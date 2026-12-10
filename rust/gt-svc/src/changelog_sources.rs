//! `src/services/changelog-sources.ts`: where gt_changelog reads release notes from.

use crate::hosts::Hosts;
use crate::resolve::resolve_dynamic;
use gt_docs::fetcher::fetch_as_markdown_race;
use gt_sources::{lookup_by_alias, lookup_by_id};

/// `ChangelogTarget`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangelogTarget {
    pub display_name: String,
    pub github_url: Option<String>,
    pub docs_url: String,
}

/// `ChangelogTarget | string`: a message when the id cannot be resolved, which the caller surfaces verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangelogResolved {
    Target(ChangelogTarget),
    Message(String),
}

/// `fetchChangelog`'s answer: the text (none when no source had one) and the URL it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changelog {
    pub raw: Option<String>,
    pub source_url: String,
}

/// `resolveChangelogTarget`: a registry id, an alias, then dynamic resolution. The error is what a registry lookup throws.
pub async fn resolve_changelog_target(hosts: &Hosts, library_id: &str) -> Result<ChangelogResolved, String> {
    if let Some(entry) = lookup_by_id(library_id).or_else(|| lookup_by_alias(library_id)) {
        let text = |key: &str| entry[key].as_str().map(str::to_owned);
        return Ok(ChangelogResolved::Target(ChangelogTarget {
            display_name: text("name").unwrap_or_default(),
            github_url: text("githubUrl"),
            docs_url: text("docsUrl").unwrap_or_default(),
        }));
    }
    Ok(match resolve_dynamic(hosts, library_id).await? {
        Some(found) => ChangelogResolved::Target(ChangelogTarget {
            display_name: found.display_name,
            github_url: found.github_url,
            docs_url: found.docs_url,
        }),
        None => ChangelogResolved::Message(format!("Could not resolve \"{library_id}\". Try gt_resolve_library first.")),
    })
}

/// GitHub Releases, then CHANGELOG.md, then the docs site's changelog page.
pub async fn fetch_changelog(hosts: &Hosts, target: &ChangelogTarget) -> Changelog {
    if let Some(github) = target.github_url.as_deref().filter(|g| !g.is_empty()) {
        if let Some(releases) = hosts.github.fetch_releases(github).await.filter(|r| !r.is_empty()) {
            return Changelog { raw: Some(releases), source_url: format!("{github}/releases") };
        }
        if let Some(file) = hosts.github.fetch_content(github, "CHANGELOG.md", true).await {
            return Changelog { raw: Some(file.content), source_url: file.url };
        }
    }
    let docs_changelog = format!("{}/changelog", target.docs_url);
    Changelog { raw: fetch_as_markdown_race(&docs_changelog).await, source_url: docs_changelog }
}
