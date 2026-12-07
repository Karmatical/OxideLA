//! Validated operational limits, mirroring the Java `MultiplexerConfig`.

use std::{fmt, time::Duration};

use crate::codec::{MAX_FRAME_PAYLOAD, MIN_FRAME_PAYLOAD};

const KIB: u32 = 1024;
const MIB: u32 = 1024 * KIB;
/// Largest window allowed; kept well below 2^31 so window arithmetic cannot overflow.
const MAX_WINDOW_LIMIT: u32 = 1 << 30;

/// Immutable limits of a [`crate::Multiplexer`]. Build with [`MultiplexerConfig::builder`].
///
/// The first three values are advertised to the peer in HELLO; the rest are local.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiplexerConfig {
    max_frame_payload: u32,
    max_concurrent_streams: u32,
    initial_stream_window: u32,
    max_stream_window: u32,
    connection_receive_buffer: u64,
    stream_send_buffer: u32,
    connection_send_buffer: u64,
    scheduling_quantum: u32,
    handshake_timeout: Duration,
    tcp_nodelay: bool,
}

impl Default for MultiplexerConfig {
    fn default() -> Self {
        Self::builder()
            .build()
            .expect("the default configuration is valid")
    }
}

impl MultiplexerConfig {
    pub fn builder() -> MultiplexerConfigBuilder {
        MultiplexerConfigBuilder::default()
    }

    /// A builder initialised with this configuration's values.
    pub fn to_builder(&self) -> MultiplexerConfigBuilder {
        MultiplexerConfigBuilder {
            max_frame_payload: self.max_frame_payload,
            max_concurrent_streams: self.max_concurrent_streams,
            initial_stream_window: self.initial_stream_window,
            max_stream_window: self.max_stream_window,
            connection_receive_buffer: Some(self.connection_receive_buffer),
            stream_send_buffer: self.stream_send_buffer,
            connection_send_buffer: self.connection_send_buffer,
            scheduling_quantum: self.scheduling_quantum,
            handshake_timeout: self.handshake_timeout,
            tcp_nodelay: self.tcp_nodelay,
        }
    }

    /// Largest DATA payload this endpoint accepts (advertised to the peer).
    pub fn max_frame_payload(&self) -> u32 {
        self.max_frame_payload
    }

    /// Concurrently active streams the peer may open (advertised); also caps local streams.
    pub fn max_concurrent_streams(&self) -> u32 {
        self.max_concurrent_streams
    }

    /// Receive window every stream starts with (advertised to the peer).
    pub fn initial_stream_window(&self) -> u32 {
        self.initial_stream_window
    }

    /// Upper bound for automatic receive-window growth of a single stream.
    pub fn max_stream_window(&self) -> u32 {
        self.max_stream_window
    }

    /// Upper bound for all buffered inbound data.
    pub fn connection_receive_buffer(&self) -> u64 {
        self.connection_receive_buffer
    }

    /// Bytes buffered per stream that were written but not yet sent.
    pub fn stream_send_buffer(&self) -> u32 {
        self.stream_send_buffer
    }

    /// Bytes buffered across all streams that were written but not yet sent (plus a small
    /// per-stream reserve, see the crate documentation).
    pub fn connection_send_buffer(&self) -> u64 {
        self.connection_send_buffer
    }

    /// Bytes a stream may send per scheduling turn, multiplied by its weight.
    pub fn scheduling_quantum(&self) -> u32 {
        self.scheduling_quantum
    }

    /// How long [`crate::Multiplexer::new`] waits for the peer's handshake.
    pub fn handshake_timeout(&self) -> Duration {
        self.handshake_timeout
    }

    /// Whether `TCP_NODELAY` is enabled on the socket (the writer coalesces frames itself).
    pub fn tcp_nodelay(&self) -> bool {
        self.tcp_nodelay
    }
}

/// Builder for [`MultiplexerConfig`]; [`build`](Self::build) validates every value.
#[derive(Clone, Debug)]
pub struct MultiplexerConfigBuilder {
    max_frame_payload: u32,
    max_concurrent_streams: u32,
    initial_stream_window: u32,
    max_stream_window: u32,
    connection_receive_buffer: Option<u64>,
    stream_send_buffer: u32,
    connection_send_buffer: u64,
    scheduling_quantum: u32,
    handshake_timeout: Duration,
    tcp_nodelay: bool,
}

impl Default for MultiplexerConfigBuilder {
    fn default() -> Self {
        Self {
            max_frame_payload: 16 * KIB,
            max_concurrent_streams: 128,
            initial_stream_window: 64 * KIB,
            max_stream_window: MIB,
            connection_receive_buffer: None,
            stream_send_buffer: 64 * KIB,
            connection_send_buffer: 4 * u64::from(MIB),
            scheduling_quantum: 16 * KIB,
            handshake_timeout: Duration::from_secs(10),
            tcp_nodelay: true,
        }
    }
}

/// An invalid [`MultiplexerConfig`] value or combination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError(String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

