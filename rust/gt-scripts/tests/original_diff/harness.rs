//! Node on a temp copy of the originals against gt-scripts on an identical tree.

pub use crate::tree::{Files, Run, Tree, files};

/// The key line of a stderr: the first line naming an error, or all of it. A Node stack trace and
/// the Rust one-liner then compare equal.
fn key(stderr: &str) -> String {
    stderr
        .lines()
        .find(|l| l.contains("Error: "))
        .map_or_else(|| stderr.trim().to_owned(), |l| l.trim().to_owned())
}

pub struct Pair {
    pub orig: Tree,
    pub port: Tree,
    /// Compare the key line of stderr as well (default on).
    pub stderr: bool,
}

impl Pair {
    pub fn new(fixture: &[(&str, &str)]) -> Pair {
        let fixture = files(fixture);
        Pair {
            orig: Tree::new(&fixture, true),
            port: Tree::new(&fixture, false),
            stderr: true,
        }
    }

    /// Two fixtures that differ only in what the normalisation maps away.
    pub fn split(orig: &Files, port: &Files) -> Pair {
        Pair {
            orig: Tree::new(orig, true),
            port: Tree::new(port, false),
            stderr: true,
        }
    }

    /// Runs the script on both sides and asserts they agree on everything observable.
    pub fn run(&self, script: &str, args: &[&str], env: &[(&str, &str)]) -> (Run, Run) {
        let (a, b) = (
            self.orig.exec(script, args, env),
            self.port.exec(script, args, env),
        );
        let what = format!(
            "{script} {args:?} {env:?}\noriginal stderr: {}\nport stderr: {}",
            a.stderr, b.stderr
        );
        assert_eq!(a.code, b.code, "exit code: {what}");
        assert_eq!(a.stdout, b.stdout, "stdout: {what}");
        if self.stderr {
            assert_eq!(key(&a.stderr), key(&b.stderr), "stderr: {what}");
        }
        let (sa, sb) = (self.orig.snapshot(), self.port.snapshot());
        let differ: Vec<&String> = sa
            .keys()
            .chain(sb.keys())
            .filter(|k| sa.get(*k) != sb.get(*k))
            .collect();
        let shown: Vec<String> = differ
            .iter()
            .map(|k| format!("{k}: original {:?} / port {:?}", sa.get(*k), sb.get(*k)))
            .collect();
        assert!(differ.is_empty(), "files differ {shown:?}: {what}");
        (a, b)
    }

    /// Removes a fake executable from both sides; with PATH set to @bin the tool is then missing.
    pub fn without(self, tool: &str) -> Pair {
        for tree in [&self.orig, &self.port] {
            std::fs::remove_file(tree.bin.path().join(tool)).expect("remove fake");
        }
        self
    }

    /// Run once on a fresh pair.
    pub fn once(
        fixture: &[(&str, &str)],
        script: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> (Run, Run) {
        Pair::new(fixture).run(script, args, env)
    }
}
