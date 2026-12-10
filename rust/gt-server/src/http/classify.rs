//! The entry's era classification of an inbound HTTP request (SDK `classifyInboundRequest` and
//! `validateStandardRequestHeaders`): modern (2026-07-28) exchanges, legacy ones, and the rejections.

use serde_json::{Value, json};

use super::response::McpReply;
use crate::envelope::{MODERN_REVISION, claim_version, has_claim, meta_of, validate};
use crate::message::{Msg, Parsed, classify};

pub struct Rejection {
    pub status: u16,
    pub code: i64,
    pub message: String,
    pub data: Option<Value>,
}

impl Rejection {
    pub fn reply(&self, id: Value) -> McpReply {
        McpReply::error(self.status, self.code, &self.message, self.data.clone(), id)
    }
}

pub enum Outcome {
    Legacy,
    Modern { request: bool, revision: Option<String> },
    Reject(Rejection),
}

pub struct Inbound<'a> {
    pub http_method: &'a str,
    pub version: Option<&'a str>,
    pub method: Option<&'a str>,
    pub body: Option<&'a Value>,
}

const INVALID_REQUEST: i64 = -32600;
const INVALID_PARAMS: i64 = -32602;
const HEADER_MISMATCH: i64 = -32020;

fn reject(status: u16, code: i64, message: impl Into<String>, data: Option<Value>) -> Outcome {
    Outcome::Reject(Rejection { status, code, message: message.into(), data })
}

pub fn mismatch(header: &str, body: &str) -> Rejection {
    let message = format!("Bad Request: the request headers and body disagree: {body}");
    Rejection { status: 400, code: HEADER_MISMATCH, message, data: Some(json!({"mismatch": {"header": header, "body": body}})) }
}

fn is_modern_version(v: &str) -> bool {
    v >= MODERN_REVISION
}

fn modern_claim_valid(params: Option<&Value>) -> bool {
    has_claim(params) && claim_version(params).is_some_and(is_modern_version) && meta_of(params).is_some_and(|m| validate(m).is_empty())
}

fn batch(body: &[Value]) -> Outcome {
    if body.is_empty() {
        return reject(400, INVALID_REQUEST, "Bad Request: empty JSON-RPC batch", None);
    }
    for element in body {
        if has_claim(element.get("params")) && element.is_object() {
            return reject(
                400,
                INVALID_REQUEST,
                "Bad Request: JSON-RPC batches may not contain requests for protocol revision 2026-07-28 or later",
                None,
            );
        }
        if !matches!(classify(element.clone()), Parsed::Msg(_)) {
            return reject(400, INVALID_REQUEST, "Bad Request: JSON-RPC batch contains an invalid message", None);
        }
    }
    Outcome::Legacy
}

fn request_body(inbound: &Inbound, method: &str, params: Option<&Value>) -> Outcome {
    let header_modern = inbound.version.is_some_and(is_modern_version);
    if method == "initialize" && !modern_claim_valid(params) {
        if header_modern {
            let v = inbound.version.unwrap_or_default();
            return Outcome::Reject(mismatch(
                v,
                "an initialize request (legacy handshake) was sent with a modern MCP-Protocol-Version header",
            ));
        }
        return Outcome::Legacy;
    }
    if has_claim(params) {
        let issues = meta_of(params).map(validate).unwrap_or_default();
        if let Some((key, problem)) = issues.first() {
            let message = format!("Invalid _meta envelope for protocol revision {MODERN_REVISION}: {key}: {problem}");
            return reject(400, INVALID_PARAMS, message, Some(json!({"envelope": {"key": key, "problem": problem}})));
        }
        let claimed = claim_version(params);
        if let (Some(h), Some(c)) = (inbound.version, claimed)
            && h != c
        {
            return Outcome::Reject(mismatch(
                h,
                &format!("the body envelope names protocol version {c} but the MCP-Protocol-Version header names {h}"),
            ));
        }
        if let Some(m) = inbound.method.filter(|m| *m != method) {
            return Outcome::Reject(mismatch(m, &format!("the body names method {method} but the Mcp-Method header names {m}")));
        }
        return Outcome::Modern { request: true, revision: claimed.map(String::from) };
    }
    if header_modern {
        let version = inbound.version.unwrap_or_default();
        let issues = meta_of(params)
            .map(|m| validate(m).into_iter().filter(|(_, p)| p == "missing").map(|(k, _)| k.to_string()).collect::<Vec<_>>());
        let missing = match issues {
            None => vec!["_meta".to_string()],
            Some(list) if !list.is_empty() => list,
            Some(_) => vec![crate::envelope::VERSION_KEY.to_string()],
        };
        let message = format!(
            "Invalid params: the MCP-Protocol-Version header names protocol revision {version}, but the request is missing the required per-request envelope key(s): {}",
            missing.join(", ")
        );
        return reject(400, INVALID_PARAMS, message, Some(json!({"envelope": {"missing": missing}})));
    }
    Outcome::Legacy
}

fn notification_body(inbound: &Inbound, method: &str, params: Option<&Value>) -> Outcome {
    let header_modern = inbound.version.is_some_and(is_modern_version);
    let method_clash = |what: &str| {
        inbound
            .method
            .filter(|m| *m != method)
            .map(|m| Outcome::Reject(mismatch(m, &format!("the {what} body names method {method} but the Mcp-Method header names {m}"))))
    };
    if has_claim(params) {
        let Some(claimed) = claim_version(params) else {
            let issues = meta_of(params).map(validate).unwrap_or_default();
            let (key, problem) = issues
                .into_iter()
                .find(|(k, _)| *k == crate::envelope::VERSION_KEY)
                .unwrap_or((crate::envelope::VERSION_KEY, "expected a protocol version string".into()));
            let message = format!("Invalid _meta envelope for protocol revision {MODERN_REVISION}: {key}: {problem}");
            return reject(400, INVALID_PARAMS, message, Some(json!({"envelope": {"key": key, "problem": problem}})));
        };
        if let Some(h) = inbound.version.filter(|h| *h != claimed) {
            return Outcome::Reject(mismatch(
                h,
                &format!("the notification envelope names protocol version {claimed} but the MCP-Protocol-Version header names {h}"),
            ));
        }
        if is_modern_version(claimed)
            && let Some(clash) = method_clash("notification")
        {
            return clash;
        }
        return Outcome::Modern { request: false, revision: Some(claimed.to_string()) };
    }
    if header_modern {
        if let Some(clash) = method_clash("notification") {
            return clash;
        }
        return Outcome::Modern { request: false, revision: inbound.version.map(String::from) };
    }
    Outcome::Legacy
}

/// SDK `classifyInboundRequest`.
pub fn classify_inbound(inbound: &Inbound) -> Outcome {
    if !inbound.http_method.eq_ignore_ascii_case("POST") {
        return Outcome::Legacy;
    }
    let body = inbound.body.cloned().unwrap_or(Value::Null);
    if let Value::Array(items) = &body {
        return batch(items);
    }
    let params = body.get("params");
    match classify(body.clone()) {
        Parsed::Msg(Msg::Response) => Outcome::Legacy,
        Parsed::Msg(Msg::Request { method, .. }) => request_body(inbound, &method, params),
        Parsed::Msg(Msg::Notification { method, .. }) => notification_body(inbound, &method, params),
        _ => reject(400, INVALID_REQUEST, "Bad Request: the request body is not a valid JSON-RPC message", None),
    }
}
