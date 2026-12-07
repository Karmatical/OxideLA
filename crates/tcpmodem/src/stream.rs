//! Internal state of one logical stream (port of the Java `MuxStream`).
//!
//! Locking:
//! - inbound state is guarded by `inbound`; while holding it only the stream manager's lock may
//!   be taken (for window growth);
//! - outbound state is guarded by `out`, which is only ever locked while the scheduler lock is
//!   held, and never together with another stream's `out`;
//! - `write_mutex` serialises application writes and is taken before the scheduler lock.
//!
//! A stream is *finished* once both directions are done at the protocol level: inbound when the
//! peer's FIN was received, outbound when the local FIN was encoded; a reset finishes both.

use std::{
    collections::VecDeque,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};

use crate::{
    config::MultiplexerConfig,
    error::{Error, ErrorCode, Result},
    lock,
    mux::Inner,
};

pub(crate) const INPUT_DONE: u8 = 1;
pub(crate) const OUTPUT_DONE: u8 = 2;
pub(crate) const ALL_DONE: u8 = INPUT_DONE | OUTPUT_DONE;

/// What to do with a DATA frame whose header just arrived.
pub(crate) enum DataDisposition {
    Accept,
    Discard,
    FlowControlViolation,
    AfterFin,
}

struct Inbound {
    buf: VecDeque<u8>,
    recv_window: u64,
    /// Credit the peer still holds (bytes it may send before needing an update).
    recv_remaining: u64,
    /// Bytes consumed by the application that were not yet re-credited to the peer.
    recv_unacked: u64,
    /// Whether the receive-window reservation was returned to the connection budget.
    memory_released: bool,
    fin_received: bool,
    input_shutdown: bool,
    input_done_reported: bool,
    error: Option<Error>,
}

/// Outbound state; only accessed with the scheduler lock held.
pub(crate) struct Outbound {
    pub buf: VecDeque<u8>,
    pub send_window: u64,
    pub fin_sent: bool,
    /// Set once the peer sent STOP_SENDING.
    pub stop_code: Option<ErrorCode>,
    /// Set once the stream was reset; writes fail with it.
    pub error: Option<Error>,
    pub in_ready_queue: bool,
    pub in_credit_queue: bool,
    pub pending_credit: u64,
    pub weight: u32,
    pub turn_remaining: i64,
    pub last_batch_seq: u64,
}

pub(crate) struct StreamCore {
    pub id: u32,
    pub locally_initiated: bool,
    max_recv_window: u64,
    done_bits: AtomicU8,
    released: AtomicBool,
    reset_code: Mutex<Option<ErrorCode>>,
    read_timeout: Mutex<Option<Duration>>,
    /// Written with the scheduler lock held; read anywhere.
    pub output_shutdown: AtomicBool,
    inbound: Mutex<Inbound>,
    readable: Condvar,
    pub out: Mutex<Outbound>,
    /// Waited on with the scheduler lock.
    pub writable: Condvar,
    pub blocked_writers: AtomicU32,
    pub waiting_for_connection_space: AtomicBool,
    pub write_mutex: Mutex<()>,
}

impl StreamCore {
    pub fn new(
        id: u32,
        locally_initiated: bool,
        config: &MultiplexerConfig,
        initial_send_window: u32,
    ) -> Self {
        let window = u64::from(config.initial_stream_window());
        Self {
            id,
            locally_initiated,
            max_recv_window: config.max_stream_window().into(),
            done_bits: AtomicU8::new(0),
            released: AtomicBool::new(false),
            reset_code: Mutex::new(None),
            read_timeout: Mutex::new(None),
            output_shutdown: AtomicBool::new(false),
            inbound: Mutex::new(Inbound {
                buf: VecDeque::new(),
                recv_window: window,
                recv_remaining: window,
                recv_unacked: 0,
                memory_released: false,
                fin_received: false,
                input_shutdown: false,
                input_done_reported: false,
                error: None,
            }),
            readable: Condvar::new(),
            out: Mutex::new(Outbound {
                buf: VecDeque::new(),
                send_window: initial_send_window.into(),
                fin_sent: false,
                stop_code: None,
                error: None,
                in_ready_queue: false,
                in_credit_queue: false,
                pending_credit: 0,
                weight: 1,
                turn_remaining: 0,
                last_batch_seq: 0,
            }),
            writable: Condvar::new(),
            blocked_writers: AtomicU32::new(0),
            waiting_for_connection_space: AtomicBool::new(false),
            write_mutex: Mutex::new(()),
        }
    }

