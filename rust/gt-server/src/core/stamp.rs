//! The 2026-07-28 encode seam: result type, cache fields and the server identity.

use serde_json::{Value, json};

use super::Reply;
use crate::golden;

fn server_info() -> Value {
    golden::surface()["initialize"]["serverInfo"].clone()
}

fn hint(method: &str) -> Option<(u64, &'static str)> {
    match method {
        "tools/call" | "prompts/get" => None,
        "tools/list" | "prompts/list" | "resources/list" | "resources/templates/list" => Some((3_600_000, "public")),
        _ => Some((0, "private")),
    }
}

pub(super) fn stamp(method: &str, reply: Reply) -> Reply {
    let Reply::Ok(mut v) = reply else {
        return reply;
    };
    if let Some(o) = v.as_object_mut() {
        o.insert("resultType".into(), json!("complete"));
        if let Some((ttl, scope)) = hint(method) {
            o.insert("ttlMs".into(), json!(ttl));
            o.insert("cacheScope".into(), json!(scope));
        }
        o.insert("_meta".into(), json!({"io.modelcontextprotocol/serverInfo": server_info()}));
    }
    Reply::Ok(v)
}
