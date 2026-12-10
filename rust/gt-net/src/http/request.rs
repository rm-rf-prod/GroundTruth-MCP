//! `src/services/http/request.ts`: `fetchWithTimeout`, a fetch with a deadline that covers the body,
//! SSRF-checked manual redirects, the host and global semaphores and the tool call's abort signal.

use super::decode::Decoder;
use super::dispatcher::{HEADERS_TIMEOUT, client};
use super::headers::Headers;
use super::negative_cache::breaks_negotiation;
use super::response::{Abort, BodyStream, HttpResponse};
use super::semaphore::{fetch_semaphore, host_semaphore};
use super::single_flight::FlightMap;
use crate::call_signal::current_call_signal;
use crate::clock::timer_duration;
use crate::error::FetchError;
use crate::guard::assert_public_url;
use crate::logger::{LogEntry, log};
use sha2::{Digest, Sha256};
use std::sync::LazyLock;
use tokio::time::Instant;
use url::Url;

#[cfg(feature = "utils")]
pub use super::cache_doc::cache_doc;
pub use super::cache_doc::github_auth_headers;
use super::hop::{challenge_cookie, hop_headers, literal_blocked};

/// Docs hosts that support it answer this with the page's own markdown: 20x smaller than the HTML.
pub const MARKDOWN_ACCEPT: &str = "text/markdown, text/html;q=0.9, text/plain;q=0.8, */*;q=0.5";
pub const HTML_ACCEPT: &str = "text/plain,text/html,*/*";

const MAX_REDIRECTS: usize = 5;

/// Accept for a docs page: markdown, unless the host is known to 404 pages under negotiation.
pub fn page_accept(url: &str) -> &'static str {
    if breaks_negotiation(url) {
        HTML_ACCEPT
    } else {
        MARKDOWN_ACCEPT
    }
}

/// In-flight deduplication: prevents N concurrent fetches of the same URL.
pub fn in_flight_requests() -> &'static FlightMap<Option<String>> {
    static MAP: LazyLock<FlightMap<Option<String>>> = LazyLock::new(FlightMap::new);
    &MAP
}

/// `hashContent`: the first 16 hex digits of the SHA-256.
pub fn hash_content(content: &str) -> String {
    let digest = Sha256::digest(content.as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn build_request(
    hop: &Url,
    headers: &[(String, String)],
) -> Result<reqwest::RequestBuilder, FetchError> {
    let encoding = if hop.scheme() == "https" {
        "br, gzip, deflate, zstd"
    } else {
        "gzip, deflate"
    };
    let mut request = client()?
        .get(hop.as_str())
        .header("Accept-Encoding", encoding);
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    Ok(request)
}

async fn send(
    request: reqwest::RequestBuilder,
    abort: &Abort,
) -> Result<reqwest::Response, FetchError> {
    tokio::select! {
        reason = abort.fired() => Err(FetchError::aborted(&reason)),
        sent = tokio::time::timeout(HEADERS_TIMEOUT, request.send()) => match sent {
            Err(_) => Err(FetchError::network("Headers Timeout Error")),
            Ok(Err(err)) => Err(FetchError::network(error_chain(&err))),
            Ok(Ok(response)) => Ok(response),
        },
    }
}

fn error_chain(err: &dyn std::error::Error) -> String {
    let mut text = err.to_string();
    let mut source = err.source();
    while let Some(next) = source {
        text.push_str(" <- ");
        text.push_str(&next.to_string());
        source = next.source();
    }
    text
}

/// `fetchWithTimeout(url, ms, extraHeaders)`.
pub async fn fetch_with_timeout(
    url: &str,
    ms: f64,
    extra_headers: &[(&str, &str)],
) -> Result<HttpResponse, FetchError> {
    let call = current_call_signal();
    // Host bulkhead first, then the global cap: acquiring globally first would let queued same-host
    // waiters occupy global slots while blocked.
    let host_permit = match host_semaphore(url) {
        Some(host) => Some(host.acquire(call.as_ref()).await?),
        None => None,
    };
    let _global = fetch_semaphore().acquire(call.as_ref()).await?;
    let _host = host_permit;
    let deadline = Instant::now() + timer_duration(ms);
    let abort = Abort {
        deadline: Some(deadline),
        call: call.clone(),
    };
    let origin = Url::parse(url)
        .map_err(|_| FetchError::type_error("Invalid URL"))?
        .origin();
    let mut current = url.to_string();
    let mut cookie: Option<String> = None;
    for _ in 0..=MAX_REDIRECTS {
        let hop = Url::parse(&current).map_err(|_| FetchError::type_error("Invalid URL"))?;
        if !hop.username().is_empty() || hop.password().is_some() {
            return Err(FetchError::type_error(format!(
                "Request cannot be constructed from a URL that includes credentials: {current}"
            )));
        }
        if let Some(host) = literal_blocked(&hop) {
            return Err(FetchError::network(format!(
                "SSRF blocked: {host} resolves to private/blocked IP"
            )));
        }
        let headers = hop_headers(extra_headers, hop.origin() != origin, cookie.as_deref());
        let response = send(build_request(&hop, &headers)?, &abort).await?;
        let status = response.status().as_u16();
        let response_headers = Headers::from_map(response.headers());
        if (300..400).contains(&status) {
            let Some(location) = response_headers.get("location") else {
                return Ok(finish(
                    response,
                    response_headers,
                    Abort {
                        deadline: None,
                        call,
                    },
                ));
            };
            drop(response);
            let next = hop
                .join(&location)
                .map_err(|_| FetchError::type_error("Invalid URL"))?;
            if cookie.is_none() && next.origin() == origin {
                cookie = challenge_cookie(&response_headers, &current, next.as_str());
            }
            current = next.as_str().to_string();
            if let Err(err) = assert_public_url(&current) {
                log(LogEntry::warn("fetchWithTimeout.ssrf_redirect_blocked")
                    .field("url", current.as_str())
                    .field("error", err));
                return Ok(HttpResponse {
                    status,
                    status_text: String::new(),
                    headers: response_headers,
                    body: None,
                });
            }
            continue;
        }
        return Ok(finish(response, response_headers, abort));
    }
    Err(FetchError::error(format!("Too many redirects for {url}")))
}

/// The response the caller reads; null-body statuses carry no stream.
fn finish(response: reqwest::Response, headers: Headers, abort: Abort) -> HttpResponse {
    let status = response.status();
    let status_text = if response.version() == reqwest::Version::HTTP_2 {
        String::new()
    } else {
        status.canonical_reason().unwrap_or("").to_string()
    };
    let decoder = Decoder::for_encoding(headers.get("content-encoding").as_deref());
    let bodyless = matches!(status.as_u16(), 101 | 103 | 204 | 205 | 304);
    HttpResponse {
        status: status.as_u16(),
        status_text,
        headers,
        body: (!bodyless).then(|| BodyStream::new(response, decoder, abort)),
    }
}
