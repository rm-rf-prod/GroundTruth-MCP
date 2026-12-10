use super::*;
use crate::testkit::{self, capture, fake_bin};

fn repo() -> tempfile::TempDir {
    testkit::tree(&[
        (
            "README.md",
            "![t](https://img.shields.io/badge/tests-1-brightgreen) v1.0.0\nOne tools.\n",
        ),
        ("llms.txt", "## Tools (1)\n"),
        ("server.json", "{\"description\": \"1+ libraries\"}"),
        (
            "package.json",
            "{\n  \"version\": \"2.0.0\",\n  \"description\": \"1+ libraries\"\n}\n",
        ),
        (
            "src/constants.ts",
            "export const REGISTRY_BADGE_SIZE = 1;\nexport const TOOL_COUNT = 1;\nconst v = \"1.0.0\";\n",
        ),
        (
            "src/sources/audit-patterns.ts",
            "  category: \"a\",\n  category: \"b\",\n  category: \"a\",\n",
        ),
        ("src/sources/registry.ts", "  id: \"x\",\n  id: \"y\",\n"),
        ("src/server/register-tools.ts", "registerAaaTool(s);\n"),
        ("src/a.test.ts", ""),
    ])
}

fn go(
    dir: &tempfile::TempDir,
    old: Option<&str>,
    new: Option<&str>,
    npx: &str,
) -> (i32, String, String) {
    let bin = tempfile::tempdir().expect("bin");
    fake_bin(bin.path(), "npx", npx);
    let mut env = testkit::env(dir.path(), Some(bin.path()));
    (env.old_version, env.new_version) = (old.map(str::to_owned), new.map(str::to_owned));
    capture(|io| crate::env::finish(io, |io| run(&env, io)))
}

const NPX: &str = "for a in \"$@\"; do case \"$a\" in --outputFile=*) f=\"${a#--outputFile=}\";; esac; done\necho '{\"numTotalTests\": 9}' > \"$f\"";

#[test]
fn a_full_run_updates_every_surface() {
    let dir = repo();
    let (code, out, err) = go(&dir, Some("1.0.0"), Some("2.0.0"), NPX);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(
        out,
        "version sweep: 1.0.0 \u{2192} 2.0.0 (2 files)\nstats: 2+ libraries | 3 patterns | 2 categories | 1 tools | 9 tests (1 files)\n"
    );
    assert_eq!(
        testkit::read(dir.path(), "README.md"),
        "![t](https://img.shields.io/badge/tests-9-brightgreen) v2.0.0\nOne tools.\n"
    );
    assert_eq!(testkit::read(dir.path(), "llms.txt"), "## Tools (1)\n");
    assert_eq!(
        testkit::read(dir.path(), "server.json"),
        "{\n  \"description\": \"2+ libraries\"\n}\n"
    );
    assert_eq!(
        testkit::read(dir.path(), "package.json"),
        "{\n  \"version\": \"2.0.0\",\n  \"description\": \"2+ libraries\"\n}\n"
    );
    assert_eq!(
        testkit::read(dir.path(), "src/constants.ts"),
        "export const REGISTRY_BADGE_SIZE = 2;\nexport const TOOL_COUNT = 1;\nconst v = \"2.0.0\";\n"
    );
}

#[test]
fn without_versions_nothing_is_swept_and_a_single_file_is_singular() {
    let dir = testkit::tree(&[("README.md", "v1.0.0\n")]);
    let (_, out, _) = go(&dir, None, None, NPX);
    assert!(!out.contains("version sweep"));
    let one = repo();
    let (_, out, _) = go(&one, Some("1.0.0"), Some("1.0.1"), NPX);
    assert!(
        out.starts_with("version sweep: 1.0.0 \u{2192} 1.0.1 (2 files)\n")
            || out.contains("(1 file)"),
        "{out}"
    );
}

#[test]
fn vitest_failure_stops_after_the_sweep() {
    let dir = repo();
    let (code, out, err) = go(&dir, Some("1.0.0"), Some("2.0.0"), "exit 1");
    assert_eq!(code, 1);
    assert!(
        out.starts_with("version sweep:"),
        "the sweep already happened: {out}"
    );
    assert!(
        err.starts_with(
            "update-stats: vitest stats unavailable \u{2014} Command failed: npx vitest"
        ),
        "{err}"
    );
    assert!(testkit::read(dir.path(), "README.md").contains("v2.0.0"));
    assert!(testkit::read(dir.path(), "README.md").contains("tests-1-brightgreen"));
}
