//! src/sources/migration-paths.ts: conventional migration documentation locations.

use crate::data::{load, strings};
use gt_core::s16::{U, u};
use std::sync::LazyLock;

struct Paths {
    paths: Vec<String>,
    url_suffixes: Vec<String>,
}

static PATHS: LazyLock<Paths> = LazyLock::new(|| {
    let v = load(
        "migration_paths",
        include_str!("../data/migration_paths.json"),
    );
    Paths {
        paths: strings("migration_paths", &v["paths"]),
        url_suffixes: strings("migration_paths", &v["urlSuffixes"]),
    }
});

/// MIGRATION_PATHS.
pub fn migration_paths() -> &'static [String] {
    &PATHS.paths
}

/// MIGRATION_URL_SUFFIXES.
pub fn migration_url_suffixes() -> &'static [String] {
    &PATHS.url_suffixes
}

const SUFFIX_PREFIXES: [&str; 5] = [
    "/docs/app/guides/upgrading/version-",
    "/docs/app/building-your-application/upgrading/version-",
    "/docs/upgrading/version-",
    "/docs/guides/upgrade-to-",
    "/docs/migration/",
];

/// `versionDocSuffixes(toVersion)` on UTF-16 text: `toVersion.replace(/^v/, "")` drops one leading
/// lowercase `v`; a lone surrogate in the version reaches the paths as it is.
pub fn version_doc_suffixes_u16(to_version: &[u16]) -> Vec<U> {
    let v = match to_version.split_first() {
        Some((118, rest)) => rest,
        _ => to_version,
    };
    SUFFIX_PREFIXES
        .iter()
        .map(|p| [u(p).as_slice(), v].concat())
        .collect()
}

/// `versionDocSuffixes(toVersion)`: doc-site path templates that point at a version-specific upgrade guide.
pub fn version_doc_suffixes(to_version: &str) -> Vec<String> {
    version_doc_suffixes_u16(&u(to_version))
        .iter()
        .map(|s| gt_core::s16::string(s))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{list, text};

    #[test]
    fn tables_equal_the_json_counts() {
        let v = load(
            "migration_paths",
            include_str!("../data/migration_paths.json"),
        );
        assert_eq!(migration_paths().len(), list("t", &v["paths"]).len());
        assert_eq!(
            (migration_paths().len(), migration_url_suffixes().len()),
            (7, 7)
        );
        assert_eq!(text("t", &v["paths"][0]), "MIGRATION.md");
        assert_eq!(migration_url_suffixes()[6], "/upgrade");
    }

    #[test]
    fn version_suffixes_drop_one_leading_v() {
        let s = version_doc_suffixes("v15");
        assert_eq!(s[0], "/docs/app/guides/upgrading/version-15");
        assert_eq!(s[4], "/docs/migration/15");
        assert_eq!(
            version_doc_suffixes("vv15")[2],
            "/docs/upgrading/version-v15"
        );
        assert_eq!(version_doc_suffixes("V3")[3], "/docs/guides/upgrade-to-V3");
        assert_eq!(
            version_doc_suffixes("")[1],
            "/docs/app/building-your-application/upgrading/version-"
        );
        assert_eq!(version_doc_suffixes("v")[4], "/docs/migration/");
    }

    #[test]
    fn a_lone_surrogate_in_the_version_survives() {
        let s = version_doc_suffixes_u16(&[118, 0xD83D, 49]);
        assert_eq!(s[4], [u("/docs/migration/"), vec![0xD83D, 49]].concat());
    }
}
