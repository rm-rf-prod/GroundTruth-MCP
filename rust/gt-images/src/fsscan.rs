//! File reads and match counting of scripts/lib/fs-scan.mjs, with Node's error texts.

use crate::jsv::R;
use gt_core::{rx::Rx, s16};
use std::io::ErrorKind;
use std::path::Path;

/// Node's text for a failed fs call: "ENOENT: no such file or directory, open 'path'".
pub fn io_text(err: &std::io::Error, call: &str, path: &Path) -> String {
    let p = path.display();
    match err.kind() {
        ErrorKind::NotFound => format!("ENOENT: no such file or directory, {call} '{p}'"),
        ErrorKind::PermissionDenied => format!("EACCES: permission denied, {call} '{p}'"),
        ErrorKind::NotADirectory => format!("ENOTDIR: not a directory, {call} '{p}'"),
        ErrorKind::AlreadyExists => format!("EEXIST: file already exists, {call} '{p}'"),
        ErrorKind::IsADirectory => "EISDIR: illegal operation on a directory, read".into(),
        _ => format!("{err}, {call} '{p}'"),
    }
}

/// readFileSync(path, "utf-8").
pub fn read_path(path: &Path) -> R<String> {
    let bytes = std::fs::read(path).map_err(|e| io_text(&e, "open", path))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// read(rel): a file below the repository root.
pub fn read(root: &Path, rel: &str) -> R<String> {
    read_path(&root.join(rel))
}

/// (content.match(re) || []).length for a global pattern.
pub fn count_matches(content: &str, re: &Rx) -> usize {
    re.all(&s16::u(content)).len()
}
