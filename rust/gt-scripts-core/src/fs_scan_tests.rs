use super::*;
use gt_core::s16::u;

fn tree() -> tempfile::TempDir {
    let d = tempfile::tempdir().expect("temp dir");
    let r = d.path();
    for (p, c) in [
        ("package.json", "{}"),
        ("CHANGELOG.md", "x"),
        ("package-lock.json", "{}"),
        ("a.TS", ""),
        (".hidden", ""),
        ("src/b.ts", "b"),
        ("src/b.test.ts", "t"),
        ("src/z/c.mjs", ""),
        ("src/z/d.png", ""),
        ("src/a.md", ""),
        ("node_modules/n/index.js", ""),
        ("scripts/s.mjs", ""),
        (".github/w.yml", ""),
        ("dist/d.js", ""),
        ("docs/t.txt", ""),
        ("docs/deep/e.yaml", ""),
    ] {
        let f = r.join(p);
        std::fs::create_dir_all(f.parent().expect("parent")).expect("mkdir");
        std::fs::write(f, c).expect("write");
    }
    d
}

#[test]
fn source_files_skip_the_listed_dirs_and_files() {
    let d = tree();
    let mut got = Vec::new();
    find_source_files(d.path(), ".", &mut got).expect("scan");
    assert_eq!(
        got,
        [
            "docs/deep/e.yaml",
            "docs/t.txt",
            "package.json",
            "src/a.md",
            "src/b.test.ts",
            "src/b.ts",
            "src/z/c.mjs"
        ]
    );
}

#[test]
fn test_files_only_skip_the_four_dirs() {
    let d = tree();
    let mut got = vec!["keep".to_owned()];
    find_test_files(d.path(), "src", &mut got).expect("scan");
    assert_eq!(got, ["keep", "src/b.test.ts"]);
    let mut all = Vec::new();
    find_test_files(d.path(), ".", &mut all).expect("scan");
    assert_eq!(all, ["src/b.test.ts"]);
}

#[test]
fn missing_dir_reads_like_node() {
    let d = tree();
    let e = find_source_files(d.path(), "nope", &mut Vec::new()).expect_err("missing");
    assert_eq!(
        e.message,
        format!(
            "ENOENT: no such file or directory, scandir '{}/nope'",
            d.path().display()
        )
    );
}

#[test]
fn read_write_and_count() {
    let d = tree();
    write(d.path(), "src/./x.txt", "h\u{e9}llo\n").expect("write");
    assert_eq!(read(d.path(), "src/x.txt").expect("read"), "h\u{e9}llo\n");
    std::fs::write(d.path().join("bad"), [b'a', 0xff, b'b']).expect("write");
    assert_eq!(read(d.path(), "bad").expect("read"), "a\u{fffd}b");
    assert_eq!(
        read(d.path(), "src").expect_err("dir").message,
        "EISDIR: illegal operation on a directory, read"
    );
    assert!(read(d.path(), "none").is_err());
    let re = gt_core::rx::fixed(r#"^\s+id:\s+""#, "gm");
    assert_eq!(
        count_matches(&u("  id: \"a\"\n  id: \"b\"\nid: \"c\""), &re),
        2
    );
}
