//! Content-Encoding decoding, as undici does it: gzip, deflate (zlib or raw), br and zstd, applied in the
//! reverse of the header order; an unknown coding leaves the body as it came. Every stage writes into a
//! sink with a byte limit, so a small compressed body cannot expand past what the reader accepts.

use crate::error::FetchError;
use flate2::write::{DeflateDecoder, ZlibDecoder};
use std::io::Write;

#[path = "decode_sink.rs"]
mod sink;
use sink::{Sink, sink};
#[path = "decode_gzip.rs"]
mod gzip;
use gzip::Gunzip;

/// What one chunk may decode to when the reader set no smaller limit; the original had none.
pub(crate) const UNCAPPED_READ_LIMIT: usize = 128 * 1024 * 1024;
/// undici's cap on the codings of one response (`maxContentEncodings`).
const MAX_CODINGS: usize = 5;

enum Stage {
    Gzip(Box<Gunzip>),
    Zlib(ZlibDecoder<Sink>),
    Raw(DeflateDecoder<Sink>),
    Deflate,
    Brotli(Box<brotli_decompressor::DecompressorWriter<Sink>>),
    Zstd(Box<zstd::stream::write::Decoder<'static, Sink>>),
}

/// The decoder chain of one response body.
pub struct Decoder {
    stages: Vec<Stage>,
    limit: usize,
    refused: Option<String>,
}

fn bad(err: impl std::fmt::Display) -> FetchError {
    FetchError::terminated(err.to_string())
}

fn stage(coding: &str) -> Option<Stage> {
    let out = sink(UNCAPPED_READ_LIMIT);
    match coding {
        "gzip" | "x-gzip" => Some(Stage::Gzip(Box::new(Gunzip::new(out)))),
        "deflate" => Some(Stage::Deflate),
        "br" => Some(Stage::Brotli(Box::new(
            brotli_decompressor::DecompressorWriter::new(out, 4096),
        ))),
        "zstd" => zstd::stream::write::Decoder::new(out)
            .ok()
            .map(|d| Stage::Zstd(Box::new(d))),
        _ => None,
    }
}

fn sink_of(stage: &mut Stage) -> Option<&mut Sink> {
    match stage {
        Stage::Gzip(d) => Some(d.sink()),
        Stage::Zlib(d) => Some(d.get_mut()),
        Stage::Raw(d) => Some(d.get_mut()),
        Stage::Brotli(d) => Some(d.get_mut()),
        Stage::Zstd(d) => Some(d.get_mut()),
        Stage::Deflate => None,
    }
}

impl Decoder {
    /// The chain for a `Content-Encoding` value (None: identity).
    pub fn for_encoding(header: Option<&str>) -> Decoder {
        let mut decoder = Decoder {
            stages: Vec::new(),
            limit: UNCAPPED_READ_LIMIT,
            refused: None,
        };
        let Some(header) = header else {
            return decoder;
        };
        let codings: Vec<String> = header
            .to_ascii_lowercase()
            .split(',')
            .map(|c| c.trim().to_owned())
            .collect();
        if codings.len() > MAX_CODINGS {
            decoder.refused = Some(format!(
                "too many content-encodings in response: {}, maximum allowed is {MAX_CODINGS}",
                codings.len()
            ));
            return decoder;
        }
        for coding in codings.iter().rev() {
            match stage(coding) {
                Some(s) => decoder.stages.push(s),
                None => {
                    decoder.stages.clear();
                    return decoder;
                }
            }
        }
        decoder
    }

    /// The most bytes one chunk may decode to; the reader of a capped body sets its cap plus one.
    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit;
        for stage in &mut self.stages {
            if let Some(out) = sink_of(stage) {
                out.limit = limit;
            }
        }
    }

    /// Whether a stage stopped because its output passed the limit.
    pub fn overflowed(&mut self) -> bool {
        self.stages
            .iter_mut()
            .any(|s| sink_of(s).is_some_and(|out| out.over))
    }

    fn check(&self) -> Result<(), FetchError> {
        self.refused.as_ref().map_or(Ok(()), |msg| Err(bad(msg)))
    }

    /// Feeds one chunk through the chain and returns what came out.
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<u8>, FetchError> {
        self.check()?;
        let mut data = chunk.to_vec();
        for stage in &mut self.stages {
            data = feed(stage, &data, self.limit)?;
        }
        Ok(data)
    }

    /// Flushes the chain at the end of the body.
    pub fn finish(&mut self) -> Result<Vec<u8>, FetchError> {
        self.check()?;
        let mut carried: Vec<u8> = Vec::new();
        for stage in &mut self.stages {
            let mut out = feed(stage, &carried, self.limit)?;
            out.extend(close(stage)?);
            carried = out;
        }
        Ok(carried)
    }
}

fn take(out: &mut Sink) -> Vec<u8> {
    std::mem::take(&mut out.buf)
}

fn feed(stage: &mut Stage, data: &[u8], limit: usize) -> Result<Vec<u8>, FetchError> {
    if let Stage::Deflate = stage {
        if data.is_empty() {
            return Ok(Vec::new());
        }
        // undici: a zlib header (low nibble 8 in the first byte) means zlib, anything else raw deflate.
        *stage = match data.first() {
            Some(b) if b & 0x0f == 8 => Stage::Zlib(ZlibDecoder::new(sink(limit))),
            _ => Stage::Raw(DeflateDecoder::new(sink(limit))),
        };
    }
    match stage {
        Stage::Gzip(d) => d.write(data).map(|()| take(d.sink())).map_err(bad),
        Stage::Zlib(d) => d.write_all(data).map(|()| take(d.get_mut())).map_err(bad),
        Stage::Raw(d) => d.write_all(data).map(|()| take(d.get_mut())).map_err(bad),
        Stage::Brotli(d) => d.write_all(data).map(|()| take(d.get_mut())).map_err(bad),
        Stage::Zstd(d) => d.write_all(data).map(|()| take(d.get_mut())).map_err(bad),
        Stage::Deflate => Ok(Vec::new()),
    }
}

fn close(stage: &mut Stage) -> Result<Vec<u8>, FetchError> {
    match stage {
        Stage::Gzip(d) => d.finish().map(|()| take(d.sink())).map_err(bad),
        // undici decodes with finishFlush Z_SYNC_FLUSH: a stream cut short keeps what decoded.
        Stage::Zlib(d) => d.flush().map(|()| take(d.get_mut())).map_err(bad),
        Stage::Raw(d) => d.flush().map(|()| take(d.get_mut())).map_err(bad),
        Stage::Brotli(d) => d.flush().map(|()| take(d.get_mut())).map_err(bad),
        Stage::Zstd(d) => d.flush().map(|()| take(d.get_mut())).map_err(bad),
        Stage::Deflate => Ok(Vec::new()),
    }
}

#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;
