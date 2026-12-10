//! `src/services/http/jina.ts`: Jina Reader converts any URL to clean markdown.

use super::body::{MAX_RESPONSE_BYTES, discard_body, read_body_capped};
use super::negative_cache::is_known_missing;
use super::request::{fetch_with_timeout, in_flight_requests};
use super::single_flight::single_flight;
use crate::cache::doc_cache;
use crate::circuit_breaker::{extract_domain, is_circuit_open, record_failure, record_success};
use crate::constants::{JINA_BASE_URL, cache_ttls};
use crate::content_guards::is_garbage_content;
use crate::guard::assert_public_url;
use crate::logger::{LogEntry, log};
use crate::utils_bridge::sanitize_content;
use std::time::Duration;

/// Anonymous Jina traffic is the most aggressively rate-limited pool; a key moves calls out of it.
fn jina_auth_headers() -> Vec<(String, String)> {
    match std::env::var_os("GT_JINA_API_KEY")
        .map(|v| v.to_string_lossy().into_owned())
        .filter(|k| !k.is_empty())
    {
        Some(key) => vec![("Authorization".to_string(), format!("Bearer {key}"))],
        None => Vec::new(),
    }
}

fn js_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// `fetchViaJina(url)`.
pub async fn fetch_via_jina(url: &str) -> Option<String> {
    fetch_via_jina_at(&jina_base(), url).await
}

#[cfg(feature = "test-support")]
fn jina_base() -> String {
    crate::testing::jina_base_override().unwrap_or_else(|| JINA_BASE_URL.to_string())
}

#[cfg(not(feature = "test-support"))]
fn jina_base() -> String {
    JINA_BASE_URL.to_string()
}

pub(crate) async fn fetch_via_jina_at(base: &str, url: &str) -> Option<String> {
    if let Err(err) = assert_public_url(url) {
        log(LogEntry::warn("fetchViaJina.ssrf_blocked")
            .field("url", url)
            .field("error", err));
        return None;
    }
    let jina_domain = extract_domain(base);
    if is_circuit_open(&jina_domain) || is_known_missing(url) {
        return None;
    }
    let jina_url = format!("{base}/{url}");
    let cache_key = format!("jina:{url}");
    // Memory only: every caller persists the result under its own key, so a disk copy would be a duplicate.
    if let Some(cached) = doc_cache().get(&cache_key).filter(|text| !text.is_empty()) {
        return Some(cached);
    }
    let url = url.to_string();
    single_flight(in_flight_requests(), &cache_key.clone(), move || {
        fetch_rendered(jina_domain, jina_url, url, cache_key)
    })
    .await
}

async fn fetch_rendered(
    jina_domain: String,
    jina_url: String,
    url: String,
    cache_key: String,
) -> Option<String> {
    let mut headers: Vec<(String, String)> = vec![
        ("X-Return-Format".into(), "markdown".into()),
        ("X-Exclude-Selector".into(), "nav,footer,aside,.sidebar,.ads,#comments,.cookie-banner,.cookie-consent,#cookie-notice,.newsletter-signup".into()),
        ("X-Wait-For-Selector".into(), "main,article,.docs-content,[role=main]".into()),
    ];
    headers.extend(jina_auth_headers());
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    for attempt in 0..2 {
        let attempt_result = async {
            let mut res = fetch_with_timeout(&jina_url, 25_000.0, &pairs).await.ok()?;
            if !res.ok() {
                discard_body(&mut res);
            }
            if res.status == 429 || res.status == 503 {
                record_failure(&jina_domain);
                return Some(if attempt == 0 {
                    Step::Retry(1500)
                } else {
                    Step::Done(None)
                });
            }
            if !res.ok() {
                record_failure(&jina_domain);
                return Some(Step::Done(None));
            }
            match read_body_capped(&mut res, MAX_RESPONSE_BYTES).await {
                Ok(Some(text)) => Some(Step::Text(text)),
                Ok(None) => {
                    record_failure(&jina_domain);
                    log(LogEntry::warn("fetchViaJina.body_too_large").field("url", url.as_str()));
                    Some(Step::Done(None))
                }
                Err(_) => None,
            }
        }
        .await;
        match attempt_result {
            Some(Step::Retry(ms)) => tokio::time::sleep(Duration::from_millis(ms)).await,
            Some(Step::Done(value)) => return value,
            Some(Step::Text(text)) => return accept(&jina_domain, &url, &cache_key, text),
            None => {
                record_failure(&jina_domain);
                if attempt == 0 {
                    tokio::time::sleep(Duration::from_millis(1000)).await;
                }
            }
        }
    }
    None
}

enum Step {
    Retry(u64),
    Done(Option<String>),
    Text(String),
}

fn accept(jina_domain: &str, url: &str, cache_key: &str, text: String) -> Option<String> {
    if js_len(&text) < 100 {
        return None;
    }
    // Jina answers 200 even when the TARGET page 404'd or is a challenge/login shell.
    let garbage = is_garbage_content(&text);
    if garbage.garbage {
        log(LogEntry::warn("fetchViaJina.garbage_rejected")
            .field("url", url)
            .field("reason", garbage.reason));
        record_success(jina_domain);
        return None;
    }
    record_success(jina_domain);
    doc_cache().set_ttl(cache_key, sanitize_content(&text), cache_ttls::JINA_RESULT);
    Some(text)
}
