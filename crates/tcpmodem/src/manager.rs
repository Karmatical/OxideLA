//! Registry of active streams: identifier allocation, concurrency limits, the accept queue and the
//! connection-wide receive budget (port of the Java `StreamManager`).
//!
//! The endpoint with the larger handshake nonce allocates odd identifiers, the other even ones.
//! Identifiers strictly increase and are never reused, so a frame for an identifier that was used
//! before but is no longer registered refers to a closed stream, and one above the highest opened
//! refers to an idle stream (a protocol violation).
//!
//! Lock order: the scheduler lock and a stream's inbound lock may be held when calling in here,
//! never the other way round. The connection state lock is a leaf and may be taken from here.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};

use crate::{
    codec::MAX_STREAM_ID,
    config::MultiplexerConfig,
    error::{Error, ErrorCode, Result},
    lock,
    mux::Inner,
    stream::StreamCore,
};

struct State {
    streams: HashMap<u32, Arc<StreamCore>>,
    accept_queue: VecDeque<Arc<StreamCore>>,
    local_odd: bool,
    next_local_id: u64,
    last_local_id: u32,
    last_remote_id: u32,
    local_active: u32,
    remote_active: u32,
    peer_initial_window: u32,
    peer_max_concurrent_streams: u32,
    reserved_receive: u64,
    terminated: bool,
}

pub(crate) struct StreamManager {
    config: MultiplexerConfig,
    receive_budget: u64,
    state: Mutex<State>,
    changed: Condvar,
}

impl StreamManager {
    pub fn new(config: &MultiplexerConfig) -> Self {
        Self {
            config: config.clone(),
            receive_budget: config.connection_receive_buffer(),
            state: Mutex::new(State {
                streams: HashMap::new(),
                accept_queue: VecDeque::new(),
                local_odd: false,
                next_local_id: 2,
                last_local_id: 0,
                last_remote_id: 0,
                local_active: 0,
                remote_active: 0,
                peer_initial_window: 0,
                peer_max_concurrent_streams: 0,
                reserved_receive: 0,
                terminated: false,
            }),
            changed: Condvar::new(),
        }
    }

    pub fn on_handshake(
        &self,
        local_odd: bool,
        peer_initial_window: u32,
        peer_max_concurrent_streams: u32,
    ) {
        let mut st = lock(&self.state);
        st.local_odd = local_odd;
        st.next_local_id = if local_odd { 1 } else { 2 };
        st.peer_initial_window = peer_initial_window;
        st.peer_max_concurrent_streams = peer_max_concurrent_streams;
    }

    /// Allocates and registers a locally initiated stream. Called with the scheduler lock held.
    pub fn open_local(&self) -> Result<Arc<StreamCore>> {
        let mut st = lock(&self.state);
        if st.terminated {
            return Err(Error::closed("Connection is closed"));
        }
        let limit = self
            .config
            .max_concurrent_streams()
            .min(st.peer_max_concurrent_streams);
        if st.local_active >= limit {
            let whose = if limit == st.peer_max_concurrent_streams {
                ", advertised by the peer)"
            } else {
                ", local limit)"
            };
            return Err(Error::StreamLimit(format!(
                "Concurrent stream limit reached ({limit}{whose}"
            )));
        }
        if st.next_local_id > MAX_STREAM_ID {
            return Err(Error::StreamLimit(
                "Stream identifier space of this connection is exhausted".into(),
            ));
        }
        let window = u64::from(self.config.initial_stream_window());
        if st.reserved_receive + window > self.receive_budget {
            return Err(Error::StreamLimit(format!(
                "Connection receive buffer exhausted by unread data ({} of {} bytes reserved)",
                st.reserved_receive, self.receive_budget
            )));
        }
        st.reserved_receive += window;
        let id = st.next_local_id as u32;
        st.next_local_id += 2;
        st.last_local_id = id;
        let s = Arc::new(StreamCore::new(
            id,
            true,
            &self.config,
            st.peer_initial_window,
        ));
        st.streams.insert(id, s.clone());
        st.local_active += 1;
        Ok(s)
    }

    /// Validates the identifier of a peer OPEN frame; violations are connection-fatal.
    pub fn check_remote_open(&self, id: u32) -> Result<()> {
        let mut st = lock(&self.state);
        if !is_remote_id(&st, id) {
            return Err(Error::protocol(
                ErrorCode::ProtocolError,
                format!(
                    "Peer opened stream {id} with an identifier of the locally allocated parity"
                ),
            ));
        }
        if id <= st.last_remote_id {
            return Err(Error::protocol(
                ErrorCode::ProtocolError,
                format!(
                    "Peer opened stream {id} but identifiers must increase (last was {})",
                    st.last_remote_id
                ),
            ));
        }
        st.last_remote_id = id;
        Ok(())
    }

