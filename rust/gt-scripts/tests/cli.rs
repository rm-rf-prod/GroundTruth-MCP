//! The gt-scripts binary: usage, unknown commands, --root and the exit codes.

use std::process::{Command, Output};

fn run(args: &[&str], cwd: &std::path::Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gt-scripts"))
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run gt-scripts")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn no_command_and_unknown_command_print_usage_and_exit_2() {
    let dir = tempfile::tempdir().expect("dir");
    let none = run(&[], dir.path());
    assert_eq!(none.status.code(), Some(2));
    assert!(
        text(&none.stderr).starts_with("usage: gt-scripts [--root DIR] <command> [args]"),
        "{}",
        text(&none.stderr)
    );
    let unknown = run(&["frobnicate"], dir.path());
    assert_eq!(unknown.status.code(), Some(2));
    assert!(
        text(&unknown.stderr).starts_with("gt-scripts: unknown command 'frobnicate'\nusage: "),
        "{}",
        text(&unknown.stderr)
    );
    assert_eq!(text(&unknown.stdout), "");
    let flag_only = run(&["--root", "/x"], dir.path());
    assert_eq!(flag_only.status.code(), Some(2));
}

#[test]
fn root_flag_picks_the_tree_and_the_default_is_the_working_directory() {
    let tree = tempfile::tempdir().expect("tree");
    std::fs::write(tree.path().join("package.json"), "{\"version\": \"1.2.3\"}").expect("write");
    std::fs::create_dir_all(tree.path().join("src")).expect("mkdir");
    std::fs::write(
        tree.path().join("src/constants.ts"),
        "export const SERVER_VERSION = \"0.0.1\";\n",
    )
    .expect("write");
    let elsewhere = tempfile::tempdir().expect("elsewhere");
    let out = run(
        &["--root", &tree.path().to_string_lossy(), "update-version"],
        elsewhere.path(),
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        "update-version: SERVER_VERSION \u{2192} 1.2.3\nupdate-version: server.json not found, skipping\n"
    );
    assert_eq!(
        std::fs::read_to_string(tree.path().join("src/constants.ts")).expect("read"),
        "export const SERVER_VERSION = \"1.2.3\";\n"
    );
    let again = run(&["update-version"], tree.path());
    assert_eq!(
        again.status.code(),
        Some(1),
        "the version is already in constants.ts: the original exits 1 with a warning"
    );
    assert!(
        text(&again.stderr).starts_with("update-version: WARNING"),
        "{}",
        text(&again.stderr)
    );
}

#[test]
fn an_uncaught_error_prints_class_and_message_and_exits_1() {
    let dir = tempfile::tempdir().expect("dir");
    let out = run(&["update-version"], dir.path());
    assert_eq!(out.status.code(), Some(1));
    let err = text(&out.stderr);
    assert!(
        err.starts_with("Error: ENOENT: no such file or directory, open '"),
        "{err}"
    );
    assert!(err.ends_with("package.json'\n"), "{err}");
}

#[test]
fn apply_enrichment_without_its_argument_prints_the_usage_line() {
    let dir = tempfile::tempdir().expect("dir");
    let out = run(&["apply-enrichment"], dir.path());
    assert_eq!(
        (out.status.code(), text(&out.stderr).as_str()),
        (Some(1), "Usage: gt-scripts apply-enrichment <data.json>\n")
    );
}
