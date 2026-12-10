//! JS bindings for `src/services/best-practices/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;

/// mimalloc: faster than the system allocator per call, and batches on all cores do not
/// serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `sitemapCandidates`.
#[napi(js_name = "sitemapCandidates")]
pub async fn sitemap_candidates(docs_url: String, topic: String) -> napi::Result<Vec<String>> {
    crate::run_async(async move {
        let out = port::sitemap_candidates(docs_url, topic).await?;
        Ok(out)
    })
    .await
}

/// `fetchDocsLlmsTxt`.
#[napi(js_name = "fetchDocsLlmsTxt")]
pub async fn fetch_docs_llms_txt(
    docs_url: String,
    llms_txt_url: Option<String>,
    llms_full_txt_url: Option<String>,
    topic: String,
    tokens: f64,
) -> napi::Result<String> {
    crate::run_async(async move {
        let out =
            port::fetch_docs_llms_txt(docs_url, llms_txt_url, llms_full_txt_url, topic, tokens)
                .await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `fetchFromGitHub`.
#[napi(js_name = "fetchFromGitHub")]
pub async fn fetch_from_git_hub(
    github_url: String,
    topic: String,
    tokens: f64,
) -> napi::Result<String> {
    crate::run_async(async move {
        let out = port::fetch_from_git_hub(github_url, topic, tokens).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `escalateWeakEvidence`.
#[napi(js_name = "escalateWeakEvidence")]
pub async fn escalate_weak_evidence(input: String) -> napi::Result<String> {
    crate::run_async(async move {
        let input = crate::js::from_json(&input)?;
        let out = port::escalate_weak_evidence(input).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `fetchBestPracticesContent`.
#[napi(js_name = "fetchBestPracticesContent")]
pub async fn fetch_best_practices_content(
    library_id: String,
    docs_url: String,
    llms_txt_url: Option<String>,
    llms_full_txt_url: Option<String>,
    github_url: Option<String>,
    topic: String,
    tokens: f64,
    best_practices_paths: String,
    url_patterns: String,
) -> napi::Result<String> {
    crate::run_async(async move {
        let best_practices_paths = crate::js::from_json(&best_practices_paths)?;
        let url_patterns = crate::js::from_json(&url_patterns)?;
        let out = port::fetch_best_practices_content(
            library_id,
            docs_url,
            llms_txt_url,
            llms_full_txt_url,
            github_url,
            topic,
            tokens,
            best_practices_paths,
            url_patterns,
        )
        .await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `raceUrls`.
#[napi(js_name = "raceUrls")]
pub async fn race_urls(urls: Vec<String>, topic: Option<String>) -> napi::Result<String> {
    crate::run_async(async move {
        let out = port::race_urls(urls, topic).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `resolveBestPracticesTarget`.
#[napi(js_name = "resolveBestPracticesTarget")]
pub async fn resolve_best_practices_target(library_id: String) -> napi::Result<String> {
    crate::run_async(async move {
        let out = port::resolve_best_practices_target(library_id).await?;
        crate::js::to_json(&out)
    })
    .await
}