impl MultiplexerConfigBuilder {
    /// Range 1 KiB ..= 16 MiB. Default 16 KiB.
    pub fn max_frame_payload(mut self, bytes: u32) -> Self {
        self.max_frame_payload = bytes;
        self
    }

    /// Range 1 ..= 1,048,576. Default 128.
    pub fn max_concurrent_streams(mut self, streams: u32) -> Self {
        self.max_concurrent_streams = streams;
        self
    }

    /// Range 1 KiB ..= 1 GiB. Default 64 KiB.
    pub fn initial_stream_window(mut self, bytes: u32) -> Self {
        self.initial_stream_window = bytes;
        self
    }

    /// Range initial window ..= 1 GiB. Default 1 MiB. Equal to the initial window disables growth.
    pub fn max_stream_window(mut self, bytes: u32) -> Self {
        self.max_stream_window = bytes;
        self
    }

    /// At least `2 * max_concurrent_streams * initial_stream_window`. Defaults to that plus 16 MiB.
    pub fn connection_receive_buffer(mut self, bytes: u64) -> Self {
        self.connection_receive_buffer = Some(bytes);
        self
    }

    /// Range 1 KiB ..= 1 GiB. Default 64 KiB.
    pub fn stream_send_buffer(mut self, bytes: u32) -> Self {
        self.stream_send_buffer = bytes;
        self
    }

    /// At least `stream_send_buffer`. Default 4 MiB.
    pub fn connection_send_buffer(mut self, bytes: u64) -> Self {
        self.connection_send_buffer = bytes;
        self
    }

    /// Range 512 B ..= 16 MiB. Default 16 KiB.
    pub fn scheduling_quantum(mut self, bytes: u32) -> Self {
        self.scheduling_quantum = bytes;
        self
    }

    /// Must be positive. Default 10 seconds.
    pub fn handshake_timeout(mut self, timeout: Duration) -> Self {
        self.handshake_timeout = timeout;
        self
    }

    /// Default `true`.
    pub fn tcp_nodelay(mut self, enabled: bool) -> Self {
        self.tcp_nodelay = enabled;
        self
    }

    pub fn build(self) -> Result<MultiplexerConfig, ConfigError> {
        check_range(
            "maxFramePayload",
            self.max_frame_payload.into(),
            MIN_FRAME_PAYLOAD.into(),
            MAX_FRAME_PAYLOAD.into(),
        )?;
        check_range(
            "maxConcurrentStreams",
            self.max_concurrent_streams.into(),
            1,
            1 << 20,
        )?;
        check_range(
            "initialStreamWindow",
            self.initial_stream_window.into(),
            KIB.into(),
            MAX_WINDOW_LIMIT.into(),
        )?;
        check_range(
            "maxStreamWindow",
            self.max_stream_window.into(),
            self.initial_stream_window.into(),
            MAX_WINDOW_LIMIT.into(),
        )?;
        check_range(
            "streamSendBuffer",
            self.stream_send_buffer.into(),
            KIB.into(),
            MAX_WINDOW_LIMIT.into(),
        )?;
        check_range(
            "schedulingQuantum",
            self.scheduling_quantum.into(),
            512,
            (16 * MIB).into(),
        )?;
        if self.connection_send_buffer < u64::from(self.stream_send_buffer) {
            return Err(ConfigError(format!(
                "connectionSendBuffer ({}) must be at least streamSendBuffer ({})",
                self.connection_send_buffer, self.stream_send_buffer
            )));
        }
        if self.handshake_timeout.is_zero() {
            return Err(ConfigError("handshakeTimeout must be positive".into()));
        }
        let reserve =
            2 * u64::from(self.max_concurrent_streams) * u64::from(self.initial_stream_window);
        let connection_receive_buffer = match self.connection_receive_buffer {
            None => reserve + 16 * u64::from(MIB),
            Some(bytes) if bytes < reserve => {
                return Err(ConfigError(format!(
                    "connectionReceiveBuffer ({bytes}) must be at least 2 * maxConcurrentStreams * \
                     initialStreamWindow ({reserve}) so that every stream can be granted its \
                     initial window; lower maxConcurrentStreams or initialStreamWindow, or raise \
                     the buffer"
                )));
            }
            Some(bytes) => bytes,
        };
        Ok(MultiplexerConfig {
            max_frame_payload: self.max_frame_payload,
            max_concurrent_streams: self.max_concurrent_streams,
            initial_stream_window: self.initial_stream_window,
            max_stream_window: self.max_stream_window,
            connection_receive_buffer,
            stream_send_buffer: self.stream_send_buffer,
            connection_send_buffer: self.connection_send_buffer,
            scheduling_quantum: self.scheduling_quantum,
            handshake_timeout: self.handshake_timeout,
            tcp_nodelay: self.tcp_nodelay,
        })
    }
}

fn check_range(name: &str, value: u64, min: u64, max: u64) -> Result<(), ConfigError> {
    if value < min || value > max {
        return Err(ConfigError(format!(
            "{name} must be in [{min}, {max}] but was {value}"
        )));
    }
    Ok(())
}
