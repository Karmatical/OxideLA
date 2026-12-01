//! The HELLO frame: the first frame each endpoint sends, exactly once.
//!
//! ```text
//! magic          u32   0x544D5558 ("TMUX")
//! minVersion     u16   lowest protocol version the sender speaks
//! maxVersion     u16   highest protocol version the sender speaks
//! nonce          u64   random; the endpoint with the larger nonce (compared as a signed
//!                      64-bit integer, as Java does) allocates odd stream ids
//! settingCount   u16
//! settings       settingCount * (id u16, value u32)
//! ```

use crate::{
    codec::{self, HEADER_SIZE, MAX_FRAME_PAYLOAD, MAX_SEND_WINDOW, MIN_FRAME_PAYLOAD},
    config::MultiplexerConfig,
    error::{Error, ErrorCode, Result},
};

pub(crate) const MAGIC: u32 = 0x544D_5558;
pub(crate) const MIN_SUPPORTED_VERSION: u16 = 1;
pub(crate) const MAX_SUPPORTED_VERSION: u16 = 1;
pub(crate) const FIXED_PAYLOAD_SIZE: usize = 4 + 2 + 2 + 8 + 2;
const SETTING_SIZE: usize = 6;

const SETTING_MAX_FRAME_PAYLOAD: u16 = 1;
const SETTING_INITIAL_STREAM_WINDOW: u16 = 2;
const SETTING_MAX_CONCURRENT_STREAMS: u16 = 3;

const DEFAULT_MAX_FRAME_PAYLOAD: u32 = 16 * 1024;
const DEFAULT_INITIAL_STREAM_WINDOW: u32 = 64 * 1024;
const DEFAULT_MAX_CONCURRENT_STREAMS: u32 = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hello {
    pub min_version: u16,
    pub max_version: u16,
    /// Signed, because Java compares the nonces as `long`.
    pub nonce: i64,
    pub max_frame_payload: u32,
    pub initial_stream_window: u32,
    pub max_concurrent_streams: u32,
}

impl Hello {
    pub fn local(config: &MultiplexerConfig, nonce: i64) -> Self {
        Self {
            min_version: MIN_SUPPORTED_VERSION,
            max_version: MAX_SUPPORTED_VERSION,
            nonce,
            max_frame_payload: config.max_frame_payload(),
            initial_stream_window: config.initial_stream_window(),
            max_concurrent_streams: config.max_concurrent_streams(),
        }
    }

    pub fn encode_frame(&self) -> Vec<u8> {
        let payload = FIXED_PAYLOAD_SIZE + 3 * SETTING_SIZE;
        let mut f = vec![0; HEADER_SIZE + payload];
        codec::write_header(&mut f, codec::TYPE_HELLO, 0, 0, payload as u32);
        let mut p = Vec::with_capacity(payload);
        p.extend_from_slice(&MAGIC.to_be_bytes());
        p.extend_from_slice(&self.min_version.to_be_bytes());
        p.extend_from_slice(&self.max_version.to_be_bytes());
        p.extend_from_slice(&self.nonce.to_be_bytes());
        p.extend_from_slice(&3u16.to_be_bytes());
        for (id, value) in [
            (SETTING_MAX_FRAME_PAYLOAD, self.max_frame_payload),
            (SETTING_INITIAL_STREAM_WINDOW, self.initial_stream_window),
            (SETTING_MAX_CONCURRENT_STREAMS, self.max_concurrent_streams),
        ] {
            p.extend_from_slice(&id.to_be_bytes());
            p.extend_from_slice(&value.to_be_bytes());
        }
        f[HEADER_SIZE..].copy_from_slice(&p);
        f
    }

    pub fn decode(p: &[u8]) -> Result<Self> {
        if p.len() < FIXED_PAYLOAD_SIZE || codec::get_u32(p, 0) != MAGIC {
            return Err(Error::protocol(
                ErrorCode::ProtocolError,
                "Peer is not speaking the multiplexing protocol (bad HELLO magic)",
            ));
        }
        let min_version = codec::get_u16(p, 4);
        let max_version = codec::get_u16(p, 6);
        let nonce = codec::get_u64(p, 8) as i64;
        let count = usize::from(codec::get_u16(p, 16));
        if min_version > max_version {
            return Err(Error::protocol(
                ErrorCode::ProtocolError,
                format!("Invalid HELLO version range {min_version}..{max_version}"),
            ));
        }
        if p.len() != FIXED_PAYLOAD_SIZE + count * SETTING_SIZE {
            return Err(Error::protocol(
                ErrorCode::FrameSizeError,
                format!(
                    "HELLO length {} does not match its setting count {count}",
                    p.len()
                ),
            ));
        }
        let mut hello = Self {
            min_version,
            max_version,
            nonce,
            max_frame_payload: DEFAULT_MAX_FRAME_PAYLOAD,
            initial_stream_window: DEFAULT_INITIAL_STREAM_WINDOW,
            max_concurrent_streams: DEFAULT_MAX_CONCURRENT_STREAMS,
        };
        for i in 0..count {
            let off = FIXED_PAYLOAD_SIZE + i * SETTING_SIZE;
            let id = codec::get_u16(p, off);
            let value = codec::get_u32(p, off + 2);
            match id {
                SETTING_MAX_FRAME_PAYLOAD => {
                    hello.max_frame_payload = require_setting(
                        "MAX_FRAME_PAYLOAD",
                        value,
                        MIN_FRAME_PAYLOAD.into(),
                        MAX_FRAME_PAYLOAD.into(),
                    )?;
                }
                SETTING_INITIAL_STREAM_WINDOW => {
                    hello.initial_stream_window =
                        require_setting("INITIAL_STREAM_WINDOW", value, 0, MAX_SEND_WINDOW)?;
                }
                SETTING_MAX_CONCURRENT_STREAMS => {
                    hello.max_concurrent_streams =
                        require_setting("MAX_CONCURRENT_STREAMS", value, 0, i32::MAX as u64)?;
                }
                _ => {} // unknown settings are ignored for forward compatibility
            }
        }
        Ok(hello)
    }

    /// Returns the negotiated version or fails with INCOMPATIBLE_VERSION.
    pub fn negotiate(local: &Hello, remote: &Hello) -> Result<u16> {
        let version = local.max_version.min(remote.max_version);
        if version < local.min_version.max(remote.min_version) {
            return Err(Error::protocol(
                ErrorCode::IncompatibleVersion,
                format!(
                    "No common protocol version: local supports {}..{}, peer supports {}..{}",
                    local.min_version, local.max_version, remote.min_version, remote.max_version
                ),
            ));
        }
        Ok(version)
    }
}

fn require_setting(name: &str, value: u32, min: u64, max: u64) -> Result<u32> {
    if u64::from(value) < min || u64::from(value) > max {
        return Err(Error::protocol(
            ErrorCode::ProtocolError,
            format!("HELLO setting {name}={value} outside [{min}, {max}]"),
        ));
    }
    Ok(value)
}
