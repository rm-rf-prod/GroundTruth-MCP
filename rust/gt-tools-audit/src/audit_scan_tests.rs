//! The walk limits of readProjectFiles: file size, depth, maxFiles, skipped directories and the order.

use crate::audit_scan::read_project_files;
use std::path::Path;

fn put(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
    std::fs::write(path, bytes).expect("write");
}

fn names(root: &Path, max_files: usize) -> Vec<String> {
    let dir = root.to_string_lossy().into_owned();
    read_project_files(&dir, max_files)
        .into_iter()
        .map(|f| f.path)
        .collect()
}

#[test]
fn a_source_file_is_read_up_to_200000_bytes() {
    let dir = tempfile::tempdir().expect("dir");
    put(dir.path(), "exact.ts", &vec![b'a'; 200_000]);
    put(dir.path(), "over.ts", &vec![b'a'; 200_001]);
    assert_eq!(names(dir.path(), 50), ["exact.ts"]);
}

#[test]
fn directories_are_read_seven_levels_deep() {
    let dir = tempfile::tempdir().expect("dir");
    put(dir.path(), "a/b/c/d/e/f/in.ts", b"x");
    put(dir.path(), "a/b/c/d/e/f/g/out.ts", b"x");
    assert_eq!(names(dir.path(), 50), ["a/b/c/d/e/f/in.ts"]);
}

#[test]
fn max_files_counts_across_directories_and_names_sort_by_bytes() {
    let dir = tempfile::tempdir().expect("dir");
    for rel in ["b/2.ts", "b/1.ts", "a.ts", "B.ts", "c.ts"] {
        put(dir.path(), rel, b"x");
    }
    assert_eq!(
        names(dir.path(), 50),
        ["B.ts", "a.ts", "b/1.ts", "b/2.ts", "c.ts"]
    );
    assert_eq!(names(dir.path(), 3), ["B.ts", "a.ts", "b/1.ts"]);
}

#[test]
fn skipped_directories_odd_names_and_other_extensions_are_left_out() {
    let dir = tempfile::tempdir().expect("dir");
    for rel in [
        "node_modules/x.ts",
        "venv/x.py",
        ".ts",
        "notes.md",
        "a.TS",
        "ok.vue",
    ] {
        put(dir.path(), rel, b"x");
    }
    assert_eq!(names(dir.path(), 50), ["ok.vue"]);
}

#[test]
fn a_missing_directory_gives_no_files() {
    assert!(names(Path::new("/tmp/gt-no-such-dir-for-audit-tests"), 50).is_empty());
}
