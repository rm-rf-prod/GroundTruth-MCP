//! src/tools/snippets-resolve.ts: the sources gt_snippets indexes for a libraryId.

use crate::docs_resolve::is_valid_package_name;
use gt_net::guard::assert_public_url;
use gt_sources::{lookup_by_alias, lookup_by_id};
use gt_tools_audit::support::entry::Entry;
use url::Url;

/// SnippetTarget.
#[derive(Clone, Debug, PartialEq)]
pub struct SnippetTarget {
    pub library: String,
    pub display_name: String,
    pub docs_url: String,
    pub llms_txt_url: Option<String>,
    pub llms_full_txt_url: Option<String>,
    pub github_url: Option<String>,
}

/// `SnippetTarget | string`: a message when the identifier is unusable, which the caller surfaces verbatim.
#[derive(Clone, Debug, PartialEq)]
pub enum SnippetResolved {
    Target(SnippetTarget),
    Message(String),
}

/// `resolveLibraryEntry`: a registry ID, then an alias.
pub fn resolve_library_entry(library_id: &str) -> Option<Entry> {
    lookup_by_id(library_id)
        .or_else(|| lookup_by_alias(library_id))
        .map(Entry::new)
}

fn bare(library: &str, docs_url: String, display_name: String) -> SnippetResolved {
    SnippetResolved::Target(SnippetTarget {
        library: library.to_owned(),
        display_name,
        docs_url,
        llms_txt_url: None,
        llms_full_txt_url: None,
        github_url: None,
    })
}

/// `resolveSnippetTarget`: a registry entry, an npm: or pypi: package, or a public URL.
pub fn resolve_snippet_target(library_id: &str) -> SnippetResolved {
    if let Some(entry) = resolve_library_entry(library_id) {
        return SnippetResolved::Target(SnippetTarget {
            library: entry.id().to_owned(),
            display_name: entry.name().to_owned(),
            docs_url: entry.docs_url().to_owned(),
            llms_txt_url: entry.llms_txt_url().map(str::to_owned),
            llms_full_txt_url: entry.llms_full_txt_url().map(str::to_owned),
            github_url: entry.github_url().map(str::to_owned),
        });
    }
    if let Some(pkg) = library_id.strip_prefix("npm:") {
        if !is_valid_package_name(pkg) {
            return SnippetResolved::Message(format!("Invalid npm package name: \"{pkg}\"."));
        }
        return bare(
            library_id,
            format!("https://www.npmjs.com/package/{pkg}"),
            pkg.to_owned(),
        );
    }
    if let Some(pkg) = library_id.strip_prefix("pypi:") {
        if !is_valid_package_name(pkg) {
            return SnippetResolved::Message(format!("Invalid PyPI package name: \"{pkg}\"."));
        }
        return bare(
            library_id,
            format!("https://pypi.org/project/{pkg}"),
            pkg.to_owned(),
        );
    }
    if library_id.starts_with("http://") || library_id.starts_with("https://") {
        if assert_public_url(library_id).is_err() {
            return SnippetResolved::Message(
                "URL not allowed: must be a public HTTPS address.".to_owned(),
            );
        }
        // INFALLIBLE: assertPublicUrl parsed the same text.
        let host = Url::parse(library_id)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_default();
        return bare(library_id, library_id.to_owned(), host);
    }
    SnippetResolved::Message(format!(
        "Could not resolve \"{library_id}\". Run gt_resolve_library first."
    ))
}
