//! `src/services/migration-sources.ts`: the sources behind gt_migration. ADR-010: where the original races candidates with
//! `Promise.any` (the winner varies between runs), this port takes the highest-priority candidate that succeeds; the
//! candidates are still fetched together and the answer is known as soon as the best one is.

use crate::hosts::Hosts;
use crate::search::engines::web_search;
use crate::search::url_rank::is_authoritative_url;
use crate::util::{hostname, js_len};
use futures::StreamExt;
use futures::future::join_all;
use futures::stream::FuturesOrdered;
use gt_docs::fetcher::fetch_as_markdown_race;
use gt_sources::{migration_paths, migration_url_suffixes, version_doc_suffixes};
use gt_utils::evidence_gate::check_evidence;
use gt_utils::port::filter_releases_by_version;
use url::Url;

/// `MigrationSection`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationSection {
    pub source: String,
    pub content: String,
}

/// `new URL(docsUrl).origin`; `None` where the constructor throws.
fn origin_of(url: &str) -> Option<String> {
    Some(Url::parse(url).ok()?.origin().ascii_serialization())
}

/// The first of `suffixes` (in order) whose page on `origin` has more than 300 characters.
async fn first_page(origin: &str, suffixes: &[String]) -> Option<MigrationSection> {
    let mut fetches: FuturesOrdered<_> = suffixes
        .iter()
        .map(|suffix| async move {
            let url = format!("{origin}{suffix}");
            let content = fetch_as_markdown_race(&url).await.filter(|c| js_len(c) > 300)?;
            Some(MigrationSection { source: url, content })
        })
        .collect();
    while let Some(found) = fetches.next().await {
        if found.is_some() {
            return found;
        }
    }
    None
}

/// Version-specific upgrade guide, the gold-standard source when the target version is known (e.g.
/// nextjs.org/docs/app/guides/upgrading/version-16). Fetched first and unconditionally so a stale monolithic
/// docs/upgrading.md on GitHub cannot pre-empt the correct page.
pub async fn fetch_version_guide(docs_url: &str, to_version: &str) -> Option<MigrationSection> {
    first_page(&origin_of(docs_url)?, &version_doc_suffixes(to_version)).await
}

/// MIGRATION.md / UPGRADING.md style files plus filtered release notes.
pub async fn fetch_git_hub_migration_docs(
    hosts: &Hosts,
    github_url: &str,
    from_version: Option<&str>,
    to_version: Option<&str>,
) -> Result<Vec<MigrationSection>, String> {
    let mut sections = Vec::new();
    let docs = join_all(migration_paths().iter().map(|path| async move {
        let found = hosts.github.fetch_content(github_url, path, true).await?;
        (js_len(&found.content) > 200).then(|| MigrationSection { source: format!("GitHub: {path}"), content: found.content })
    }))
    .await;
    for doc in docs.into_iter().flatten() {
        sections.push(doc);
        if sections.len() >= 2 {
            break;
        }
    }
    if let Some(releases) = hosts.github.fetch_releases(github_url).await.filter(|r| js_len(r) > 200) {
        let wanted = from_version.is_some_and(|v| !v.is_empty()) || to_version.is_some_and(|v| !v.is_empty());
        let relevant = if wanted {
            filter_releases_by_version(releases, from_version.map(str::to_owned), to_version.map(str::to_owned))?
        } else {
            releases
        };
        if js_len(&relevant) > 200 {
            sections.push(MigrationSection { source: "GitHub Releases".to_owned(), content: relevant });
        }
    }
    Ok(sections)
}

/// The conventional upgrade-doc paths on the docs origin, fetched in one round.
pub async fn fetch_conventional_upgrade_docs(docs_url: &str) -> Option<MigrationSection> {
    first_page(&origin_of(docs_url)?, migration_url_suffixes()).await
}

/// `version.replace(/^v/, "")`.
fn bare(version: &str) -> &str {
    version.strip_prefix('v').unwrap_or(version)
}

/// Release notes alone are not a migration guide. Official upgrade guides often live at unguessable URLs (react.dev
/// publishes them as dated blog posts), so find them the way a human would: the library's own docs host first, then
/// other authoritative domains.
pub async fn search_for_upgrade_guide(
    hosts: &Hosts,
    display_name: &str,
    docs_url: &str,
    from_version: Option<&str>,
    to_version: Option<&str>,
) -> Result<Option<MigrationSection>, String> {
    let docs_host = hostname(docs_url).unwrap_or_default();
    let from = from_version.filter(|v| !v.is_empty()).map(|v| format!("from {}", bare(v)));
    let to = to_version.filter(|v| !v.is_empty()).map(|v| format!("to {}", bare(v)));
    let words: Vec<String> = [Some(display_name.to_owned()), Some("upgrade guide".to_owned()), from, to]
        .into_iter()
        .flatten()
        .filter(|w| !w.is_empty())
        .collect();
    let found = web_search(hosts, &words.join(" ")).await;
    let mut candidates: Vec<&String> = Vec::new();
    let same_host = found.iter().filter(|u| hostname(u).is_some_and(|h| h == docs_host));
    for url in same_host.chain(found.iter().filter(|u| is_authoritative_url(u))) {
        if !candidates.contains(&url) {
            candidates.push(url);
        }
    }
    candidates.truncate(3);
    let fetched = join_all(candidates.iter().map(|url| async move { (url.as_str(), fetch_as_markdown_race(url).await) })).await;
    for (url, content) in fetched {
        let Some(content) = content.filter(|c| js_len(c) > 500) else { continue };
        if check_evidence(&content.encode_utf16().collect::<Vec<u16>>(), "upgrade migration breaking changes")?.match_ratio > 0.0 {
            return Ok(Some(MigrationSection { source: url.to_owned(), content }));
        }
    }
    Ok(None)
}
