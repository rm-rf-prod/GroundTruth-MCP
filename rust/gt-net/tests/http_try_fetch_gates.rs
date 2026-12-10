//! `try_fetch_page` negotiation, the size cap, cancellation and the address gate.
//! Every test owns a loopback address, so its circuit breaker and host bulkhead are its own.

use gt_net::call_signal::{CallSignal, run_with_call_signal};
use gt_net::circuit_breaker::{extract_domain, is_circuit_open};
use gt_net::guard::assert_public_url;
use gt_net::http::body::MAX_RESPONSE_BYTES;
use gt_net::http::negative_cache::{breaks_negotiation, is_known_missing, is_oversize};
use gt_net::http::request::{HTML_ACCEPT, MARKDOWN_ACCEPT};
use gt_net::http::try_fetch::{try_fetch, try_fetch_page};
use gt_net::logger_capture::captured_lines;
use gt_net::stub::{Reply, Stub};
use std::time::{Duration, Instant};

fn body(len: usize) -> String {
    "x".repeat(len)
}

fn negotiating(seen: &gt_net::stub::Seen) -> Reply {
    match (seen.path.as_str(), seen.header("accept")) {
        ("/gone", _) => Reply::status(404),
        (_, Some(accept)) if accept == MARKDOWN_ACCEPT => {
            Reply::status(if seen.path == "/406" { 406 } else { 404 })
        }
        _ => Reply::ok(&body(90)).header("Content-Type", "text/html"),
    }
}

#[tokio::test]
async fn a_host_that_404s_markdown_is_asked_again_for_html_and_remembered() {
    let stub = Stub::start_on("127.0.0.25", negotiating).await;
    let first = stub.url("/guide");
    assert_eq!(
        try_fetch_page(&first, 0).await.map(|p| p.text),
        Some(body(90))
    );
    let accepts: Vec<_> = stub
        .seen()
        .iter()
        .filter_map(|s| s.header("accept").map(str::to_string))
        .collect();
    assert_eq!(accepts, [MARKDOWN_ACCEPT, HTML_ACCEPT]);
    assert!(breaks_negotiation(&first) && !is_known_missing(&first));
    assert!(try_fetch_page(&stub.url("/406"), 0).await.is_some());
    let before = stub.seen().len();
    assert!(try_fetch_page(&stub.url("/other"), 0).await.is_some());
    let after = stub.seen();
    assert_eq!(
        after.len(),
        before + 1,
        "the host is no longer asked for markdown"
    );
    assert_eq!(
        after.last().and_then(|s| s.header("accept")),
        Some(HTML_ACCEPT)
    );
    let all_404 = Stub::start_on("127.0.0.26", negotiating).await;
    let url = all_404.url("/gone");
    assert_eq!(try_fetch_page(&url, 0).await, None);
    assert_eq!(all_404.seen().len(), 2);
    assert!(!breaks_negotiation(&url) && is_known_missing(&url));
}

#[tokio::test]
async fn an_oversize_body_is_dropped_remembered_and_logged() {
    let stub = Stub::start_on("127.0.0.27", |_| {
        Reply::ok(&body(MAX_RESPONSE_BYTES + 1000))
    })
    .await;
    let url = stub.url("/big");
    assert_eq!(try_fetch(&url, 0, &[]).await, None);
    assert!(is_oversize(&url));
    assert_eq!(try_fetch(&url, 0, &[]).await, None);
    assert_eq!(stub.seen().len(), 1);
    assert_eq!(
        captured_lines(&url),
        [
            format!("[warn] tryFetch.body_too_large url={url} status=200"),
            format!("[debug] tryFetch.negative_cache_hit url={url}"),
        ]
    );
}

#[tokio::test]
async fn a_cancelled_call_returns_quietly_without_blaming_the_domain() {
    let stub = Stub::start_on("127.0.0.28", |_| Reply {
        delay_ms: 600,
        ..Reply::ok(&body(80))
    })
    .await;
    let url = stub.url("/slow");
    let signal = CallSignal::new();
    let aborter = signal.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        aborter.abort();
    });
    let started = Instant::now();
    assert_eq!(
        run_with_call_signal(signal, try_fetch(&url, 1, &[])).await,
        None
    );
    assert!(started.elapsed() < Duration::from_millis(400));
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(captured_lines(&url), Vec::<String>::new());
    assert!(!is_circuit_open(&extract_domain(&url)));
}

#[tokio::test]
async fn blocked_addresses_are_refused_before_any_request() {
    for url in [
        "http://10.0.0.1/x",
        "http://169.254.169.254/latest/meta-data",
        "ftp://example.com/x",
    ] {
        let reason = assert_public_url(url).expect_err("blocked");
        assert_eq!(try_fetch(url, 1, &[]).await, None);
        assert_eq!(
            captured_lines(url),
            [format!(
                "[warn] tryFetch.ssrf_blocked url={url} error={reason}"
            )]
        );
    }
}
