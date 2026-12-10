use super::*;
use crate::testkit::{self, capture, fake_bin};

const CHANGELOG: &str = "# Changelog\n\n## [1.2.0] \u{2014} 2030-01-01\n\nnew\nstuff\n\n---\n\n## [1.1.0] \u{2014} 2029\n\nold\n";

#[test]
fn notes_are_the_section_up_to_the_next_one() {
    let n = |c: &str, v: &str| release_notes(&u(c), v, &format!("v{v}")).expect("notes");
    assert_eq!(n(CHANGELOG, "1.2.0"), "new\nstuff");
    assert_eq!(n(CHANGELOG, "1.1.0"), "old");
    assert_eq!(n(CHANGELOG, "9.9.9"), "Release v9.9.9");
    assert_eq!(n(CHANGELOG, "1x2x0"), "Release v1x2x0");
    assert_eq!(n("## [1.0.0]\ntext", "1.0.0"), "text");
    assert_eq!(n("## [1.0.0] x", "1.0.0"), "Release v1.0.0");
    assert_eq!(n("## [1.0.0]\n\n---   \n", "1.0.0"), "---");
    assert_eq!(n("## [1.0.0]\ntext\n\n---   \n", "1.0.0"), "text");
    assert_eq!(n("## [1.0.0]\na\n---\nb\n---", "1.0.0"), "a\n---\nb");
}

fn run_with(dir: &tempfile::TempDir, bin: Option<&std::path::Path>) -> (i32, String, String) {
    let mut env = testkit::env(dir.path(), bin);
    env.tmpdir = dir.path().join("tmp");
    std::fs::create_dir_all(&env.tmpdir).expect("tmp");
    capture(|io| crate::env::finish(io, |io| run(&env, io)))
}

#[test]
fn gh_gets_the_tag_and_a_notes_file_that_is_removed_after() {
    let dir = testkit::tree(&[
        ("package.json", "{\"version\": \"1.2.0\"}"),
        ("CHANGELOG.md", CHANGELOG),
    ]);
    let bin = tempfile::tempdir().expect("bin");
    let cap = dir.path().join("cap");
    let body = format!(
        "echo \"$@\" > '{0}.args'\ncp \"$7\" '{0}.notes'\npwd > '{0}.cwd'",
        cap.display()
    );
    fake_bin(bin.path(), "gh", &body);
    let (code, _, err) = run_with(&dir, Some(bin.path()));
    assert_eq!((code, err.as_str()), (0, ""));
    let args = std::fs::read_to_string(dir.path().join("cap.args")).expect("args");
    assert!(
        args.starts_with("release create v1.2.0 --title v1.2.0 --notes-file "),
        "{args}"
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("cap.notes")).expect("notes"),
        "new\nstuff"
    );
    assert_eq!(
        std::fs::read_dir(dir.path().join("tmp"))
            .expect("tmp")
            .count(),
        0,
        "notes file removed"
    );
    let cwd = std::fs::read_to_string(dir.path().join("cap.cwd")).expect("cwd");
    assert_eq!(
        std::fs::canonicalize(cwd.trim()).expect("cwd"),
        std::fs::canonicalize(dir.path()).expect("root")
    );
}

#[test]
fn a_failing_or_missing_gh_is_an_error_and_still_cleans_up() {
    let dir = testkit::tree(&[
        ("package.json", "{\"version\": \"1.2.0\"}"),
        ("CHANGELOG.md", CHANGELOG),
    ]);
    let bin = tempfile::tempdir().expect("bin");
    fake_bin(bin.path(), "gh", "exit 4");
    let (code, _, err) = run_with(&dir, Some(bin.path()));
    assert_eq!(code, 1);
    assert!(
        err.starts_with("Error: Command failed: gh release create v1.2.0"),
        "{err}"
    );
    assert_eq!(
        std::fs::read_dir(dir.path().join("tmp"))
            .expect("tmp")
            .count(),
        0
    );
    let (code, _, err) = run_with(&dir, None);
    assert_eq!((code, err.as_str()), (1, "Error: spawnSync gh ENOENT\n"));
}

#[test]
fn bad_inputs_fail_before_gh_runs() {
    let no_log = testkit::tree(&[("package.json", "{\"version\": \"1.2.0\"}")]);
    assert!(run_with(&no_log, None).2.starts_with("Error: ENOENT"));
    let no_version = testkit::tree(&[("package.json", "{}"), ("CHANGELOG.md", "x")]);
    assert_eq!(
        run_with(&no_version, None).2,
        "TypeError: Cannot read properties of undefined (reading 'replace')\n"
    );
    let numeric = testkit::tree(&[("package.json", "{\"version\": 3}"), ("CHANGELOG.md", "x")]);
    assert_eq!(
        run_with(&numeric, None).2,
        "TypeError: version.replace is not a function\n"
    );
}
