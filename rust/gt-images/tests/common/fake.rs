//! Fake browsers: small shell scripts that record what they were called with.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

static EXEC: Mutex<()> = Mutex::new(());

/// Tests that write and run scripts take turns, so no fork holds a script's write handle open.
pub fn serial() -> MutexGuard<'static, ()> {
    EXEC.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn script(dir: &Path, name: &str, body: &str, mode: u32) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap_or_else(|e| panic!("{e}"));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))
        .unwrap_or_else(|e| panic!("{e}"));
    path
}

/// A browser that writes a PNG to its --screenshot path and keeps its arguments and the page it was given.
pub fn chrome(dir: &Path, name: &str) -> PathBuf {
    let log = dir.join(format!("{name}.args"));
    let page = dir.join(format!("{name}.page"));
    let body = format!(
        "printf '%s\\n' \"$@\" > '{}'\nfor a in \"$@\"; do case \"$a\" in --screenshot=*) printf PNGDATA > \"$(echo \"$a\" | cut -c14-)\";; file://*) cat \"$(echo \"$a\" | cut -c8-)\" > '{}';; esac; done",
        log.display(),
        page.display()
    );
    script(dir, name, &body, 0o755)
}

pub fn recorded(dir: &Path, name: &str, what: &str) -> String {
    std::fs::read_to_string(dir.join(format!("{name}.{what}"))).unwrap_or_default()
}
