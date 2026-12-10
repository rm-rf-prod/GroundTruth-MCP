//! `src/services/sitemap.ts`: the documentation page URLs a site's sitemap.xml lists.

use crate::github_url::is_github_host;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_net::cache::{disk_doc_cache, doc_cache};
use gt_net::constants::cache_ttls;
use gt_net::http::single_flight::{FlightMap, single_flight};
use gt_net::http::swr::read_cached;
use gt_net::http::try_fetch::try_fetch;
use gt_net::json_out::stringify;
use serde_json::Value;
use std::sync::{Arc, LazyLock};
use url::Url;

/// Bounds what one docs path keeps after scoping; tanstack.com alone lists 5,000+ pages.
const MAX_SITEMAP_URLS: usize = 2000;
/// Sites with no usable sitemap are re-checked hourly instead of on every call.
const EMPTY_SITEMAP_TTL_MS: f64 = 60.0 * 60.0 * 1000.0;

static IN_FLIGHT: LazyLock<FlightMap<Vec<String>>> = LazyLock::new(FlightMap::new);

struct Patterns {
    loc: Rx,
    docs_path: Rx,
    origin: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    loc: fixed(r"<loc>\s*(https?:\/\/[^<]+)\s*<\/loc>", "g"),
    docs_path: fixed(r"\/(docs?|guide|api|reference|learn|tutorial)\/", "i"),
    origin: fixed(r"^https?:\/\/[^/]+", ""),
});

/// The URL list of a cached entry; a corrupt one reads as a miss. A cached `[]` is a hit.
fn parse_url_list(raw: Option<&str>) -> Option<Vec<String>> {
    let parsed = gt_core::json_js::parse(raw.filter(|text| !text.is_empty())?)?;
    match &*parsed {
        Value::Array(items) => items
            .iter()
            .map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => None,
    }
}

#[derive(Clone)]
struct Download {
    candidates: Vec<String>,
    first_segment: Option<String>,
    cache_key: String,
}

impl Download {
    async fn run(&self) -> Vec<String> {
        let mut urls: Vec<String> = Vec::new();
        for sitemap_url in &self.candidates {
            let Some(content) = try_fetch(sitemap_url, 0, &[])
                .await
                .filter(|c| !c.is_empty())
            else {
                continue;
            };
            let units = u(&content);
            for m in P.loc.all(&units) {
                let url = s16::string(s16::trim(m.get(&units, 1).unwrap_or(&[])));
                if !url.is_empty() && P.docs_path.test(&u(&url)) {
                    urls.push(url);
                }
            }
            if !urls.is_empty() {
                break;
            }
        }
        // Multi-product domains (tanstack.com: query, router, start) list every product in one sitemap; keep the
        // library's own docs path when it has any.
        if let Some(segment) = &self.first_segment {
            let prefix = format!("/{segment}/");
            let scoped: Vec<String> = urls
                .iter()
                .filter(|url| {
                    s16::string(&P.origin.replace_all_lit(&u(url), &[])).starts_with(&prefix)
                })
                .cloned()
                .collect();
            if !scoped.is_empty() {
                urls = scoped;
            }
        }
        urls.truncate(MAX_SITEMAP_URLS);
        let ttl = if urls.is_empty() {
            EMPTY_SITEMAP_TTL_MS
        } else {
            cache_ttls::SITEMAP
        };
        let json = stringify(&Value::Array(
            urls.iter().cloned().map(Value::String).collect(),
        ));
        doc_cache().set_ttl(&self.cache_key, json.clone(), ttl);
        disk_doc_cache().set_detached(&self.cache_key, json, ttl);
        urls
    }

    async fn refresh(self) -> Vec<String> {
        let key = self.cache_key.clone();
        single_flight(&IN_FLIGHT, &key, move || async move { self.run().await }).await
    }
}

/// `fetchSitemapUrls`: sitemap.xml of the docs site, at the docs path first (docs.swmansion.com/reanimated/
/// publishes its sitemap under the project path), then at the root.
pub async fn fetch_sitemap_urls(docs_url: &str) -> Vec<String> {
    let Ok(parsed) = Url::parse(docs_url) else {
        return Vec::new();
    };
    // A repo has no sitemap of its own; github.com's sitemaps index GitHub itself.
    if is_github_host(docs_url) {
        return Vec::new();
    }
    let origin = parsed.origin().ascii_serialization();
    let first_segment = parsed
        .path()
        .split('/')
        .find(|s| !s.is_empty())
        .map(str::to_string);
    let mut candidates = Vec::new();
    if let Some(segment) = &first_segment {
        candidates.push(format!("{origin}/{segment}/sitemap.xml"));
    }
    candidates.push(format!("{origin}/sitemap.xml"));
    let cache_key = format!(
        "sitemap:{origin}:{}",
        first_segment.as_deref().unwrap_or("")
    );
    let job = Arc::new(Download {
        candidates,
        first_segment,
        cache_key: cache_key.clone(),
    });
    let background = Arc::clone(&job);
    let cached = read_cached(&cache_key, move || (*background).clone().refresh()).await;
    match parse_url_list(cached.as_deref()) {
        Some(urls) => urls,
        None => (*job).clone().refresh().await,
    }
}
