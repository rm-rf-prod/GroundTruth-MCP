//! The hermetic child process of one oracle case: a fresh copy of rust/fixtures, the GT_* environment and no network.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const MARK: &str = "ORACLE_RESULT:";
pub const MARK_STRUCTURED: &str = "ORACLE_STRUCTURED:";

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The absolute path of rust/ that {RUST} stands for.
fn rust_dir() -> String {
    let real = std::fs::canonicalize(crate_dir().join("..")).expect("rust dir");
    real.to_string_lossy().into_owned()
}

pub fn fixture_lines(name: &str) -> Vec<String> {
    let text = std::fs::read_to_string(crate_dir().join("tests/fixtures").join(name))
        .expect("fixture file");
    text.lines()
        .map(|l| l.replace("{RUST}", &rust_dir()))
        .collect()
}

/// The symlink fixtures, made again where a copy of the crate kept only files and folders.
#[cfg(unix)]
pub fn ensure_links() {
    let projects = crate_dir().join("tests/fixtures/projects");
    for (link, target) in [
        ("evil-link", "/etc"),
        ("linked/evil", "/etc"),
        ("linked/link-dir", "real-dir"),
        ("linked/link-file.ts", "real.ts"),
    ] {
        let path = projects.join(link);
        if std::fs::symlink_metadata(&path).is_err() {
            std::os::unix::fs::symlink(target, &path).expect("fixture symlink");
        }
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create dir");
    for entry in std::fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy");
        }
    }
}

/// The handler's answer for one input, in a child process of this test binary.
pub fn run_in_child(input: &str, scratch: &Path) -> Result<(String, String), String> {
    let home = scratch.join("fixtures");
    copy_dir(Path::new(gt_fixtures::DIR), &home);
    let case: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let cwd = case["cwd"]
        .as_str()
        .map_or_else(|| scratch.to_path_buf(), PathBuf::from);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = if std::env::var_os("GT_TOOLS_AUDIT_NO_SANDBOX").is_some() {
        Command::new(&exe)
    } else {
        let mut sandbox = Command::new("bwrap");
        sandbox
            .args(["--dev-bind", "/", "/", "--unshare-net"])
            .arg(&exe);
        sandbox
    };
    let out = cmd
        .args([
            "--ignored",
            "--exact",
            "child_case",
            "--nocapture",
            "--test-threads=1",
        ])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", home.join("home"))
        .env("GT_CACHE_DIR", home.join("gt-cache"))
        .env("GT_NO_UPDATE_CHECK", "1")
        .env("GT_NO_WATERMARK", "1")
        .env("GT_LOG_LEVEL", "error")
        .env("GT_CACHE_TTL_MS", "999999999999")
        .env("GT_SWR_STALE_TTL_MS", "999999999999")
        .env("GT_ORACLE_CASE", input)
        .current_dir(cwd)
        .output()
        .map_err(|e| format!("cannot start the child (bwrap installed?): {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    // the harness prints "test child_case ... " before the child's own first line
    let after = |mark: &str| {
        stdout
            .lines()
            .find_map(|l| l.split_once(mark).map(|(_, rest)| rest.to_owned()))
    };
    match (after(MARK), after(MARK_STRUCTURED)) {
        (Some(result), Some(structured)) => Ok((result, structured)),
        _ => Err(format!(
            "no result: {}",
            String::from_utf8_lossy(&out.stderr)
        )),
    }
}
