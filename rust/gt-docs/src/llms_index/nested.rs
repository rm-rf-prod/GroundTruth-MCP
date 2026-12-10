//! The nested index step of `src/services/llms-index.ts`: one fetch to follow a pointer-style llms.txt.

use super::{P, path_segments, shared_prefix};
use gt_core::s16::{self, u};
use gt_net::http::try_fetch::try_fetch;
use gt_net::logger::{LogEntry, log};
use url::Url;

/// A nested index and the URL it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedIndex {
    pub content: String,
    pub url: String,
}

fn host_of(url: &str) -> Option<String> {
    Url::parse(url)
        .ok()
        .map(|parsed| parsed.host_str().unwrap_or("").to_string())
}

/// `followNestedLlmsIndex`: pointer-style llms.txt files (nextjs.org/llms.txt) hold no index themselves, they
/// link to the real index one level down (nextjs.org/docs/llms.txt). Follows same-host llms.txt links exactly one
/// hop, preferring the non-full variant (llms-full.txt can be megabytes) and, among several, the one under the
/// library's own docs path (svelte.dev lists docs/svelte before docs/kit).
pub async fn follow_nested_llms_index(
    content: &str,
    fetched_url: &str,
    docs_url: Option<&str>,
) -> Option<NestedIndex> {
    let text = u(content);
    if text.len() > 20_000 {
        return None;
    }
    let links: Vec<String> = P
        .llms_link
        .all(&text)
        .iter()
        .filter_map(|m| m.get(&text, 1).map(s16::string))
        .collect();
    if links.is_empty() {
        return None;
    }
    let host = host_of(fetched_url)?;
    let docs_path = docs_url
        .filter(|d| !d.is_empty())
        .map(path_segments)
        .unwrap_or_default();
    let mut target: Option<&String> = None;
    let mut best: i64 = -1;
    for link in links.iter().filter(|l| {
        host_of(l).is_some_and(|h| h == host)
            && l.as_str() != fetched_url
            && !l.contains("llms-full")
    }) {
        let shared = shared_prefix(&path_segments(link), &docs_path) as i64;
        if shared > best {
            target = Some(link);
            best = shared;
        }
    }
    let target = target?;
    let nested = try_fetch(target, 1, &[]).await?;
    if nested.encode_utf16().count() > text.len() {
        log(LogEntry::info("fetchDocs.nested_llms_index")
            .field("from", fetched_url)
            .field("to", target.as_str()));
        return Some(NestedIndex {
            content: nested,
            url: target.clone(),
        });
    }
    None
}
