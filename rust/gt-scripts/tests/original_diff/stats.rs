//! scripts/update-stats.mjs with scripts/lib/*: the stats, the README and public surfaces rewrite,
//! the version sweep and every way the vitest report can fail.

use crate::harness::Pair;
use crate::stats_fixture::{
    AUDIT, CONSTANTS, LLMS, PKG, README, REGISTRY, SERVER, TOOLS, base, sweepable,
};

fn report(json: &str) -> [(&str, &str); 1] {
    [("FAKE_REPORT", json)]
}

fn go(files: &[(&str, &str)], env: &[(&str, &str)]) -> String {
    let (a, _) = Pair::once(files, "update-stats", &[], env);
    a.stdout
}

#[test]
fn counts_and_rewrites() {
    let quiet = Pair::new(&base()).run("update-stats", &[], &report("{\"numTotalTests\": 42}"));
    assert_eq!(
        (quiet.1.stderr.as_str(), quiet.1.stdout.contains("npx-")),
        ("", false),
        "the output of npx is dropped"
    );
    let out = go(&base(), &report("{\"numTotalTests\": 42}"));
    assert_eq!(
        out,
        "stats: 3+ libraries | 4 patterns | 4 categories | 3 tools | 42 tests (2 files)\n"
    );
}

#[test]
fn the_sweep_runs_only_for_a_real_bump() {
    let env = [
        ("FAKE_REPORT", "{\"numTotalTests\": 1}"),
        ("npm_old_version", "1.0.0"),
        ("npm_new_version", "2.0.0"),
    ];
    let out = go(&sweepable(), &env);
    assert!(
        out.starts_with("version sweep: 1.0.0 \u{2192} 2.0.0 ("),
        "{out}"
    );
    let one = go(
        &[
            ("package.json", PKG),
            ("README.md", README),
            ("llms.txt", LLMS),
            ("server.json", SERVER),
            ("src/constants.ts", CONSTANTS),
            ("src/sources/audit-patterns.ts", AUDIT),
            ("src/sources/registry.ts", REGISTRY),
            ("src/server/register-tools.ts", TOOLS),
            ("src/src/a.test.ts", ""),
        ],
        &[
            ("FAKE_REPORT", "{}"),
            ("npm_old_version", "0.0.1"),
            ("npm_new_version", "0.0.2"),
        ],
    );
    assert!(!one.contains("version sweep"), "{one}");
    for env in [
        [("npm_old_version", "1.0.0"), ("npm_new_version", "1.0.0")],
        [("npm_old_version", "1.0.0"), ("npm_new_version", "")],
        [("npm_old_version", ""), ("npm_new_version", "2.0.0")],
        [("npm_old_version", "1.0.0"), ("npm_new_version", "$&$$x")],
        [
            ("npm_old_version", "1.0.0"),
            ("npm_new_version", "2.0.0-rc.1+b"),
        ],
        [("npm_old_version", "1+0"), ("npm_new_version", "2")],
    ] {
        go(&sweepable(), &[env[0], env[1], ("FAKE_REPORT", "{}")]);
    }
}

#[test]
fn the_report_decides_the_test_count() {
    for json in [
        "{}",
        "{\"numTotalTests\": null}",
        "{\"numTotalTests\": 0}",
        "{\"numTotalTests\": 1.5}",
        "{\"numTotalTests\": \"7\"}",
        "{\"numTotalTests\": \"$&\"}",
        "{\"numTotalTests\": true}",
        "{\"numTotalTests\": [1,2]}",
        "{\"numTotalTests\": {\"a\":1}}",
        "\"x\"",
        "5",
        "[]",
        "{\"numTotalTests\": 1e21}",
        "{\"numTotalTests\": -0}",
        "{\"numTotalTests\": 12345678901234567890}",
        "-0",
        "1e400",
        "{\"numTotalTests\": 1e400}",
        "{\"numTotalTests\": -1e400}",
        "{\"numTotalTests\": -0}",
        "{\"numTotalTests\": 5e-324}",
        "{\"$num\": \"x\"}",
    ] {
        go(&base(), &report(json));
    }
    go(&base(), &[]);
}

#[test]
fn vitest_trouble_ends_the_run() {
    for env in [
        vec![("FAKE_NPX_EXIT", "3")],
        vec![("FAKE_REPORT", "{")],
        vec![("FAKE_REPORT", "null")],
        vec![("FAKE_REPORT", "[")],
    ] {
        let pair = Pair::new(&base());
        pair.run("update-stats", &[], &env);
    }
    Pair::new(&base())
        .without("npx")
        .run("update-stats", &[], &[("PATH", "@bin")]);
}

#[test]
fn the_log_is_the_same_command() {
    let pair = Pair::new(&base());
    pair.run("update-stats", &[], &report("{\"numTotalTests\": 42}"));
    assert_eq!(pair.orig.log(), pair.port.log());
    assert!(
        pair.port
            .log()
            .contains("vitest run --reporter=json --outputFile=<root>/.vitest-stats.json"),
        "{}",
        pair.port.log()
    );
}

#[test]
fn a_failing_surface_leaves_the_earlier_files_written() {
    let long = format!("{{\"description\":\"{}\"}}", "x".repeat(101));
    let mut f = base();
    f.retain(|(p, _)| *p != "server.json");
    f.push(("server.json", long.as_str()));
    go(&f, &report("{\"numTotalTests\": 5}"));
    for server in [
        "null",
        "{}",
        "{\"description\": null}",
        "{\"description\": 5}",
        "[",
        "{\"description\": \"700+ libraries\"}",
    ] {
        let mut f = base();
        f.retain(|(p, _)| *p != "server.json");
        f.push(("server.json", server));
        go(&f, &report("{}"));
    }
}

#[test]
fn missing_files_are_uncaught() {
    for drop in [
        "README.md",
        "llms.txt",
        "server.json",
        "package.json",
        "src/constants.ts",
        "src/sources/audit-patterns.ts",
        "src/sources/registry.ts",
        "src/server/register-tools.ts",
    ] {
        let mut f = base();
        f.retain(|(p, _)| *p != drop);
        go(&f, &report("{}"));
    }
}

#[test]
fn constants_and_package_json_edge_cases() {
    for (constants, pkg) in [
        ("export const X = 1;\n", PKG),
        (CONSTANTS, "{}"),
        (CONSTANTS, "{\n  \"description\": \"a\"\n}"),
        (
            CONSTANTS,
            "{\n  \"description\": \"700+ curated libraries\",\n}",
        ),
        (CONSTANTS, "  \"description\":   \"x \"700+ libraries\"  "),
        ("REGISTRY_BADGE_SIZE=1\nTOOL_COUNT   =   2\n", PKG),
    ] {
        let mut f = base();
        f.retain(|(p, _)| *p != "src/constants.ts" && *p != "package.json");
        f.extend([("src/constants.ts", constants), ("package.json", pkg)]);
        go(&f, &report("{}"));
    }
}
