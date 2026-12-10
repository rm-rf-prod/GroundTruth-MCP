//! What the registry lookups of `src/services/resolve/` share.

use gt_core::js::string_units;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_docs::llms_probe::probe_llms_txt;
use gt_net::cache::resolve_cache;
use gt_net::constants::cache_ttls;
use gt_net::logger::{LogEntry, log};
use gt_net::types::{LibraryMatch, LlmsProbe};
use gt_utils::port::{is_host_or_subdomain, sanitize_inline};
use serde_json::Value;
use std::sync::LazyLock;

static TRAILING_SLASHES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\/+$", ""));

/// `text.replace(/\/+$/, "")`.
pub fn trim_trailing_slashes(text: &str) -> String {
    s16::string(&TRAILING_SLASHES.replace_all_lit(&u(text), &[]))
}

/// `sanitizeInline(text)`; the error is what the sanitizer throws.
pub fn inline(text: &str) -> Result<String, String> {
    let flat = sanitize_inline(text.to_owned(), None)?;
    string_units(&flat).map(|t| s16::string(&t)).ok_or_else(|| "sanitizeInline did not return a string".to_owned())
}

/// `value ?? ""` of a field read as text. A value that is not text has no `.replace`, which throws in the original.
pub fn text_or_empty(value: Option<&Value>, what: &str) -> Result<String, String> {
    match value {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("{what} is not a string")),
    }
}

/// `probeLlmsTxt(homepage)` when there is a homepage, else `{}`.
pub async fn probe_if(homepage: &str) -> LlmsProbe {
    if homepage.is_empty() { LlmsProbe::default() } else { probe_llms_txt(homepage).await }
}

/// `repository && isHostOrSubdomain(repository, "github.com") ? repository : undefined`.
pub fn github_repository(repository: Option<&str>) -> Option<String> {
    let url = repository.filter(|r| !r.is_empty())?;
    is_host_or_subdomain(url.to_owned(), "github.com".to_owned()).unwrap_or(false).then(|| url.to_string())
}

/// `resolveCache.set(key, match, CACHE_TTLS.RESOLVE)`.
pub fn remember_match(key: &str, found: &LibraryMatch) {
    resolve_cache().set_ttl(key, found.clone(), cache_ttls::RESOLVE);
}

/// The debug line of a failed external lookup, whose result is then null.
pub fn lookup_failed(cache_key: &str, error: &str) {
    log(LogEntry::debug("resolve.external_lookup_failed").field("cacheKey", cache_key).field("error", error));
}
