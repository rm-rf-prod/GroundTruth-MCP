//! src/tools/audit-scan.ts: the project's source files, the audit patterns run over them, and the grouping.

use crate::support::comment_map::{build_comment_map, skip_file};
use crate::support::notebook_flat::flatten_notebook;
use gt_core::notebook::{NOTEBOOK_MAX_BYTES, parse_notebook};
use gt_core::s16::{self, U, u};
use gt_sources::audit::{Ctx, Issue, audit_patterns, split_lines};
use std::collections::HashMap;
use std::fs::FileType;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

const SOURCE_EXT: [&str; 12] = [
    ".ts", ".tsx", ".js", ".jsx", ".css", ".scss", ".html", ".mjs", ".py", ".vue", ".svelte",
    ".ipynb",
];
const SKIP_DIRS: [&str; 16] = [
    "node_modules",
    ".git",
    ".next",
    "dist",
    "build",
    ".turbo",
    "coverage",
    ".cache",
    "out",
    ".vercel",
    "storybook-static",
    "__pycache__",
    ".venv",
    "venv",
    "env",
    ".ipynb_checkpoints",
];
const SOURCE_MAX_BYTES: u64 = 200_000;
const MAX_DEPTH: usize = 6;

/// SourceFile: `line_map` is set for notebooks only (per content line: code cell, line within it).
pub struct SourceFile {
    pub path: String,
    pub content: U,
    pub line_map: Option<Vec<(usize, usize)>>,
}

/// `path.extname(name)`: from the last dot, empty when that dot starts the name.
fn extname(name: &str) -> &str {
    match name.rfind('.') {
        Some(at) if at > 0 => &name[at..],
        _ => "",
    }
}

/// A source file's text and, for a notebook, its line map.
type Source = (U, Option<Vec<(usize, usize)>>);

fn read_source(full: &Path, name: &str) -> Option<Source> {
    let is_notebook = extname(name) == ".ipynb";
    let limit = if is_notebook {
        NOTEBOOK_MAX_BYTES
    } else {
        SOURCE_MAX_BYTES
    };
    if std::fs::metadata(full).ok()?.len() > limit {
        return None;
    }
    let raw = String::from_utf8_lossy(&std::fs::read(full).ok()?).into_owned();
    if !is_notebook {
        return Some((u(&raw), None));
    }
    let source = flatten_notebook(&parse_notebook(&raw)?);
    Some((source.content, Some(source.line_map)))
}

/// The entries of a directory in the order `readdir` lists them: sorted by name bytes (libuv's scandir).
fn entries(dir: &Path) -> Option<Vec<(String, FileType)>> {
    let mut list = Vec::new();
    for entry in std::fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        if let Ok(kind) = entry.file_type() {
            list.push((entry.file_name(), kind));
        }
    }
    list.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    Some(
        list.into_iter()
            .map(|(n, t)| (n.to_string_lossy().into_owned(), t))
            .collect(),
    )
}

fn walk(dir: &Path, rel_dir: &str, depth: usize, max_files: usize, files: &mut Vec<SourceFile>) {
    if depth > MAX_DEPTH || files.len() >= max_files {
        return;
    }
    let Some(list) = entries(dir) else { return };
    for (name, kind) in list {
        if files.len() >= max_files {
            break;
        }
        let rel = if rel_dir.is_empty() {
            name.clone()
        } else {
            format!("{rel_dir}/{name}")
        };
        if kind.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk(&dir.join(&name), &rel, depth + 1, max_files, files);
            }
        } else if kind.is_file()
            && SOURCE_EXT.contains(&extname(&name))
            && let Some((content, line_map)) = read_source(&dir.join(&name), &name)
        {
            files.push(SourceFile {
                path: rel,
                content,
                line_map,
            });
        }
    }
}

/// readProjectFiles: at most `max_files` source files, seven directory levels deep, in walk order.
pub fn read_project_files(project_path: &str, max_files: usize) -> Vec<SourceFile> {
    let mut files = Vec::new();
    walk(Path::new(project_path), "", 0, max_files, &mut files);
    files
}

/// runPatterns: one issue per pattern per line, comments and skipped files left out.
pub fn run_patterns(files: &[SourceFile], categories: &[String]) -> Vec<Issue> {
    let mut issues = Vec::new();
    let check_all = categories.iter().any(|c| c == "all");
    for file in files {
        let path = u(&file.path);
        if skip_file(&path) {
            continue;
        }
        let comments = build_comment_map(&file.content);
        let lines = split_lines(&file.content);
        let mut char_offset = 0;
        for (i, line) in lines.iter().enumerate() {
            let cell_line = file.line_map.as_ref().and_then(|m| m.get(i));
            let trimmed = s16::trim_start(line);
            let line_comment = s16::starts_with(trimmed, "//") || s16::starts_with(trimmed, "#");
            if !comments.has(char_offset) && !line_comment {
                let ctx = Ctx {
                    line,
                    content: &file.content,
                    char_offset,
                    lines: &lines,
                    line_index: i,
                    file_path: Some(&path),
                };
                let hit = audit_patterns()
                    .iter()
                    .filter(|p| check_all || categories.contains(&p.category))
                    .find(|p| p.test(&ctx));
                if let Some(pattern) = hit {
                    issues.push(pattern.issue(
                        &file.path,
                        cell_line.map_or(i + 1, |c| c.1),
                        cell_line.map(|c| c.0),
                    ));
                }
            }
            char_offset += line.len() + 1;
        }
    }
    issues
}

/// groupIssues: by title, in first-seen order.
pub fn group_issues(issues: &[Issue]) -> Vec<(String, Vec<&Issue>)> {
    let mut groups: Vec<(String, Vec<&Issue>)> = Vec::new();
    let mut index: HashMap<&str, usize> = HashMap::new();
    for issue in issues {
        match index.get(issue.title.as_str()) {
            Some(at) => groups[*at].1.push(issue),
            None => {
                index.insert(&issue.title, groups.len());
                groups.push((issue.title.clone(), vec![issue]));
            }
        }
    }
    groups
}
