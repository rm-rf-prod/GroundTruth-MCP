use super::*;
use crate::testkit;

fn repo() -> tempfile::TempDir {
    testkit::tree(&[
        (
            "README.md",
            "v8.1.1 and \"8.1.1\" and `8.1.1` and pkg@8.1.1 and --x=8.1.1 and 8.1.10 and v8.1.11\n",
        ),
        ("src/net.ts", "// 172.16.0.0/12 and 8.1.1 stay\n"),
        ("pnpm-lock.yaml", "ws@8.1.1\n"),
        ("docs/pnpm-workspace.yaml", "ws@8.1.1\n"),
        ("CHANGELOG.md", "v8.1.1\n"),
        ("scripts/s.mjs", "v8.1.1\n"),
        ("image.png", "v8.1.1"),
    ])
}

#[test]
fn only_the_five_strict_shapes_change() {
    let dir = repo();
    let n = sweep_versions(dir.path(), Some("8.1.1"), Some("8.2.0")).expect("sweeps");
    assert_eq!(n, 1);
    assert_eq!(
        testkit::read(dir.path(), "README.md"),
        "v8.2.0 and \"8.2.0\" and `8.2.0` and pkg@8.2.0 and --x=8.2.0 and 8.1.10 and v8.1.11\n"
    );
    assert_eq!(
        testkit::read(dir.path(), "src/net.ts"),
        "// 172.16.0.0/12 and 8.1.1 stay\n"
    );
    for kept in [
        "pnpm-lock.yaml",
        "docs/pnpm-workspace.yaml",
        "CHANGELOG.md",
        "scripts/s.mjs",
        "image.png",
    ] {
        assert!(testkit::read(dir.path(), kept).contains("8.1.1"), "{kept}");
    }
}

#[test]
fn nothing_to_do_returns_zero() {
    let dir = repo();
    for (old, new) in [
        (None, Some("1")),
        (Some("1"), None),
        (Some(""), Some("2")),
        (Some("1"), Some("")),
        (Some("1"), Some("1")),
    ] {
        assert_eq!(sweep_versions(dir.path(), old, new), Ok(0));
    }
    assert!(testkit::read(dir.path(), "README.md").contains("v8.1.1"));
}

#[test]
fn the_new_version_text_expands_dollar_patterns() {
    let dir = testkit::tree(&[("a.md", "v1.0.0 @1.0.0\n")]);
    assert_eq!(
        sweep_versions(dir.path(), Some("1.0.0"), Some("2.0$&")),
        Ok(1)
    );
    assert_eq!(testkit::read(dir.path(), "a.md"), "v2.0v1.0.0 @2.0@1.0.0\n");
}

#[test]
fn regex_characters_in_the_old_version_are_literal() {
    let dir = testkit::tree(&[("a.md", "v1.0.0+b and v1x0x0+b\n")]);
    assert_eq!(
        sweep_versions(dir.path(), Some("1.0.0+b"), Some("2.0.0")),
        Ok(1)
    );
    assert_eq!(testkit::read(dir.path(), "a.md"), "v2.0.0 and v1x0x0+b\n");
}
