//! The Hydra channel protocol (version 1): framed messages on the one TCPModem stream the client
//! opens after the handshake. It mirrors `ChannelProtocol.java` in the HydraProtocol plugin.
//!
//! Every frame is `u32 length` (the bytes after it, 1..=[`MAX_FRAME`]), `u8 type`, then the
//! payload, big-endian. A string is a u16 byte length and UTF-8; a text is a u32 byte length and
//! UTF-8. Unknown frame types are skipped, so a later server can add messages.
//!
//! | type | name       | client → server   | server → client                          |
//! |------|------------|-------------------|------------------------------------------|
//! | 0x01 | HELLO      | string token      |                                          |
//! | 0x02 | WELCOME    |                   | (empty): the token was accepted          |
//! | 0x10 | EMOTE_PLAY | string id, text clip | i32 entity, i32 elapsed ms, string id, text clip |
//! | 0x11 | EMOTE_STOP | (empty)           | i32 entity                               |

use std::{
    io::{self, Read},
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};

pub const HELLO: u8 = 0x01;
pub const WELCOME: u8 = 0x02;
pub const EMOTE_PLAY: u8 = 0x10;
pub const EMOTE_STOP: u8 = 0x11;

/// Longest token, in bytes.
pub const MAX_TOKEN: usize = 64;
/// Longest emote id, in bytes.
pub const MAX_EMOTE_ID: usize = 64;
/// Largest clip JSON, in bytes.
pub const MAX_CLIP: usize = 256 * 1024;
/// Largest frame either side accepts.
pub const MAX_FRAME: usize = MAX_CLIP + 1024;
/// The WELCOME is empty; anything this big before it is not a Hydra server.
pub const MAX_WELCOME_FRAME: usize = 1024;

#[derive(Debug)]
pub struct Frame {
    pub kind: u8,
    pub payload: Vec<u8>,
}

/// What the server tells this client about other players.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The player whose entity is `entity` started `clip` (its JSON), `elapsed` ago.
    EmotePlayed {
        entity: i32,
        elapsed: Duration,
        id: String,
        clip: String,
    },
    /// That player's emote ended or was interrupted.
    EmoteStopped { entity: i32 },
}

/// Reads one frame, or `None` at a clean end of stream between frames.
pub fn read_frame(read: &mut impl Read, max: usize) -> io::Result<Option<Frame>> {
    let mut header = [0; 4];
    let mut filled = 0;
    while filled < header.len() {
        match read.read(&mut header[filled..]) {
            Ok(0) if filled == 0 => return Ok(None),
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => filled += n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    let length = u32::from_be_bytes(header) as usize;
    if length == 0 || length > max {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("frame length {length} outside 1..={max}"),
        ));
    }
    let mut body = vec![0; length];
    read.read_exact(&mut body)?;
    let kind = body.remove(0);
    Ok(Some(Frame {
        kind,
        payload: body,
    }))
}

struct Writer {
    kind: u8,
    payload: Vec<u8>,
}

impl Writer {
    fn new(kind: u8) -> Self {
        Self {
            kind,
            payload: Vec::new(),
        }
    }

    #[cfg(test)]
    fn int(mut self, value: i32) -> Self {
        self.payload.extend(value.to_be_bytes());
        self
    }

    fn string(mut self, value: &str, max: usize) -> Result<Self> {
        ensure!(
            value.len() <= max.min(usize::from(u16::MAX)),
            "{} bytes is longer than {max}",
            value.len()
        );
        self.payload.extend((value.len() as u16).to_be_bytes());
        self.payload.extend(value.as_bytes());
        Ok(self)
    }

    fn text(mut self, value: &str, max: usize) -> Result<Self> {
        ensure!(
            value.len() <= max,
            "{} bytes is longer than {max}",
            value.len()
        );
        self.payload.extend((value.len() as u32).to_be_bytes());
        self.payload.extend(value.as_bytes());
        Ok(self)
    }

