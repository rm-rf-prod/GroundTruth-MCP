//! Session, protocol and initialization checks of the 2025-era transport.

use serde_json::Value;

use super::{Legacy, fail};
use crate::core::LEGACY_VERSIONS;
use crate::http::request::{McpRequest, ReqBody, body_text, too_large_message};
use crate::http::response::McpReply;
use crate::message::Msg;
use crate::params;

/// `crypto.randomUUID()`.
fn uuid_v4() -> Option<String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).ok()?;
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    Some(format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]))
}

pub(super) fn is_initialize(msg: &Msg) -> bool {
    matches!(msg, Msg::Request { method, params, .. } if method == "initialize" && params::check("initialize", params.as_ref()).is_none())
}

impl Legacy {
    pub(super) fn validate_session(&self, req: &McpRequest) -> Option<McpReply> {
        if !self.stateful {
            return None;
        }
        if !self.st().initialized {
            return Some(fail(400, -32000, "Bad Request: Server not initialized"));
        }
        match req.headers.get("mcp-session-id").filter(|s| !s.is_empty()) {
            None => Some(fail(400, -32000, "Bad Request: Mcp-Session-Id header is required")),
            Some(id) if Some(&id) != self.st().session.as_ref() => Some(fail(404, -32001, "Session not found")),
            Some(_) => None,
        }
    }

    pub(super) fn validate_protocol(&self, req: &McpRequest) -> Option<McpReply> {
        let version = req.headers.get("mcp-protocol-version")?;
        if LEGACY_VERSIONS.contains(&version.as_str()) {
            return None;
        }
        let message = format!("Bad Request: Unsupported protocol version: {version} (supported versions: {})", LEGACY_VERSIONS.join(", "));
        Some(fail(400, -32000, &message))
    }

    pub(super) fn parse_body(req: &McpRequest) -> Result<Value, McpReply> {
        match &req.body {
            ReqBody::TooLarge => Err(fail(413, -32000, &too_large_message())),
            ReqBody::Bytes(b) => serde_json::from_str(&body_text(b)).map_err(|_| fail(400, -32700, "Parse error: Invalid JSON")),
        }
    }

    /// Initialization bookkeeping, or session and protocol checks for everything else.
    pub(super) fn admit(&self, req: &McpRequest, messages: &[Msg]) -> Option<McpReply> {
        if !messages.iter().any(is_initialize) {
            return self.validate_session(req).or_else(|| self.validate_protocol(req));
        }
        let mut state = self.st();
        if state.initialized && state.session.is_some() {
            return Some(fail(400, -32600, "Invalid Request: Server already initialized"));
        }
        if messages.len() > 1 {
            return Some(fail(400, -32600, "Invalid Request: Only one initialization request is allowed"));
        }
        if self.stateful {
            let Some(id) = uuid_v4() else {
                return Some(fail(500, -32603, "Internal server error"));
            };
            state.session = Some(id);
        }
        state.initialized = true;
        None
    }
}
