use super::*;
use crate::testkit;

fn root_of(d: &tempfile::TempDir) -> String {
    std::fs::canonicalize(d.path())
        .expect("canonical")
        .to_string_lossy()
        .into_owned()
}

#[test]
fn decoding_follows_decode_uri_component() {
    assert_eq!(decode_uri_component("a%2Fb%20c"), Ok("a/b c".into()));
    assert_eq!(
        decode_uri_component("%C3%A9%E2%82%AC%F0%9F%98%80"),
        Ok("\u{e9}\u{20ac}\u{1f600}".into())
    );
    for bad in [
        "%",
        "%2",
        "%zz",
        "%C3",
        "%C3%28",
        "%80",
        "%FF",
        "%C0%80",
        "%ED%A0%80",
        "%F4%90%80%80",
        "%C3x",
    ] {
        assert_eq!(decode_uri_component(bad), Err(UriError), "{bad}");
    }
    assert_eq!(decode_uri_component("100%"), Err(UriError));
}

#[test]
fn full_decode_runs_to_a_fixed_point_and_stops_at_bad_input() {
    assert_eq!(fully_decode("%252e%252e%252fx"), "../x");
    assert_eq!(fully_decode("a%2"), "a%2");
    assert_eq!(fully_decode("%2541"), "A");
    assert_eq!(fully_decode("%2541%zz"), "%2541%zz");
    let mut deep = "/".to_owned();
    for _ in 0..12 {
        deep = deep.replace('%', "%25").replace('/', "%2F");
    }
    assert_eq!(
        fully_decode(&deep),
        "%252F",
        "ten decodes peel ten of the twelve layers"
    );
}

#[test]
fn every_refusal_has_its_text() {
    let d = testkit::tree(&[
        ("a.json", "{}"),
        ("dir.json/x", ""),
        ("a.txt", ""),
        ("docs/private/registry.ts", ""),
    ]);
    let root = root_of(&d);
    let msg = |raw: &str, ext: &str| safe_resolve_input(&root, raw, ext).expect_err(raw).message;
    assert_eq!(msg("", ".json"), "Path must be a non-empty string");
    assert_eq!(msg("a%00.json", ".json"), "Path contains NUL byte");
    assert_eq!(msg("/etc/passwd", ".json"), "Absolute paths not allowed");
    assert_eq!(
        msg("%2Fetc%2Fpasswd", ".json"),
        "Absolute paths not allowed"
    );
    assert_eq!(msg("C:a.json", ".json"), "Drive letters not allowed");
    assert_eq!(msg("%5C%5Cserver", ".json"), "UNC paths not allowed");
    assert_eq!(
        msg("a b.json", ".json"),
        "Path contains disallowed characters"
    );
    assert_eq!(
        msg("a\\b.json", ".json"),
        "Path contains disallowed characters"
    );
    assert_eq!(
        msg("a.json\n", ".json"),
        "Path contains disallowed characters"
    );
    assert_eq!(msg("a.txt", ".json"), "Only .json files allowed");
    assert_eq!(msg("dir.json", ".json"), "Path is not a regular file");
    assert_eq!(
        msg("../x.json", ".json"),
        format!(
            "Cannot resolve path: ENOENT: no such file or directory, lstat '{}/x.json'",
            std::path::Path::new(&root)
                .parent()
                .expect("parent")
                .display()
        )
        .replace(
            &format!(
                "{}/x.json",
                std::path::Path::new(&root)
                    .parent()
                    .expect("parent")
                    .display()
            ),
            &format!(
                "{}/x.json",
                std::path::Path::new(&root)
                    .parent()
                    .expect("parent")
                    .display()
            )
        )
    );
    assert_eq!(
        msg("nope.json", ".json"),
        format!("Cannot resolve path: ENOENT: no such file or directory, lstat '{root}/nope.json'")
    );
    assert_eq!(
        safe_resolve_input(&root, "%61.json", ".json"),
        Ok(std::path::PathBuf::from(format!("{root}/a.json")))
    );
    assert_eq!(
        safe_resolve_input(&root, "docs/private/registry.ts", ".ts"),
        Ok(std::path::PathBuf::from(format!(
            "{root}/docs/private/registry.ts"
        )))
    );
}

#[test]
fn a_symlink_out_of_the_root_is_refused() {
    let outside = testkit::tree(&[("secret.json", "{}")]);
    let d = testkit::tree(&[]);
    std::os::unix::fs::symlink(
        outside.path().join("secret.json"),
        d.path().join("link.json"),
    )
    .expect("symlink");
    let root = root_of(&d);
    let e = safe_resolve_input(&root, "link.json", ".json").expect_err("escapes");
    assert!(
        e.message.starts_with("Path escapes allowed root: "),
        "{}",
        e.message
    );
    std::os::unix::fs::symlink(".", d.path().join("self")).expect("symlink");
    std::fs::write(d.path().join("in.JSON"), "{}").expect("write");
    assert!(
        safe_resolve_input(&root, "self/self/in.JSON", ".json").is_ok(),
        "extension compares lowercased"
    );
}
