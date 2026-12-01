//! Wire format constants, frame encoders and header validation.
//!
//! ```text
//!  0               1               2               3
//! +---------------+---------------+-------------------------------+
//! |  Frame Type   |     Flags     |      Reserved (must be 0)     |
//! +---------------+---------------+-------------------------------+
//! |R|                      Stream ID (31 bits)                    |
//! +---------------------------------------------------------------+
//! |                    Payload Length (unsigned)                  |
//! +---------------------------------------------------------------+
//! |                       Payload (variable)                    ...
//! ```
//!
//! All integers are big-endian. Byte-for-byte identical to the Java `FrameCodec`.

use crate::error::{Error, ErrorCode, Result};

pub(crate) const HEADER_SIZE: usize = 12;

pub(crate) const TYPE_DATA: u8 = 0;
pub(crate) const TYPE_OPEN: u8 = 1;
pub(crate) const TYPE_WINDOW_UPDATE: u8 = 2;
pub(crate) const TYPE_RESET: u8 = 3;
pub(crate) const TYPE_STOP_SENDING: u8 = 4;
pub(crate) const TYPE_PING: u8 = 5;
pub(crate) const TYPE_GOAWAY: u8 = 6;
pub(crate) const TYPE_HELLO: u8 = 7;
const MAX_TYPE: u8 = TYPE_HELLO;

/// DATA: last frame of the sender's direction of the stream (half-close).
pub(crate) const FLAG_FIN: u8 = 0x1;
/// PING: this frame acknowledges a PING.
pub(crate) const FLAG_ACK: u8 = 0x1;

pub(crate) const MAX_STREAM_ID: u64 = 0x7FFF_FFFF;
/// Largest flow-control window a sender may accumulate.
pub(crate) const MAX_SEND_WINDOW: u64 = 0x7FFF_FFFF;

pub(crate) const MIN_FRAME_PAYLOAD: u32 = 1024;
pub(crate) const MAX_FRAME_PAYLOAD: u32 = 16 * 1024 * 1024;

pub(crate) const MAX_GOAWAY_MESSAGE: usize = 256;
pub(crate) const MAX_HELLO_PAYLOAD: u32 = 1024;
/// Upper bound of any non-DATA payload; sizes the decoder's control buffer.
pub(crate) const MAX_CONTROL_PAYLOAD: usize = MAX_HELLO_PAYLOAD as usize;

pub(crate) fn type_name(ty: u8) -> String {
    const NAMES: [&str; 8] = [
        "DATA",
        "OPEN",
        "WINDOW_UPDATE",
        "RESET",
        "STOP_SENDING",
        "PING",
        "GOAWAY",
        "HELLO",
    ];
    NAMES
        .get(usize::from(ty))
        .map_or_else(|| format!("0x{ty:x}"), |name| (*name).to_owned())
}

pub(crate) fn get_u16(b: &[u8], off: usize) -> u16 {
    u16::from_be_bytes([b[off], b[off + 1]])
}

