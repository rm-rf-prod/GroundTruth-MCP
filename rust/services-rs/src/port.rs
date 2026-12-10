//! The Rust port of `src/services/`.
//!
//! The logic lives in `gt-docs` (fetching), `gt-net` (the kernel) and `gt-svc` (intent routing); each function here
//! only converts the arguments the JS caller passes and the value it gets back. Network functions stay in TypeScript:
//! the bridge keeps them out (`rust-anything.json`) and the Rust tests of `gt-docs` and `gt-svc` prove them.
//! After changing a signature, run `rust-anything refresh` to regenerate the bindings.

#![forbid(unsafe_code)]

use gt_core::js;
use gt_core::jsval::{prop, template, truthy};
use gt_core::s16;
use gt_docs::deep_fetch;
use gt_docs::mdn_bcd::{Baseline, format_baseline as pure_baseline};
use gt_docs::{content_guards as guards, github_url, links, llms_index};
use gt_net::circuit_breaker::extract_domain as pure_extract_domain;
use serde_json::{Map, Value};

#[cfg(test)]
mod tests;
mod values;

use values::{links_of, pages_of};

/// Port of `extractDomain` (`src/services/circuit-breaker.ts:37`).
pub fn extract_domain(url: String) -> Result<String, String> {
    Ok(pure_extract_domain(&url))
}

/// Port of `isHtmlBlob` (`src/services/content-guards.ts:11`).
pub fn is_html_blob(content: String) -> Result<bool, String> {
    Ok(guards::is_html_blob(&content))
}

/// Port of `isErrorPage` (`src/services/content-guards.ts:32`).
pub fn is_error_page(content: String) -> Result<bool, String> {
    Ok(guards::is_error_page(&content))
}

/// Port of `isLoginWall` (`src/services/content-guards.ts:56`).
pub fn is_login_wall(content: String) -> Result<bool, String> {
    Ok(guards::is_login_wall(&content))
}

/// Port of `isCloudflareChallenge` (`src/services/content-guards.ts:77`).
pub fn is_cloudflare_challenge(content: String) -> Result<bool, String> {
    Ok(guards::is_cloudflare_challenge(&content))
}

/// Port of `isRateLimitPage` (`src/services/content-guards.ts:93`).
pub fn is_rate_limit_page(content: String) -> Result<bool, String> {
    Ok(guards::is_rate_limit_page(&content))
}

/// Port of `isMarketingPage` (`src/services/content-guards.ts:108`).
pub fn is_marketing_page(content: String) -> Result<bool, String> {
    Ok(guards::is_marketing_page(&content))
}

/// Port of `isEmptySPAShell` (`src/services/content-guards.ts:125`).
pub fn is_empty_spa_shell(content: String) -> Result<bool, String> {
    Ok(guards::is_empty_spa_shell(&content))
}

/// Port of `isGarbageContent` (`src/services/content-guards.ts:148`).
pub fn is_garbage_content(content: String) -> Result<serde_json::Value, String> {
    let found = guards::is_garbage_content(&content);
    let mut out = Map::new();
    out.insert("garbage".into(), Value::Bool(found.garbage));
    out.insert("reason".into(), Value::String(found.reason.to_string()));
    Ok(Value::Object(out))
}

/// Port of `assemblePages` (`src/services/deep-fetch-pages.ts:124`).
pub fn assemble_pages(pages: serde_json::Value) -> Result<String, String> {
    Ok(gt_docs::deep_fetch_pages::assemble_pages(&pages_of(
        &pages,
    )?))
}

/// Port of `splitTopics` (`src/services/deep-fetch.ts:15`).
pub fn split_topics(topic: String) -> Result<Vec<String>, String> {
    Ok(deep_fetch::split_topics(&topic))
}

/// Port of `isGitHubHost` (`src/services/github-url.ts:1`).
pub fn is_git_hub_host(url: String) -> Result<bool, String> {
    Ok(github_url::is_github_host(&url))
}

/// Port of `hasDotSegment` (`src/services/github-url.ts:15`).
pub fn has_dot_segment(path: String) -> Result<bool, String> {
    Ok(github_url::has_dot_segment(&path))
}

