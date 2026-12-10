//! `src/services/resolve/search.ts`: fuzzy library search over the npm text search and GitHub repository search.

use super::shared::{github_repository, lookup_failed, probe_if, remember_match, text_or_empty, trim_trailing_slashes};
use crate::hosts::Hosts;
use gt_docs::js_uri::encode_uri_component;
use gt_net::cache::resolve_cache;
use gt_net::http::body::discard_body;
use gt_net::http::request::{fetch_with_timeout, github_auth_headers};
use gt_net::types::{LibraryMatch, MatchSource};
use serde_json::Value;

/// A JSON answer: `Ok(None)` for a non-ok status, an error for a failed request or a body that is not JSON.
async fn answer(url: &str, headers: &[(&str, &str)]) -> Result<Option<Value>, String> {
    let mut res = fetch_with_timeout(url, 8000.0, headers).await.map_err(|e| e.to_string())?;
    if !res.ok() {
        discard_body(&mut res);
        return Ok(None);
    }
    res.json().await.map(Some).map_err(|e| e.to_string())
}

fn first_of<'a>(data: &'a Value, key: &str) -> Option<&'a Value> {
    data.get(key).and_then(Value::as_array).and_then(|items| items.first())
}

async fn npm_answer(hosts: &Hosts, query: &str) -> Result<Option<LibraryMatch>, String> {
    let url = format!("{}/-/v1/search?text={}&size=3", hosts.docs.npm, encode_uri_component(query));
    let Some(data) = answer(&url, &[]).await? else {
        return Ok(None);
    };
    let Some(first) = first_of(&data, "objects") else {
        return Ok(None);
    };
    let pkg = first.get("package").filter(|p| !p.is_null()).ok_or("Cannot read properties of undefined")?;
    let links = pkg.get("links");
    let homepage = trim_trailing_slashes(&text_or_empty(links.and_then(|l| l.get("homepage")), "links.homepage")?);
    let name = pkg.get("name").and_then(Value::as_str).ok_or("pkg.name is not a string")?;
    let probe = probe_if(&homepage).await;
    let docs_url = if homepage.is_empty() { format!("https://www.npmjs.com/package/{name}") } else { homepage };
    Ok(Some(LibraryMatch {
        id: format!("npm:{name}"),
        name: name.to_string(),
        description: text_or_empty(pkg.get("description"), "pkg.description")?,
        docs_url,
        llms_txt_url: probe.llms_txt_url,
        llms_full_txt_url: probe.llms_full_txt_url,
        github_url: github_repository(links.and_then(|l| l.get("repository")).and_then(Value::as_str)),
        score: 65.0,
        source: MatchSource::Npm,
    }))
}

/// `searchNpm`: the best npm text-search hit; any failure is a debug line and no match.
pub async fn search_npm(hosts: &Hosts, query: &str) -> Option<LibraryMatch> {
    let cache_key = format!("npm-search:{query}");
    if let Some(cached) = resolve_cache().get(&cache_key) {
        return Some(cached);
    }
    settle(&cache_key, npm_answer(hosts, query).await)
}

async fn github_answer(hosts: &Hosts, query: &str) -> Result<Option<LibraryMatch>, String> {
    let url = format!("{}/search/repositories?q={}&sort=stars&per_page=3", hosts.docs.github_api, encode_uri_component(query));
    let auth = github_auth_headers();
    let mut headers: Vec<(&str, &str)> = vec![("Accept", "application/vnd.github.v3+json")];
    headers.extend(auth.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let Some(data) = answer(&url, &headers).await? else {
        return Ok(None);
    };
    let Some(repo) = first_of(&data, "items") else {
        return Ok(None);
    };
    let full_name = repo.get("full_name").and_then(Value::as_str).ok_or("repo.full_name is not a string")?;
    let html_url = repo.get("html_url").and_then(Value::as_str).ok_or("repo.html_url is not a string")?;
    let homepage = trim_trailing_slashes(&text_or_empty(repo.get("homepage"), "repo.homepage")?);
    let probe = probe_if(&homepage).await;
    let docs_url = if homepage.is_empty() { html_url.to_string() } else { homepage };
    Ok(Some(LibraryMatch {
        id: format!("github:{full_name}"),
        name: full_name.rsplit('/').next().unwrap_or(full_name).to_string(),
        description: text_or_empty(repo.get("description"), "repo.description")?,
        docs_url,
        llms_txt_url: probe.llms_txt_url,
        llms_full_txt_url: probe.llms_full_txt_url,
        github_url: Some(html_url.to_string()),
        score: 55.0,
        source: MatchSource::Github,
    }))
}

/// `searchGitHub`: the most starred repository for the query; any failure is a debug line and no match.
pub async fn search_github(hosts: &Hosts, query: &str) -> Option<LibraryMatch> {
    let cache_key = format!("github-search:{query}");
    if let Some(cached) = resolve_cache().get(&cache_key) {
        return Some(cached);
    }
    settle(&cache_key, github_answer(hosts, query).await)
}

fn settle(cache_key: &str, outcome: Result<Option<LibraryMatch>, String>) -> Option<LibraryMatch> {
    match outcome {
        Ok(Some(found)) => {
            remember_match(cache_key, &found);
            Some(found)
        }
        Ok(None) => None,
        Err(error) => {
            lookup_failed(cache_key, &error);
            None
        }
    }
}
