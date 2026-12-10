//! The README and file reads of `src/services/github.ts`: the raw file first, the REST API as the fallback.

use super::{GitHubApi, P, refs, repo_of};
use crate::github_url::has_dot_segment;
use gt_net::constants::cache_ttls;
use gt_net::http::request::{cache_doc, github_auth_headers};
use gt_net::http::swr::read_through;
use gt_net::http::try_fetch::try_fetch;
use gt_net::logger::{LogEntry, log};
use gt_net::types::{FetchResult, SourceType};
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Clone)]
struct ContentJob {
    github: Arc<GitHubApi>,
    raw_url: String,
    api_url: String,
    repo_path: String,
    auth: Vec<(String, String)>,
    url: Arc<Mutex<String>>,
}

impl ContentJob {
    fn set_url(&self, url: &str) {
        *self.url.lock().unwrap_or_else(PoisonError::into_inner) = url.to_string();
    }

    async fn run(&self) -> Option<String> {
        if let Some(raw) = try_fetch(&self.raw_url, 1, &refs(&self.auth)).await {
            self.set_url(&self.raw_url);
            return Some(raw);
        }
        let mut headers = vec![("Accept", "application/vnd.github.raw+json")];
        headers.extend(refs(&self.auth));
        let api = match self.github.api_get(&self.api_url, &headers).await {
            Ok(body) => body,
            Err(err) => {
                log(LogEntry::debug("fetchGitHubContent.api_error")
                    .field("repo", self.repo_path.as_str())
                    .field("error", err.message()));
                None
            }
        };
        if api.as_deref().is_some_and(|body| !body.is_empty()) {
            self.set_url(&self.api_url);
        }
        api
    }
}

impl GitHubApi {
    /// README or a specific file of a repo. `authenticated: false` keeps GT_GITHUB_TOKEN off requests built from a
    /// caller-supplied URL, so a caller cannot read the operator's private repos through it.
    pub async fn fetch_content(
        self: &Arc<Self>,
        github_url: &str,
        path: &str,
        authenticated: bool,
    ) -> Option<FetchResult> {
        // Registry docsUrls carry #readme / #documentation fragments; they must not leak into the raw path.
        let repo_path = repo_of(&P.content_repo, github_url)?;
        if has_dot_segment(&repo_path) || has_dot_segment(path) {
            return None;
        }
        let auth = if authenticated {
            github_auth_headers()
        } else {
            Vec::new()
        };
        // Anonymous reads get their own key: a token-read private file must never answer them.
        let cache_key = format!(
            "gh:{repo_path}:{path}{}",
            if authenticated { "" } else { ":anon" }
        );
        // HEAD resolves the repo's default branch (canary, develop, ...) in one request. The REST API is the
        // fallback; /readme also finds readme.md and README.rst, which the exact-name raw path misses.
        let api_url = if path == "README.md" {
            format!("{}/repos/{repo_path}/readme", self.api)
        } else {
            format!("{}/repos/{repo_path}/contents/{path}", self.api)
        };
        let job = ContentJob {
            github: Arc::clone(self),
            raw_url: format!("{}/{repo_path}/HEAD/{path}", self.raw),
            api_url,
            repo_path,
            auth,
            url: Arc::new(Mutex::new(github_url.to_string())),
        };
        let url = Arc::clone(&job.url);
        let store_key = cache_key.clone();
        let content = read_through(
            &cache_key,
            move || {
                let job = job.clone();
                async move { job.run().await }
            },
            move |c| cache_doc(&store_key, c, cache_ttls::GITHUB_README),
        )
        .await
        .filter(|content| !content.is_empty())?;
        let url = url.lock().unwrap_or_else(PoisonError::into_inner).clone();
        Some(FetchResult {
            content,
            url,
            source_type: SourceType::GithubReadme,
            content_hash: None,
            fetched_at: None,
        })
    }
}
