//! `src/services/doc-fetch.ts`: the documentation of a library: its llms files, a GitHub README, or the page.

use crate::doc_fetch_cache::{cache_docs, read_docs};
use crate::doc_fetch_sources::LlmsDocs;
use crate::github::GitHubApi;
use gt_net::http::single_flight::{FlightMap, single_flight};
use gt_net::types::FetchResult;
use std::sync::{Arc, LazyLock};

mod find;

use find::find_docs;

/// Single-flight per cache key: two concurrent gt_get_docs / gt_auto_scan calls for the same library must not
/// each run the llms.txt -> page -> Jina chain. `None`: nothing could be fetched.
static IN_FLIGHT_DOCS: LazyLock<FlightMap<Option<LlmsDocs>>> = LazyLock::new(FlightMap::new);

fn filled(text: Option<&str>) -> Option<&str> {
    text.filter(|t| !t.is_empty())
}

/// What a refresh needs; cloned into the background refresh of a stale entry.
#[derive(Clone)]
struct Refresh {
    github: Arc<GitHubApi>,
    docs_url: String,
    llms_txt_url: Option<String>,
    llms_full_txt_url: Option<String>,
    key: String,
}

impl Refresh {
    async fn run(self) -> Option<LlmsDocs> {
        let key = self.key.clone();
        single_flight(&IN_FLIGHT_DOCS, &key, move || async move {
            let found = find_docs(&self).await?;
            let main = cache_docs(&self.key, found.docs.main, found.ttl);
            let index = found
                .docs
                .index
                .map(|index| cache_docs(&format!("{}:index", self.key), index, found.ttl));
            Some(LlmsDocs { main, index })
        })
        .await
    }
}

/// `fetchDocs`: the documentation of `docs_url`; the error is the message the original throws.
pub async fn fetch_docs(
    docs_url: &str,
    llms_txt_url: Option<&str>,
    llms_full_txt_url: Option<&str>,
    topic: Option<&str>,
) -> Result<FetchResult, String> {
    fetch_docs_with(
        &crate::github::live(),
        docs_url,
        llms_txt_url,
        llms_full_txt_url,
        topic,
    )
    .await
}

/// `fetchDocs` with its GitHub access given.
pub async fn fetch_docs_with(
    github: &Arc<GitHubApi>,
    docs_url: &str,
    llms_txt_url: Option<&str>,
    llms_full_txt_url: Option<&str>,
    topic: Option<&str>,
) -> Result<FetchResult, String> {
    // The llms files are part of the key: an entry fetched under other ones (an older registry entry, a caller
    // without them) must not answer for these.
    let key = if filled(llms_txt_url).is_some() || filled(llms_full_txt_url).is_some() {
        format!(
            "docs:{docs_url}|{}|{}",
            llms_txt_url.unwrap_or(""),
            llms_full_txt_url.unwrap_or("")
        )
    } else {
        format!("docs:{docs_url}")
    };
    let refresh = Refresh {
        github: Arc::clone(github),
        docs_url: docs_url.to_string(),
        llms_txt_url: llms_txt_url.map(str::to_string),
        llms_full_txt_url: llms_full_txt_url.map(str::to_string),
        key: key.clone(),
    };
    let topic = filled(topic).is_some();
    // A topic is answered from the llms.txt index when one was kept beside an oversized llms-full.txt.
    let mut cached = None;
    if topic {
        let again = refresh.clone();
        cached = read_docs(&format!("{key}:index"), docs_url, move || again.run()).await;
    }
    if cached.is_none() {
        let again = refresh.clone();
        cached = read_docs(&key, docs_url, move || again.run()).await;
    }
    if let Some(hit) = cached {
        return Ok(hit);
    }
    let fresh = refresh
        .run()
        .await
        .ok_or_else(|| format!("Failed to fetch documentation from {docs_url}"))?;
    Ok(topic.then_some(fresh.index).flatten().unwrap_or(fresh.main))
}
