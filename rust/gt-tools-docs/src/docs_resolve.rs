//! src/tools/docs-resolve.ts: turns a libraryId into the URLs gt_get_docs fetches.

use gt_net::guard::assert_public_url;
use gt_sources::{lookup_by_alias, lookup_by_id};
use gt_tools_audit::support::entry::Entry;
use url::Url;

/// DocsTarget.
#[derive(Clone, Debug, PartialEq)]
pub struct DocsTarget {
    pub docs_url: String,
    pub llms_txt_url: Option<String>,
    pub llms_full_txt_url: Option<String>,
    pub github_url: Option<String>,
    pub display_name: String,
}

/// `DocsTarget | string`: a message when the identifier is unusable, which the caller surfaces verbatim.
#[derive(Clone, Debug, PartialEq)]
pub enum Resolved {
    Target(DocsTarget),
    Message(String),
}

/// `resolveLibraryFromId`: a registry ID, then an alias.
pub fn resolve_library_from_id(library_id: &str) -> Option<Entry> {
    lookup_by_id(library_id)
        .or_else(|| lookup_by_alias(library_id))
        .map(Entry::new)
}

/// `isValidPackageName` (`/^@?[a-z0-9._-]+(?:\/[a-z0-9._-]+)?$/i`): an optional @scope/ prefix and the standard name charset;
/// no `..`, no `//`, at most 214 units.
pub fn is_valid_package_name(pkg: &str) -> bool {
    if pkg.is_empty() || pkg.encode_utf16().count() > 214 {
        return false;
    }
    if pkg.contains("..") || pkg.contains("//") {
        return false;
    }
    let name_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    let unscoped = pkg.strip_prefix('@').unwrap_or(pkg);
    // An ASCII test, not the pattern with its /i flag: V8 does not fold U+017F or U+212A into [a-z] there.
    let (first, rest) = unscoped
        .split_once('/')
        .map_or((unscoped, None), |(a, b)| (a, Some(b)));
    let part = |s: &str| !s.is_empty() && s.chars().all(name_char);
    part(first) && rest.is_none_or(part)
}

fn bare(docs_url: String, display_name: String) -> Resolved {
    Resolved::Target(DocsTarget {
        docs_url,
        llms_txt_url: None,
        llms_full_txt_url: None,
        github_url: None,
        display_name,
    })
}

/// `resolveDocsTarget`: entries are not probed for llms files here (fetchDocs discovers them in parallel with the
/// page fetch); a URL, an npm: or pypi: package, a host name or a bare package name becomes a docs URL.
pub fn resolve_docs_target(library_id: &str, entry: Option<Entry>) -> Resolved {
    if let Some(entry) = entry {
        return Resolved::Target(DocsTarget {
            docs_url: entry.docs_url().to_owned(),
            llms_txt_url: entry.llms_txt_url().map(str::to_owned),
            llms_full_txt_url: entry.llms_full_txt_url().map(str::to_owned),
            github_url: entry.github_url().map(str::to_owned),
            display_name: entry.name().to_owned(),
        });
    }
    if library_id.starts_with("http://") || library_id.starts_with("https://") {
        if assert_public_url(library_id).is_err() {
            return Resolved::Message(
                "URL not allowed: must be a public HTTPS address.".to_owned(),
            );
        }
        // INFALLIBLE: assertPublicUrl parsed the same text.
        let host = Url::parse(library_id)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_default();
        return bare(library_id.to_owned(), host);
    }
    if let Some(pkg) = library_id.strip_prefix("npm:") {
        if !is_valid_package_name(pkg) {
            return Resolved::Message(format!("Invalid npm package name: \"{pkg}\"."));
        }
        return bare(
            format!("https://www.npmjs.com/package/{pkg}"),
            pkg.to_owned(),
        );
    }
    if let Some(pkg) = library_id.strip_prefix("pypi:") {
        if !is_valid_package_name(pkg) {
            return Resolved::Message(format!("Invalid PyPI package name: \"{pkg}\"."));
        }
        return bare(format!("https://pypi.org/project/{pkg}"), pkg.to_owned());
    }
    if library_id.contains('.') {
        let candidate = format!("https://{library_id}");
        if assert_public_url(&candidate).is_err() {
            return Resolved::Message(format!(
                "URL not allowed: \"{library_id}\" resolves to a private/internal target. Must be a public host."
            ));
        }
        return bare(candidate, library_id.to_owned());
    }
    if !is_valid_package_name(library_id) {
        return Resolved::Message(format!("Invalid library name: \"{library_id}\"."));
    }
    bare(
        format!("https://www.npmjs.com/package/{library_id}"),
        library_id.to_owned(),
    )
}
