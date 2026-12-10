//! The Rust port of `src/services/best-practices/`: wrappers over the logic in `gt-svc` (ADR-014). Every function of the folder
//! is a network function; they run here against the hosts of the process (offline in the recording, against the frozen cache).

#![forbid(unsafe_code)]

use gt_core::js::string_units;
use gt_core::s16::out;
use gt_sources::registry::lookup_by_id;
use gt_svc::best_practices::discovery;
use gt_svc::best_practices::escalate::{EscalationInput, escalate_weak_evidence as escalated};
use gt_svc::best_practices::fetch::{
    BestPracticesContent, FetchRequest, fetch_best_practices_content as fetched,
};
use gt_svc::best_practices::race;
use gt_svc::best_practices::target;
use gt_svc::hosts::Hosts;
use serde_json::{Map, Value, json};

/// A property the original sets from a field that may be `undefined`: the key is there either way.
fn field(value: Option<Value>) -> Value {
    value.unwrap_or_else(crate::js::undefined)
}

/// `BestPracticesContent` as the original returns it.
fn content(found: BestPracticesContent) -> Value {
    json!({
        "text": out(&found.text),
        "sourceUrl": found.source_url,
        "truncated": found.truncated,
        "extraSources": found.extra_sources,
        "sourceType": found.source_type,
    })
}

/// Port of `sitemapCandidates` (`src/services/best-practices/discovery.ts:17`).
pub async fn sitemap_candidates(docs_url: String, topic: String) -> Result<Vec<String>, String> {
    discovery::sitemap_candidates(&docs_url, &topic).await
}

/// Port of `fetchDocsLlmsTxt` (`src/services/best-practices/discovery.ts:34`).
pub async fn fetch_docs_llms_txt(
    docs_url: String,
    llms_txt_url: Option<String>,
    llms_full_txt_url: Option<String>,
    topic: String,
    tokens: f64,
) -> Result<Option<serde_json::Value>, String> {
    let found = discovery::fetch_docs_llms_txt(
        &docs_url,
        llms_txt_url.as_deref(),
        llms_full_txt_url.as_deref(),
        &topic,
        tokens,
    )
    .await?;
    Ok(found.map(content))
}

/// Port of `fetchFromGitHub` (`src/services/best-practices/discovery.ts:72`). The caller of the original names no registry
/// entry, so the read is anonymous: GT_GITHUB_TOKEN authenticates registry targets only.
pub async fn fetch_from_git_hub(
    github_url: String,
    topic: String,
    tokens: f64,
) -> Result<Option<serde_json::Value>, String> {
    let found =
        discovery::fetch_from_github(Hosts::live(), &github_url, &topic, tokens, false).await?;
    Ok(found.map(content))
}

/// Port of `escalateWeakEvidence` (`src/services/best-practices/escalate.ts:36`).
pub async fn escalate_weak_evidence(input: serde_json::Value) -> Result<serde_json::Value, String> {
    // The original reads the topic first: a missing one is the TypeError of `topic.match`.
    match input.get("topic") {
        Some(Value::String(_)) => {}
        Some(Value::Null) => {
            return Err("TypeError: Cannot read properties of null (reading 'match')".to_owned());
        }
        _ => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'match')".to_owned(),
            );
        }
    }
    let text = |key: &str| input[key].as_str().unwrap_or_default().to_owned();
    let patterns: Option<Vec<String>> = input["urlPatterns"].as_array().map(|list| {
        list.iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    });
    let (topic, docs_url) = (text("topic"), text("docsUrl"));
    let found = escalated(EscalationInput {
        text: string_units(&input["text"]).unwrap_or_default(),
        source_url: text("sourceUrl"),
        truncated: input["truncated"].as_bool().unwrap_or_default(),
        source_type: text("sourceType"),
        topic: &topic,
        docs_url: &docs_url,
        tokens: input["tokens"].as_f64().unwrap_or_default(),
        url_patterns: patterns.as_deref(),
    })
    .await?;
    let evidence = &found.evidence;
    let mut result = Map::new();
    result.insert("text".to_owned(), out(&found.text));
    result.insert("sourceUrl".to_owned(), json!(found.source_url));
    result.insert("truncated".to_owned(), json!(found.truncated));
    result.insert("sourceType".to_owned(), json!(found.source_type));
    result.insert(
        "evidence".to_owned(),
        json!({
            "ok": evidence.ok, "matchRatio": evidence.match_ratio, "occurrences": evidence.occurrences,
            "matchedTokens": evidence.matched_tokens, "missingTokens": evidence.missing_tokens,
            "topicInHeading": evidence.topic_in_heading, "topicInCode": evidence.topic_in_code,
        }),
    );
    result.insert("escalated".to_owned(), json!(found.escalated));
    if let Some((url, source_type)) = found.extra_source {
        result.insert(
            "extraSource".to_owned(),
            json!({ "url": url, "sourceType": source_type }),
        );
    }
    Ok(Value::Object(result))
}

/// Port of `fetchBestPracticesContent` (`src/services/best-practices/fetch.ts:64`). A library id the registry knows is a registry
/// target, whose GitHub reads may use the token.
pub async fn fetch_best_practices_content(
    library_id: String,
    docs_url: String,
    llms_txt_url: Option<String>,
    llms_full_txt_url: Option<String>,
    github_url: Option<String>,
    topic: String,
    tokens: f64,
    best_practices_paths: Option<Vec<String>>,
    url_patterns: Option<Vec<String>>,
) -> Result<serde_json::Value, String> {
    let request = FetchRequest {
        authenticated: lookup_by_id(&library_id).is_some(),
        library_id: &library_id,
        docs_url: &docs_url,
        llms_txt_url: llms_txt_url.as_deref(),
        llms_full_txt_url: llms_full_txt_url.as_deref(),
        github_url: github_url.as_deref(),
        topic: &topic,
        tokens,
        best_practices_paths: best_practices_paths.as_deref(),
        url_patterns: url_patterns.as_deref(),
    };
    Ok(content(fetched(Hosts::live(), &request).await?))
}

/// Port of `raceUrls` (`src/services/best-practices/race.ts:9`).
pub async fn race_urls(
    urls: Vec<String>,
    topic: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let hit = race::race_urls(&urls, topic.as_deref().unwrap_or_default()).await?;
    Ok(hit.map(|h| json!({ "content": h.content, "url": h.url, "extraUrls": h.extra_urls })))
}

/// Port of `resolveBestPracticesTarget` (`src/services/best-practices/target.ts:20`).
pub async fn resolve_best_practices_target(
    library_id: String,
) -> Result<Option<serde_json::Value>, String> {
    let Some(found) = target::resolve_best_practices_target(Hosts::live(), &library_id).await?
    else {
        return Ok(None);
    };
    Ok(Some(json!({
        "docsUrl": found.docs_url,
        "llmsTxtUrl": field(found.llms_txt_url.map(Value::from)),
        "llmsFullTxtUrl": field(found.llms_full_txt_url.map(Value::from)),
        "githubUrl": field(found.github_url.map(Value::from)),
        "displayName": found.display_name,
        "bestPracticesPaths": field(found.best_practices_paths.map(Value::from)),
        "urlPatterns": field(found.url_patterns.map(Value::from)),
        "resolvedId": found.resolved_id,
    })))
}
