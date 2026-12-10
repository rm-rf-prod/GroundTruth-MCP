//! `cacheDoc` and `githubAuthHeaders` of `src/services/http/request.ts`.

#[cfg(feature = "utils")]
use crate::cache::{disk_doc_cache, doc_cache};
#[cfg(feature = "utils")]
use crate::utils_bridge::sanitize_content;

#[cfg(feature = "utils")]
/// Writes fetched documentation CONTENT to the memory and disk cache, sanitized once before storage so
/// poisoned upstream content is never persisted raw. Metadata (npm/pypi JSON, sitemap URL lists) must not
/// go through this: the injection stripper would corrupt the JSON.
pub fn cache_doc(cache_key: &str, content: &str, ttl: f64) {
    let clean = sanitize_content(content);
    doc_cache().set_ttl(cache_key, clean.clone(), ttl);
    disk_doc_cache().set_detached(cache_key, clean, ttl);
}

/// The Authorization header for the GitHub API when GT_GITHUB_TOKEN is set.
pub fn github_auth_headers() -> Vec<(String, String)> {
    github_auth_from(std::env::var_os("GT_GITHUB_TOKEN").map(|v| v.to_string_lossy().into_owned()))
}

fn github_auth_from(token: Option<String>) -> Vec<(String, String)> {
    match token.filter(|t| !t.is_empty()) {
        Some(token) => vec![("Authorization".to_string(), format!("Bearer {token}"))],
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::github_auth_from;

    #[test]
    fn a_token_becomes_a_bearer_header_and_nothing_else_adds_one() {
        let header = (
            "Authorization".to_string(),
            "Bearer ghp_example".to_string(),
        );
        assert_eq!(github_auth_from(Some("ghp_example".into())), vec![header]);
        assert!(github_auth_from(Some(String::new())).is_empty());
        assert!(github_auth_from(None).is_empty());
    }
}
