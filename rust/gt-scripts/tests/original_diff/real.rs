//! The scripts on temp copies of the real repository files (README, CHANGELOG, the 800-entry
//! registry, every source file for the version sweep). The real files are
//! only read; both sides edit their own copies.

use crate::harness::{Files, Pair};
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

const SKIP_DIRS: [&str; 11] = [
    "node_modules",
    ".git",
    "rust",
    "dist",
    "coverage",
    "target",
    ".tokensave",
    "docs",
    "graphify-out",
    "scripts",
    ".claude",
];
const EXTENSIONS: [&str; 9] = ["ts", "mts", "mjs", "js", "json", "md", "yml", "yaml", "txt"];

fn walk(base: &Path, dir: &Path, out: &mut Files) {
    for e in std::fs::read_dir(dir).expect("read dir").flatten() {
        let path = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().expect("type").is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk(base, &path, out);
            }
        } else if path
            .extension()
            .is_some_and(|x| EXTENSIONS.contains(&x.to_string_lossy().as_ref()))
        {
            let rel = path
                .strip_prefix(base)
                .expect("under repo")
                .to_string_lossy()
                .into_owned();
            if let Ok(text) = std::fs::read_to_string(&path).map(|t| {
                if t.len() > 2_000_000 {
                    String::new()
                } else {
                    t
                }
            }) {
                out.push((rel, text));
            }
        }
    }
}

fn real_tree() -> Files {
    let mut out = Vec::new();
    walk(&repo(), &repo(), &mut out);
    assert!(
        out.iter().any(|(p, _)| p == "src/sources/registry.ts"),
        "the real registry is missing"
    );
    out
}

fn real(rel: &str) -> String {
    std::fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn pair(extra: &[(&str, String)]) -> Pair {
    let mut files = real_tree();
    files.extend(extra.iter().map(|(p, c)| ((*p).to_owned(), c.clone())));
    Pair::split(&files, &files)
}

#[test]
fn update_stats_on_the_real_files() {
    let p = pair(&[]);
    let (a, _) = p.run(
        "update-stats",
        &[],
        &[("FAKE_REPORT", "{\"numTotalTests\": 2060}")],
    );
    assert!(a.stdout.starts_with("stats: "), "{}", a.stdout);
}

#[test]
fn update_stats_with_a_version_sweep_over_every_file() {
    let p = pair(&[]);
    // the sweep only reports when the real files still carry the old version
    let pkg: serde_json::Value = serde_json::from_str(&real("package.json")).expect("package.json");
    let old = pkg["version"].as_str().expect("version").to_owned();
    let env = [
        ("FAKE_REPORT", "{\"numTotalTests\": 1}"),
        ("npm_old_version", old.as_str()),
        ("npm_new_version", "99.0.0"),
    ];
    let (a, _) = p.run("update-stats", &[], &env);
    assert!(
        a.stdout
            .starts_with(&format!("version sweep: {old} \u{2192} 99.0.0 (")),
        "{}",
        a.stdout
    );
}

#[test]
fn update_version_changelog_and_release_on_the_real_files() {
    let p = pair(&[]);
    p.run("update-version", &[], &[]);
    p.run(
        "update-changelog",
        &[],
        &[
            ("npm_new_version", "8.1.2"),
            ("FAKE_TAG", "v8.1.1"),
            ("FAKE_COMMITS", "abc1234 fix: one\n0def567 feat: two\n"),
        ],
    );
    let (_, _) = p.run("create-release", &[], &[]);
    assert_eq!(p.orig.log(), p.port.log());
    assert_eq!(p.orig.notes(), p.port.notes());
    p.run("update-changelog", &[], &[("npm_new_version", "8.1.1")]);
}

#[test]
fn the_url_extraction_on_the_real_tables_is_the_same_list() {
    let source = real("scripts/check-urls.mjs");
    let cut = source.find("main().catch(").expect("the call of main");
    let dir = tempfile::tempdir().expect("temp dir");
    let module = dir.path().join("check-urls-lib.mjs");
    std::fs::write(
        &module,
        format!("{}export {{ extractUrls }};\n", &source[..cut]),
    )
    .expect("write module");
    let script = format!(
        "import {{ extractUrls }} from 'file://{}'; import {{ readFileSync }} from 'fs'; const f = {:?}; console.log(JSON.stringify([...new Set(f.flatMap((x) => extractUrls(readFileSync(x, 'utf-8'))))]));",
        module.display(),
        gt_scripts::check_urls::URL_FILES
    );
    let out = std::process::Command::new("/usr/bin/node")
        .args(["--input-type=module", "-e", &script])
        .current_dir(repo())
        .output()
        .expect("node");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let expected: Vec<String> = serde_json::from_slice(&out.stdout).expect("json list");
    let mut seen = std::collections::HashSet::new();
    let mut got = Vec::new();
    for file in gt_scripts::check_urls::URL_FILES {
        let text = gt_core::s16::u(&real(file));
        got.extend(
            gt_scripts::check_urls::extract_urls(&text)
                .into_iter()
                .filter(|u| seen.insert(u.clone())),
        );
    }
    assert!(expected.len() > 500, "{}", expected.len());
    assert_eq!(got, expected);
}
