//! `src/services/packages.ts`: npm and PyPI metadata, devdocs pages.

use crate::hosts::Hosts;
use crate::js_uri::encode_uri_component;
use gt_core::json_js::parse;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_net::cache::{disk_doc_cache, doc_cache};
use gt_net::constants::cache_ttls;
use gt_net::content_guards::is_error_page;
use gt_net::http::jina::fetch_via_jina;
use gt_net::http::request::{cache_doc, in_flight_requests};
use gt_net::http::single_flight::single_flight;
use gt_net::http::swr::{read_cached, read_through};
use gt_net::http::try_fetch::try_fetch;
use serde_json::Value;
use std::sync::{Arc, LazyLock};

/// Parsed JSON, or `None` for a missing or corrupt body (a JSON `null` is a value).
fn parse_json(raw: Option<&str>) -> Option<Value> {
    parse(raw.filter(|text| !text.is_empty())?).map(|parsed| (*parsed).clone())
}

/// Registry metadata JSON, cached raw (cacheDoc's sanitizer would corrupt it). A stale entry is served while
/// it refreshes; a corrupt one is refetched.
async fn fetch_json_meta(url: String, cache_key: String) -> Value {
    let fresh = {
        let key = cache_key.clone();
        move || {
            let (url, key) = (url.clone(), key.clone());
            async move {
                let flight_key = key.clone();
                single_flight(in_flight_requests(), &flight_key, move || async move {
                    let content = try_fetch(&url, 1, &[]).await?;
                    parse_json(Some(&content))?;
                    doc_cache().set_ttl(&key, content.clone(), cache_ttls::PACKAGE_METADATA);
                    disk_doc_cache().set_detached(
                        &key,
                        content.clone(),
                        cache_ttls::PACKAGE_METADATA,
                    );
                    Some(content)
                })
                .await
            }
        }
    };
    let cached = read_cached(&cache_key, fresh.clone()).await;
    if let Some(value) = parse_json(cached.as_deref()).filter(|v| !v.is_null()) {
        return value;
    }
    let again = fresh().await;
    parse_json(again.as_deref()).unwrap_or(Value::Null)
}

/// `fetchNpmPackage`: package metadata from the npm registry.
pub async fn fetch_npm_package(package_name: &str) -> Value {
    fetch_npm_package_at(&Hosts::live(), package_name).await
}

pub async fn fetch_npm_package_at(hosts: &Hosts, package_name: &str) -> Value {
    let url = format!("{}/{}", hosts.npm, encode_uri_component(package_name));
    fetch_json_meta(url, format!("npm:{package_name}")).await
}

/// `fetchPypiPackage`: package metadata from PyPI.
pub async fn fetch_pypi_package(package_name: &str) -> Value {
    fetch_pypi_package_at(&Hosts::live(), package_name).await
}

pub async fn fetch_pypi_package_at(hosts: &Hosts, package_name: &str) -> Value {
    let url = format!("{}/{}/json", hosts.pypi, encode_uri_component(package_name));
    fetch_json_meta(url, format!("pypi:{package_name}")).await
}

/// `DEVDOCS_SLUGS[slug]`: the devdocs slug of a well-known name, `None` for any other (it is its own slug). The
/// two inherited keys a lower-cased name can hit, `constructor` and `__proto__`, give what the original prints
/// for the function and the prototype object.
fn devdocs_slug(name: &str) -> Option<&'static str> {
    Some(match name {
        "constructor" => "function Object() { [native code] }",
        "__proto__" => "[object Object]",
        "react" => "react",
        "node" => "node",
        "python" => "python~3.12",
        "go" => "go",
        "typescript" => "typescript",
        "javascript" => "javascript",
        "rust" => "rust",
        "css" => "css",
        "html" => "html",
        "postgresql" => "postgresql~16",
        "redis" => "redis",
        "mongodb" => "mongodb",
        "docker" => "docker",
        "nginx" => "nginx",
        "git" => "git",
        "bash" => "bash",
        "ruby" => "ruby~3.3",
        "php" => "php",
        "java" => "openjdk~21",
        "kotlin" => "kotlin",
        "swift" => "swift",
        "dart" => "dart~3",
        "elixir" => "elixir",
        "django" => "django~5.0",
        "flask" => "flask~3.0",
        "express" => "express",
        "vue" => "vue~3",
        "angular" => "angular",
        "svelte" => "svelte",
        "tailwindcss" => "tailwindcss",
        "rails" => "ruby_on_rails~7.1",
        "laravel" => "laravel~11",
        _ => return None,
    })
}

struct SlugPatterns {
    spaces: Rx,
    unwanted: Rx,
}

static P: LazyLock<SlugPatterns> = LazyLock::new(|| SlugPatterns {
    spaces: fixed(r"\s+", "g"),
    unwanted: fixed(r"[^a-z0-9-]", "g"),
});

/// `fetchDevDocs`: documentation from devdocs.io, via Jina: a topic page first, then the root page.
pub async fn fetch_dev_docs(slug: &str, topic: Option<&str>) -> Option<String> {
    fetch_dev_docs_at(&Hosts::live(), slug, topic).await
}

pub async fn fetch_dev_docs_at(hosts: &Hosts, slug: &str, topic: Option<&str>) -> Option<String> {
    let lowered = slug.to_lowercase();
    let resolved = devdocs_slug(&lowered).unwrap_or(&lowered);
    let slug_encoded = encode_uri_component(resolved);
    let cache_key = format!("devdocs:{slug_encoded}:{}", topic.unwrap_or(""));
    // Try the topic-specific doc page first, then the root page.
    let mut urls = Vec::new();
    if let Some(topic) = topic.filter(|t| !t.is_empty()) {
        let dashed = P.spaces.replace_all_lit(&s16::lower(&u(topic)), &u("-"));
        let topic_slug = s16::string(&P.unwanted.replace_all_lit(&dashed, &[]));
        urls.push(format!("{}/{slug_encoded}/{topic_slug}", hosts.devdocs));
    }
    urls.push(format!("{}/{slug_encoded}/", hosts.devdocs));
    let urls = Arc::new(urls);
    let store_key = cache_key.clone();
    read_through(
        &cache_key,
        move || {
            let urls = Arc::clone(&urls);
            async move {
                for url in urls.iter() {
                    let content = fetch_via_jina(url).await;
                    if let Some(content) = content.filter(|c| {
                        c.chars().map(char::len_utf16).sum::<usize>() >= 200 && !is_error_page(c)
                    }) {
                        return Some(content);
                    }
                }
                None
            }
        },
        move |c| cache_doc(&store_key, c, cache_ttls::DEVDOCS),
    )
    .await
}
