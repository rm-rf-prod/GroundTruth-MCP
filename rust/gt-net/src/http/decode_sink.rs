//! The output side of a decoder stage: a buffer that refuses to grow past its limit.

use std::io::Write;

/// The decoded bytes of one stage, refusing to grow past `limit`.
#[derive(Default)]
pub(super) struct Sink {
    pub(super) buf: Vec<u8>,
    pub(super) limit: usize,
    pub(super) over: bool,
}

impl Write for Sink {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if self.buf.len() + data.len() > self.limit {
            self.over = true;
            return Err(std::io::Error::other("decoded body too large"));
        }
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub(super) fn sink(limit: usize) -> Sink {
    Sink {
        limit,
        ..Sink::default()
    }
}
