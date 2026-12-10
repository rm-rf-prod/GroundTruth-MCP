//! The example and migration files of `src/services/github.ts`: the first of the usual docs paths a repo has.

use super::{GitHubApi, P, refs, repo_of};
use futures::future::join_all;
use gt_core::s16::{self, u};
use gt_net::constants::cache_ttls;
use gt_net::http::request::{cache_doc, github_auth_headers};
use gt_net::http::swr::read_through;
use gt_net::http::try_fetch::try_fetch;
use std::sync::Arc;

impl GitHubApi {
    /// Examples or migration guides from the official repo.
    pub async fn fetch_examples(self: &Arc<Self>, github_url: &str) -> Option<String> {
        self.fetch_examples_as(github_url, true).await
    }

    /// `fetch_examples` with the token choice of `fetch_content`: `authenticated: false` keeps GT_GITHUB_TOKEN off the
    /// requests of a repo the caller named, and the anonymous read has its own cache key so a token-read private file
    /// never answers it.
    pub async fn fetch_examples_as(
        self: &Arc<Self>,
        github_url: &str,
        authenticated: bool,
    ) -> Option<String> {
        let repo_path = repo_of(&P.repo, github_url)?;
        let cache_key = format!(
            "gh-examples:{repo_path}{}",
            if authenticated { "" } else { ":anon" }
        );
        let store_key = cache_key.clone();
        let raw = self.raw.clone();
        read_through(
            &cache_key,
            move || {
                let (raw, repo_path) = (raw.clone(), repo_path.clone());
                async move { examples_file(&raw, &repo_path, authenticated).await }
            },
            move |c| cache_doc(&store_key, c, cache_ttls::CHANGELOG),
        )
        .await
    }
}

/// Common docs paths that hold best practices or examples.
const EXAMPLE_PATHS: [&str; 7] = [
    "CHANGELOG.md",
    "MIGRATION.md",
    "docs/MIGRATION.md",
    "docs/migration.md",
    "docs/best-practices.md",
    "docs/BEST_PRACTICES.md",
    "docs/patterns.md",
];

async fn examples_file(raw: &str, repo_path: &str, authenticated: bool) -> Option<String> {
    let auth = if authenticated {
        github_auth_headers()
    } else {
        Vec::new()
    };
    // Up to 6 candidates at once, the first hit in path order wins.
    let auth = &auth;
    for batch in EXAMPLE_PATHS.chunks(6) {
        let results = join_all(batch.iter().map(|path| async move {
            // HEAD = the default branch, one request per path instead of main + master.
            let content =
                try_fetch(&format!("{raw}/{repo_path}/HEAD/{path}"), 0, &refs(auth)).await?;
            let units = u(&content);
            (units.len() > 300).then(|| {
                format!(
                    "## {path} (GitHub)\n\n{}",
                    s16::string(s16::head(&units, 4000))
                )
            })
        }))
        .await;
        if let Some(found) = results.into_iter().flatten().find(|text| !text.is_empty()) {
            return Some(found);
        }
    }
    None
}