/// Port of `gitHubDocFile` (`src/services/github-url.ts:30`).
pub fn git_hub_doc_file(url: String) -> Result<Option<serde_json::Value>, String> {
    Ok(github_url::git_hub_doc_file(&url).map(|file| {
        let mut out = Map::new();
        out.insert("repoUrl".into(), Value::String(file.repo_url));
        out.insert("path".into(), Value::String(file.path));
        Value::Object(out)
    }))
}

/// Port of `scoreTopicRelevance` (`src/services/links.ts:11`).
pub fn score_topic_relevance(content: String, topic: String) -> Result<f64, String> {
    links::score_topic_relevance(&content, &topic)
}

/// Port of `hasTopicIdentifiers` (`src/services/links.ts:53`).
pub fn has_topic_identifiers(content: String, topic: String) -> Result<bool, String> {
    links::has_topic_identifiers(&content, &topic)
}

/// Port of `extractInternalLinks` (`src/services/links.ts:82`).
pub fn extract_internal_links(
    content: String,
    base_url: String,
) -> Result<Vec<serde_json::Value>, String> {
    let found = links::extract_internal_links(&content, &base_url);
    Ok(found
        .into_iter()
        .map(|link| values::link_value(link.url, link.text, None))
        .collect())
}

/// Port of `rankLinksForTopic` (`src/services/links.ts:119`).
pub fn rank_links_for_topic(
    links: serde_json::Value,
    topic: String,
) -> Result<Vec<serde_json::Value>, String> {
    let Value::Array(items) = &links else {
        return values::ranked_non_array(&links, &topic);
    };
    if items.is_empty() || links::topic_link_scorer(&topic).is_none() {
        return Ok(Vec::new());
    }
    let ranked = gt_docs::links::rank_links_for_topic(&links_of(items)?, &topic)?;
    Ok(ranked
        .into_iter()
        .map(|link| values::link_value(link.url, link.text, Some(link.score)))
        .collect())
}

/// Port of `buildTopicUrls` (`src/services/links.ts:145`).
pub fn build_topic_urls(
    docs_url: String,
    topic: String,
    url_patterns: Option<Vec<String>>,
) -> Result<Vec<String>, String> {
    Ok(links::build_topic_urls(
        &docs_url,
        &topic,
        url_patterns.as_deref(),
    ))
}

/// Port of `isIndexContent` (`src/services/llms-index.ts:11`).
pub fn is_index_content(content: String) -> Result<bool, String> {
    Ok(llms_index::is_index_content(&content))
}

/// Port of `rankIndexLinks` (`src/services/llms-index.ts:31`).
pub fn rank_index_links(
    content: String,
    topic: String,
    base_url: Option<String>,
    docs_url: Option<String>,
) -> Result<Vec<String>, String> {
    llms_index::rank_index_links(&content, &topic, base_url.as_deref(), docs_url.as_deref())
}

/// Port of `formatBaseline` (`src/services/mdn-bcd.ts:191`): the baseline of a page, or anything else the
/// caller passes (`level` and the dates are read as JS reads them).
pub fn format_baseline(baseline: serde_json::Value) -> Result<String, String> {
    if js::is_undefined(&baseline) || !truthy(Some(&baseline)) {
        return Ok(String::new());
    }
    let level = match prop(&baseline, "level")? {
        Some(Value::String(level)) => level.clone(),
        _ => String::new(),
    };
    let date = |key: &str| -> Result<Option<String>, String> {
        Ok(prop(&baseline, key)?
            .filter(|v| truthy(Some(v)))
            .map(|v| s16::string(&template(Some(v)))))
    };
    let typed = Baseline {
        level,
        low_date: date("lowDate")?,
        high_date: date("highDate")?,
    };
    Ok(pure_baseline(Some(&typed)))
}

/// Port of `detectIntent` (`src/services/intent-router.ts:43`).
pub fn detect_intent(arg0: serde_json::Value) -> Result<serde_json::Value, String> {
    gt_svc::intent_router_input::detect_intent_input(&arg0)
}
