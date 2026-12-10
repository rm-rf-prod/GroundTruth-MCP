//! `src/services/resolve/registries.ts` (npm and PyPI, with the helper both share); crates.io and Go are in
//! `registries_other`.

pub use super::registries_other::{resolve_from_crates, resolve_from_go};
use super::shared::{inline, probe_if, remember_match, text_or_empty, trim_trailing_slashes};
use crate::hosts::Hosts;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_docs::llms_probe::probe_llms_txt;
use gt_docs::packages::{fetch_npm_package_at, fetch_pypi_package_at};
use gt_net::cache::resolve_cache;
use gt_net::types::{LibraryMatch, MatchSource};
use serde_json::Value;
use std::sync::LazyLock;

static GIT_PREFIX: LazyLock<Rx> = LazyLock::new(|| fixed(r"^git\+", ""));
static GIT_SUFFIX: LazyLock<Rx> = LazyLock::new(|| fixed(r"\.git$", ""));

fn strip_git(url: &str) -> String {
    let t = GIT_PREFIX.replace_first(&u(url), |_| Vec::new());
    s16::string(&GIT_SUFFIX.replace_first(&t, |_| Vec::new()))
}

/// `extractGithubUrl`: the repository URL of a package manifest field, as text or as `{ url }`.
pub fn extract_github_url(repo_field: &Value) -> Option<String> {
    match repo_field {
        Value::String(s) => Some(strip_git(s)),
        Value::Object(o) => o.get("url").and_then(Value::as_str).map(strip_git),
        _ => None,
    }
}

fn nonempty_str<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// `resolveFromNpm`: the error is what the original throws on a malformed manifest.
pub async fn resolve_from_npm(hosts: &Hosts, package_name: &str) -> Result<Option<LibraryMatch>, String> {
    let cache_key = format!("npm-resolve:{package_name}");
    if let Some(cached) = resolve_cache().get(&cache_key) {
        return Ok(Some(cached));
    }
    let data = fetch_npm_package_at(&hosts.docs, package_name).await;
    // The answer must carry a string name before it is trusted.
    let Some(name) = data.as_object().and_then(|_| nonempty_str(&data, "name")) else {
        return Ok(None);
    };
    let homepage = trim_trailing_slashes(&text_or_empty(data.get("homepage"), "pkg.homepage?.replace")?);
    let github_url = data.get("repository").and_then(extract_github_url);
    let probe = probe_if(&homepage).await;
    let description = inline(&text_or_empty(data.get("description"), "pkg.description")?)?;
    let docs_url = if homepage.is_empty() { format!("https://www.npmjs.com/package/{name}") } else { homepage }; // recorded-literal: the original spells this template in src/services/resolve/registries.ts:58, another unit of this shared crate
    let found = LibraryMatch {
        id: format!("npm:{name}"),
        name: name.to_string(),
        description,
        docs_url,
        llms_txt_url: probe.llms_txt_url,
        llms_full_txt_url: probe.llms_full_txt_url,
        github_url,
        score: 70.0,
        source: MatchSource::Npm,
    };
    remember_match(&cache_key, &found);
    Ok(Some(found))
}

/// `info.project_urls?.[key]`.
fn project_url<'a>(info: &'a Value, key: &str) -> Option<&'a Value> {
    info.get("project_urls").and_then(|urls| urls.get(key)).filter(|v| !v.is_null())
}

/// `resolveFromPypi`: the error is what the original throws on a malformed answer.
pub async fn resolve_from_pypi(hosts: &Hosts, package_name: &str) -> Result<Option<LibraryMatch>, String> {
    let cache_key = format!("pypi-resolve:{package_name}");
    if let Some(cached) = resolve_cache().get(&cache_key) {
        return Ok(Some(cached));
    }
    let data = fetch_pypi_package_at(&hosts.docs, package_name).await;
    // The answer must carry an info object before it is trusted.
    let Some(info) = data.get("info").filter(|i| i.is_object()) else {
        return Ok(None);
    };
    let Some(name) = nonempty_str(info, "name") else {
        return Ok(None);
    };
    let fallback = format!("https://pypi.org/project/{name}");
    let homepage_raw = [info.get("home_page").filter(|v| !v.is_null()), project_url(info, "Documentation"), project_url(info, "Homepage")]
        .into_iter()
        .flatten()
        .next();
    let raw = match homepage_raw {
        Some(value) => text_or_empty(Some(value), "homepageRaw.replace")?,
        None => fallback,
    };
    let homepage = trim_trailing_slashes(&raw);
    let probe = probe_llms_txt(&homepage).await;
    let github_url = ["Source", "Repository", "GitHub"].iter().find_map(|k| project_url(info, k)).map(crate::util::js_string);
    let found = LibraryMatch {
        id: format!("pypi:{name}"),
        name: name.to_string(),
        description: inline(&text_or_empty(info.get("summary"), "info.summary")?)?,
        docs_url: homepage,
        llms_txt_url: probe.llms_txt_url,
        llms_full_txt_url: probe.llms_full_txt_url,
        github_url,
        score: 65.0,
        source: MatchSource::Pypi,
    };
    remember_match(&cache_key, &found);
    Ok(Some(found))
}
