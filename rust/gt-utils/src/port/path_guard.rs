//! safeguardPath and generateRequestId (guard.ts). Kept out of the unit check (cwd-dependent,
//! random); proven by these tests and the gt_audit app cases.

use super::watermark;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::u;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const BLOCKED: [&str; 14] = [
    "/etc",
    "/proc",
    "/sys",
    "/dev",
    "/boot",
    "/root",
    "/var/root",
    "/private/var/root",
    "/var/run",
    "/run",
    "/var/log",
    "/private/etc",
    "/private/var/log",
    "/private/var/run",
];

static HIDDEN: LazyLock<Rx> = LazyLock::new(|| fixed(r"^\/\.[^\/]", ""));
static HIDDEN_OK: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"^\/\.(?:git|vscode|cursor|github|eslint|prettier|node-version|env)(?=\/|$)",
        "",
    )
});

/// path.resolve for POSIX paths.
fn resolve(input: &str) -> String {
    let joined = if input.starts_with('/') {
        input.to_owned()
    } else {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        format!("{cwd}/{input}")
    };
    let mut parts: Vec<&str> = Vec::new();
    for seg in joined.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    format!("/{}", parts.join("/"))
}

fn errno_error(e: &std::io::Error, path: &str) -> String {
    let (code, text) = match e.raw_os_error() {
        Some(13) => ("EACCES", "permission denied"),
        Some(20) => ("ENOTDIR", "not a directory"),
        Some(40) => ("ELOOP", "too many symbolic links encountered"),
        Some(36) => ("ENAMETOOLONG", "name too long"),
        _ => ("EIO", "i/o error"),
    };
    format!("{code}: {text}, lstat '{path}'")
}

/// Canonical form of a path that may not exist: the deepest existing ancestor is resolved
/// and the missing tail appended; a dangling symlink is followed to where it points.
fn canonical(path: &Path, depth: u32) -> std::io::Result<PathBuf> {
    match std::fs::canonicalize(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if depth > 40 {
                return Err(std::io::Error::from_raw_os_error(40));
            }
            if std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink()) {
                let target = std::fs::read_link(path)?;
                // A relative target starts at the real directory of the link, not at a
                // symlinked parent: `..` there walks the real tree.
                let parent = canonical(path.parent().unwrap_or(Path::new("/")), depth + 1)?;
                let joined = parent.join(target);
                return canonical(Path::new(&resolve(&joined.to_string_lossy())), depth + 1);
            }
            match (path.parent(), path.file_name()) {
                (Some(parent), Some(name)) => Ok(canonical(parent, depth)?.join(name)),
                _ => Ok(path.to_path_buf()),
            }
        }
        other => other,
    }
}

/// macOS volumes are case-insensitive by default: /ETC is /etc there.
fn fold(path: &str) -> String {
    if cfg!(target_os = "macos") {
        path.to_lowercase()
    } else {
        path.to_owned()
    }
}

fn blocked(path: &str) -> bool {
    let path = fold(path);
    BLOCKED
        .iter()
        .any(|b| path == *b || path.starts_with(&format!("{b}/")))
}

/// A hidden component that is not on the allow list, judged one component at a time.
fn hidden_denied(path: &str) -> bool {
    path.split('/').filter(|c| !c.is_empty()).any(|c| {
        let part = u(&format!("/{c}"));
        HIDDEN.test(&part) && !HIDDEN_OK.test(&part)
    })
}

/// safeguardPath: system paths are tested lexically and canonically, hidden paths canonically.
pub fn safeguard_path(input: &str) -> Result<String, String> {
    let lexical = resolve(input);
    let real = canonical(Path::new(&lexical), 0)
        .map_err(|e| errno_error(&e, &lexical))?
        .to_string_lossy()
        .into_owned();
    if let Some(hit) = [&lexical, &real].into_iter().find(|p| blocked(p)) {
        return Err(format!("Access to system path denied: {hit}"));
    }
    if hidden_denied(&real) {
        return Err(format!("Access to hidden path denied: {real}"));
    }
    Ok(real)
}

/// generateRequestId.
pub fn generate_request_id() -> Result<String, String> {
    watermark::random_hex8()
}

#[cfg(test)]
#[path = "path_guard_tests.rs"]
mod tests;
