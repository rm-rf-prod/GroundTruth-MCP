//! One side of a comparison: a temp tree, the fake executables beside it, and how to run a script in it.

use crate::bins::install_bins;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const NODE: &str = "/usr/bin/node";
const ORIGINAL_SCRIPTS: [&str; 10] = [
    "update-changelog",
    "enrich-registry",
    "swap-private",
    "revert-private",
    "update-version",
    "update-stats",
    "create-release",
    "check-urls",
    "apply-enrichment",
    "postinstall",
];

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub type Files = Vec<(String, String)>;

pub fn files(list: &[(&str, &str)]) -> Files {
    list.iter()
        .map(|(p, c)| ((*p).to_owned(), (*c).to_owned()))
        .collect()
}

/// One side: a temp tree (with the original scripts in it when it is the original side) and its
/// own directory of fake executables.
pub struct Tree {
    _dir: tempfile::TempDir,
    pub bin: tempfile::TempDir,
    pub root: PathBuf,
    pub subs: Vec<(String, String)>,
    original: bool,
}

impl Tree {
    pub fn new(fixture: &Files, original: bool) -> Tree {
        let dir = tempfile::tempdir().expect("temp dir");
        let root = std::fs::canonicalize(dir.path()).expect("canonical root");
        for (rel, content) in fixture {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(path, content).expect("write fixture");
        }
        for sub in ["home", "tmp"] {
            std::fs::create_dir_all(root.join(sub)).expect("mkdir");
        }
        let bin = tempfile::tempdir().expect("bin dir");
        install_bins(bin.path());
        let tree = Tree {
            _dir: dir,
            bin,
            root,
            subs: Vec::new(),
            original,
        };
        if original {
            tree.copy_originals();
        }
        tree
    }

    fn copy_originals(&self) {
        assert!(Path::new(NODE).exists(), "node is missing at {NODE}");
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        std::fs::create_dir_all(self.root.join("scripts/lib")).expect("mkdir scripts");
        for name in ORIGINAL_SCRIPTS {
            let from = if name == "postinstall" {
                repo.join("postinstall.mjs")
            } else {
                repo.join(format!("scripts/{name}.mjs"))
            };
            assert!(from.exists(), "the original {} is missing", from.display());
            std::fs::copy(&from, self.root.join(format!("scripts/{name}.mjs")))
                .expect("copy script");
        }
        for entry in std::fs::read_dir(repo.join("scripts/lib"))
            .expect("read scripts/lib")
            .flatten()
        {
            std::fs::copy(
                entry.path(),
                self.root.join("scripts/lib").join(entry.file_name()),
            )
            .expect("copy lib");
        }
    }

    pub fn exec(&self, script: &str, args: &[&str], env: &[(&str, &str)]) -> Run {
        let mut cmd = if self.original {
            let mut c = Command::new(NODE);
            c.arg(self.root.join(format!("scripts/{script}.mjs")));
            c
        } else {
            let mut c = Command::new(env!("CARGO_BIN_EXE_gt-scripts"));
            c.arg(script);
            c
        };
        let bin = self.bin.path().to_string_lossy().into_owned();
        cmd.args(args)
            .current_dir(&self.root)
            .env_clear()
            .env("PATH", format!("{bin}:/usr/bin:/bin"))
            .env("HOME", self.root.join("home"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("FAKE_LOG", self.bin.path().join("log"));
        for (k, v) in env {
            cmd.env(k, if *v == "@bin" { bin.as_str() } else { v });
        }
        let out = cmd.output().expect("run");
        Run {
            code: out.status.code().unwrap_or(-1),
            stdout: self.norm(&String::from_utf8_lossy(&out.stdout)),
            stderr: self.norm(&String::from_utf8_lossy(&out.stderr)),
        }
    }

    pub fn norm(&self, text: &str) -> String {
        let mut text = text.replace(&*self.root.to_string_lossy(), "<root>");
        for (from, to) in &self.subs {
            text = text.replace(from.as_str(), to);
        }
        text
    }

    /// Every file but the originals' scripts and the HOME, by relative path.
    pub fn snapshot(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        self.walk(&self.root, &mut out);
        out
    }

    fn walk(&self, dir: &Path, out: &mut BTreeMap<String, String>) {
        for e in std::fs::read_dir(dir).expect("read dir").flatten() {
            let rel = e
                .path()
                .strip_prefix(&self.root)
                .expect("under root")
                .to_string_lossy()
                .into_owned();
            if rel == "scripts" || rel == "home" {
                continue;
            }
            if e.file_type().expect("type").is_dir() {
                self.walk(&e.path(), out);
            } else {
                out.insert(
                    rel,
                    self.norm(&String::from_utf8_lossy(
                        &std::fs::read(e.path()).expect("read"),
                    )),
                );
            }
        }
    }

    pub fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root.join(rel)).expect("read file")
    }

    /// What the fake gh and npx logged, and the notes file the fake gh was handed.
    pub fn log(&self) -> String {
        self.norm(&std::fs::read_to_string(self.bin.path().join("log")).unwrap_or_default())
    }

    pub fn notes(&self) -> String {
        std::fs::read_to_string(self.bin.path().join("log.notes")).unwrap_or_default()
    }
}
