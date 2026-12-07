//! TCP socket multiplexing: many independent, flow-controlled, bidirectional byte streams over a
//! single [`std::net::TcpStream`].
//!
//! This is a port of the Java TCPModem library and is wire-compatible with it (protocol
//! version 1): a Rust endpoint and a Java `SocketMultiplexer` can talk to each other directly.
//! Error semantics, flow control, window growth, scheduling and the lifecycle rules follow the
//! Java implementation.
//!
//! ```no_run
//! use std::{io::{Read, Write}, net::TcpStream};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let mux = tcpmodem::Multiplexer::new(TcpStream::connect("127.0.0.1:9000")?)?;
//! let mut out = mux.create_stream()?;        // open a stream to the peer
//! out.write_all(b"request")?;
//! out.shutdown_output();                      // FIN: the peer reads EOF after the data
//!
//! let mut incoming = mux.accept_stream()?;   // accept a stream the peer opened
//! let mut body = Vec::new();
//! incoming.read_to_end(&mut body)?;
//! mux.shutdown_gracefully(std::time::Duration::from_secs(5));
//! # Ok(()) }
//! ```
//!
//! # Wire protocol (version 1)
//!
//! Every frame has a 12-byte big-endian header: type u8, flags u8, reserved u16 (0),
//! stream id u32 (top bit reserved), payload length u32. Types: DATA 0 (FIN 0x1), OPEN 1,
//! WINDOW_UPDATE 2, RESET 3, STOP_SENDING 4, PING 5 (ACK 0x1), GOAWAY 6, HELLO 7. HELLO carries
//! magic `0x544D5558`, a version range, a random nonce (the larger, compared as signed 64-bit,
//! allocates odd stream ids) and settings MAX_FRAME_PAYLOAD (1), INITIAL_STREAM_WINDOW (2) and
//! MAX_CONCURRENT_STREAMS (3).
//!
//! # Threads
//!
//! Each multiplexer runs a reader and a writer thread. No thread is created per stream. Like the
//! Java library, all streams share one TCP connection, so TCP head-of-line blocking applies.

mod codec;
mod config;
mod decoder;
mod error;
mod hello;
mod manager;
mod mux;
mod reader;
mod scheduler;
mod stream;

pub use config::{ConfigError, MultiplexerConfig, MultiplexerConfigBuilder};
pub use error::{Error, ErrorCode, Result};
pub use mux::{Multiplexer, MultiplexerListener, State, VirtualStream};

/// Locks a mutex, ignoring poisoning: every critical section leaves its state consistent before
/// anything that could panic.
pub(crate) fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests;
