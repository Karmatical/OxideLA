//! The Hydra Protocol side channel: a TCPModem connection the server offers with
//! Packet252EstablishChannel after it sees `protocol::HYDRA_LOGIN_DIMENSION` in our login.
//!
//! Connecting (DNS, TCP, TCPModem handshake) runs on its own thread so neither the game nor the
//! packet reader waits on it. The channel lives as long as the game [`super::network`]
//! connection that offered it; a failure is logged and never disconnects the game.

use std::{
    net::{TcpStream, ToSocketAddrs},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use tcpmodem::Multiplexer;

use crate::protocol::HYDRA_CHANNEL_HOST_LIMIT;

/// Channel protocol versions this client speaks; the TCPModem wire protocol is version 1.
pub const SUPPORTED_PROTOCOL_VERSIONS: std::ops::RangeInclusive<i32> = 1..=1;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

enum Slot {
    Idle,
    Connecting,
    Open(Arc<Multiplexer>),
    Failed,
}

struct Shared {
    slot: Mutex<Slot>,
    closed: AtomicBool,
}

/// One connection's side channel. Clones share it.
#[derive(Clone)]
pub struct HydraChannel {
    shared: Arc<Shared>,
}

impl Default for HydraChannel {
    fn default() -> Self {
        Self {
            shared: Arc::new(Shared {
                slot: Mutex::new(Slot::Idle),
                closed: AtomicBool::new(false),
            }),
        }
    }
}

fn lock(shared: &Shared) -> std::sync::MutexGuard<'_, Slot> {
    shared.slot.lock().unwrap_or_else(|e| e.into_inner())
}

impl HydraChannel {
    /// Validates a Packet252EstablishChannel and starts connecting in the background. Only the
    /// first offer per game connection is used.
    pub fn establish(&self, host: &str, port: i32, protocol_version: i32) -> Result<()> {
        ensure!(
            SUPPORTED_PROTOCOL_VERSIONS.contains(&protocol_version),
            "unsupported channel protocol version {protocol_version}"
        );
        ensure!(
            !host.is_empty() && host.encode_utf16().count() <= HYDRA_CHANNEL_HOST_LIMIT,
            "invalid channel host {host:?}"
        );
        let port = u16::try_from(port)
            .ok()
            .filter(|&p| p != 0)
            .with_context(|| format!("invalid channel port {port}"))?;
        {
            let mut slot = lock(&self.shared);
            if self.shared.closed.load(Ordering::Acquire) {
                bail!("the game connection is closing");
            }
            if !matches!(*slot, Slot::Idle) {
                bail!("a channel was already offered on this connection");
            }
            *slot = Slot::Connecting;
        }
        let shared = self.shared.clone();
        let host = host.to_owned();
        thread::Builder::new()
            .name("hydra-channel".into())
            .spawn(move || {
                let result = open(&host, port);
                let mut slot = lock(&shared);
                match result {
                    Ok(mux) if !shared.closed.load(Ordering::Acquire) => {
                        println!("Hydra channel open to {host}:{port}");
                        *slot = Slot::Open(Arc::new(mux));
                    }
                    // The game connection ended while we were connecting.
                    Ok(mux) => {
                        drop(slot);
                        drop(mux);
                    }
                    Err(error) => {
                        eprintln!("Hydra channel to {host}:{port} failed: {error:#}");
                        *slot = Slot::Failed;
                    }
                }
            })
            .context("Could not start the Hydra channel thread")?;
        Ok(())
    }

    /// The open channel, once connected and handshaken.
    #[cfg_attr(not(test), allow(dead_code))] // the entry point for features built on the channel
    pub fn multiplexer(&self) -> Option<Arc<Multiplexer>> {
        match &*lock(&self.shared) {
            Slot::Open(mux) if mux.is_open() => Some(mux.clone()),
            _ => None,
        }
    }

    /// Closes the channel without blocking the caller (TCPModem waits up to a second for the
    /// peer to acknowledge). Further offers are refused.
    pub fn close(&self) {
        self.shared.closed.store(true, Ordering::Release);
        let previous = std::mem::replace(&mut *lock(&self.shared), Slot::Failed);
        if let Slot::Open(mux) = previous {
            let _ = thread::Builder::new()
                .name("hydra-channel-close".into())
                .spawn(move || mux.close());
        }
    }
}

fn open(host: &str, port: u16) -> Result<Multiplexer> {
    let mut last_error = None;
    for address in (host, port)
        .to_socket_addrs()
        .with_context(|| format!("Cannot resolve {host}"))?
    {
        match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(socket) => {
                return Multiplexer::new(socket).context("TCPModem handshake failed");
            }
            Err(error) => last_error = Some(error),
        }
    }
    match last_error {
        Some(error) => Err(error).context("Cannot connect"),
        None => bail!("{host} has no addresses"),
    }
}