pub(crate) fn get_u32(b: &[u8], off: usize) -> u32 {
    u32::from_be_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

pub(crate) fn get_u64(b: &[u8], off: usize) -> u64 {
    (u64::from(get_u32(b, off)) << 32) | u64::from(get_u32(b, off + 4))
}

pub(crate) fn write_header(b: &mut [u8], ty: u8, flags: u8, stream_id: u32, length: u32) {
    b[0] = ty;
    b[1] = flags;
    b[2] = 0;
    b[3] = 0;
    b[4..8].copy_from_slice(&stream_id.to_be_bytes());
    b[8..12].copy_from_slice(&length.to_be_bytes());
}

fn frame(ty: u8, flags: u8, stream_id: u32, payload: &[u8]) -> Vec<u8> {
    let mut f = vec![0; HEADER_SIZE + payload.len()];
    write_header(&mut f, ty, flags, stream_id, payload.len() as u32);
    f[HEADER_SIZE..].copy_from_slice(payload);
    f
}

pub(crate) fn open(stream_id: u32) -> Vec<u8> {
    frame(TYPE_OPEN, 0, stream_id, &[])
}

pub(crate) fn reset(stream_id: u32, code: ErrorCode) -> Vec<u8> {
    frame(TYPE_RESET, 0, stream_id, &code.wire().to_be_bytes())
}

pub(crate) fn stop_sending(stream_id: u32, code: ErrorCode) -> Vec<u8> {
    frame(TYPE_STOP_SENDING, 0, stream_id, &code.wire().to_be_bytes())
}

pub(crate) fn ping(ack: bool, opaque: u64) -> Vec<u8> {
    let flags = if ack { FLAG_ACK } else { 0 };
    frame(TYPE_PING, flags, 0, &opaque.to_be_bytes())
}

pub(crate) fn go_away(code: ErrorCode, message: &str) -> Vec<u8> {
    let msg = &message.as_bytes()[..message.len().min(MAX_GOAWAY_MESSAGE)];
    let mut payload = Vec::with_capacity(4 + msg.len());
    payload.extend_from_slice(&code.wire().to_be_bytes());
    payload.extend_from_slice(msg);
    frame(TYPE_GOAWAY, 0, 0, &payload)
}

/// Encodes a WINDOW_UPDATE frame at the start of `b` and returns its length.
pub(crate) fn write_window_update(b: &mut [u8], stream_id: u32, increment: u32) -> usize {
    write_header(b, TYPE_WINDOW_UPDATE, 0, stream_id, 4);
    b[HEADER_SIZE..HEADER_SIZE + 4].copy_from_slice(&increment.to_be_bytes());
    HEADER_SIZE + 4
}

pub(crate) fn decode_go_away_message(payload: &[u8]) -> String {
    String::from_utf8_lossy(&payload[4..]).into_owned()
}

/// Validates a frame header before any payload is read or any state is modified.
pub(crate) fn validate_header(
    ty: u8,
    flags: u8,
    reserved: u16,
    stream_id_field: u32,
    length: u32,
    max_data_payload: u32,
) -> Result<()> {
    if ty > MAX_TYPE {
        return Err(Error::protocol(
            ErrorCode::ProtocolError,
            format!("Unknown frame type {}", type_name(ty)),
        ));
    }
    if reserved != 0 {
        return Err(Error::protocol(
            ErrorCode::ProtocolError,
            format!("Reserved header bits set in {} frame", type_name(ty)),
        ));
    }
    if stream_id_field & 0x8000_0000 != 0 {
        return Err(Error::protocol(
            ErrorCode::ProtocolError,
            format!("Reserved stream-id bit set in {} frame", type_name(ty)),
        ));
    }
    let allowed_flags = match ty {
        TYPE_DATA => FLAG_FIN,
        TYPE_PING => FLAG_ACK,
        _ => 0,
    };
    if flags & !allowed_flags != 0 {
        return Err(Error::protocol(
            ErrorCode::ProtocolError,
            format!("Invalid flags 0x{flags:x} for {} frame", type_name(ty)),
        ));
    }
    let connection_level = matches!(ty, TYPE_PING | TYPE_GOAWAY | TYPE_HELLO);
    if connection_level != (stream_id_field == 0) {
        let rule = if connection_level {
            "must use stream id 0"
        } else {
            "must not use stream id 0"
        };
        return Err(Error::protocol(
            ErrorCode::ProtocolError,
            format!("{} frame {rule}", type_name(ty)),
        ));
    }
    let (min, max) = match ty {
        TYPE_DATA => (0, max_data_payload),
        TYPE_OPEN => (0, 0),
        TYPE_WINDOW_UPDATE | TYPE_RESET | TYPE_STOP_SENDING => (4, 4),
        TYPE_PING => (8, 8),
        TYPE_GOAWAY => (4, 4 + MAX_GOAWAY_MESSAGE as u32),
        _ => (crate::hello::FIXED_PAYLOAD_SIZE as u32, MAX_HELLO_PAYLOAD),
    };
    if length < min || length > max {
        return Err(Error::protocol(
            ErrorCode::FrameSizeError,
            format!(
                "Invalid payload length {length} for {} frame (allowed {min}..{max})",
                type_name(ty)
            ),
        ));
    }
    Ok(())
}
