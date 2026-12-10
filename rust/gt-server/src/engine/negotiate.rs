//! Era negotiation on the opening exchange of a stdio connection.

use serde_json::{Value, json};

use crate::envelope;
use crate::jsonrpc::{INVALID_PARAMS, RpcError, UNSUPPORTED_PROTOCOL_VERSION, error_line};

pub(super) fn unsupported(requested: Option<&str>) -> RpcError {
    let supported = json!([envelope::MODERN_REVISION]);
    match requested {
        Some(r) => RpcError::new(UNSUPPORTED_PROTOCOL_VERSION, format!("Unsupported protocol version: {r}"))
            .with_data(json!({"supported": supported, "requested": r})),
        None => RpcError::new(UNSUPPORTED_PROTOCOL_VERSION, "Unsupported protocol version: the request did not name a protocol version")
            .with_data(json!({"supported": supported})),
    }
}

pub(super) enum Opening {
    Legacy,
    Invalid(&'static str, String),
    Unsupported(String),
    Modern,
}

/// The answer to `subscriptions/listen`: the acknowledgement notification, or the error line of a bad request.
pub fn listen_reply(id: &Value, params: Option<&Value>) -> Result<String, String> {
    let claim = envelope::has_claim(params);
    let issue = if claim {
        envelope::meta_of(params).and_then(|m| envelope::validate(m).into_iter().next()).map(|(k, p)| format!("{k}: {p}"))
    } else {
        Some("_meta: the per-request envelope is required on protocol revision 2026-07-28".to_string())
    };
    if let Some(text) = issue {
        let e = RpcError::new(INVALID_PARAMS, format!("Invalid _meta envelope: {text}"));
        return Err(error_line(id, &e));
    }
    let version = envelope::claim_version(params);
    if version != Some(envelope::MODERN_REVISION) {
        return Err(error_line(id, &unsupported(version.or(Some("unknown")))));
    }
    let note = json!({"jsonrpc": "2.0", "method": "notifications/subscriptions/acknowledged",
        "params": {"notifications": params.and_then(|p| p.get("notifications")).cloned().unwrap_or_else(|| json!({})),
                   "_meta": {"io.modelcontextprotocol/subscriptionId": id}}});
    Ok(gt_net::json_out::stringify(&note))
}

pub(super) fn valid_claim(params: Option<&Value>) -> bool {
    envelope::has_claim(params) && envelope::meta_of(params).is_some_and(|m| envelope::validate(m).is_empty())
}

pub(super) fn classify_opening(method: &str, params: Option<&Value>) -> Opening {
    if method == "initialize" && !valid_claim(params) || !envelope::has_claim(params) {
        return Opening::Legacy;
    }
    if let Some((key, problem)) = envelope::meta_of(params).and_then(|m| envelope::validate(m).into_iter().next()) {
        return Opening::Invalid(key, problem);
    }
    match envelope::claim_version(params) {
        Some(v) if v == envelope::MODERN_REVISION => Opening::Modern,
        other => Opening::Unsupported(other.unwrap_or("unknown").to_string()),
    }
}
