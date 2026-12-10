//! scripts/check-urls.mjs: URL health check. Validates that all curated documentation URLs are
//! reachable; used in CI (weekly) to detect dead links before users hit them. Only permanent
//! misses (404, 410) fail the run, because timeouts, blocks and 5xx would make the job flaky.

use crate::env::{Env, Fail, Io, Res};
use crate::error::JsError;
use crate::fs_scan;
pub use crate::url_list::extract_urls;
use gt_core::s16::u;
use reqwest::{Client, Method};
use std::collections::HashSet;
use std::time::Duration;

/// Curated URL tables live in src/sources/ (moved out of src/tools/ in 7.5.0).
pub const URL_FILES: [&str; 3] = [
    "src/sources/best-practice-urls.ts",
    "src/sources/topic-urls.ts",
    "src/sources/registry.ts",
];
const CONCURRENCY: usize = 10;
pub const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    pub url: String,
    /// 0 when no response came.
    pub status: u16,
    pub ok: bool,
    pub error: Option<String>,
}

/// The one client: no proxy from the environment, redirects followed (up to 20, as fetch does).
pub fn client() -> Result<Client, JsError> {
    Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::limited(20))
        .user_agent("GroundTruth-URLCheck/1.0")
        .build()
        .map_err(|e| JsError::error(e.to_string()))
}

/// HEAD first (cheap), GET retry second: some hosts (MDN, bot-guarded CDNs) reject or time out
/// HEAD requests while serving GET fine.
pub async fn check_url(client: &Client, url: &str, timeout: Duration) -> CheckResult {
    let fail = |status, error: Option<String>| CheckResult {
        url: url.to_owned(),
        status,
        ok: false,
        error,
    };
    for method in [Method::HEAD, Method::GET] {
        let last = method == Method::GET;
        let sent = match url::Url::parse(url) {
            Err(_) => Err(format!("Failed to parse URL from {url}")),
            Ok(p) if !p.username().is_empty() || p.password().is_some() => Err(format!(
                "Request cannot be constructed from a URL that includes credentials: {url}"
            )),
            Ok(p) => match tokio::time::timeout(timeout, client.request(method, p).send()).await {
                Err(_) => Err("This operation was aborted".to_owned()),
                Ok(Err(_)) => Err("fetch failed".to_owned()),
                Ok(Ok(res)) => Ok(res.status()),
            },
        };
        match sent {
            Ok(status) if status.is_success() => {
                return CheckResult {
                    url: url.to_owned(),
                    status: status.as_u16(),
                    ok: true,
                    error: None,
                };
            }
            Ok(status) if last => return fail(status.as_u16(), None),
            Err(message) if last => return fail(0, Some(message)),
            _ => {}
        }
    }
    fail(0, None)
}

/// Checks every URL in batches of ten, one batch after the other.
pub async fn check_all(client: &Client, urls: &[String], timeout: Duration) -> Vec<CheckResult> {
    let mut results = Vec::with_capacity(urls.len());
    for batch in urls.chunks(CONCURRENCY) {
        results.extend(
            futures::future::join_all(batch.iter().map(|u| check_url(client, u, timeout))).await,
        );
    }
    results
}

fn collect_urls(env: &Env) -> Result<Vec<String>, JsError> {
    let mut all: Vec<String> = Vec::new();
    for file in URL_FILES {
        all.extend(extract_urls(&u(&fs_scan::read_rel(&env.root, file)?)));
    }
    let mut seen = HashSet::new();
    let unique: Vec<String> = all.into_iter().filter(|x| seen.insert(x.clone())).collect();
    // An empty scan means the tables moved again; fail loudly instead of passing on zero URLs.
    if unique.is_empty() {
        return Err(JsError::error(format!(
            "No URLs found in {}",
            URL_FILES.join(", ")
        )));
    }
    Ok(unique)
}

fn report(io: &mut Io, results: &[CheckResult]) -> bool {
    let dead: Vec<&CheckResult> = results
        .iter()
        .filter(|r| !r.ok && (r.status == 404 || r.status == 410))
        .collect();
    let flaky: Vec<&CheckResult> = results
        .iter()
        .filter(|r| !r.ok && r.status != 404 && r.status != 410)
        .collect();
    io.log(&format!(
        "Alive: {}",
        results.iter().filter(|r| r.ok).count()
    ));
    io.log(&format!("Dead (404/410): {}", dead.len()));
    io.log(&format!(
        "Unreachable/blocked (warning only): {}\n",
        flaky.len()
    ));
    if !flaky.is_empty() {
        io.log("Warnings (not failing):");
        for r in &flaky {
            let status = if r.status == 0 {
                "TIMEOUT".to_owned()
            } else {
                r.status.to_string()
            };
            let note = r
                .error
                .as_ref()
                .map_or_else(String::new, |e| format!(" ({e})"));
            io.log(&format!("  {status} {}{note}", r.url));
        }
        io.log("");
    }
    if dead.is_empty() {
        io.log("No dead URLs.");
        return true;
    }
    io.log("Dead URLs:");
    for r in dead {
        io.log(&format!("  {} {}", r.status, r.url));
    }
    false
}

async fn main_async(env: &Env, io: &mut Io<'_>) -> Result<bool, JsError> {
    let urls = collect_urls(env)?;
    io.log(&format!("Checking {} URLs...\n", urls.len()));
    let results = check_all(&client()?, &urls, TIMEOUT).await;
    Ok(report(io, &results))
}

/// The whole script. A failure to even start is `Fatal`, as in the original.
pub fn run(env: &Env, io: &mut Io) -> Res<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build();
    let outcome = match runtime {
        Ok(rt) => rt.block_on(main_async(env, io)),
        Err(e) => Err(JsError::error(e.to_string())),
    };
    match outcome {
        Ok(true) => Ok(()),
        Ok(false) => Err(Fail::Exit(1)),
        Err(e) => {
            io.error(&format!("Fatal: {e}"));
            Err(Fail::Exit(1))
        }
    }
}

#[cfg(test)]
#[path = "check_urls_tests.rs"]
mod tests;
