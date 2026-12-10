//! `src/services/http/try-fetch.ts`: single-URL fetch with retry, circuit-breaker accounting and negative caching.

use super::body::{MAX_RESPONSE_BYTES, discard_body, read_body_capped, response_header};
use super::negative_cache::{
    backoff_delay_ms, is_known_missing, is_oversize, is_retryable_status,
    remember_broken_negotiation, remember_missing, remember_oversize,
};
use super::request::{HTML_ACCEPT, MARKDOWN_ACCEPT, fetch_with_timeout, page_accept};
use crate::circuit_breaker::{extract_domain, is_circuit_open, record_failure, record_success};
use crate::constants::fetch_timeout_ms;
use crate::guard::assert_public_url;
use crate::logger::{LogEntry, log};
use retry::{Stop, failed};
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

mod retry;

/// A fetched page and its declared content type ("" when absent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedText {
    pub text: String,
    pub content_type: String,
}

fn js_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

async fn sleep_ms(ms: f64) {
    tokio::time::sleep(Duration::from_millis(ms as u64)).await;
}

/// `tryFetch`.
pub async fn try_fetch(url: &str, retries: u32, extra_headers: &[(&str, &str)]) -> Option<String> {
    try_fetch_text(url, retries, extra_headers)
        .await
        .map(|page| page.text)
}

/// `tryFetchPage`: a docs page, negotiating markdown with hosts that serve it.
pub async fn try_fetch_page(url: &str, retries: u32) -> Option<FetchedText> {
    try_fetch_text(url, retries, &[("Accept", page_accept(url))]).await
}

/// `tryFetchText`: `tryFetch` that also reports the response's content type.
pub fn try_fetch_text<'a>(
    url: &'a str,
    retries: u32,
    extra_headers: &'a [(&'a str, &'a str)],
) -> Pin<Box<dyn Future<Output = Option<FetchedText>> + Send + 'a>> {
    Box::pin(try_fetch_text_inner(url, retries, extra_headers))
}

async fn try_fetch_text_inner(
    url: &str,
    retries: u32,
    extra_headers: &[(&str, &str)],
) -> Option<FetchedText> {
    if let Err(err) = assert_public_url(url) {
        log(LogEntry::warn("tryFetch.ssrf_blocked")
            .field("url", url)
            .field("error", err));
        return None;
    }
    if is_known_missing(url) || is_oversize(url) {
        log(LogEntry::debug("tryFetch.negative_cache_hit").field("url", url));
        return None;
    }
    let domain = extract_domain(url);
    if is_circuit_open(&domain) {
        log(LogEntry::debug("tryFetch.circuit_open")
            .field("url", url)
            .field("domain", domain.as_str()));
        return None;
    }
    let negotiating = extra_headers
        .iter()
        .any(|(name, value)| *name == "Accept" && *value == MARKDOWN_ACCEPT);
    let (mut last_error, mut last_status): (Option<String>, Option<u16>) = (None, None);
    for attempt in 0..=retries {
        match fetch_with_timeout(url, fetch_timeout_ms(), extra_headers).await {
            Ok(mut res) => {
                last_status = Some(res.status);
                if !res.ok() {
                    discard_body(&mut res);
                }
                if is_retryable_status(res.status) {
                    record_failure(&domain);
                    if attempt < retries {
                        sleep_ms(backoff_delay_ms(attempt, 1000.0, 8000.0)).await;
                        continue;
                    }
                    log(LogEntry::warn("tryFetch.upstream_unavailable")
                        .field("url", url)
                        .field("status", res.status)
                        .field("attempts", attempt + 1));
                    return None;
                }
                if !res.ok() {
                    // A 4xx answers for ONE url, not for a sick domain; recordSuccess also resolves a half-open probe.
                    record_success(&domain);
                    if negotiating && (res.status == 404 || res.status == 406) {
                        let mut plain: Vec<(&str, &str)> = extra_headers
                            .iter()
                            .filter(|(n, _)| *n != "Accept")
                            .copied()
                            .collect();
                        plain.push(("Accept", HTML_ACCEPT));
                        let page = try_fetch_text(url, 0, &plain).await;
                        if page.is_some() {
                            remember_broken_negotiation(url);
                        }
                        return page;
                    }
                    if res.status == 404 || res.status == 410 {
                        remember_missing(url);
                    }
                    log(LogEntry::debug("tryFetch.http_error")
                        .field("url", url)
                        .field("status", res.status));
                    return None;
                }
                match read_body_capped(&mut res, MAX_RESPONSE_BYTES).await {
                    Ok(None) => {
                        record_success(&domain);
                        remember_oversize(url);
                        log(LogEntry::warn("tryFetch.body_too_large")
                            .field("url", url)
                            .field("status", res.status));
                        return None;
                    }
                    Ok(Some(text)) if js_len(&text) > 50 => {
                        record_success(&domain);
                        return Some(FetchedText {
                            text,
                            content_type: response_header(&res, "content-type").unwrap_or_default(),
                        });
                    }
                    Ok(Some(text)) => {
                        // Served fine, just empty: the domain is healthy, so this resolves the circuit.
                        record_success(&domain);
                        log(LogEntry::debug("tryFetch.too_short")
                            .field("url", url)
                            .field("length", js_len(&text)));
                        return None;
                    }
                    Err(err) => match failed(&domain, &err, url, attempt, &mut last_error) {
                        Stop::Return => return None,
                        Stop::Break => break,
                        Stop::Retry => {}
                    },
                }
            }
            Err(err) => match failed(&domain, &err, url, attempt, &mut last_error) {
                Stop::Return => return None,
                Stop::Break => break,
                Stop::Retry => {}
            },
        }
        if attempt < retries {
            sleep_ms(backoff_delay_ms(attempt, 500.0, 8000.0)).await;
        }
    }
    if last_error.is_some() || last_status.is_some() {
        let mut entry = LogEntry::warn("tryFetch.exhausted")
            .field("url", url)
            .field("attempts", retries + 1);
        if let Some(error) = &last_error {
            entry = entry.field("error", error.as_str());
        }
        if let Some(status) = last_status {
            entry = entry.field("lastStatus", Value::from(status));
        }
        log(entry);
    }
    None
}
