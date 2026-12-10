//! `src/services/resolve.ts`: resolve a dynamic library id (npm:pkg, pypi:pkg, crates:pkg, go:module, a URL or a bare
//! name) to docs metadata.

pub mod registries;
pub mod registries_other;
pub mod search;
pub mod shared;

use crate::hosts::Hosts;
use futures::join;
use gt_docs::llms_probe::probe_llms_txt;
use gt_net::cache::resolve_cache;
use gt_net::guard::assert_public_url;
use gt_net::types::LibraryMatch;
use registries::{resolve_from_npm, resolve_from_pypi};
use registries_other::{resolve_from_crates, resolve_from_go};
use search::{search_github, search_npm};
use serde::Serialize;
use shared::trim_trailing_slashes;

/// `ResolvedLibrary`: only the fields that have a value are set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedLibrary {
    pub docs_url: String,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llms_txt_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llms_full_txt_url: Option<String>,
}

fn from_match(m: LibraryMatch) -> ResolvedLibrary {
    ResolvedLibrary {
        docs_url: m.docs_url,
        display_name: m.name,
        github_url: m.github_url,
        llms_txt_url: m.llms_txt_url,
        llms_full_txt_url: m.llms_full_txt_url,
    }
}

/// A URL or hostname library id: public, with its llms.txt files probed.
async fn from_site(url: &str, display_name: &str, probe_url: &str) -> Option<ResolvedLibrary> {
    assert_public_url(url).ok()?;
    let probe = probe_llms_txt(probe_url).await;
    Some(ResolvedLibrary {
        docs_url: url.to_string(),
        display_name: display_name.to_string(),
        github_url: None,
        llms_txt_url: probe.llms_txt_url,
        llms_full_txt_url: probe.llms_full_txt_url,
    })
}

/// A bare name: npm and pypi together, then crates.io and Go, then npm text search and GitHub repository search.
async fn from_bare_name(hosts: &Hosts, id: &str) -> Result<Option<LibraryMatch>, String> {
    let (npm, pypi) = join!(resolve_from_npm(hosts, id), resolve_from_pypi(hosts, id));
    let (npm, pypi) = (npm?, pypi?);
    if let Some(found) = npm.or(pypi) {
        return Ok(Some(found));
    }
    let (crates, go) = join!(resolve_from_crates(hosts, id), resolve_from_go(hosts, id));
    let (crates, go) = (crates, go?);
    if let Some(found) = crates.or(go) {
        return Ok(Some(found));
    }
    let (npm_search, github) = join!(search_npm(hosts, id), search_github(hosts, id));
    Ok(npm_search.or(github))
}

/// `resolveDynamic`: `None` when resolution fails entirely. The error is what a registry lookup throws (a text the
/// sanitizer rejects, a malformed answer).
pub async fn resolve_dynamic(hosts: &Hosts, library_id: &str) -> Result<Option<ResolvedLibrary>, String> {
    if let Some(cached) = resolve_cache().get(&format!("dynamic-resolve:{library_id}")) {
        return Ok(Some(from_match(cached)));
    }
    let found = if let Some(name) = library_id.strip_prefix("npm:") {
        resolve_from_npm(hosts, name).await?
    } else if let Some(name) = library_id.strip_prefix("pypi:") {
        resolve_from_pypi(hosts, name).await?
    } else if let Some(name) = library_id.strip_prefix("crates:") {
        resolve_from_crates(hosts, name).await
    } else if let Some(name) = library_id.strip_prefix("go:") {
        resolve_from_go(hosts, name).await?
    } else if library_id.starts_with("http://") || library_id.starts_with("https://") {
        let host = crate::util::hostname(library_id).unwrap_or_default();
        return Ok(from_site(library_id, &host, &trim_trailing_slashes(library_id)).await);
    } else if library_id.contains('.') && !library_id.contains(' ') {
        // Looks like a hostname (e.g. "fastify.dev").
        let url = format!("https://{library_id}");
        return Ok(from_site(&url, library_id, &url).await);
    } else {
        from_bare_name(hosts, library_id).await?
    };
    Ok(found.map(from_match))
}
