//! The `Response` stand-in of the fetch layer: status, headers and a body that is read in chunks under
//! the call's deadline and abort signal.

use super::decode::{Decoder, UNCAPPED_READ_LIMIT};
use super::headers::Headers;
use crate::call_signal::CallSignal;
use crate::error::{AbortReason, FetchError};
use serde_json::Value;
use std::collections::VecDeque;
use std::future::pending;
use std::time::Duration;
use tokio::time::Instant;

#[path = "json_depth.rs"]
mod json_depth;
use json_depth::too_deep;

/// undici `bodyTimeout`: the longest wait between two body chunks.
const BODY_IDLE_TIMEOUT: Duration = Duration::from_secs(30);

/// The deadline of a fetch and the call signal; whichever fires first aborts the read.
#[derive(Debug, Clone, Default)]
pub struct Abort {
    pub deadline: Option<Instant>,
    pub call: Option<CallSignal>,
}

impl Abort {
    pub async fn fired(&self) -> AbortReason {
        let timer = async {
            match self.deadline {
                Some(at) => tokio::time::sleep_until(at).await,
                None => pending().await,
            }
        };
        let call = async {
            match &self.call {
                Some(signal) => signal.aborted().await,
                None => pending().await,
            }
        };
        tokio::select! {
            () = timer => AbortReason::default(),
            reason = call => reason,
        }
    }
}

pub(crate) struct BodyStream {
    pub(crate) inner: reqwest::Response,
    pub(crate) decoder: Decoder,
    pub(crate) abort: Abort,
    pending: VecDeque<Vec<u8>>,
    finished: bool,
}

impl BodyStream {
    pub(crate) fn new(inner: reqwest::Response, decoder: Decoder, abort: Abort) -> Self {
        BodyStream {
            inner,
            decoder,
            abort,
            pending: VecDeque::new(),
            finished: false,
        }
    }

    async fn next(&mut self) -> Result<Option<Vec<u8>>, FetchError> {
        loop {
            if let Some(chunk) = self.pending.pop_front() {
                return Ok(Some(chunk));
            }
            if self.finished {
                return Ok(None);
            }
            let step = tokio::select! {
                reason = self.abort.fired() => return Err(FetchError::aborted(&reason)),
                step = tokio::time::timeout(BODY_IDLE_TIMEOUT, self.inner.chunk()) => step,
            };
            let out = match step {
                Err(_) => return Err(FetchError::terminated("Body Timeout Error")),
                Ok(Err(err)) => return Err(FetchError::terminated(err.to_string())),
                Ok(Ok(Some(bytes))) => self.decoder.push(&bytes)?,
                Ok(Ok(None)) => {
                    self.finished = true;
                    self.decoder.finish()?
                }
            };
            if !out.is_empty() {
                self.pending.push_back(out);
            }
        }
    }
}

pub struct HttpResponse {
    pub status: u16,
    pub status_text: String,
    pub headers: Headers,
    pub(crate) body: Option<BodyStream>,
}

impl HttpResponse {
    /// `res.ok`.
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// `responseHeader(res, name)`.
    pub fn header(&self, name: &str) -> Option<String> {
        self.headers.get(name)
    }

    /// The next decoded body chunk, `None` at the end (or when there is no body).
    pub async fn read_chunk(&mut self) -> Result<Option<Vec<u8>>, FetchError> {
        match self.body.as_mut() {
            Some(body) => body.next().await,
            None => Ok(None),
        }
    }

    /// The whole body, `None` once it grows past `max` bytes (the read is then abandoned).
    pub async fn bytes_capped(&mut self, max: usize) -> Result<Option<Vec<u8>>, FetchError> {
        if let Some(body) = self.body.as_mut() {
            body.decoder.set_limit(max.saturating_add(1));
        }
        let mut all = Vec::new();
        loop {
            let chunk = match self.read_chunk().await {
                Ok(Some(chunk)) => chunk,
                Ok(None) => return Ok(Some(all)),
                Err(_) if self.body.as_mut().is_some_and(|b| b.decoder.overflowed()) => {
                    self.discard();
                    return Ok(None);
                }
                Err(err) => return Err(err),
            };
            if all.len() + chunk.len() > max {
                self.discard();
                return Ok(None);
            }
            all.extend(chunk);
        }
    }

    /// `res.text()`: UTF-8 with the byte order mark dropped.
    pub async fn text(&mut self) -> Result<String, FetchError> {
        let bytes = self
            .bytes_capped(UNCAPPED_READ_LIMIT)
            .await?
            .ok_or_else(|| FetchError::type_error("Response body is too large"))?;
        let text = String::from_utf8_lossy(&bytes);
        Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
    }

    /// `res.json()`. Nesting deeper than MAX_JSON_DEPTH is refused: the returned Value clones and
    /// drops recursively, so a deep document would overflow the worker's stack.
    pub async fn json(&mut self) -> Result<Value, FetchError> {
        let text = self.text().await?;
        if too_deep(&text) {
            return Err(FetchError::new_named(
                "SyntaxError",
                "JSON nesting too deep",
            ));
        }
        let parsed = gt_core::json_js::parse(&text)
            .ok_or_else(|| FetchError::new_named("SyntaxError", "Unexpected token in JSON"))?;
        Ok((*parsed).clone())
    }

    /// `discardBody`: drops a body nobody will read, which frees its connection.
    pub fn discard(&mut self) {
        self.body = None;
    }
}
