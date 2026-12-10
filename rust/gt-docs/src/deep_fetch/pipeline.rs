//! The pipeline of `deepFetchForTopic`.

use crate::deep_fetch_pages::{
    assemble_pages, fetch_first_successful, fetch_multiple_pages, page_nav_links,
};
use crate::doc_fetch_cache::source_type_name;
use crate::links::{
    Link, build_topic_urls, extract_internal_links, has_topic_identifiers, rank_links_for_topic,
    score_topic_relevance,
};
use crate::llms_index::{is_index_content, rank_index_links};
use crate::sitemap::fetch_sitemap_urls;
use crate::task::spawn_scoped;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_net::clock::timer_duration;
use gt_net::constants::{
    deep_fetch_max_pages, deep_fetch_relevance_threshold, deep_fetch_timeout_ms,
};
use gt_net::logger::{LogEntry, log};
use gt_net::types::{FetchResult, SourceType};
use std::sync::LazyLock;

struct Patterns {
    llms_or_github: Rx,
    http: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    llms_or_github: fixed(r"^(?:llms|github)", ""),
    http: fixed(r"^https?:\/\/", ""),
});

#[derive(Clone)]
struct Job {
    initial: FetchResult,
    topic: String,
    docs_url: String,
    url_patterns: Option<Vec<String>>,
    max_pages: f64,
}

/// The pages of `urls`, assembled into one result.
async fn from_pages(urls: &[String], max_pages: f64) -> Option<FetchResult> {
    let pages = fetch_multiple_pages(urls, max_pages).await;
    let first = pages.first()?;
    Some(FetchResult {
        content: assemble_pages(&pages),
        url: first.url.clone(),
        source_type: SourceType::DeepFetch,
        content_hash: None,
        fetched_at: None,
    })
}

async fn from_links(
    links: &[Link],
    topic: &str,
    max_pages: f64,
) -> Result<Option<FetchResult>, String> {
    let urls: Vec<String> = rank_links_for_topic(links, topic)?
        .into_iter()
        .map(|l| l.url)
        .collect();
    if urls.is_empty() {
        return Ok(None);
    }
    Ok(from_pages(&urls, max_pages).await)
}

impl Job {
    async fn run(self) -> Result<FetchResult, String> {
        let (initial, topic, docs_url) =
            (&self.initial, self.topic.as_str(), self.docs_url.as_str());
        let page_url = if initial.url.is_empty() {
            docs_url
        } else {
            initial.url.as_str()
        };
        // Real links from an index/TOC (llms.txt) beat fabricated slug URLs: try them FIRST. Guessed slugs mostly
        // 404 and used to burn the deep-fetch time budget before the reliable path ever ran.
        if is_index_content(&initial.content) {
            let ranked = rank_index_links(&initial.content, topic, Some(page_url), Some(docs_url))?;
            if let Some(found) = from_pages(&ranked, self.max_pages).await {
                return Ok(found);
            }
        }
        let internal = extract_internal_links(&initial.content, docs_url);
        if !internal.is_empty()
            && let Some(found) = from_links(&internal, topic, self.max_pages).await?
        {
            return Ok(found);
        }
        // An HTML page's sidebar, which its markdown no longer has. llms files and READMEs have none.
        let kind = u(source_type_name(initial.source_type));
        if !P.llms_or_github.test(&kind) && P.http.test(&u(page_url)) {
            let nav = page_nav_links(page_url).await;
            if let Some(found) = from_links(&nav, topic, self.max_pages).await? {
                return Ok(found);
            }
        }
        // Guessed slugs come after every real link source: they mostly 404, and each miss used to spend the shared
        // time budget before real links ran.
        let topic_urls = build_topic_urls(docs_url, topic, self.url_patterns.as_deref());
        if !topic_urls.is_empty() {
            let first_six = topic_urls.get(..6).unwrap_or(&topic_urls);
            if let Some(hit) = fetch_first_successful(first_six, 300).await {
                return Ok(hit);
            }
        }
        let sitemap: Vec<Link> = fetch_sitemap_urls(docs_url)
            .await
            .into_iter()
            .map(|url| Link {
                text: url.clone(),
                url,
            })
            .collect();
        if !sitemap.is_empty()
            && let Some(found) = from_links(&sitemap, topic, self.max_pages).await?
        {
            return Ok(found);
        }
        Ok(self.initial)
    }
}

/// `deepFetchForTopic`: the pages of `docs_url` that cover `topic`, else `initial`. The error is a failure of
/// the relevance check, which the original throws.
pub async fn deep_fetch_for_topic(
    initial: &FetchResult,
    topic: &str,
    docs_url: &str,
    url_patterns: Option<&[String]>,
    max_pages: Option<f64>,
    force: bool,
) -> Result<FetchResult, String> {
    deep_fetch_for_topic_within(
        deep_fetch_timeout_ms(),
        initial,
        topic,
        docs_url,
        url_patterns,
        max_pages,
        force,
    )
    .await
}

/// `deepFetchForTopic` with its time budget given.
pub async fn deep_fetch_for_topic_within(
    timeout_ms: f64,
    initial: &FetchResult,
    topic: &str,
    docs_url: &str,
    url_patterns: Option<&[String]>,
    max_pages: Option<f64>,
    force: bool,
) -> Result<FetchResult, String> {
    if s16::trim(&u(topic)).is_empty() {
        return Ok(initial.clone());
    }
    // force=true bypasses the cheap relevance early-exit. Used by the evidence gate: scoreTopicRelevance accepts a
    // single passing mention, but when the FINAL extracted output fails the stricter checkEvidence bar, tools
    // re-run the pipeline here to hunt topic pages.
    if !force {
        let relevance = score_topic_relevance(&initial.content, topic)?;
        // A page with "mock" and "module" but never "vi.mock" is a neighbour of the answer, not the answer:
        // identifiers must appear as written to stop here.
        if relevance >= deep_fetch_relevance_threshold()
            && has_topic_identifiers(&initial.content, topic)?
        {
            return Ok(initial.clone());
        }
    }
    let job = Job {
        initial: initial.clone(),
        topic: topic.to_string(),
        docs_url: docs_url.to_string(),
        url_patterns: url_patterns.map(<[String]>::to_vec),
        max_pages: max_pages.unwrap_or_else(deep_fetch_max_pages),
    };
    // The pipeline keeps running past its budget, as the promise it is does.
    let task = spawn_scoped(job.run());
    tokio::select! {
        done = task => Ok(done.ok().and_then(Result::ok).unwrap_or_else(|| initial.clone())),
        () = tokio::time::sleep(timer_duration(timeout_ms)) => {
            // Surface persistent timeouts so operators can see the deep-fetch budget is too low or upstreams are
            // slow; other errors fall through silently.
            log(LogEntry::warn("deep-fetch-timeout")
                .field("topic", topic)
                .field("docsUrl", docs_url)
                .field("timeoutMs", deep_fetch_timeout_ms()));
            Ok(initial.clone())
        }
    }
}
