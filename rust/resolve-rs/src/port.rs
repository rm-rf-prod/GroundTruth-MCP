//! The Rust port of `src/services/resolve/`: wrappers over the logic in `gt-svc`. The registry and search lookups of that
//! folder are network calls (`js_only` here) and are ported in `gt-svc` with stub tests.

#![forbid(unsafe_code)]

use gt_svc::resolve::registries;

/// Port of `extractGithubUrl` (`src/services/resolve/registries.ts:22`).
pub fn extract_github_url(repo_field: serde_json::Value) -> Result<Option<String>, String> {
    Ok(registries::extract_github_url(&repo_field))
}
