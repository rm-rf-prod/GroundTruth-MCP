use super::*;
use crate::testkit::{self, capture, fake_bin};
use serde_json::json;

const AUDIT: &str = "export const A = [\n  {\n    category: \"security\",\n  },\n  {\n    category: \"security\",\n  },\n  {\n    category: \"perf\",\n  },\n    category:    \"a11y\",\n];\nconst x = { category: \"inline\" };\n";
const REGISTRY: &str = "export const R = [\n  {\n    id: \"a\",\n  },\n  {\n    id: \"b\",\n    nested: { id: \"c\" },\n  },\n    id:  \"d\",\n];\n";
const TOOLS: &str = "registerSearchTool(s);\nregisterDocsTool (s);\nregister_x_tool(s);\n// registerNotATool\nregisterAuditTool(s);\n";

fn repo() -> tempfile::TempDir {
    testkit::tree(&[
        ("src/sources/audit-patterns.ts", AUDIT),
        ("src/sources/registry.ts", REGISTRY),
        ("src/server/register-tools.ts", TOOLS),
        ("src/a.test.ts", ""),
        ("src/deep/b.test.ts", ""),
        ("src/deep/c.ts", ""),
    ])
}

fn bins(report: &str) -> tempfile::TempDir {
    let bin = tempfile::tempdir().expect("bin dir");
    let body = format!(
        "for a in \"$@\"; do case \"$a\" in --outputFile=*) f=\"${{a#--outputFile=}}\";; esac; done\n{report}"
    );
    fake_bin(bin.path(), "npx", &body);
    bin
}

fn stats_of(dir: &tempfile::TempDir, bin: &tempfile::TempDir) -> (Result<Stats, Fail>, String) {
    let env = testkit::env(dir.path(), Some(bin.path()));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = compute_stats(
        &env,
        &mut Io {
            out: &mut out,
            err: &mut err,
        },
    );
    (result, String::from_utf8_lossy(&err).into_owned())
}

#[test]
fn counts_come_from_the_source_files() {
    let (dir, bin) = (repo(), bins("echo '{\"numTotalTests\": 42}' > \"$f\""));
    let (stats, err) = stats_of(&dir, &bin);
    assert_eq!(err, "");
    assert_eq!(
        stats.expect("computes"),
        Stats {
            library_badge_size: 3,
            pattern_count: 4,
            category_count: 4,
            tool_count: 3,
            test_file_count: 2,
            test_count: json!(42)
        }
    );
    assert!(!dir.path().join(".vitest-stats.json").exists());
}

#[test]
fn a_report_without_a_total_counts_zero_and_no_report_counts_zero() {
    let dir = repo();
    assert_eq!(
        stats_of(&dir, &bins("echo '{}' > \"$f\""))
            .0
            .expect("computes")
            .test_count,
        json!(0)
    );
    assert_eq!(
        stats_of(&dir, &bins("echo '{\"numTotalTests\": null}' > \"$f\""))
            .0
            .expect("computes")
            .test_count,
        json!(0)
    );
    assert_eq!(
        stats_of(&dir, &bins("true"))
            .0
            .expect("computes")
            .test_count,
        json!(0)
    );
    assert_eq!(
        stats_of(&dir, &bins("echo '\"x\"' > \"$f\""))
            .0
            .expect("computes")
            .test_count,
        json!(0)
    );
}

#[test]
fn vitest_trouble_ends_the_run() {
    let dir = repo();
    let msg = |bin: &tempfile::TempDir| {
        let (r, err) = stats_of(&dir, bin);
        assert!(matches!(r, Err(Fail::Exit(1))));
        err
    };
    let cmd = format!(
        "npx vitest run --reporter=json --outputFile=\"{}/.vitest-stats.json\" 2>/dev/null",
        dir.path().display()
    );
    assert_eq!(
        msg(&bins("exit 3")),
        format!("update-stats: vitest stats unavailable \u{2014} Command failed: {cmd}\n")
    );
    let none = tempfile::tempdir().expect("empty bin");
    assert_eq!(
        msg(&none),
        format!("update-stats: vitest stats unavailable \u{2014} Command failed: {cmd}\n")
    );
    let bad = msg(&bins("echo '{' > \"$f\""));
    assert_eq!(
        bad,
        "update-stats: vitest stats unavailable \u{2014} Expected property name or '}' in JSON at position 2 (line 2 column 1)\n"
    );
    assert!(
        dir.path().join(".vitest-stats.json").exists(),
        "an unreadable report is left behind, as in the original"
    );
    assert_eq!(
        msg(&bins("echo null > \"$f\"")),
        "update-stats: vitest stats unavailable \u{2014} Cannot read properties of null (reading 'numTotalTests')\n"
    );
}

#[test]
fn a_missing_source_file_is_uncaught() {
    let dir = testkit::tree(&[]);
    let env = testkit::env(dir.path(), None);
    let (code, _, err) =
        capture(|io| crate::env::finish(io, |io| compute_stats(&env, io).map(|_| ())));
    assert_eq!(code, 1);
    assert!(
        err.contains("ENOENT: no such file or directory, open")
            && err.contains("audit-patterns.ts"),
        "{err}"
    );
}

#[test]
fn library_count_alone() {
    assert_eq!(compute_library_count(repo().path()), Ok(3));
}