    fn frame(self) -> Vec<u8> {
        let length = self.payload.len() as u32 + 1;
        let mut bytes = Vec::with_capacity(5 + self.payload.len());
        bytes.extend(length.to_be_bytes());
        bytes.push(self.kind);
        bytes.extend(self.payload);
        bytes
    }
}

struct Body<'a>(&'a [u8]);

impl Body<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        ensure!(self.0.len() >= n, "frame ends early");
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    fn int(&mut self) -> Result<i32> {
        Ok(i32::from_be_bytes(self.take(4)?.try_into()?))
    }

    fn string(&mut self, max: usize) -> Result<String> {
        let length = usize::from(u16::from_be_bytes(self.take(2)?.try_into()?));
        ensure!(
            length <= max,
            "string of {length} bytes is longer than {max}"
        );
        Ok(std::str::from_utf8(self.take(length)?)
            .context("string is not UTF-8")?
            .to_owned())
    }

    fn text(&mut self, max: usize) -> Result<String> {
        let length = u32::from_be_bytes(self.take(4)?.try_into()?) as usize;
        ensure!(length <= max, "text of {length} bytes is longer than {max}");
        Ok(std::str::from_utf8(self.take(length)?)
            .context("text is not UTF-8")?
            .to_owned())
    }
}

pub fn hello(token: &str) -> Result<Vec<u8>> {
    Ok(Writer::new(HELLO).string(token, MAX_TOKEN)?.frame())
}

/// This client's player started an emote: its id and its clip's JSON.
pub fn emote_play(id: &str, clip: &str) -> Result<Vec<u8>> {
    Ok(Writer::new(EMOTE_PLAY)
        .string(id, MAX_EMOTE_ID)?
        .text(clip, MAX_CLIP)?
        .frame())
}

/// This client's player's emote ended.
pub fn emote_stop() -> Vec<u8> {
    Writer::new(EMOTE_STOP).frame()
}

/// What a server frame says, if it is one this client acts on.
pub fn decode(frame: &Frame) -> Result<Option<Event>> {
    let mut body = Body(&frame.payload);
    Ok(match frame.kind {
        EMOTE_PLAY => {
            let entity = body.int()?;
            let elapsed = body.int()?;
            ensure!(elapsed >= 0, "negative elapsed time");
            Some(Event::EmotePlayed {
                entity,
                elapsed: Duration::from_millis(elapsed as u64),
                id: body.string(MAX_EMOTE_ID)?,
                clip: body.text(MAX_CLIP)?,
            })
        }
        EMOTE_STOP => Some(Event::EmoteStopped {
            entity: body.int()?,
        }),
        WELCOME => None,
        HELLO => bail!("the server sent HELLO"),
        // A later server's message this client does not know.
        _ => None,
    })
}

/// The server's side, for tests that stand in for the plugin.
#[cfg(test)]
pub mod server {
    use super::*;

    pub fn welcome() -> Vec<u8> {
        Writer::new(WELCOME).frame()
    }

    pub fn emote_played(entity: i32, elapsed_ms: i32, id: &str, clip: &str) -> Result<Vec<u8>> {
        Ok(Writer::new(EMOTE_PLAY)
            .int(entity)
            .int(elapsed_ms)
            .string(id, MAX_EMOTE_ID)?
            .text(clip, MAX_CLIP)?
            .frame())
    }

    pub fn emote_stopped(entity: i32) -> Vec<u8> {
        Writer::new(EMOTE_STOP).int(entity).frame()
    }

    /// The token in a client's HELLO.
    pub fn read_hello(frame: &Frame) -> Result<String> {
        ensure!(frame.kind == HELLO, "expected HELLO, got {}", frame.kind);
        Body(&frame.payload).string(MAX_TOKEN)
    }

    /// The id and clip of a client's EMOTE_PLAY.
    pub fn read_emote_play(frame: &Frame) -> Result<(String, String)> {
        ensure!(
            frame.kind == EMOTE_PLAY,
            "expected EMOTE_PLAY, got {}",
            frame.kind
        );
        let mut body = Body(&frame.payload);
        Ok((body.string(MAX_EMOTE_ID)?, body.text(MAX_CLIP)?))
    }
}

#[cfg(test)]
mod tests;
