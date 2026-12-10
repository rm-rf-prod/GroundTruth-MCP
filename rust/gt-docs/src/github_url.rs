//! `src/services/github-url.ts`: which GitHub pages a docs URL names.

use crate::js_uri::decode_uri_component;
use url::Url;

/// `isGitHubHost`: `new URL(url).hostname === "github.com"`, false for an unparsable URL.
pub fn is_github_host(url: &str) -> bool {
    Url::parse(url).is_ok_and(|parsed| parsed.host_str() == Some("github.com"))
}

/// `hasDotSegment`: a `.` or `..` segment, raw or percent-encoded at any depth (`%2F` and `\` count as separators
/// once decoded), or a path that cannot be decoded. Appended to `/repos/{repo}/contents/`, such a segment climbs
/// onto any api.github.com endpoint.
pub fn has_dot_segment(path: &str) -> bool {
    let mut decoded: Vec<u16> = path.encode_utf16().collect();
    let mut prev: Vec<u16> = Vec::new();
    while decoded != prev {
        prev = decoded.clone();
        match decode_uri_component(&decoded) {
            Some(next) => decoded = next,
            None => return true,
        }
    }
    decoded
        .split(|unit| *unit == u16::from(b'/') || *unit == u16::from(b'\\'))
        .any(|segment| segment == [46] || segment == [46, 46])
}

/// The repo file a github.com docs URL names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocFile {
    pub repo_url: String,
    pub path: String,
}

/// `gitHubDocFile`: README.md for the repo, branch (`/tree/`) or wiki page, the file for a `/blob/{ref}/{path}`
/// URL, `None` for every other page. Read from the parsed pathname, so `..` and `%2e%2e` are already resolved
/// and cannot reach outside the repo.
pub fn git_hub_doc_file(url: &str) -> Option<DocFile> {
    if !is_github_host(url) {
        return None;
    }
    let parsed = Url::parse(url).ok()?;
    let mut parts = parsed.path().split('/').filter(|part| !part.is_empty());
    let (owner, repo) = (parts.next()?, parts.next()?);
    let (kind, reference) = (parts.next(), parts.next());
    let rest: Vec<&str> = parts.collect();
    let repo_url = format!("https://github.com/{owner}/{repo}");
    match kind {
        None | Some("tree" | "wiki") => Some(DocFile {
            repo_url,
            path: "README.md".to_string(),
        }),
        Some("blob") if reference.is_some() && !rest.is_empty() => Some(DocFile {
            repo_url,
            path: rest.join("/"),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_github_com_is_a_github_host() {
        assert!(is_github_host("https://github.com/a/b"));
        assert!(is_github_host("https://GitHub.com"));
        for no in [
            "https://gist.github.com/a",
            "github.com",
            "",
            "https://github.com.evil.dev/",
            "mailto:a@github.com",
        ] {
            assert!(!is_github_host(no), "{no}");
        }
    }

    #[test]
    fn dot_segments_hide_in_encodings_and_undecodable_text() {
        for bad in [
            "..",
            ".",
            "a/../b",
            "a\\..\\b",
            "%2e%2e",
            "a%2F..%2Fb",
            "%252e%252e",
            "a/%2e/b",
            "%",
            "x%E0%A4%A",
        ] {
            assert!(has_dot_segment(bad), "{bad}");
        }
        for ok in [
            "",
            "README.md",
            "docs/a.b",
            "a/.../b",
            "...",
            ".hidden/file",
            "docs/%41",
        ] {
            assert!(!has_dot_segment(ok), "{ok}");
        }
    }

    #[test]
    fn the_doc_file_is_the_readme_or_the_blob_path() {
        let file = |url: &str| git_hub_doc_file(url).map(|f| (f.repo_url, f.path));
        let some = |repo: &str, path: &str| Some((repo.to_string(), path.to_string()));
        assert_eq!(
            file("https://github.com/o/r"),
            some("https://github.com/o/r", "README.md")
        );
        assert_eq!(
            file("https://github.com/o/r/tree/main/x"),
            some("https://github.com/o/r", "README.md")
        );
        assert_eq!(
            file("https://github.com/o/r/wiki/Page"),
            some("https://github.com/o/r", "README.md")
        );
        assert_eq!(
            file("https://github.com/o/r/blob/main/docs/a.md"),
            some("https://github.com/o/r", "docs/a.md")
        );
        assert_eq!(
            file("https://github.com/o/r/blob/main/a/%2e%2e/b.md"),
            some("https://github.com/o/r", "b.md")
        );
        assert_eq!(
            file("https://github.com/o/r/blob/%2e%2e/%2e%2e/x"),
            some("https://github.com/o/x", "README.md")
        );
        assert_eq!(file("https://github.com/o/r/blob/main"), None);
        assert_eq!(file("https://github.com/o/r/issues/1"), None);
        assert_eq!(file("https://github.com/o"), None);
        assert_eq!(file("https://example.com/o/r"), None);
    }
}
