//! gzip as undici's gunzip (zlib, finishFlush Z_SYNC_FLUSH) decodes it: members one after another, a
//! zero byte after a member ends the body (padding), any other byte must start the next member, and a
//! body that stops early yields what decoded so far. Header, data and length checks still fail.

use super::sink::Sink;
use flate2::Crc;
use flate2::write::DeflateDecoder;
use std::io::{Error, ErrorKind, Result, Write};

fn corrupt(msg: &str) -> Error {
    Error::new(ErrorKind::InvalidData, msg)
}

/// A member header, read byte by byte so a long name or comment is never buffered.
#[derive(Default)]
struct Head {
    fixed: Vec<u8>,
    flags: u8,
    xlen: Vec<u8>,
    skip: usize,
    hcrc: Vec<u8>,
    crc: Crc,
}

impl Head {
    /// Takes one header byte; true once the header is complete.
    fn step(&mut self, b: u8) -> Result<bool> {
        if self.fixed.len() < 10 {
            self.fixed.push(b);
            self.crc.update(&[b]);
            let h = &self.fixed;
            if h.len() == 2 && h[..] != [0x1f, 0x8b] {
                return Err(corrupt("incorrect header check"));
            }
            if h.len() == 4 {
                if h[2] != 8 {
                    return Err(corrupt("unknown compression method"));
                }
                if h[3] & 0xe0 != 0 {
                    return Err(corrupt("unknown header flags set"));
                }
                self.flags = h[3] & 0x1e;
            }
            return Ok(h.len() == 10 && self.flags == 0);
        }
        if self.flags & 4 != 0 {
            self.crc.update(&[b]);
            if self.xlen.len() < 2 {
                self.xlen.push(b);
                if self.xlen.len() == 2 {
                    self.skip = usize::from(u16::from_le_bytes([self.xlen[0], self.xlen[1]]));
                }
            } else {
                self.skip -= 1;
            }
            if self.xlen.len() == 2 && self.skip == 0 {
                self.flags &= !4;
            }
        } else if let Some(bit) = [8u8, 16].into_iter().find(|bit| self.flags & bit != 0) {
            self.crc.update(&[b]);
            if b == 0 {
                self.flags &= !bit;
            }
        } else {
            self.hcrc.push(b);
            if self.hcrc.len() == 2 {
                if u16::from_le_bytes([self.hcrc[0], self.hcrc[1]]) != self.crc.sum() as u16 {
                    return Err(corrupt("header crc mismatch"));
                }
                self.flags = 0;
            }
        }
        Ok(self.flags == 0)
    }
}

enum Part {
    Header(Box<Head>),
    Body(DeflateDecoder<Sink>, Crc),
    Trailer(Vec<u8>, Crc),
    Ended,
    Padded,
}

pub(super) struct Gunzip {
    part: Part,
    /// The output while no member body is open; an open body's decoder holds it.
    out: Sink,
}

/// Runs one decoder call and adds what reached the sink to the member checksum.
fn tracked(
    d: &mut DeflateDecoder<Sink>,
    crc: &mut Crc,
    call: impl FnOnce(&mut DeflateDecoder<Sink>) -> Result<usize>,
) -> Result<usize> {
    let start = d.get_ref().buf.len();
    let n = call(d)?;
    crc.update(&d.get_ref().buf[start..]);
    Ok(n)
}

fn check_trailer(t: &[u8], crc: &Crc) -> Result<()> {
    if t.len() >= 4 && t[..4] != crc.sum().to_le_bytes() {
        return Err(corrupt("incorrect data check"));
    }
    if t.len() == 8 && t[4..] != crc.amount().to_le_bytes() {
        return Err(corrupt("incorrect length check"));
    }
    Ok(())
}

impl Gunzip {
    pub(super) fn new(out: Sink) -> Gunzip {
        Gunzip {
            part: Part::Header(Box::default()),
            out,
        }
    }

    pub(super) fn sink(&mut self) -> &mut Sink {
        match &mut self.part {
            Part::Body(d, _) => d.get_mut(),
            _ => &mut self.out,
        }
    }

    pub(super) fn write(&mut self, mut data: &[u8]) -> Result<()> {
        while !data.is_empty() && !matches!(self.part, Part::Padded) {
            let used = self.step(data)?;
            data = &data[used..];
        }
        Ok(())
    }

    /// Advances by part of `data` and returns how many bytes it used (0 when only the part changed).
    fn step(&mut self, data: &[u8]) -> Result<usize> {
        match &mut self.part {
            Part::Padded => Ok(data.len()),
            Part::Ended => {
                self.part = if data[0] == 0 {
                    Part::Padded
                } else {
                    Part::Header(Box::default())
                };
                Ok(0)
            }
            Part::Header(head) => {
                for (i, &b) in data.iter().enumerate() {
                    if head.step(b)? {
                        let out = std::mem::take(&mut self.out);
                        self.part = Part::Body(DeflateDecoder::new(out), Crc::new());
                        return Ok(i + 1);
                    }
                }
                Ok(data.len())
            }
            Part::Body(d, crc) => {
                let n = tracked(d, crc, |d| d.write(data))?;
                if n == 0 {
                    // flate2 takes no input once the deflate stream ended: flush it, then read the trailer.
                    tracked(d, crc, |d| d.try_finish().map(|()| 0))?;
                    self.out = std::mem::take(d.get_mut());
                    self.part = Part::Trailer(Vec::new(), std::mem::take(crc));
                }
                Ok(n)
            }
            Part::Trailer(t, crc) => {
                let used = (8 - t.len()).min(data.len());
                t.extend_from_slice(&data[..used]);
                check_trailer(t, crc)?;
                if t.len() == 8 {
                    self.part = Part::Ended;
                }
                Ok(used)
            }
        }
    }

    /// The end of the body: a member cut short keeps what decoded, as Z_SYNC_FLUSH does.
    pub(super) fn finish(&mut self) -> Result<()> {
        if let Part::Body(d, crc) = &mut self.part {
            tracked(d, crc, |d| d.flush().map(|()| 0))?;
        }
        Ok(())
    }
}
