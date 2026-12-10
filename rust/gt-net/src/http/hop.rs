//! The per-hop request headers and checks of `fetchWithTimeout`.

use super::headers::Headers;
use super::request::HTML_ACCEPT;
use crate::constants::SERVER_VERSION;
use crate::ssrf_policy::is_blocked_for_fetch;
use url::{Host, Url};

fn user_agent() -> String {
    format!(
        "GroundTruth/{SERVER_VERSION} (docs-fetcher; +https://github.com/rm-rf-prod/GroundTruth-MCP)"
    )
}

/// The request headers of one hop: the defaults, then the caller's, names folded the way `Headers` does.
pub(super) fn hop_headers(
    extra: &[(&str, &str)],
    origin_changed: bool,
    cookie: Option<&str>,
) -> Vec<(String, String)> {
    let defaults = [
        ("User-Agent", user_agent()),
        ("Accept", HTML_ACCEPT.to_string()),
        ("Accept-Language", "en-US,en;q=0.9".to_string()),
    ];
    let mut pairs: Vec<(String, String)> = defaults
        .into_iter()
        .map(|(n, v)| (n.to_string(), v))
        .collect();
    for (name, value) in extra {
        match pairs.iter_mut().find(|(n, _)| n == name) {
            Some(existing) => existing.1 = (*value).to_string(),
            None => pairs.push(((*name).to_string(), (*value).to_string())),
        }
    }
    if origin_changed {
        pairs.retain(|(n, _)| !n.eq_ignore_ascii_case("authorization"));
    } else if let Some(cookie) = cookie {
        pairs.push(("Cookie".to_string(), cookie.to_string()));
    }
    let mut merged: Vec<(String, String)> = Vec::new();
    for (name, value) in pairs {
        match merged
            .iter_mut()
            .find(|(n, _)| n.eq_ignore_ascii_case(&name))
        {
            Some(existing) => existing.1 = format!("{}, {value}", existing.1),
            None => merged.push((name, value)),
        }
    }
    merged
}

/// The cookies a same-URL redirect sets (milvus.io answers 302 + Set-Cookie back to the same page).
pub(super) fn challenge_cookie(headers: &Headers, from: &str, to: &str) -> Option<String> {
    let cookies = headers.get_set_cookie();
    if to != from || cookies.is_empty() {
        return None;
    }
    Some(
        cookies
            .iter()
            .map(|c| c.split(';').next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("; "),
    )
}

/// A literal address is never resolved, so the resolver cannot filter it: gate it here.
pub(super) fn literal_blocked(url: &Url) -> Option<String> {
    let blocked = match url.host()? {
        Host::Ipv4(ip) => is_blocked_for_fetch(ip.into()),
        Host::Ipv6(ip) => is_blocked_for_fetch(ip.into()),
        Host::Domain(_) => false,
    };
    blocked.then(|| url.host_str().unwrap_or("").to_string())
}
