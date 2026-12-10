//! Spawning git, gh and npx: program lookup on a given PATH, and the Node-style error texts.

use crate::error::JsError;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The first executable file called `name` on `path`.
pub fn which(name: &str, path: Option<&OsString>) -> Option<PathBuf> {
    let dirs = std::env::split_paths(path?);
    dirs.map(|d| {
        if d.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            d
        }
    })
    .map(|d| d.join(name))
    .find(|c| {
        std::fs::metadata(c).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

/// What a finished run left.
pub struct Ran {
    pub success: bool,
    pub stdout: Vec<u8>,
}

/// Runs `name args` in `cwd`; stdout captured, stderr as given. None when the program cannot start.
pub fn capture(
    name: &str,
    args: &[&str],
    cwd: &Path,
    path: Option<&OsString>,
    stderr: Stdio,
) -> Option<Ran> {
    let exe = which(name, path)?;
    let out = Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stderr(stderr)
        .output()
        .ok()?;
    Some(Ran {
        success: out.status.success(),
        stdout: out.stdout,
    })
}

/// execFileSync(name, args, { cwd, stdio: "inherit" }): Err when it cannot start or exits non-zero.
pub fn inherit(
    name: &str,
    args: &[&str],
    cwd: &Path,
    path: Option<&OsString>,
) -> Result<(), JsError> {
    let exe =
        which(name, path).ok_or_else(|| JsError::error(format!("spawnSync {name} ENOENT")))?;
    let status = Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .status()
        .map_err(|e| JsError::error(format!("spawnSync {name} {e}")))?;
    if status.success() {
        return Ok(());
    }
    let shown = status
        .code()
        .map_or_else(|| "a signal".to_owned(), |c| format!("status {c}"));
    Err(JsError::error(format!(
        "Command failed: {name} {}: exited with {shown}",
        args.join(" ")
    )))
}
