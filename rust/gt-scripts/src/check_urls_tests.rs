use super::*;
use crate::testkit::{self, Reply, Stub, capture, stub};
use tokio::runtime::Runtime;

fn rt() -> Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
}

fn routes(method: &str, path: &str) -> Reply {
    match (method, path) {
        (_, "/ok") => Reply::status(200),
        ("HEAD", "/nohead") => Reply::status(405),
        (_, "/nohead") => Reply::status(200),
        ("HEAD", "/headtimeout") => Reply {
            status: 200,
            location: None,
            delay_ms: 600,
        },
        (_, "/headtimeout") => Reply::status(200),
        (_, "/gone") => Reply::status(404),
        (_, "/dead") => Reply::status(410),
        (_, "/five") => Reply::status(503),
        (_, "/redir") => Reply {
            status: 301,
            location: Some("/ok".into()),
            delay_ms: 0,
        },
        (_, "/loop") => Reply {
            status: 302,
            location: Some("/loop".into()),
            delay_ms: 0,
        },
        (_, "/slow") => Reply {
            status: 200,
            location: None,
            delay_ms: 800,
        },
        _ => Reply::status(404),
    }
}

#[test]
fn extract_keeps_real_addresses_once() {
    let text = "a: \"https://docs.dev/a\", \"https://docs.dev/a\" (http://x.org/b) [https://x.org/c] https://x.org/{slug} \
        https://localhost/z http://127.0.0.1:3000/q https://example.com/e https://api.example.com/e https://d.dev/end. \
        https://d.dev/e2, 'https://d.dev/p?a=1' ${https://t.dev} ftp://no.dev https://[::1]/v6 https://localhost.evil.dev/";
    assert_eq!(
        extract_urls(&u(text)),
        [
            "https://docs.dev/a",
            "http://x.org/b",
            "https://x.org/c",
            "https://d.dev/e2",
            "https://d.dev/p?a=1",
            "https://t.dev",
            "https://[::1",
            "https://localhost.evil.dev/"
        ]
    );
}

#[test]
fn a_url_is_alive_after_head_or_get() {
    let s = stub(routes);
    let c = client().expect("client");
    let r = rt();
    let check = |p: &str| r.block_on(check_url(&c, &s.url(p), Duration::from_millis(300)));
    let ok = check("/ok");
    assert_eq!((ok.status, ok.ok, ok.error), (200, true, None));
    assert_eq!(check("/redir").status, 200);
    assert_eq!(check("/nohead").status, 200);
    assert_eq!(
        s.requests().iter().filter(|r| *r == "GET /nohead").count(),
        1
    );
    assert_eq!(check("/headtimeout").status, 200);
    let gone = check("/gone");
    assert_eq!((gone.status, gone.ok, gone.error), (404, false, None));
    assert_eq!(
        s.requests().iter().filter(|r| r.ends_with("/gone")).count(),
        2,
        "HEAD then GET"
    );
    assert_eq!(check("/five").status, 503);
}

#[test]
fn failures_become_a_status_zero_with_a_message() {
    let s = stub(routes);
    let c = client().expect("client");
    let r = rt();
    let check = |u: &str| r.block_on(check_url(&c, u, Duration::from_millis(300)));
    let slow = check(&s.url("/slow"));
    assert_eq!(
        (slow.status, slow.error.as_deref()),
        (0, Some("This operation was aborted"))
    );
    assert_eq!(
        check(&s.url("/loop")).error.as_deref(),
        Some("fetch failed")
    );
    assert_eq!(
        check("https://127.0.0.2:1/x").error.as_deref(),
        Some("fetch failed")
    );
    assert_eq!(
        check("https://u:p@127.0.0.2:1/x").error.as_deref(),
        Some(
            "Request cannot be constructed from a URL that includes credentials: https://u:p@127.0.0.2:1/x"
        )
    );
    assert_eq!(
        check("https://[bad/").error.as_deref(),
        Some("Failed to parse URL from https://[bad/")
    );
}

fn repo(base: &Stub) -> tempfile::TempDir {
    let list = |paths: &[&str]| {
        paths
            .iter()
            .map(|p| format!("  url: \"{}\",\n", base.url(p)))
            .collect::<String>()
    };
    testkit::tree(&[
        (
            "src/sources/best-practice-urls.ts",
            &list(&["/ok", "/redir", "/five"]),
        ),
        ("src/sources/topic-urls.ts", &list(&["/ok", "/nohead"])),
        ("src/sources/registry.ts", &list(&["/dead"])),
    ])
}

fn go(dir: &tempfile::TempDir) -> (i32, String, String) {
    let env = testkit::env(dir.path(), None);
    capture(|io| crate::env::finish(io, |io| run(&env, io)))
}

#[test]
fn the_report_lists_dead_urls_and_fails() {
    let s = stub(routes);
    let (code, out, err) = go(&repo(&s));
    assert_eq!(code, 1, "{err}");
    let p = |x: &str| s.url(x);
    assert_eq!(
        out,
        format!(
            "Checking 5 URLs...\n\nAlive: 3\nDead (404/410): 1\nUnreachable/blocked (warning only): 1\n\nWarnings (not failing):\n  503 {}\n\nDead URLs:\n  410 {}\n",
            p("/five"),
            p("/dead")
        )
    );
}

#[test]
fn only_warnings_pass() {
    let s = stub(routes);
    let dir = testkit::tree(&[
        (
            "src/sources/best-practice-urls.ts",
            &format!("\"{}\" \"{}\"", s.url("/ok"), s.url("/loop")),
        ),
        ("src/sources/topic-urls.ts", "x"),
        ("src/sources/registry.ts", "x"),
    ]);
    let (code, out, _) = go(&dir);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        format!(
            "Checking 2 URLs...\n\nAlive: 1\nDead (404/410): 0\nUnreachable/blocked (warning only): 1\n\nWarnings (not failing):\n  TIMEOUT {} (fetch failed)\n\nNo dead URLs.\n",
            s.url("/loop")
        )
    );
}

#[test]
fn an_empty_scan_or_a_missing_file_is_fatal() {
    let empty = testkit::tree(&[
        ("src/sources/best-practice-urls.ts", "x"),
        ("src/sources/topic-urls.ts", "y"),
        ("src/sources/registry.ts", "http://127.0.0.1/a"),
    ]);
    let (code, out, err) = go(&empty);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(
        err,
        "Fatal: Error: No URLs found in src/sources/best-practice-urls.ts, src/sources/topic-urls.ts, src/sources/registry.ts\n"
    );
    let (code, _, err) = go(&testkit::tree(&[]));
    assert_eq!(code, 1);
    assert!(
        err.starts_with("Fatal: Error: ENOENT: no such file or directory, open"),
        "{err}"
    );
}
