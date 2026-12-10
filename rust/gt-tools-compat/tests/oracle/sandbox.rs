//! The hermetic child process of one oracle case: a fresh copy of rust/fixtures (plus the case's seed files), the GT_*
//! environment and no network.

use std::path::{Path, PathBuf};
use std::process::Command;

pub const MARK: &str = "ORACLE_RESULT:";
pub const MARK_STRUCTURED: &str = "ORACLE_STRUCTURED:";

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn fixture_lines(name: &str) -> Vec<String> {
    let text = std::fs::read_to_string(crate_dir().join("tests/fixtures").join(name))
        .expect("fixture file");
    text.lines().map(str::to_owned).collect()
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

/// The stdout of the ignored test `child_case` of this binary run as a child: no network, a fresh fixture copy with the
/// seed files (file name, body) in its cache, the hermetic environment, and `GT_ORACLE_CASE` set to `case`.
pub fn run_child(case: &str, seed: &[(String, String)], scratch: &Path) -> Result<String, String> {
    let home = scratch.join("fixtures");
    copy_dir(&crate_dir().join("../fixtures"), &home);
    for (file, body) in seed {
        std::fs::write(home.join("gt-cache").join(file), body).map_err(|e| e.to_string())?;
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = if std::env::var_os("GT_TOOLS_COMPAT_NO_SANDBOX").is_some() {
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
        .env("GT_ORACLE_CASE", case)
        .current_dir(scratch)
        .output()
        .map_err(|e| format!("cannot start the child (bwrap installed?): {e}"))?;
    if out.stdout.is_empty() {
        return Err(format!(
            "no output: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The text after `mark` on the first line that has it (the harness prints "test name ... " before a child's first line).
pub fn after(stdout: &str, mark: &str) -> Option<String> {
    stdout
        .lines()
        .find_map(|l| l.split_once(mark).map(|(_, rest)| rest.to_owned()))
}
