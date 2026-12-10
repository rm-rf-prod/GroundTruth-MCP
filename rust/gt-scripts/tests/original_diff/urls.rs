//! scripts/check-urls.mjs against a local HTTP stub, one stub per side (the same answers).

use crate::harness::{Files, Pair, Run, files};
use gt_scripts::testkit::{Reply, Stub, stub};

fn answer(method: &str, path: &str) -> Reply {
    let at = |status, to: &str| Reply {
        status,
        location: Some(to.to_owned()),
        delay_ms: 0,
    };
    let head = method == "HEAD";
    match path {
        "/gone" => Reply::status(404),
        "/removed" => Reply::status(410),
        "/err" => Reply::status(500),
        "/blocked" => Reply::status(403),
        "/headfail" => Reply::status(if head { 405 } else { 200 }),
        "/headgone" => Reply::status(if head { 404 } else { 200 }),
        "/getgone" => Reply::status(if head { 200 } else { 404 }),
        "/head500" => Reply::status(if head { 500 } else { 404 }),
        "/redir" => at(302, "/ok"),
        "/redir404" => at(301, "/gone"),
        "/loop" => at(302, "/loop"),
        _ => Reply::status(200),
    }
}

fn tables(addr: &str, paths: &[&str]) -> Files {
    let urls = |list: &[&str]| {
        list.iter()
            .map(|p| format!("  \"http://{addr}{p}\",\n"))
            .collect::<String>()
    };
    let third = format!(
        "export const R = [\n  {{ docsUrl: \"http://{addr}/ok\", urlPatterns: [\"http://{addr}/p/{{slug}}\"] }},\n  {{ id: \"a\", docsUrl: \"https://example.com/x\" }},\n];\n// see http://{addr}/ok. and http://{addr}/ok,\n"
    );
    let mut first = urls(paths);
    first.push_str("  \"http://localhost:9/b\",\n  \"http://127.0.0.1:9/c\",\n  \"https://sub.example.com/x\",\n  \"https://t.dev/$");
    first.push_str("{x}\",\n  \"http://[::1:9/x\",\n");
    files(&[
        ("src/sources/best-practice-urls.ts", first.as_str()),
        (
            "src/sources/topic-urls.ts",
            urls(&["/ok", paths.first().copied().unwrap_or("/ok")]).as_str(),
        ),
        ("src/sources/registry.ts", third.as_str()),
    ])
}

struct Sides {
    orig: Stub,
    port: Stub,
    pair: Pair,
}

fn sides(paths: &[&str]) -> Sides {
    let (orig, port) = (stub(answer), stub(answer));
    let mut pair = Pair::split(
        &tables(&orig.addr.to_string(), paths),
        &tables(&port.addr.to_string(), paths),
    );
    pair.orig
        .subs
        .push((orig.addr.to_string(), "<stub>".to_owned()));
    pair.port
        .subs
        .push((port.addr.to_string(), "<stub>".to_owned()));
    Sides { orig, port, pair }
}

fn check(paths: &[&str]) -> (Run, Run) {
    let s = sides(paths);
    let runs = s.pair.run("check-urls", &[], &[]);
    let sorted = |stub: &Stub| {
        let mut r = stub.requests();
        r.sort();
        r
    };
    assert_eq!(
        sorted(&s.orig),
        sorted(&s.port),
        "the requests the stub saw"
    );
    for agent in s.orig.user_agents().into_iter().chain(s.port.user_agents()) {
        assert_eq!(agent, "user-agent=GroundTruth-URLCheck/1.0");
    }
    assert_eq!(s.orig.user_agents().len(), s.port.user_agents().len());
    runs
}

#[test]
fn every_url_alive() {
    let (a, _) = check(&["/ok", "/headfail", "/redir", "/headgone", "/getgone"]);
    assert!(
        a.stdout
            .contains("Alive: 5\nDead (404/410): 0\nUnreachable/blocked (warning only): 1\n"),
        "{}",
        a.stdout
    );
    assert!(
        a.stdout
            .contains("TIMEOUT http://[::1:9/x (Failed to parse URL from http://[::1:9/x)"),
        "{}",
        a.stdout
    );
    assert!(a.stdout.ends_with("No dead URLs.\n"), "{}", a.stdout);
}

#[test]
fn dead_urls_fail_and_the_rest_only_warn() {
    let (a, _) = check(&[
        "/ok",
        "/gone",
        "/removed",
        "/err",
        "/blocked",
        "/head500",
        "/redir404",
        "/loop",
    ]);
    assert_eq!(a.code, 1);
    assert!(
        a.stdout.contains("Warnings (not failing):\n"),
        "{}",
        a.stdout
    );
    assert!(
        a.stdout
            .contains("Dead URLs:\n  404 http://<stub>/gone\n  410 http://<stub>/removed\n"),
        "{}",
        a.stdout
    );
}

#[test]
fn unreachable_and_flaky_only_warn() {
    let (a, _) = check(&["/ok", "/err"]);
    assert_eq!(a.code, 0, "{}", a.stdout);
    let refused = [
        (
            "src/sources/best-practice-urls.ts",
            "\"http://127.0.0.2:1/x\"",
        ),
        ("src/sources/topic-urls.ts", ""),
        ("src/sources/registry.ts", ""),
    ];
    let (a, _) = Pair::once(&refused, "check-urls", &[], &[]);
    assert!(
        a.stdout.contains("  TIMEOUT") || a.stdout.contains("(fetch failed)"),
        "{}",
        a.stdout
    );
}

#[test]
fn urls_are_deduplicated_across_the_tables() {
    let (a, _) = check(&["/ok", "/ok", "/gone", "/gone"]);
    assert!(
        a.stdout.starts_with("Checking 3 URLs...\n\n"),
        "{}",
        a.stdout
    );
}

#[test]
fn many_urls_run_in_batches_of_ten() {
    let paths: Vec<String> = (0..25)
        .map(|i| {
            if i % 7 == 3 {
                "/err".to_owned()
            } else {
                format!("/ok?n={i}")
            }
        })
        .collect();
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    check(&refs);
}

#[test]
fn an_empty_scan_or_missing_table_is_fatal() {
    Pair::once(
        &[
            ("src/sources/best-practice-urls.ts", ""),
            ("src/sources/topic-urls.ts", "x"),
            ("src/sources/registry.ts", "https://example.com/x"),
        ],
        "check-urls",
        &[],
        &[],
    );
    Pair::once(
        &[("src/sources/best-practice-urls.ts", "x")],
        "check-urls",
        &[],
        &[],
    );
    Pair::once(&[], "check-urls", &[], &[]);
}
