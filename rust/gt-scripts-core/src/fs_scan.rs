//! scripts/lib/fs-scan.mjs: read and write repo files by relative path, count regex matches,
//! and list source and test files. Paths are joined as node:path does, so a relative result
//! reads `src/x.ts`, not `./src/x.ts`.

use crate::error::JsError;
use crate::jspath;
use gt_core::rx::Rx;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

const SCAN_SKIP_DIRS: [&str; 6] = [
    "node_modules",
    "dist",
    "coverage",
    ".git",
    ".github",
    "scripts",
];
const SCAN_EXTENSIONS: [&str; 9] = [
    ".ts", ".mts", ".mjs", ".js", ".json", ".md", ".yml", ".yaml", ".txt",
];
const SCAN_SKIP_FILES: [&str; 2] = ["package-lock.json", "CHANGELOG.md"];
const TEST_SKIP_DIRS: [&str; 4] = ["node_modules", "dist", "coverage", ".git"];

/// join(root, rel).
pub fn abs(root: &Path, rel: &str) -> PathBuf {
    PathBuf::from(jspath::join(&[&root.to_string_lossy(), rel]))
}

/// readFileSync(path, "utf-8"): invalid bytes become U+FFFD, a BOM stays. `shown` is the path an
/// error names (the path as the script gave it).
fn read_named(path: &Path, shown: &Path) -> Result<String, JsError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(e) if e.raw_os_error() == Some(21) => Err(JsError::fs(&e, "read", "")),
        Err(e) => Err(JsError::fs_path(&e, "open", shown)),
    }
}

pub fn read_path(path: &Path) -> Result<String, JsError> {
    read_named(path, path)
}

/// readFileSync(rel) for a path the original gives relative to the working directory: the file is
/// found under `root`, an error names `rel` as written.
pub fn read_rel(root: &Path, rel: &str) -> Result<String, JsError> {
    read_named(&abs(root, rel), Path::new(rel))
}

/// writeFileSync(rel, content) for a path relative to the working directory.
pub fn write_rel(root: &Path, rel: &str, content: &str) -> Result<(), JsError> {
    std::fs::write(abs(root, rel), content)
        .map_err(|e| JsError::fs_path(&e, "open", Path::new(rel)))
}

/// writeFileSync(path, content, "utf-8").
pub fn write_path(path: &Path, content: &str) -> Result<(), JsError> {
    std::fs::write(path, content).map_err(|e| JsError::fs_path(&e, "open", path))
}

pub fn read(root: &Path, rel: &str) -> Result<String, JsError> {
    read_path(&abs(root, rel))
}

pub fn write(root: &Path, rel: &str, content: &str) -> Result<(), JsError> {
    write_path(&abs(root, rel), content)
}

/// `(content.match(re) || []).length` for a global regex.
pub fn count_matches(content: &[u16], re: &Rx) -> usize {
    re.all(content).len()
}

struct Entry {
    name: String,
    is_dir: bool,
}

/// readdirSync(dir, { withFileTypes: true }): libuv sorts the names bytewise; a symlink is not a directory.
fn entries(dir: &Path) -> Result<Vec<Entry>, JsError> {
    let scan = |e: std::io::Error| JsError::fs_path(&e, "scandir", dir);
    let mut raw = Vec::new();
    for item in std::fs::read_dir(dir).map_err(scan)? {
        let item = item.map_err(scan)?;
        let is_dir = item.file_type().map_err(scan)?.is_dir();
        raw.push((item.file_name(), is_dir));
    }
    raw.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    Ok(raw
        .into_iter()
        .map(|(n, is_dir)| Entry {
            name: n.to_string_lossy().into_owned(),
            is_dir,
        })
        .collect())
}

pub fn find_source_files(root: &Path, dir: &str, results: &mut Vec<String>) -> Result<(), JsError> {
    for e in entries(&abs(root, dir))? {
        if e.is_dir {
            if !SCAN_SKIP_DIRS.contains(&e.name.as_str()) {
                find_source_files(root, &jspath::join(&[dir, &e.name]), results)?;
            }
        } else if SCAN_EXTENSIONS.contains(&jspath::extname(&e.name).as_str())
            && !SCAN_SKIP_FILES.contains(&e.name.as_str())
        {
            results.push(jspath::join(&[dir, &e.name]));
        }
    }
    Ok(())
}

pub fn find_test_files(root: &Path, dir: &str, results: &mut Vec<String>) -> Result<(), JsError> {
    for e in entries(&abs(root, dir))? {
        if e.is_dir && !TEST_SKIP_DIRS.contains(&e.name.as_str()) {
            find_test_files(root, &jspath::join(&[dir, &e.name]), results)?;
        } else if e.name.ends_with(".test.ts") {
            results.push(jspath::join(&[dir, &e.name]));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "fs_scan_tests.rs"]
mod tests;
