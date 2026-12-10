//! The version-pinned sources of src/tools/docs-fetch.ts: a README at a version tag, a versioned npm page.

use crate::docs_resolve::is_valid_package_name;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::u;
use gt_docs::fetcher::fetch_as_markdown_race;
use gt_net::types::{FetchResult, SourceType};
use gt_tools_audit::support::entry::Entry;
use gt_tools_audit::support::extract::js_len;
use std::sync::LazyLock;

static GITHUB_REPO: LazyLock<Rx> = LazyLock::new(|| fixed(r"github\.com\/([^/]+\/[^/]+)", ""));
static VERSION: LazyLock<Rx> = LazyLock::new(|| fixed(r"^[\w.-]+$", ""));

/// README at a version tag, when the library has a GitHub repo.
pub async fn fetch_tagged_readme(github_url: &str, version: &str) -> Option<FetchResult> {
    let text = u(github_url);
    let found = GITHUB_REPO.find(&text, 0)?;
    let repo = gt_core::s16::string(found.get(&text, 1)?);
    let tag = if version.starts_with('v') {
        version.to_owned()
    } else {
        format!("v{version}")
    };
    let raw_url = format!("https://raw.githubusercontent.com/{repo}/{tag}/README.md");
    let raw = fetch_as_markdown_race(&raw_url).await?;
    (js_len(&raw) > 200).then_some(FetchResult {
        content: raw,
        url: raw_url,
        source_type: SourceType::GithubReadme,
        content_hash: None,
        fetched_at: None,
    })
}

/// `entry?.id?.replace(/^[^/]+\//, "") ?? libraryId.replace(/^npm:/, "")`.
fn package_of(entry: Option<Entry>, library_id: &str) -> String {
    match entry {
        Some(e) => match e.id().split_once('/') {
            Some((head, rest)) if !head.is_empty() => rest.to_owned(),
            _ => e.id().to_owned(),
        },
        None => library_id
            .strip_prefix("npm:")
            .unwrap_or(library_id)
            .to_owned(),
    }
}

/// Versioned npm package page, used when no tagged README exists.
pub async fn fetch_versioned_npm(
    entry: Option<Entry>,
    library_id: &str,
    version: &str,
) -> Option<FetchResult> {
    let pkg = package_of(entry, library_id);
    if !is_valid_package_name(&pkg) || !VERSION.test(&u(version)) {
        return None;
    }
    let url = format!("https://www.npmjs.com/package/{pkg}/v/{version}");
    let raw = fetch_as_markdown_race(&url).await?;
    (js_len(&raw) > 200).then_some(FetchResult {
        content: raw,
        url,
        source_type: SourceType::Npm,
        content_hash: None,
        fetched_at: None,
    })
}