    pub fn reset_code(&self) -> Option<ErrorCode> {
        *lock(&self.reset_code)
    }

    pub fn set_reset_code(&self, code: ErrorCode) {
        *lock(&self.reset_code) = Some(code);
    }

    pub fn read_timeout(&self) -> Option<Duration> {
        *lock(&self.read_timeout)
    }

    pub fn set_read_timeout(&self, timeout: Option<Duration>) {
        *lock(&self.read_timeout) = timeout.filter(|t| !t.is_zero());
    }

    // ============================================================ application reads

    /// Reads buffered data; `Ok(0)` at end of stream (or for an empty `dst`).
    pub fn read(self: &Arc<Self>, inner: &Inner, dst: &mut [u8]) -> Result<usize> {
        if dst.is_empty() {
            return Ok(0);
        }
        let (n, credit, freed);
        {
            let mut g = lock(&self.inbound);
            g = match self.await_data(g)? {
                Some(g) => g,
                None => return Ok(0),
            };
            n = dst.len().min(g.buf.len());
            let (a, b) = g.buf.as_slices();
            let first = n.min(a.len());
            dst[..first].copy_from_slice(&a[..first]);
            dst[first..n].copy_from_slice(&b[..n - first]);
            g.buf.drain(..n);
            if g.buf.is_empty() && g.buf.capacity() > 64 * 1024 {
                g.buf.shrink_to(64 * 1024);
            }
            credit = self.credit_for_consumed(inner, &mut g, n as u64);
            freed = Self::memory_to_release(&mut g);
        }
        if credit > 0 {
            inner.scheduler.queue_credit(self, credit);
        }
        release_memory(inner, freed);
        Ok(n)
    }

    pub fn available(&self) -> usize {
        lock(&self.inbound).buf.len()
    }

