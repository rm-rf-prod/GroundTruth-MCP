//! The lookups of src/tools/migration.ts before the report: resolving the library and gathering the sources.

use crate::migration::given;
use gt_svc::hosts::Hosts;
use gt_svc::migration_sources::{
    MigrationSection, fetch_conventional_upgrade_docs, fetch_git_hub_migration_docs,
    fetch_version_guide, search_for_upgrade_guide,
};
use gt_svc::resolve::resolve_dynamic;
use gt_tools_audit::support::entry::Entry;

pub struct Resolved {
    pub docs_url: String,
    pub github_url: Option<String>,
    pub display_name: String,
    pub resolved_id: String,
}

pub async fn resolve(hosts: &Hosts, library_id: &str) -> Result<Option<Resolved>, String> {
    if let Some(entry) =
        gt_sources::lookup_by_id(library_id).or_else(|| gt_sources::lookup_by_alias(library_id))
    {
        let entry = Entry::new(entry);
        return Ok(Some(Resolved {
            docs_url: entry.docs_url().to_owned(),
            github_url: entry.github_url().map(str::to_owned),
            display_name: entry.name().to_owned(),
            resolved_id: entry.id().to_owned(),
        }));
    }
    Ok(resolve_dynamic(hosts, library_id).await?.map(|r| Resolved {
        docs_url: r.docs_url,
        github_url: r.github_url,
        display_name: r.display_name,
        resolved_id: library_id.to_owned(),
    }))
}

pub async fn gather(
    hosts: &Hosts,
    target: &Resolved,
    from: &Option<String>,
    to: &Option<String>,
) -> Result<Vec<MigrationSection>, String> {
    let mut sections: Vec<MigrationSection> = Vec::new();
    if let Some(version) = given(to) {
        sections.extend(fetch_version_guide(&target.docs_url, version).await);
    }
    if let Some(github) = target.github_url.as_deref().filter(|g| !g.is_empty()) {
        sections.extend(
            fetch_git_hub_migration_docs(hosts, github, from.as_deref(), to.as_deref()).await?,
        );
    }
    if sections.is_empty() {
        sections.extend(fetch_conventional_upgrade_docs(&target.docs_url).await);
    }
    if !sections.iter().any(|s| !s.source.contains("Releases"))
        && let Some(found) = search_for_upgrade_guide(
            hosts,
            &target.display_name,
            &target.docs_url,
            from.as_deref(),
            to.as_deref(),
        )
        .await?
    {
        sections.insert(0, found);
    }
    Ok(sections)
}
