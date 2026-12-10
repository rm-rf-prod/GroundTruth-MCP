//! detectDependencies: every manifest of a project root, then its notebooks.

use super::{json, native, notebook, python};
use gt_core::notebook::{NOTEBOOK_MAX_BYTES, parse_notebook};
use gt_core::s16::{self, U, u};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;

const MAX_NOTEBOOKS: usize = 20;

type Parse = fn(&str) -> Vec<U>;

/// (file, parser, group): only the first manifest of a group that yields dependencies counts.
const MANIFESTS: [(&str, Parse, &str); 13] = [
    ("package.json", json::package_json, ""),
    ("requirements.txt", |c| python::requirements_txt(&u(c)), ""),
    ("pyproject.toml", |c| python::pyproject(&u(c)), ""),
    ("Cargo.toml", |c| native::cargo_toml(&u(c)), ""),
    ("go.mod", |c| native::go_mod(&u(c)), ""),
    ("pom.xml", |c| native::pom_xml(&u(c)), ""),
    ("composer.json", json::composer_json, ""),
    ("build.gradle", |c| native::gradle(&u(c)), "gradle"),
    ("build.gradle.kts", |c| native::gradle(&u(c)), "gradle"),
    ("Gemfile", |c| json::gemfile(&u(c)), ""),
    ("deno.json", json::deno_json, "deno"),
    ("deno.jsonc", json::deno_json, "deno"),
    ("pubspec.yaml", |c| native::pubspec(&u(c)), ""),
];

/// path.join(dir, file): empty parts dropped, then normalized the way Node does.
pub fn join(dir: &str, file: &str) -> PathBuf {
    let joined = [dir, file]
        .iter()
        .filter(|p| !p.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/");
    let absolute = joined.starts_with('/');
    let mut stack: Vec<&str> = Vec::new();
    for seg in joined.split('/').filter(|s| !s.is_empty() && *s != ".") {
        match (seg, stack.last()) {
            ("..", Some(last)) if *last != ".." => {
                stack.pop();
            }
            ("..", _) if absolute => {}
            _ => stack.push(seg),
        }
    }
    let body = stack.join("/");
    PathBuf::from(match (absolute, body.is_empty()) {
        (true, _) => format!("/{body}"),
        (false, true) => ".".to_owned(),
        (false, false) => body,
    })
}

/// The text of a regular file (a symlink to one counts) of at most NOTEBOOK_MAX_BYTES; a FIFO, a
/// device or a larger file is skipped, so a manifest cannot block or exhaust the reader.
fn read_text(path: PathBuf) -> Option<String> {
    let file = open_nonblocking(&path)?;
    // checked on the open handle, so a file swapped for a FIFO after a path check cannot slip in
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(NOTEBOOK_MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= NOTEBOOK_MAX_BYTES).then(|| String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(unix)]
fn open_nonblocking(path: &PathBuf) -> Option<File> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
        .ok()
}

#[cfg(not(unix))]
fn open_nonblocking(path: &PathBuf) -> Option<File> {
    // no FIFOs to block on here; still refuse what is not a regular file before opening
    fs::metadata(path)
        .ok()?
        .is_file()
        .then(|| File::open(path).ok())?
}

fn source(file: &str, deps: Vec<U>) -> Value {
    let mut entry = Map::new();
    entry.insert("file".into(), Value::String(file.to_owned()));
    entry.insert(
        "dependencies".into(),
        Value::Array(deps.iter().map(|d| s16::out(d)).collect()),
    );
    Value::Object(entry)
}

/// The .ipynb files of the root, in code-unit order, at most MAX_NOTEBOOKS.
fn notebook_names(root: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root) else {
        return vec![];
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".ipynb"))
        .collect();
    names.sort_by_key(|n| n.encode_utf16().collect::<Vec<_>>());
    names.truncate(MAX_NOTEBOOKS);
    names
}

fn notebook_sources(root: &str) -> Vec<Value> {
    let mut sources = Vec::new();
    for file in notebook_names(root) {
        let Some(Some(cells)) = read_text(join(root, &file)).map(|t| parse_notebook(&t)) else {
            continue;
        };
        let deps = notebook::dependencies(&cells);
        if !deps.is_empty() {
            sources.push(source(&file, deps));
        }
    }
    sources
}

pub fn detect(root: &str) -> Vec<Value> {
    let (mut sources, mut done): (Vec<Value>, HashSet<&str>) = (Vec::new(), HashSet::new());
    for (file, parse, group) in MANIFESTS {
        if !group.is_empty() && done.contains(group) {
            continue;
        }
        let Some(content) = read_text(join(root, file)).filter(|c| !c.is_empty()) else {
            continue;
        };
        let deps = parse(&content);
        if deps.is_empty() {
            continue;
        }
        sources.push(source(file, deps));
        done.insert(group);
    }
    sources.extend(notebook_sources(root));
    sources
}

#[cfg(test)]
#[path = "detect_tests.rs"]
mod tests;
