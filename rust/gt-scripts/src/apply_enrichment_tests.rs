use super::*;
use crate::testkit::{self, capture};

const REGISTRY: &str = "export const R = [
  {
    id: \"a.b\",
    name: \"A B\",
    docsUrl: \"https://a.b/\",
  },
  {
    id: \"axb\",
    docsUrl: \"https://a.b/\",
    urlPatterns: [\"/old\"],
  },
  {
    id: \"c\",
  },
];
";

fn setup(data: &str) -> tempfile::TempDir {
    testkit::tree(&[("docs/private/registry.ts", REGISTRY), ("data.json", data)])
}

fn go(dir: &tempfile::TempDir, arg: Option<&str>) -> (i32, String, String) {
    let env = testkit::env(dir.path(), None);
    capture(|io| crate::env::finish(io, |io| run(&env, io, arg)))
}

#[test]
fn missing_tables_are_added_per_entry() {
    let dir = setup(
        r#"{"a.b": {"bestPracticesPaths": ["/x", "/y"], "urlPatterns": ["/p/{slug}"]}, "axb": {"bestPracticesPaths": ["/z"], "urlPatterns": ["/new"]}, "c": {}, "zz": {"urlPatterns": ["/q"]}, "0": {"bestPracticesPaths": 1}}"#,
    );
    let (code, out, _) = go(&dir, Some("data.json"));
    assert_eq!((code, out.as_str()), (0, "Applied: 2, Skipped: 3\n"));
    let got = testkit::read(dir.path(), "docs/private/registry.ts");
    assert!(got.contains("name: \"A B\",\n    docsUrl: \"https://a.b/\",\n    bestPracticesPaths: [\"/x\",\"/y\"],\n    urlPatterns: [\"/p/{slug}\"],\n  },"), "{got}");
    assert!(
        got.contains("urlPatterns: [\"/old\"],\n    bestPracticesPaths: [\"/z\"],\n  },"),
        "{got}"
    );
}

#[test]
fn dollar_patterns_in_the_matched_block_expand() {
    let reg = "[\n  {\n    id: \"a\",\n    note: \"cost $5\",\n  },\n";
    let dir = testkit::tree(&[
        ("docs/private/registry.ts", reg),
        ("data.json", r#"{"a": {"urlPatterns": ["/p"]}}"#),
    ]);
    let (code, out, _) = go(&dir, Some("data.json"));
    assert_eq!((code, out.as_str()), (0, "Applied: 1, Skipped: 0\n"));
    assert!(testkit::read(dir.path(), "docs/private/registry.ts").contains("note: \"cost $5\","));
}

#[test]
fn the_argument_is_checked_first() {
    let dir = setup("{}");
    for (arg, line) in [
        (None, "Usage: gt-scripts apply-enrichment <data.json>\n"),
        (Some(""), "Usage: gt-scripts apply-enrichment <data.json>\n"),
        (
            Some("/etc/x.json"),
            "Refusing to read /etc/x.json: Absolute paths not allowed\n",
        ),
        (
            Some("data.txt"),
            "Refusing to read data.txt: Cannot resolve path: ENOENT: no such file or directory, lstat",
        ),
    ] {
        let (code, out, err) = go(&dir, arg);
        assert_eq!((code, out.as_str()), (1, ""), "{arg:?}");
        assert!(err.starts_with(line), "{arg:?}: {err}");
    }
}

#[test]
fn a_missing_registry_or_bad_data_is_uncaught() {
    let dir = testkit::tree(&[("data.json", "{}")]);
    let (code, _, err) = go(&dir, Some("data.json"));
    assert_eq!(code, 1);
    assert!(
        err.starts_with("Error: Cannot resolve path: ENOENT"),
        "{err}"
    );
    let bad = setup("{");
    let (code, _, err) = go(&bad, Some("data.json"));
    assert_eq!(
        (code, err.as_str()),
        (
            1,
            "SyntaxError: Expected property name or '}' in JSON at position 1 (line 1 column 2)\n"
        )
    );
}

#[test]
fn odd_json_roots_follow_object_entries() {
    let null = go(&setup("null"), Some("data.json"));
    assert_eq!(
        (null.0, null.2.as_str()),
        (1, "TypeError: Cannot convert undefined or null to object\n")
    );
    assert_eq!(
        go(&setup("7"), Some("data.json")).1,
        "Applied: 0, Skipped: 0\n"
    );
    assert_eq!(
        go(&setup("\"ab\""), Some("data.json")).1,
        "Applied: 0, Skipped: 2\n"
    );
    assert_eq!(
        go(&setup("[null]"), Some("data.json")).1,
        "Applied: 0, Skipped: 1\n"
    );
    let hit = go(&setup(r#"{"c": null}"#), Some("data.json"));
    assert_eq!(
        (hit.0, hit.2.as_str()),
        (
            1,
            "TypeError: Cannot read properties of null (reading 'bestPracticesPaths')\n"
        )
    );
}
