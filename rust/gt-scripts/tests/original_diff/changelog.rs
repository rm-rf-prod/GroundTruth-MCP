//! scripts/update-changelog.mjs.

use crate::harness::Pair;

const LOG: &str = "# Changelog\n\n## [1.0.0] \u{2014} 2029-01-01\n\n- old\n";
const PKG: &str = "{\"version\": \"1.0.0\"}";

fn go(changelog: &str, env: &[(&str, &str)]) -> (String, String) {
    let pair = Pair::new(&[("CHANGELOG.md", changelog), ("package.json", PKG)]);
    let (a, _) = pair.run("update-changelog", &[], env);
    (a.stdout, pair.port.read("CHANGELOG.md"))
}

#[test]
fn commits_since_the_last_tag() {
    let commits = "abc1234 feat: one\n\n  de0f111   fix: two\n 9 \nbeef cafe\n";
    let (out, got) = go(
        LOG,
        &[
            ("npm_new_version", "1.1.0"),
            ("FAKE_TAG", "v1.0.0"),
            ("FAKE_COMMITS", commits),
        ],
    );
    assert_eq!(out, "changelog: prepended section for v1.1.0\n");
    assert!(got.contains("- feat: one\n- de0f111   fix: two\n"), "{got}");
}

#[test]
fn no_tag_failing_git_and_an_empty_log() {
    for env in [
        vec![
            ("npm_new_version", "2.0.0"),
            ("FAKE_COMMITS", "aaaaaaa one\n"),
        ],
        vec![("npm_new_version", "2.0.0"), ("FAKE_GIT_EXIT", "1")],
        vec![("npm_new_version", "2.0.0"), ("FAKE_TAG", "v1.0.0")],
        vec![("npm_new_version", "2.0.0"), ("FAKE_COMMITS", "\n \n")],
    ] {
        go(LOG, &env);
    }
}

#[test]
fn dollar_patterns_in_a_commit_subject_expand_in_both() {
    let commits = "aaaaaaa cost $$5 and $& and $1 and $\x60 and $' and $<x>\n";
    go(
        LOG,
        &[("npm_new_version", "2.0.0"), ("FAKE_COMMITS", commits)],
    );
}

#[test]
fn a_hand_written_section_wins() {
    let (out, _) = go(LOG, &[("npm_new_version", "1.0.0")]);
    assert_eq!(
        out,
        "changelog: section for v1.0.0 already written by hand \u{2014} left untouched\n"
    );
    go(
        "# Changelog\n\n## [1x0x0] a\n",
        &[("npm_new_version", "1.0.0")],
    );
    go(
        "# Changelog\n\n## [1.0.0+b] a\n",
        &[("npm_new_version", "1.0.0+b")],
    );
    go(
        "# Changelog\n\n  ## [2.0.0] indented\n",
        &[("npm_new_version", "2.0.0")],
    );
}

#[test]
fn the_version_falls_back_to_package_json() {
    go(LOG, &[]);
    go("# Changelog\n\n## [1.0.0] x\n", &[]);
    go(LOG, &[("npm_new_version", "")]);
}

#[test]
fn the_header_decides_where_the_section_goes() {
    go("notes\n", &[("npm_new_version", "3.0.0")]);
    go("# Changelog\nrest\n", &[("npm_new_version", "3.0.0")]);
    go("# Changelog\n\n\n\nrest\n", &[("npm_new_version", "3.0.0")]);
    go("x\n# Changelog\n", &[("npm_new_version", "3.0.0")]);
    go("", &[("npm_new_version", "3.0.0")]);
}

#[test]
fn missing_files_are_uncaught() {
    Pair::once(&[("package.json", PKG)], "update-changelog", &[], &[]);
    Pair::once(&[("CHANGELOG.md", LOG)], "update-changelog", &[], &[]);
    Pair::once(
        &[("CHANGELOG.md", LOG), ("package.json", "{")],
        "update-changelog",
        &[],
        &[],
    );
    Pair::once(
        &[("CHANGELOG.md", LOG), ("package.json", "{}")],
        "update-changelog",
        &[],
        &[],
    );
    Pair::once(
        &[("CHANGELOG.md", LOG), ("package.json", "{\"version\": 5}")],
        "update-changelog",
        &[],
        &[],
    );
    Pair::once(
        &[("CHANGELOG.md", LOG), ("package.json", "null")],
        "update-changelog",
        &[],
        &[],
    );
}

#[test]
fn the_output_of_git_goes_where_the_original_sends_it() {
    let pair = Pair::new(&[("CHANGELOG.md", LOG), ("package.json", PKG)]);
    let env = [
        ("npm_new_version", "1.1.0"),
        ("FAKE_TAG", "v1.0.0"),
        ("FAKE_COMMITS", "abc1234 x\n"),
    ];
    let (a, b) = pair.run("update-changelog", &[], &env);
    for run in [&a, &b] {
        // git log lets its stderr through, git describe sends its own to /dev/null
        assert_eq!(run.stderr, "git-log-noise\n");
    }
}

#[test]
fn a_package_json_that_is_a_special_number_has_no_version() {
    for pkg in ["-0", "1e400"] {
        Pair::once(
            &[("package.json", pkg), ("CHANGELOG.md", LOG)],
            "update-changelog",
            &[],
            &[],
        );
    }
}
