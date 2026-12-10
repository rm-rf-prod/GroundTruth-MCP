//! The 2026-07-28 exchange: one request, one fresh instance, a JSON answer (SDK `serveModern` + per-request transport).

use std::sync::Arc;
use std::time::Duration;

use gt_net::call_signal::CallSignal;
use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::classify::{Rejection, mismatch};
use super::headers::Headers;
use super::request::echoable_id;
use super::response::{KEEPALIVE, McpReply, frame};
use crate::core::{Body, Era, Reply, Server};
use crate::engine::{listen_reply, reply_line};
use crate::envelope::MODERN_REVISION;
use crate::host::Host;
use crate::jsonrpc::UNSUPPORTED_PROTOCOL_VERSION;

const KEEPALIVE_EVERY: Duration = Duration::from_secs(15);

/// Aborts the call when the exchange is dropped before it finished (the client went away).
struct AbortOnDrop(CallSignal, bool);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        if !self.1 {
            self.0.abort();
        }
    }
}

fn strip_ows(v: &str) -> &str {
    v.trim_matches(|c| c == ' ' || c == '\t')
}

fn base64_value(b64: &str) -> Option<Vec<u8>> {
    let body = b64.trim_end_matches('=');
    let padded = b64.len() - body.len();
    if !b64.len().is_multiple_of(4) || padded > 2 || !body.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'+' || c == b'/') {
        return None;
    }
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0);
    for c in body.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            _ => 63,
        };
        acc = acc << 6 | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// `decodeMcpParamValue`: a header value, with the Base64 sentinel decoded; None when the sentinel is malformed.
fn decode_param(value: &str) -> Option<String> {
    let Some(b64) = value.strip_prefix("=?base64?").and_then(|r| r.strip_suffix("?=")) else {
        return Some(value.to_string());
    };
    String::from_utf8(base64_value(b64)?).ok()
}

fn name_source(method: &str) -> Option<&'static str> {
    match method {
        "tools/call" | "prompts/get" => Some("name"),
        "resources/read" => Some("uri"),
        "tasks/get" | "tasks/update" | "tasks/cancel" => Some("taskId"),
        _ => None,
    }
}

/// `validateStandardRequestHeaders` for a request.
fn standard_headers(headers: &Headers, method: &str, params: Option<&Value>, claimed: &str) -> Option<Rejection> {
    if headers.get("mcp-protocol-version").is_none() {
        return Some(mismatch(
            "(missing)",
            &format!("the body envelope names protocol version {claimed} but the required MCP-Protocol-Version header is absent"),
        ));
    }
    if headers.get("mcp-method").is_none() {
        return Some(mismatch("(missing)", &format!("the body names method {method} but the required Mcp-Method header is absent")));
    }
    let field = name_source(method)?;
    let value = params.and_then(|p| p.get(field)).and_then(Value::as_str);
    let Some(raw) = headers.get("mcp-name") else {
        return value.map(|v| {
            mismatch("(missing)", &format!("the body carries params.{field}=\"{v}\" but the required Mcp-Name header is absent"))
        });
    };
    let header = strip_ows(&raw);
    let Some(decoded) = decode_param(header) else {
        return Some(mismatch(header, "the Mcp-Name header carries an invalid Base64 sentinel value"));
    };
    value
        .filter(|v| *v != decoded)
        .map(|v| mismatch(header, &format!("the body carries params.{field}=\"{v}\" but the Mcp-Name header names \"{decoded}\"")))
}

/// The HTTP status of an error the ladder maps: raised while dispatching, so the answer carries it.
fn ladder_status(code: i64) -> u16 {
    match code {
        -32601 => 404,
        -32700 | -32600 | -32022 | -32021 | -32020 => 400,
        _ => 200,
    }
}

fn listen(id: &Value, params: Option<&Value>) -> McpReply {
    let (tx, rx) = mpsc::channel(8);
    let first = match listen_reply(id, params) {
        Ok(line) => frame(&line),
        Err(line) => return McpReply::json_text(200, line),
    };
    tokio::spawn(async move {
        if tx.send(first).await.is_err() {
            return;
        }
        let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + KEEPALIVE_EVERY, KEEPALIVE_EVERY);
        loop {
            tick.tick().await;
            if tx.send(KEEPALIVE.to_vec()).await.is_err() {
                return;
            }
        }
    });
    McpReply::sse(rx, None)
}

pub async fn serve(host: &Arc<dyn Host>, headers: &Headers, request: bool, revision: Option<&str>, message: &Value) -> McpReply {
    if revision != Some(MODERN_REVISION) {
        let requested = revision.unwrap_or("unknown");
        let data = json!({"supported": [MODERN_REVISION], "requested": requested});
        return McpReply::error(
            400,
            UNSUPPORTED_PROTOCOL_VERSION,
            &format!("Unsupported protocol version: {requested}"),
            Some(data),
            echoable_id(Some(message)),
        );
    }
    if !request {
        return McpReply::empty(202);
    }
    let method = message.get("method").and_then(Value::as_str).unwrap_or_default();
    let params = message.get("params");
    if let Some(rejection) = standard_headers(headers, method, params, MODERN_REVISION) {
        return rejection.reply(echoable_id(Some(message)));
    }
    let id = message.get("id").cloned().unwrap_or(Value::Null);
    if method == "subscriptions/listen" {
        return listen(&id, params);
    }
    let signal = CallSignal::new();
    let mut guard = AbortOnDrop(signal.clone(), false);
    let prepared = Server::new(host.clone()).prepare(Era::Modern, method, params, signal);
    let reply = match prepared.body {
        Body::Now(r) => r,
        Body::Later(f) => f.await,
    };
    guard.1 = true;
    let status = match &reply {
        Reply::Err(e) => ladder_status(e.code),
        Reply::Ok(_) => 200,
    };
    McpReply::json_text(status, reply_line(&id, reply))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_sentinel() {
        assert_eq!(decode_param("plain").as_deref(), Some("plain"));
        assert_eq!(decode_param("=?base64?bm9wZQ==?=").as_deref(), Some("nope"));
        assert_eq!(decode_param("=?base64?***?="), None);
        assert_eq!(decode_param("=?base64?bm9wZQ?="), None);
        assert_eq!(decode_param("=?base64?/w==?="), None);
        assert_eq!(strip_ows(" \tx \t"), "x");
    }
}
