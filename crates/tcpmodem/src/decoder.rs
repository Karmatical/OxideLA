//! Incremental, allocation-free frame parser (port of the Java `FrameDecoder`).
//!
//! `feed` accepts arbitrary slices of the TCP byte stream. Every header is validated in full
//! before any of its payload is consumed. DATA payloads are streamed to the handler in chunks;
//! other payloads are small and bounded, so they are accumulated and delivered once complete.

use crate::{
    codec::{self, HEADER_SIZE, MAX_CONTROL_PAYLOAD},
    error::{Error, ErrorCode, Result},
};

pub(crate) trait Handler {
    /// A DATA header was received; exactly `length` payload bytes follow.
    fn on_data_begin(&mut self, stream_id: u32, length: u32, fin: bool) -> Result<()>;
    fn on_data_chunk(&mut self, chunk: &[u8]);
    /// All payload of the current DATA frame was delivered.
    fn on_data_end(&mut self, stream_id: u32, fin: bool);
    /// A complete non-DATA frame.
    fn on_control_frame(&mut self, ty: u8, flags: u8, stream_id: u32, payload: &[u8])
    -> Result<()>;
}

pub(crate) struct FrameDecoder {
    max_data_payload: u32,
    header: [u8; HEADER_SIZE],
    header_pos: usize,
    control: Box<[u8; MAX_CONTROL_PAYLOAD]>,
    in_payload: bool,
    ty: u8,
    flags: u8,
    stream_id: u32,
    length: usize,
    remaining: usize,
}

impl FrameDecoder {
    pub fn new(max_data_payload: u32) -> Self {
        Self {
            max_data_payload,
            header: [0; HEADER_SIZE],
            header_pos: 0,
            control: Box::new([0; MAX_CONTROL_PAYLOAD]),
            in_payload: false,
            ty: 0,
            flags: 0,
            stream_id: 0,
            length: 0,
            remaining: 0,
        }
    }

    pub fn feed(&mut self, handler: &mut impl Handler, mut buf: &[u8]) -> Result<()> {
        while !buf.is_empty() {
            if !self.in_payload {
                let n = buf.len().min(HEADER_SIZE - self.header_pos);
                self.header[self.header_pos..self.header_pos + n].copy_from_slice(&buf[..n]);
                self.header_pos += n;
                buf = &buf[n..];
                if self.header_pos < HEADER_SIZE {
                    return Ok(()); // partial header: wait for more bytes
                }
                self.header_pos = 0;
                self.begin_frame(handler)?;
                continue;
            }
            let n = buf.len().min(self.remaining);
            if self.ty == codec::TYPE_DATA {
                handler.on_data_chunk(&buf[..n]);
            } else {
                let at = self.length - self.remaining;
                self.control[at..at + n].copy_from_slice(&buf[..n]);
            }
            buf = &buf[n..];
            self.remaining -= n;
            if self.remaining == 0 {
                self.end_frame(handler)?;
            }
        }
        Ok(())
    }

    fn begin_frame(&mut self, handler: &mut impl Handler) -> Result<()> {
        let h = &self.header;
        let ty = h[0];
        let flags = h[1];
        let reserved = codec::get_u16(h, 2);
        let id = codec::get_u32(h, 4);
        let length = codec::get_u32(h, 8);
        codec::validate_header(ty, flags, reserved, id, length, self.max_data_payload)?;
        self.ty = ty;
        self.flags = flags;
        self.stream_id = id;
        self.length = length as usize;
        self.remaining = length as usize;
        self.in_payload = true;
        if ty == codec::TYPE_DATA {
            handler.on_data_begin(id, length, flags & codec::FLAG_FIN != 0)?;
        }
        if self.remaining == 0 {
            self.end_frame(handler)?;
        }
        Ok(())
    }

    fn end_frame(&mut self, handler: &mut impl Handler) -> Result<()> {
        self.in_payload = false;
        if self.ty == codec::TYPE_DATA {
            handler.on_data_end(self.stream_id, self.flags & codec::FLAG_FIN != 0);
            Ok(())
        } else {
            handler.on_control_frame(
                self.ty,
                self.flags,
                self.stream_id,
                &self.control[..self.length],
            )
        }
    }

    /// Must be called when the transport reports end of stream.
    pub fn end_of_stream(&self) -> Result<()> {
        if self.in_payload {
            return Err(Error::protocol(
                ErrorCode::ProtocolError,
                format!(
                    "Connection closed in the middle of a {} frame ({} payload bytes missing)",
                    codec::type_name(self.ty),
                    self.remaining
                ),
            ));
        }
        if self.header_pos > 0 {
            return Err(Error::protocol(
                ErrorCode::ProtocolError,
                format!(
                    "Connection closed in the middle of a frame header ({} of {HEADER_SIZE} bytes \
                     received)",
                    self.header_pos
                ),
            ));
        }
        Ok(())
    }
}
