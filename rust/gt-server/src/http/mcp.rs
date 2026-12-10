//! The /mcp endpoint (port of `mcp-endpoint.ts` over the SDK's `createMcpHandler`): era routing, the modern
//! per-request path, the stateless 2025-era fallback and, when stateful, 2025-era sessions.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::Value;

use super::classify::{Inbound, Outcome, classify_inbound};
use super::legacy::Legacy;
use super::media::is_json_content_type;
use super::modern;
use super::request::{McpRequest, ReqBody, body_text, echoable_id, too_large_message};
use super::response::McpReply;
use super::sessions::{IDLE, Sessions};
use crate::host::Host;

enum Entry {
    TooLarge,
    /// An empty or unparseable POST body: the legacy transport answers it.
    NoJson,
    Classified(Outcome, Option<Value>),
}

/// The entry's classification step: read the body once and decide the era.
fn classify_entry(req: &McpRequest) -> Entry {
    let body = if req.is_post() {
        let ReqBody::Bytes(bytes) = &req.body else {
            return Entry::TooLarge;
        };
        let text = body_text(bytes);
        match serde_json::from_str::<Value>(&text) {
            Ok(v) if !text.is_empty() => Some(v),
            _ => return Entry::NoJson,
        }
    } else {
        None
    };
    let (version, method) = (req.headers.get("mcp-protocol-version"), req.headers.get("mcp-method"));
    let inbound = Inbound { http_method: &req.method, version: version.as_deref(), method: method.as_deref(), body: body.as_ref() };
    Entry::Classified(classify_inbound(&inbound), body)
}

impl Entry {
    fn is_legacy(&self) -> bool {
        matches!(self, Entry::NoJson | Entry::Classified(Outcome::Legacy, _))
    }

    fn into_body(self) -> Option<Value> {
        if let Entry::Classified(_, body) = self { body } else { None }
    }
}

pub struct Endpoint {
    host: Arc<dyn Host>,
    sessions: Option<Sessions>,
    closed: AtomicBool,
}

impl Endpoint {
    pub fn new(host: Arc<dyn Host>, stateful: bool) -> Self {
        Self::with_idle(host, stateful, IDLE)
    }

    pub fn with_idle(host: Arc<dyn Host>, stateful: bool, idle: Duration) -> Self {
        let sessions = stateful.then(|| Sessions::new(host.clone(), idle));
        Endpoint { host, sessions, closed: AtomicBool::new(false) }
    }

    pub fn session_count(&self) -> usize {
        self.sessions.as_ref().map_or(0, Sessions::len)
    }

    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        if let Some(s) = &self.sessions {
            s.close_all();
        }
    }

    pub async fn fetch(&self, req: McpRequest) -> McpReply {
        if self.closed.load(Ordering::SeqCst) {
            return McpReply::plain_error(500, -32603, "Internal server error");
        }
        let entry = classify_entry(&req);
        if self.sessions.is_some() && entry.is_legacy() {
            return self.legacy(&req, entry.into_body());
        }
        self.entry(&req, entry).await
    }

    fn legacy(&self, req: &McpRequest, parsed: Option<Value>) -> McpReply {
        match &self.sessions {
            Some(sessions) => sessions.serve(req, parsed),
            None if !req.is_post() => McpReply::plain_error(405, -32000, "Method not allowed."),
            None => Legacy::new(self.host.clone(), false).handle(req, parsed),
        }
    }

    async fn entry(&self, req: &McpRequest, entry: Entry) -> McpReply {
        if req.is_post() && !is_json_content_type(req.headers.get("content-type").as_deref()) {
            return McpReply::plain_error(415, -32000, "Unsupported Media Type: Content-Type must be application/json");
        }
        match entry {
            Entry::TooLarge => McpReply::plain_error(413, -32000, &too_large_message()),
            Entry::NoJson => self.legacy(req, None),
            Entry::Classified(Outcome::Reject(r), body) => r.reply(echoable_id(body.as_ref())),
            Entry::Classified(Outcome::Modern { request, revision }, body) => {
                modern::serve(&self.host, &req.headers, request, revision.as_deref(), &body.unwrap_or(Value::Null)).await
            }
            Entry::Classified(Outcome::Legacy, body) => self.legacy(req, body),
        }
    }
}
