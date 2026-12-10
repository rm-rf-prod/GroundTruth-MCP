//! `try_fetch` against stubs: text and length gate, negative caching, breaker accounting, retries.
//! Every test owns a loopback address, so its circuit breaker and host bulkhead are its own.

use gt_net::circuit_breaker::{extract_domain, is_circuit_open, reset_circuit};
use gt_net::constants::circuit_breaker_threshold;
use gt_net::http::negative_cache::is_known_missing;
use gt_net::http::try_fetch::{FetchedText, try_fetch, try_fetch_text};
use gt_net::logger_capture::captured_lines;
use gt_net::stub::{Reply, Stub};
use std::sync::atomic::{AtomicUsize, Ordering};

fn body(len: usize) -> String {
    "x".repeat(len)
}

fn count(stub: &Stub, path: &str) -> usize {
    stub.seen().iter().filter(|s| s.path == path).count()
}

#[tokio::test]
async fn returns_the_text_and_its_content_type_when_longer_than_50_utf16_units() {
    let stub = Stub::start_on("127.0.0.21", |seen| match seen.path.as_str() {
        "/typed" => Reply::ok(&body(60)).header("Content-Type", "text/plain; charset=utf-8"),
        "/len50" => Reply::ok(&body(50)),
        "/len51" => Reply::ok(&body(51)),
        "/emoji25" => Reply::ok(&"\u{1F600}".repeat(25)),
        _ => Reply::ok(&"\u{1F600}".repeat(26)),
    })
    .await;
    let typed = try_fetch_text(&stub.url("/typed"), 0, &[]).await;
    let want = FetchedText {
        text: body(60),
        content_type: "text/plain; charset=utf-8".into(),
    };
    assert_eq!(typed, Some(want));
    let untyped = try_fetch_text(&stub.url("/len51"), 0, &[]).await;
    assert_eq!(untyped.map(|p| p.content_type), Some(String::new()));
    let short = stub.url("/len50");
    assert_eq!(try_fetch(&short, 0, &[]).await, None);
    assert_eq!(
        captured_lines(&short),
        [format!("[debug] tryFetch.too_short url={short} length=50")]
    );
    assert_eq!(try_fetch(&stub.url("/emoji25"), 0, &[]).await, None);
    assert!(try_fetch(&stub.url("/emoji26"), 0, &[]).await.is_some());
}

#[tokio::test]
async fn a_404_is_remembered_and_never_opens_the_breaker() {
    let stub = Stub::start_on("127.0.0.22", |seen| match seen.path.as_str() {
        "/forbidden" => Reply::status(403),
        "/gone" => Reply::status(410),
        "/ok" => Reply::ok(&body(80)),
        _ => Reply::status(404),
    })
    .await;
    let missing = stub.url("/missing");
    assert_eq!(try_fetch(&missing, 1, &[]).await, None);
    assert_eq!(try_fetch(&missing, 1, &[]).await, None);
    assert_eq!(count(&stub, "/missing"), 1);
    assert!(is_known_missing(&missing));
    assert_eq!(
        captured_lines(&missing),
        [
            format!("[debug] tryFetch.http_error url={missing} status=404"),
            format!("[debug] tryFetch.negative_cache_hit url={missing}"),
        ]
    );
    assert_eq!(try_fetch(&stub.url("/gone"), 0, &[]).await, None);
    assert!(is_known_missing(&stub.url("/gone")));
    for _ in 0..2 {
        assert_eq!(try_fetch(&stub.url("/forbidden"), 0, &[]).await, None);
    }
    assert_eq!(count(&stub, "/forbidden"), 2);
    assert!(!is_known_missing(&stub.url("/forbidden")));
    for n in 0..6 {
        assert_eq!(
            try_fetch(&stub.url(&format!("/dead-{n}")), 0, &[]).await,
            None
        );
    }
    assert!(!is_circuit_open(&extract_domain(&missing)));
    assert!(try_fetch(&stub.url("/ok"), 0, &[]).await.is_some());
}

#[tokio::test]
async fn upstream_errors_open_the_breaker_at_the_threshold() {
    let stub = Stub::start_on("127.0.0.23", |seen| {
        if seen.path == "/ok" {
            Reply::ok(&body(80))
        } else {
            Reply::status(503)
        }
    })
    .await;
    let domain = extract_domain(&stub.url("/"));
    let threshold = circuit_breaker_threshold() as usize;
    for n in 0..threshold {
        assert!(!is_circuit_open(&domain), "open after {n} failures");
        let url = stub.url(&format!("/down-{n}"));
        assert_eq!(try_fetch(&url, 0, &[]).await, None);
        let line = format!("[warn] tryFetch.upstream_unavailable url={url} status=503 attempts=1");
        assert_eq!(captured_lines(&url), [line]);
    }
    assert!(is_circuit_open(&domain));
    let seen = stub.seen().len();
    let blocked = stub.url("/ok");
    assert_eq!(try_fetch(&blocked, 0, &[]).await, None);
    assert_eq!(
        stub.seen().len(),
        seen,
        "no request while the circuit is open"
    );
    assert_eq!(
        captured_lines(&blocked),
        [format!(
            "[debug] tryFetch.circuit_open url={blocked} domain={domain}"
        )]
    );
    reset_circuit(&domain);
    assert!(try_fetch(&blocked, 0, &[]).await.is_some());
}

#[tokio::test]
async fn rate_limits_retry_once_and_report_the_attempts() {
    static HITS: AtomicUsize = AtomicUsize::new(0);
    let stub = Stub::start_on("127.0.0.24", |seen| {
        if seen.path == "/limited" && HITS.fetch_add(1, Ordering::SeqCst) == 0 {
            Reply::status(429)
        } else if seen.path == "/limited" {
            Reply::ok(&body(70))
        } else {
            Reply::status(502)
        }
    })
    .await;
    assert!(try_fetch(&stub.url("/limited"), 1, &[]).await.is_some());
    assert_eq!(count(&stub, "/limited"), 2);
    let url = stub.url("/bad-gateway");
    assert_eq!(try_fetch(&url, 1, &[]).await, None);
    assert_eq!(count(&stub, "/bad-gateway"), 2);
    let line = format!("[warn] tryFetch.upstream_unavailable url={url} status=502 attempts=2");
    assert_eq!(captured_lines(&url), [line]);
}
