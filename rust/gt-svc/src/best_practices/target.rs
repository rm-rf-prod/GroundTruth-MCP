//! `src/services/best-practices/target.ts`: a library identifier resolved to everything the best-practices fetch needs.

use super::fetch::FetchRequest;
use crate::hosts::Hosts;
use crate::resolve::resolve_dynamic;
use gt_sources::registry::{lookup_by_alias, lookup_by_id};
use serde_json::Value;

/// `BestPracticesTarget`, plus `from_registry`: GT_GITHUB_TOKEN may authenticate a read only for a registry entry (a
/// dynamic id names a URL or package repository field that the caller or a package author controls).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BestPracticesTarget {
    pub docs_url: String,
    pub llms_txt_url: Option<String>,
    pub llms_full_txt_url: Option<String>,
    pub github_url: Option<String>,
    pub display_name: String,
    pub best_practices_paths: Option<Vec<String>>,
    pub url_patterns: Option<Vec<String>>,
    pub resolved_id: String,
    pub from_registry: bool,
}

impl BestPracticesTarget {
    /// The fetch request of this target. GT_GITHUB_TOKEN authenticates its GitHub reads only for a registry entry: a
    /// dynamic id names a URL or a package repository field the caller or a package author controls, and a token read
    /// of a private repo would reach an HTTP client.
    pub fn request<'a>(&'a self, topic: &'a str, tokens: f64) -> FetchRequest<'a> {
        FetchRequest {
            library_id: &self.resolved_id,
            docs_url: &self.docs_url,
            llms_txt_url: self.llms_txt_url.as_deref(),
            llms_full_txt_url: self.llms_full_txt_url.as_deref(),
            github_url: self.github_url.as_deref(),
            topic,
            tokens,
            best_practices_paths: self.best_practices_paths.as_deref(),
            url_patterns: self.url_patterns.as_deref(),
            authenticated: self.from_registry,
        }
    }
}

fn text(entry: &Value, field: &str) -> Option<String> {
    entry[field].as_str().map(str::to_owned)
}

fn texts(entry: &Value, field: &str) -> Option<Vec<String>> {
    let list = entry[field].as_array()?;
    Some(list.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
}

fn from_entry(entry: &Value) -> BestPracticesTarget {
    // Entries without llms URLs are not probed here: fetchDocs discovers llms files in parallel with the page fetch,
    // where a probe first was serial.
    BestPracticesTarget {
        docs_url: text(entry, "docsUrl").unwrap_or_default(),
        llms_txt_url: text(entry, "llmsTxtUrl"),
        llms_full_txt_url: text(entry, "llmsFullTxtUrl"),
        github_url: text(entry, "githubUrl"),
        display_name: text(entry, "name").unwrap_or_default(),
        best_practices_paths: texts(entry, "bestPracticesPaths"),
        url_patterns: texts(entry, "urlPatterns"),
        resolved_id: text(entry, "id").unwrap_or_default(),
        from_registry: true,
    }
}

/// Resolve a library identifier: registry ids, aliases, and dynamic (npm/PyPI/URL) identifiers. `None` when the
/// identifier cannot be resolved at all. The error is what a registry lookup throws.
pub async fn resolve_best_practices_target(hosts: &Hosts, library_id: &str) -> Result<Option<BestPracticesTarget>, String> {
    if let Some(entry) = lookup_by_id(library_id).or_else(|| lookup_by_alias(library_id)) {
        return Ok(Some(from_entry(entry)));
    }
    let Some(resolved) = resolve_dynamic(hosts, library_id).await? else {
        return Ok(None);
    };
    Ok(Some(BestPracticesTarget {
        docs_url: resolved.docs_url,
        llms_txt_url: resolved.llms_txt_url,
        llms_full_txt_url: resolved.llms_full_txt_url,
        github_url: resolved.github_url,
        display_name: resolved.display_name,
        best_practices_paths: None,
        url_patterns: None,
        resolved_id: library_id.to_owned(),
        from_registry: false,
    }))
}