    /// Waits until data is buffered; `None` at end of stream.
    fn await_data<'a>(
        &self,
        mut g: std::sync::MutexGuard<'a, Inbound>,
    ) -> Result<Option<std::sync::MutexGuard<'a, Inbound>>> {
        let deadline = self.read_timeout().map(|t| Instant::now() + t);
        while g.buf.is_empty() {
            if g.input_shutdown || g.fin_received {
                return Ok(None);
            }
            if let Some(error) = &g.error {
                return Err(error.clone());
            }
            g = match deadline {
                None => self.readable.wait(g).unwrap_or_else(|e| e.into_inner()),
                Some(deadline) => {
                    let now = Instant::now();
                    if now >= deadline {
                        return Err(Error::TimedOut(format!(
                            "Read timed out on stream {}",
                            self.id
                        )));
                    }
                    self.readable
                        .wait_timeout(g, deadline - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0
                }
            };
        }
        Ok(Some(g))
    }

    /// Accounts for consumed bytes and decides whether to re-credit the peer: credit goes back in
    /// batches of at least half a window, and the window doubles (bounded by the stream maximum
    /// and the connection growth budget) while the reader keeps up.
    fn credit_for_consumed(&self, inner: &Inner, g: &mut Inbound, n: u64) -> u64 {
        if g.fin_received || g.input_shutdown || g.error.is_some() {
            return 0;
        }
        g.recv_unacked += n;
        if g.recv_unacked < g.recv_window >> 1 {
            return 0;
        }
        let mut growth = 0;
        if (g.buf.len() as u64) <= g.recv_window >> 2 && g.recv_window < self.max_recv_window {
            // lock order: inbound -> stream manager (the manager never takes inbound)
            growth = inner
                .manager
                .try_acquire_growth(g.recv_window.min(self.max_recv_window - g.recv_window));
            g.recv_window += growth;
        }
        let credit = g.recv_unacked + growth;
        g.recv_remaining += credit;
        g.recv_unacked = 0;
        credit
    }

    /// The reservation to give back (the current window) once nothing more can be buffered and
    /// the buffer is empty, or 0.
    fn memory_to_release(g: &mut Inbound) -> u64 {
        if !g.memory_released
            && (g.fin_received || g.input_shutdown || g.error.is_some())
            && g.buf.is_empty()
        {
            g.memory_released = true;
            return g.recv_window;
        }
        0
    }

    pub fn shutdown_input(self: &Arc<Self>, inner: &Inner) {
        let (send_stop, freed);
        {
            let mut g = lock(&self.inbound);
            if g.input_shutdown {
                return;
            }
            g.input_shutdown = true;
            g.buf = VecDeque::new();
            self.readable.notify_all();
            send_stop = !g.fin_received && g.error.is_none();
            freed = Self::memory_to_release(&mut g);
        }
        if send_stop {
            inner.scheduler.enqueue_stop_sending(self);
        }
        release_memory(inner, freed);
    }

    // ============================================================ inbound, reader thread

    /// Validates a DATA frame against stream state and flow control before its payload is read.
    pub fn on_data_begin(&self, length: u32) -> DataDisposition {
        let mut g = lock(&self.inbound);
        if g.error.is_some() {
            return DataDisposition::Discard;
        }
        if g.fin_received {
            return DataDisposition::AfterFin;
        }
        if u64::from(length) > g.recv_remaining {
            return DataDisposition::FlowControlViolation;
        }
        g.recv_remaining -= u64::from(length);
        if g.input_shutdown {
            DataDisposition::Discard
        } else {
            DataDisposition::Accept
        }
    }

    pub fn on_data_chunk(&self, chunk: &[u8]) {
        let mut g = lock(&self.inbound);
        if g.error.is_some() || g.input_shutdown {
            return; // reset or shut down while the frame was arriving
        }
        let was_empty = g.buf.is_empty();
        g.buf.extend(chunk);
        if was_empty {
            self.readable.notify_all();
        }
    }

    pub fn on_fin(self: &Arc<Self>, inner: &Inner) {
        let (input_done, freed);
        {
            let mut g = lock(&self.inbound);
            if g.fin_received {
                return;
            }
            g.fin_received = true;
            self.readable.notify_all();
            input_done = !g.input_done_reported;
            g.input_done_reported = true;
            freed = Self::memory_to_release(&mut g);
        }
        release_memory(inner, freed);
        if input_done {
            self.mark_done(inner, INPUT_DONE);
        }
    }

    /// Terminates the inbound direction with an error. Buffered data stays readable unless
    /// `discard_buffered` is set and the peer had not finished its direction.
    pub fn fail_inbound(&self, inner: &Inner, error: Error, discard_buffered: bool) {
        let freed;
        {
            let mut g = lock(&self.inbound);
            if g.error.is_some() {
                return;
            }
            g.error = Some(error);
            if discard_buffered && !g.fin_received {
                g.buf = VecDeque::new();
            }
            self.readable.notify_all();
            freed = Self::memory_to_release(&mut g);
        }
        release_memory(inner, freed);
    }

    pub fn is_input_shutdown(&self) -> bool {
        lock(&self.inbound).input_shutdown
    }

    pub fn is_fin_received(&self) -> bool {
        lock(&self.inbound).fin_received
    }

    // ============================================================ lifecycle

    pub fn mark_done(self: &Arc<Self>, inner: &Inner, bits: u8) {
        let prev = self.done_bits.fetch_or(bits, Ordering::AcqRel);
        if prev != ALL_DONE && prev | bits == ALL_DONE {
            inner.on_stream_finished(self);
        }
    }

    pub fn is_fully_done(&self) -> bool {
        self.done_bits.load(Ordering::Acquire) == ALL_DONE
    }

    pub fn mark_released(&self) -> bool {
        !self.released.swap(true, Ordering::AcqRel)
    }

    pub fn is_released(&self) -> bool {
        self.released.load(Ordering::Acquire)
    }
}

fn release_memory(inner: &Inner, freed: u64) {
    if freed > 0 {
        inner.manager.release_receive_memory(freed);
    }
}
