//! `src/services/github.ts`: README, release notes and example files from GitHub.

pub use crate::github_url::is_github_host;

use crate::hosts::Hosts;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_net::clock::now_ms;
use gt_net::constants::cache_ttls;
use gt_net::error::FetchError;
use gt_net::http::body::{MAX_RESPONSE_BYTES, discard_body, read_body_capped, response_header};
use gt_net::http::negative_cache::{is_known_missing, remember_missing};
use gt_net::http::request::{cache_doc, fetch_with_timeout};
use gt_net::http::swr::read_through;
use gt_net::types::FetchResult;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

mod content;
mod examples;
mod releases;

/// How long api.github.com is left alone once it answered with its rate limit.
const RATE_LIMIT_PAUSE_MS: f64 = 60_000.0;

struct Patterns {
    content_repo: Rx,
    repo: Rx,
    dot_git: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    content_repo: fixed(r"github\.com\/([^/#?]+\/[^/#?]+)", ""),
    repo: fixed(r"github\.com\/([^/]+\/[^/]+)", ""),
    dot_git: fixed(r"\.git$", ""),
});

fn repo_of(re: &Rx, url: &str) -> Option<String> {
    let text = u(url);
    let repo = re.find(&text, 0)?.get(&text, 1).map(<[u16]>::to_vec)?;
    Some(s16::string(&P.dot_git.replace_all_lit(&repo, &[])))
}

fn refs(headers: &[(String, String)]) -> Vec<(&str, &str)> {
    headers
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect()
}

/// The GitHub endpoints, and the pause a spent rate limit puts on the API. One live instance serves the
/// process; a test builds its own against a stub so its pause stays its own.
pub struct GitHubApi {
    raw: String,
    api: String,
    paused_until: Mutex<f64>,
}

static LIVE: LazyLock<Arc<GitHubApi>> = LazyLock::new(|| GitHubApi::new(&Hosts::live()));

/// The instance that talks to the real GitHub.
pub fn live() -> Arc<GitHubApi> {
    Arc::clone(&LIVE)
}

/// `fetchGitHubContent`.
pub async fn fetch_git_hub_content(
    github_url: &str,
    path: &str,
    authenticated: bool,
) -> Option<FetchResult> {
    LIVE.fetch_content(github_url, path, authenticated).await
}

/// `fetchGitHubReleases`.
pub async fn fetch_git_hub_releases(github_url: &str) -> Option<String> {
    LIVE.fetch_releases(github_url).await
}

/// `fetchGitHubExamples` with the token choice of `fetch_git_hub_content`.
pub async fn fetch_git_hub_examples_as(github_url: &str, authenticated: bool) -> Option<String> {
    LIVE.fetch_examples_as(github_url, authenticated).await
}

/// `fetchGitHubExamples`.
pub async fn fetch_git_hub_examples(github_url: &str) -> Option<String> {
    LIVE.fetch_examples(github_url).await
}

impl GitHubApi {
    pub fn new(hosts: &Hosts) -> Arc<GitHubApi> {
        Arc::new(GitHubApi {
            raw: hosts.github_raw.clone(),
            api: hosts.github_api.clone(),
            paused_until: Mutex::new(0.0),
        })
    }

    fn paused_until(&self) -> f64 {
        *self
            .paused_until
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// GET an api.github.com URL: the body, or `None` for a non-ok answer (network errors are `Err`). Its rate
    /// limit (403/429 with x-ratelimit-remaining 0 or retry-after) pauses every API call for
    /// RATE_LIMIT_PAUSE_MS, so a spent budget is not spent again on certain refusals.
    pub async fn api_get(
        &self,
        url: &str,
        headers: &[(&str, &str)],
    ) -> Result<Option<String>, FetchError> {
        if now_ms() < self.paused_until() || is_known_missing(url) {
            return Ok(None);
        }
        let mut res = fetch_with_timeout(url, 10_000.0, headers).await?;
        if res.ok() {
            return read_body_capped(&mut res, MAX_RESPONSE_BYTES).await;
        }
        discard_body(&mut res);
        let limited = response_header(&res, "x-ratelimit-remaining").as_deref() == Some("0")
            || response_header(&res, "retry-after").is_some();
        if (res.status == 403 || res.status == 429) && limited {
            *self
                .paused_until
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = now_ms() + RATE_LIMIT_PAUSE_MS;
        }
        if res.status == 404 {
            remember_missing(url);
        }
        Ok(None)
    }

    /// Latest release notes (tag name + body) of a repo.
    pub async fn fetch_releases(self: &Arc<Self>, github_url: &str) -> Option<String> {
        let repo_path = repo_of(&P.repo, github_url)?;
        let cache_key = format!("gh-releases:{repo_path}");
        let store_key = cache_key.clone();
        let github = Arc::clone(self);
        read_through(
            &cache_key,
            move || {
                let (github, repo_path) = (Arc::clone(&github), repo_path.clone());
                async move { github.release_notes(&repo_path).await }
            },
            move |c| cache_doc(&store_key, c, cache_ttls::GITHUB_RELEASES),
        )
        .await
    }
}
