//! Wire error codes and the library's error type.

use std::{fmt, io};

/// Error codes carried by RESET, STOP_SENDING and GOAWAY frames.
///
/// The numeric values are part of the wire protocol. Codes received from a peer that this
/// implementation does not know are reported as [`ErrorCode::Unknown`]; the raw value remains
/// available from the error that carried it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// Graceful termination, no error.
    NoError,
    /// The peer violated the framing protocol.
    ProtocolError,
    /// An unexpected internal failure of the sending endpoint.
    InternalError,
    /// The peer violated flow control.
    FlowControlError,
    /// A frame arrived for a stream direction that had already been closed.
    StreamClosed,
    /// A frame exceeded a size limit or had the wrong size for its type.
    FrameSizeError,
    /// The stream was refused before any application processing (safe to retry).
    RefusedStream,
    /// The stream was cancelled by the application (or abandoned without being closed).
    Cancel,
    /// The endpoints do not share a protocol version.
    IncompatibleVersion,
    /// The peer generated an excessive amount of work (for example a control-frame flood).
    ExcessiveLoad,
    /// A code that this implementation does not recognise. Never sent on the wire.
    Unknown,
}

impl ErrorCode {
    /// The 32-bit wire value, or `None` for [`ErrorCode::Unknown`].
    pub fn code(self) -> Option<u32> {
        Some(match self {
            Self::NoError => 0,
            Self::ProtocolError => 1,
            Self::InternalError => 2,
            Self::FlowControlError => 3,
            Self::StreamClosed => 4,
            Self::FrameSizeError => 5,
            Self::RefusedStream => 6,
            Self::Cancel => 7,
            Self::IncompatibleVersion => 8,
            Self::ExcessiveLoad => 9,
            Self::Unknown => return None,
        })
    }

    pub(crate) fn wire(self) -> u32 {
        self.code().unwrap_or(Self::InternalError as u32)
    }

    /// Maps a wire value to a code; unrecognised values map to [`ErrorCode::Unknown`].
    pub fn from_code(raw: u32) -> Self {
        match raw {
            0 => Self::NoError,
            1 => Self::ProtocolError,
            2 => Self::InternalError,
            3 => Self::FlowControlError,
            4 => Self::StreamClosed,
            5 => Self::FrameSizeError,
            6 => Self::RefusedStream,
            7 => Self::Cancel,
            8 => Self::IncompatibleVersion,
            9 => Self::ExcessiveLoad,
            _ => Self::Unknown,
        }
    }

    /// The Java enum constant name, used in messages so both implementations read alike.
    pub fn name(self) -> &'static str {
        match self {
            Self::NoError => "NO_ERROR",
            Self::ProtocolError => "PROTOCOL_ERROR",
            Self::InternalError => "INTERNAL_ERROR",
            Self::FlowControlError => "FLOW_CONTROL_ERROR",
            Self::StreamClosed => "STREAM_CLOSED",
            Self::FrameSizeError => "FRAME_SIZE_ERROR",
            Self::RefusedStream => "REFUSED_STREAM",
            Self::Cancel => "CANCEL",
            Self::IncompatibleVersion => "INCOMPATIBLE_VERSION",
            Self::ExcessiveLoad => "EXCESSIVE_LOAD",
            Self::Unknown => "UNKNOWN",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Every failure the multiplexer reports.
///
/// Stream I/O goes through [`std::io::Read`] and [`std::io::Write`], which return
/// [`std::io::Error`]; [`Error::from_io`] recovers this type from such an error.
#[derive(Clone, Debug)]
pub enum Error {
    /// One stream was aborted, locally or by the peer. The connection is unaffected.
    StreamReset {
        stream_id: u32,
        raw_code: u32,
        remote: bool,
    },
    /// The connection is gone, or no new streams can be opened because an endpoint is shutting
    /// down. `code` is the GOAWAY code involved, or [`ErrorCode::NoError`].
    ConnectionClosed { message: String, code: ErrorCode },
    /// The peer violated the protocol. Connection-fatal.
    Protocol { code: ErrorCode, message: String },
    /// A new stream cannot be opened right now (concurrency limit, receive-memory budget, or
    /// identifier space exhausted).
    StreamLimit(String),
    /// A read, handshake or ping did not complete in time. The stream stays usable.
    TimedOut(String),
    /// A transport failure or a local misuse (for example writing after `shutdown_output`).
    Io {
        kind: io::ErrorKind,
        message: String,
    },
}

impl Error {
    pub(crate) fn protocol(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Protocol {
            code,
            message: message.into(),
        }
    }

    pub(crate) fn closed(message: impl Into<String>) -> Self {
        Self::ConnectionClosed {
            message: message.into(),
            code: ErrorCode::NoError,
        }
    }

    pub(crate) fn io(kind: io::ErrorKind, message: impl Into<String>) -> Self {
        Self::Io {
            kind,
            message: message.into(),
        }
    }

    /// The reset or termination code associated with this error, if any.
    pub fn error_code(&self) -> ErrorCode {
        match self {
            Self::StreamReset { raw_code, .. } => ErrorCode::from_code(*raw_code),
            Self::ConnectionClosed { code, .. } | Self::Protocol { code, .. } => *code,
            _ => ErrorCode::NoError,
        }
    }

    /// Recovers the multiplexer error carried by an [`io::Error`] from stream I/O.
    pub fn from_io(error: &io::Error) -> Option<&Error> {
        error.get_ref()?.downcast_ref()
    }

    fn kind(&self) -> io::ErrorKind {
        match self {
            Self::StreamReset { .. } => io::ErrorKind::ConnectionReset,
            Self::ConnectionClosed { .. } => io::ErrorKind::ConnectionAborted,
            Self::Protocol { .. } => io::ErrorKind::InvalidData,
            Self::StreamLimit(_) => io::ErrorKind::Other,
            Self::TimedOut(_) => io::ErrorKind::TimedOut,
            Self::Io { kind, .. } => *kind,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StreamReset {
                stream_id,
                raw_code,
                remote,
            } => {
                let side = if *remote { "by the peer" } else { "locally" };
                match ErrorCode::from_code(*raw_code) {
                    ErrorCode::Unknown => write!(
                        f,
                        "Stream {stream_id} was reset {side} (error code {raw_code})"
                    ),
                    code => write!(f, "Stream {stream_id} was reset {side} ({code})"),
                }
            }
            Self::ConnectionClosed { message, .. }
            | Self::Protocol { message, .. }
            | Self::StreamLimit(message)
            | Self::TimedOut(message)
            | Self::Io { message, .. } => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        if let Some(inner) = Error::from_io(&error) {
            return inner.clone();
        }
        Self::Io {
            kind: error.kind(),
            message: error.to_string(),
        }
    }
}

impl From<Error> for io::Error {
    fn from(error: Error) -> Self {
        io::Error::new(error.kind(), error)
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
