//! `src/services/resolve/registries.ts`: crates.io and Go.

use super::shared::{github_repository, inline, lookup_failed, probe_if, remember_match, trim_trailing_slashes};
use crate::hosts::Hosts;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_docs::js_uri::encode_uri_component;
use gt_net::cache::resolve_cache;
use gt_net::http::body::discard_body;
use gt_net::http::markdown::fetch_as_markdown_race;
use gt_net::http::request::fetch_with_timeout;
use gt_net::types::{LibraryMatch, MatchSource};
use serde_json::Value;
use std::sync::LazyLock;

struct Patterns {
    title_404: Rx,
    heading_404: Rx,
    first_line: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    title_404: fixed(r"title:\s*404 not found\b", "i"),
    heading_404: fixed(r"404 not found - go packages", "i"),
    first_line: fixed(r"^(.{20,300})", "m"),
});

/// `crate.documentation ?? crate.homepage ?? crate.repository ?? ""` as text; a value without `.replace` throws.
fn crate_homepage(krate: &Value) -> Result<String, String> {
    let first = ["documentation", "homepage", "repository"].iter().find_map(|k| krate.get(k).filter(|v| !v.is_null()));
    match first {
        None => Ok(String::new()),
        Some(Value::String(s)) => Ok(trim_trailing_slashes(s)),
        Some(_) => Err("homepage.replace is not a function".to_string()),
    }
}

async fn crates_answer(hosts: &Hosts, package_name: &str) -> Result<Option<LibraryMatch>, String> {
    let url = format!("{}/api/v1/crates/{}", hosts.crates, encode_uri_component(package_name));
    let mut res = fetch_with_timeout(&url, 8000.0, &[]).await.map_err(|e| e.to_string())?;
    if !res.ok() {
        discard_body(&mut res);
        return Ok(None);
    }
    let data = res.json().await.map_err(|e| e.to_string())?;
    let Some(krate) = data.get("crate").filter(|c| !c.is_null()) else {
        return Ok(None);
    };
    let Some(name) = krate.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()) else {
        return Ok(None);
    };
    let homepage = crate_homepage(krate)?;
    let probe = probe_if(&homepage).await;
    let description = match krate.get("description") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => inline(s)?,
        Some(_) => return Err("description is not a string".to_string()),
    };
    let docs_url = if homepage.is_empty() { format!("{}/crates/{name}", hosts.crates) } else { homepage };
    Ok(Some(LibraryMatch {
        id: format!("crates:{name}"),
        name: name.to_string(),
        description,
        docs_url,
        llms_txt_url: probe.llms_txt_url,
        llms_full_txt_url: probe.llms_full_txt_url,
        github_url: github_repository(krate.get("repository").and_then(Value::as_str)),
        score: 60.0,
        source: MatchSource::Crates,
    }))
}

/// `resolveFromCrates`: any failure is a debug line and no match.
pub async fn resolve_from_crates(hosts: &Hosts, package_name: &str) -> Option<LibraryMatch> {
    let cache_key = format!("crates-resolve:{package_name}");
    if let Some(cached) = resolve_cache().get(&cache_key) {
        return Some(cached);
    }
    match crates_answer(hosts, package_name).await {
        Ok(Some(found)) => {
            remember_match(&cache_key, &found);
            Some(found)
        }
        Ok(None) => None,
        Err(error) => {
            lookup_failed(&cache_key, &error);
            None
        }
    }
}

/// pkg.go.dev answers HTTP 200 with a "404 Not Found" body for unknown modules; detect that page.
fn is_go_pkg_not_found(content: &str) -> bool {
    let units = u(content);
    let head = s16::lower(s16::head(&units, 1500));
    if P.title_404.test(s16::head(&units, 500)) || P.heading_404.test(&head) {
        return true;
    }
    s16::includes(&head, "could not find") && s16::includes(&head, "pkg.go.dev")
}

/// `resolveFromGo`: the error is what the sanitizer throws on the description.
pub async fn resolve_from_go(hosts: &Hosts, module_name: &str) -> Result<Option<LibraryMatch>, String> {
    let cache_key = format!("go-resolve:{module_name}");
    if let Some(cached) = resolve_cache().get(&cache_key) {
        return Ok(Some(cached));
    }
    let page_url = format!("{}/{module_name}", hosts.go);
    let Some(content) = fetch_as_markdown_race(&page_url).await.filter(|c| !c.is_empty()) else {
        return Ok(None);
    };
    // pkg.go.dev serves a 200-OK 404 page for unknown modules: reject it so "404 Not Found - Go Packages" is no result.
    if is_go_pkg_not_found(&content) {
        return Ok(None);
    }
    let units = u(&content);
    let line = P.first_line.find(&units, 0).and_then(|m| m.get(&units, 1).map(s16::string)).unwrap_or_default();
    let found = LibraryMatch {
        id: format!("go:{module_name}"),
        name: module_name.to_string(),
        description: inline(&line)?,
        docs_url: page_url,
        llms_txt_url: None,
        llms_full_txt_url: None,
        github_url: module_name.starts_with("github.com/").then(|| format!("https://{module_name}")),
        score: 55.0,
        source: MatchSource::Go,
    };
    remember_match(&cache_key, &found);
    Ok(Some(found))
}
