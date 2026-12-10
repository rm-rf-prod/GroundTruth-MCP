use super::*;
use crate::testkit::{self, capture, fake_bin};

fn go(
    dir: &tempfile::TempDir,
    bin: Option<&std::path::Path>,
    version: Option<&str>,
) -> (i32, String, String) {
    let mut env = testkit::env(dir.path(), bin);
    env.new_version = version.map(str::to_owned);
    capture(|io| crate::env::finish(io, |io| run(&env, io)))
}

fn git(bin: &std::path::Path, log: &std::path::Path, tag: &str, commits: &str) {
    let body = format!(
        "echo \"$@\" >> '{}'\ncase \"$1\" in\n  describe) {tag};;\n  log) printf '{commits}';;\nesac",
        log.display()
    );
    fake_bin(bin, "git", &body);
}

const CHANGELOG: &str = "# Changelog\n\n## [1.0.0] \u{2014} 2029-01-01\n\n- old\n";

#[test]
fn commits_since_the_last_tag_become_bullets() {
    let dir = testkit::tree(&[("CHANGELOG.md", CHANGELOG)]);
    let bin = tempfile::tempdir().expect("bin");
    let log = dir.path().join("git.log");
    git(
        bin.path(),
        &log,
        "echo v1.0.0",
        "abc1234 feat: one\\n\\n  de0f111   fix: two\\n 9 \\n",
    );
    let (code, out, _) = go(&dir, Some(bin.path()), Some("1.1.0"));
    assert_eq!(
        (code, out.as_str()),
        (0, "changelog: prepended section for v1.1.0\n")
    );
    assert_eq!(
        testkit::read(dir.path(), "CHANGELOG.md"),
        "# Changelog\n\n## [1.1.0] \u{2014} 2030-01-02\n\n- feat: one\n- de0f111   fix: two\n- 9\n\n---\n\n## [1.0.0] \u{2014} 2029-01-01\n\n- old\n"
    );
    assert_eq!(
        std::fs::read_to_string(&log).expect("git log"),
        "describe --tags --abbrev=0 HEAD\nlog --oneline --no-merges --end-of-options v1.0.0..HEAD\n"
    );
}

#[test]
fn dollar_patterns_in_a_commit_subject_expand_like_the_original() {
    let dir = testkit::tree(&[("CHANGELOG.md", "# Changelog\n\nrest\n")]);
    let bin = tempfile::tempdir().expect("bin");
    git(
        bin.path(),
        &dir.path().join("l"),
        "exit 1",
        "aaaaaaa cost $$5 and $&\\n",
    );
    go(&dir, Some(bin.path()), Some("2.0.0"));
    let got = testkit::read(dir.path(), "CHANGELOG.md");
    assert!(got.starts_with("# Changelog\n\n## [2.0.0] \u{2014} 2030-01-02\n\n- cost $5 and # Changelog\n\n\n\n---\n\nrest\n"), "{got:?}");
}

#[test]
fn no_tag_logs_all_of_head_and_a_failing_git_gives_the_fallback_bullet() {
    let dir = testkit::tree(&[("CHANGELOG.md", CHANGELOG)]);
    let bin = tempfile::tempdir().expect("bin");
    let log = dir.path().join("git.log");
    git(bin.path(), &log, "exit 128", "x");
    go(&dir, Some(bin.path()), Some("2.0.0"));
    assert!(
        std::fs::read_to_string(&log)
            .expect("log")
            .contains("log --oneline --no-merges --end-of-options HEAD\n")
    );
    let failing = tempfile::tempdir().expect("bin");
    fake_bin(failing.path(), "git", "exit 1");
    let dir2 = testkit::tree(&[("CHANGELOG.md", CHANGELOG)]);
    go(&dir2, Some(failing.path()), Some("2.0.0"));
    assert!(testkit::read(dir2.path(), "CHANGELOG.md").contains(
        "## [2.0.0] \u{2014} 2030-01-02\n\n- See diff for changes.\n\n---\n\n## [1.0.0]"
    ));
    let none = testkit::tree(&[("CHANGELOG.md", CHANGELOG)]);
    go(&none, None, Some("2.0.0"));
    assert!(testkit::read(none.path(), "CHANGELOG.md").contains("- See diff for changes."));
}

#[test]
fn a_hand_written_section_wins() {
    let dir = testkit::tree(&[("CHANGELOG.md", CHANGELOG)]);
    let (code, out, _) = go(&dir, None, Some("1.0.0"));
    assert_eq!(
        (code, out.as_str()),
        (
            0,
            "changelog: section for v1.0.0 already written by hand \u{2014} left untouched\n"
        )
    );
    assert_eq!(testkit::read(dir.path(), "CHANGELOG.md"), CHANGELOG);
}

#[test]
fn the_version_falls_back_to_package_json_and_the_dots_are_literal() {
    let dir = testkit::tree(&[
        ("CHANGELOG.md", "# Changelog\n\n## [1x0x0] a\n"),
        ("package.json", "{\"version\": \"1.0.0\"}"),
    ]);
    let (_, out, _) = go(&dir, None, None);
    assert_eq!(out, "changelog: prepended section for v1.0.0\n");
    let bad = testkit::tree(&[("CHANGELOG.md", "x"), ("package.json", "{}")]);
    assert_eq!(
        go(&bad, None, None).2,
        "TypeError: Cannot read properties of undefined (reading 'replace')\n"
    );
    let empty = testkit::tree(&[("CHANGELOG.md", "# Changelog\n")]);
    assert_eq!(
        go(&empty, None, Some("")).1,
        "changelog: prepended section for v\n"
    );
}

#[test]
fn a_changelog_without_the_header_is_written_back_unchanged() {
    let dir = testkit::tree(&[("CHANGELOG.md", "notes\n")]);
    let (code, out, _) = go(&dir, None, Some("3.0.0"));
    assert_eq!(
        (code, out.as_str()),
        (0, "changelog: prepended section for v3.0.0\n")
    );
    assert_eq!(testkit::read(dir.path(), "CHANGELOG.md"), "notes\n");
}
