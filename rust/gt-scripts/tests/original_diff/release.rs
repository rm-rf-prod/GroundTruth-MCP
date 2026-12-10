//! scripts/create-release.mjs: the notes of the version's CHANGELOG section go to gh.

use crate::harness::Pair;

const CHANGELOG: &str = "# Changelog\n\n## [2.0.0] \u{2014} 2030-01-01\n\n- new\n- newer\n\n---\n\n## [1.0.0] \u{2014} 2029-01-01\n\n- old\n\n---\n";

fn go(version: &str, changelog: &str) -> String {
    let pkg = format!("{{\"version\": \"{version}\"}}");
    let pair = Pair::new(&[("package.json", pkg.as_str()), ("CHANGELOG.md", changelog)]);
    pair.run("create-release", &[], &[]);
    assert_eq!(pair.orig.log(), pair.port.log());
    assert_eq!(pair.orig.notes(), pair.port.notes());
    assert!(
        std::fs::read_dir(pair.port.root.join("tmp"))
            .expect("tmp")
            .next()
            .is_none(),
        "the notes file is removed"
    );
    pair.port.notes()
}

#[test]
fn the_section_of_the_version_is_the_release_notes() {
    assert_eq!(go("2.0.0", CHANGELOG), "- new\n- newer");
    assert_eq!(go("1.0.0", CHANGELOG), "- old");
}

#[test]
fn a_missing_section_gets_the_default_notes() {
    assert_eq!(go("3.0.0", CHANGELOG), "Release v3.0.0");
    assert_eq!(go("1.0", CHANGELOG), "Release v1.0");
}

#[test]
fn the_notes_are_cut_like_the_original_cuts_them() {
    let cases = [
        "## [1.0.0] x\nbody\n---   \n",
        "## [1.0.0] x\n---\nbody\n---",
        "## [1.0.0] x\n\n\n",
        "## [1.0.0] x",
        "## [1.0.0]\nbody",
        "text ## [1.0.0] x\nbody\n## [0.9.0]\nz",
        "## [1.0.0] a\nfirst\n## [1.0.0] b\nsecond\n",
        "## [1.0.0] a\r\nwin\r\n---\r\n## [0.9.0]\r\n",
        "## [1.0.0] a\nbody\n---\n---\n",
        "",
    ];
    for c in cases {
        go("1.0.0", c);
    }
}

#[test]
fn special_characters_in_the_version() {
    go("1.0.0+b", "## [1.0.0+b] x\nplus\n");
    go("1x0x0", "## [1.0.0] x\ndots\n");
    go("1.0.0-$&", "## [1.0.0-$&] x\ndollar\n");
    go("a[b", "## [a[b] x\nbracket\n");
}

#[test]
fn a_failing_gh_is_an_uncaught_error_and_the_notes_file_still_goes() {
    let mut pair = Pair::new(&[
        ("package.json", "{\"version\": \"1.0.0\"}"),
        ("CHANGELOG.md", CHANGELOG),
    ]);
    pair.stderr = false;
    let (a, b) = pair.run("create-release", &[], &[("FAKE_GH_EXIT", "4")]);
    for run in [&a, &b] {
        assert!(
            run.stderr
                .contains("Command failed: gh release create v1.0.0 --title v1.0.0 --notes-file "),
            "{}",
            run.stderr
        );
    }
    assert!(
        std::fs::read_dir(pair.port.root.join("tmp"))
            .expect("tmp")
            .next()
            .is_none()
    );
}

#[test]
fn a_missing_gh_and_missing_inputs() {
    let mut pair = Pair::new(&[
        ("package.json", "{\"version\": \"1.0.0\"}"),
        ("CHANGELOG.md", CHANGELOG),
    ])
    .without("gh");
    pair.stderr = false;
    let (a, b) = pair.run("create-release", &[], &[("PATH", "@bin")]);
    for run in [&a, &b] {
        assert!(run.stderr.contains("spawnSync gh ENOENT"), "{}", run.stderr);
    }
    Pair::once(
        &[("package.json", "{\"version\": \"1.0.0\"}")],
        "create-release",
        &[],
        &[],
    );
    Pair::once(&[("CHANGELOG.md", CHANGELOG)], "create-release", &[], &[]);
    Pair::once(
        &[("package.json", "{}"), ("CHANGELOG.md", CHANGELOG)],
        "create-release",
        &[],
        &[],
    );
    Pair::once(
        &[("package.json", "null"), ("CHANGELOG.md", CHANGELOG)],
        "create-release",
        &[],
        &[],
    );
}

#[test]
fn gh_keeps_the_stdio_of_the_script() {
    let pair = Pair::new(&[
        ("package.json", "{\"version\": \"1.0.0\"}"),
        ("CHANGELOG.md", CHANGELOG),
    ]);
    let (a, b) = pair.run("create-release", &[], &[]);
    for run in [&a, &b] {
        assert_eq!(
            (run.stdout.as_str(), run.stderr.as_str()),
            ("gh-out\n", "gh-err\n")
        );
    }
}

#[test]
fn a_package_json_that_is_a_special_number_has_no_version() {
    for pkg in ["-0", "1e400"] {
        Pair::once(
            &[("package.json", pkg), ("CHANGELOG.md", CHANGELOG)],
            "create-release",
            &[],
            &[],
        );
    }
}