    /// Registers a peer-initiated stream, or returns `None` if it must be refused.
    pub fn open_remote(&self, id: u32) -> Option<Arc<StreamCore>> {
        let mut st = lock(&self.state);
        let window = u64::from(self.config.initial_stream_window());
        if st.terminated
            || st.remote_active >= self.config.max_concurrent_streams()
            || st.reserved_receive + window > self.receive_budget
        {
            return None;
        }
        st.reserved_receive += window;
        let s = Arc::new(StreamCore::new(
            id,
            false,
            &self.config,
            st.peer_initial_window,
        ));
        st.streams.insert(id, s.clone());
        st.remote_active += 1;
        st.accept_queue.push_back(s.clone());
        self.changed.notify_all();
        Some(s)
    }

    pub fn get(&self, id: u32) -> Option<Arc<StreamCore>> {
        lock(&self.state).streams.get(&id).cloned()
    }

    /// `true` if no stream with this identifier was ever opened.
    pub fn is_idle(&self, id: u32) -> bool {
        let st = lock(&self.state);
        if is_remote_id(&st, id) {
            id > st.last_remote_id
        } else {
            id > st.last_local_id
        }
    }

    /// Waits for a peer-initiated stream; `None` on timeout. `timeout: None` waits indefinitely.
    pub fn accept(
        &self,
        inner: &Inner,
        timeout: Option<Duration>,
    ) -> Result<Option<Arc<StreamCore>>> {
        let deadline = timeout.map(|t| Instant::now() + t);
        let mut st = lock(&self.state);
        loop {
            while let Some(s) = st.accept_queue.pop_front() {
                if s.reset_code().is_none() {
                    return Ok(Some(s)); // possibly finished: its received data is still readable
                }
            }
            if st.terminated {
                return Err(inner.closed_error());
            }
            st = match deadline {
                None => self.changed.wait(st).unwrap_or_else(|e| e.into_inner()),
                Some(deadline) => {
                    let now = Instant::now();
                    if now >= deadline {
                        return Ok(None);
                    }
                    self.changed
                        .wait_timeout(st, deadline - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0
                }
            };
        }
    }

    /// Removes and returns a stream waiting to be accepted, without blocking.
    pub fn poll_pending_accept(&self) -> Option<Arc<StreamCore>> {
        lock(&self.state).accept_queue.pop_front()
    }

    pub fn pending_accept_count(&self) -> usize {
        lock(&self.state).accept_queue.len()
    }

    /// Reserves up to `wanted` bytes of window growth, keeping enough headroom for every free
    /// stream slot to receive its initial window.
    pub fn try_acquire_growth(&self, wanted: u64) -> u64 {
        let mut st = lock(&self.state);
        if st.terminated {
            return 0;
        }
        let free_slots = (2 * i64::from(self.config.max_concurrent_streams())
            - i64::from(st.local_active)
            - i64::from(st.remote_active))
        .max(0);
        let headroom = self.receive_budget as i64
            - st.reserved_receive as i64
            - free_slots * i64::from(self.config.initial_stream_window());
        let grant = headroom.min(wanted as i64);
        if grant <= 0 {
            return 0;
        }
        st.reserved_receive += grant as u64;
        grant as u64
    }

    /// Returns a stream's receive-window reservation.
    pub fn release_receive_memory(&self, bytes: u64) {
        let mut st = lock(&self.state);
        st.reserved_receive = st.reserved_receive.saturating_sub(bytes);
    }

    /// Unregisters a finished stream and releases its concurrency slot.
    pub fn release(&self, s: &Arc<StreamCore>) {
        let mut st = lock(&self.state);
        if st.streams.get(&s.id).is_some_and(|r| Arc::ptr_eq(r, s)) {
            st.streams.remove(&s.id);
            if s.locally_initiated {
                st.local_active -= 1;
            } else {
                st.remote_active -= 1;
            }
            self.changed.notify_all();
        }
    }

    /// Marks the registry terminated and returns all streams that were active.
    pub fn terminate(&self) -> Vec<Arc<StreamCore>> {
        let mut st = lock(&self.state);
        st.terminated = true;
        let snapshot = st.streams.drain().map(|(_, s)| s).collect();
        st.accept_queue.clear();
        st.local_active = 0;
        st.remote_active = 0;
        self.changed.notify_all();
        snapshot
    }

    pub fn active_count(&self) -> usize {
        lock(&self.state).streams.len()
    }

    /// Waits until no stream is active; `false` on timeout.
    pub fn await_no_active_streams(&self, deadline: Instant) -> bool {
        let mut st = lock(&self.state);
        while !st.streams.is_empty() && !st.terminated {
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            st = self
                .changed
                .wait_timeout(st, deadline - now)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        true
    }
}

fn is_remote_id(st: &State, id: u32) -> bool {
    (id & 1 == 1) != st.local_odd
}
