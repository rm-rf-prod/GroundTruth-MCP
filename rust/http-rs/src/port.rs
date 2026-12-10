//! The Rust port of `src/services/http/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use gt_core::js;
use gt_core::jsval::{prop, truthy};
use gt_net::http::direct::{self as pure, DirectMd};
use serde_json::Value;

#[cfg(test)]
mod tests;

/// Port of `docsifyToRaw` (`src/services/http/markdown.ts:23`).
pub fn docsify_to_raw(url: String) -> Result<Option<String>, String> {
    Ok(pure::docsify_to_raw(&url))
}

/// Port of `fullDirect` (`src/services/http/markdown.ts:71`): `direct && !direct.thin ? direct.md : null`, for
/// any JSON value (`md` is undefined on a value that has none).
pub fn full_direct(direct: Option<serde_json::Value>) -> Result<serde_json::Value, String> {
    let Some(direct) = direct.filter(|d| truthy(Some(d))) else {
        return Ok(Value::Null);
    };
    let thin = truthy(prop(&direct, "thin")?);
    match prop(&direct, "md")? {
        Some(Value::String(md)) => {
            let typed = Some(DirectMd {
                md: md.clone(),
                thin,
            });
            Ok(pure::full_direct(&typed).map_or(Value::Null, Value::String))
        }
        _ if thin => Ok(Value::Null),
        other => Ok(other.cloned().unwrap_or_else(js::undefined)),
    }
}

/// Port of `hashContent` (`src/services/http/request.ts:32`).
pub fn hash_content(content: String) -> Result<String, String> {
    Ok(gt_net::http::request::hash_content(&content))
}

/// Port of `isBlockedIP` (`src/services/http/ssrf.ts:3`).
pub fn is_blocked_ip(address: String) -> Result<bool, String> {
    Ok(gt_net::ssrf::is_blocked_ip(&address))
}
