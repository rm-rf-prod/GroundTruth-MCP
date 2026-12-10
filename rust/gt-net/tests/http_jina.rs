//! `fetch_via_jina` against a stub Jina: retries, breaker accounting, rejections, caching and single flight.
//! One test function, because the Jina base is process-wide.

use gt_net::cache::doc_cache;
use gt_net::circuit_breaker::{extract_domain, is_circuit_open, reset_all_circuits};
use gt_net::constants::circuit_breaker_threshold;
use gt_net::content_guards::is_garbage_content;
use gt_net::http::body::MAX_RESPONSE_BYTES;
use gt_net::http::jina::fetch_via_jina;
use gt_net::http::negative_cache::remember_missing;
use gt_net::logger_capture::captured_lines;
use gt_net::stub::{Reply, Stub};
use gt_net::testing::set_jina_base;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const CHALLENGE: &str = "Just a moment... checking your browser before accessing the page. Please wait while we verify your connection to this website.";

fn rendered() -> String {
    "Rendered content line. ".repeat(20)
}

fn target(name: &str) -> String {
    format!("http://127.0.0.32:9/{name}")
}

fn reply(path: &str) -> Reply {
    static RATE_ONCE: AtomicUsize = AtomicUsize::new(0);
    match path.rsplit('/').next().unwrap_or("") {
        "rate-once" if RATE_ONCE.fetch_add(1, Ordering::SeqCst) == 0 => Reply::status(429),
        "rate-always" => Reply::status(503),
        "server-error" => Reply::status(500),
        "short" => Reply::ok("tiny"),
        "garbage" => Reply::ok(CHALLENGE),
        "huge" => Reply::ok(&"x".repeat(MAX_RESPONSE_BYTES + 1000)),
        "slow-ok" => Reply {
            delay_ms: 150,
            ..Reply::ok(&rendered())
        },
        _ => Reply::ok(&rendered()),
    }
}

fn hits(stub: &Stub, name: &str) -> usize {
    stub.seen()
        .iter()
        .filter(|s| s.path.ends_with(&format!("/{name}")))
        .count()
}

#[tokio::test]
async fn jina_flows() {
    let jina = Stub::start_on("127.0.0.31", |seen| reply(&seen.path)).await;
    set_jina_base(Some(&format!("http://{}", jina.addr)));
    let domain = extract_domain(&format!("http://{}", jina.addr));

    let ok = target("ok");
    assert_eq!(
        fetch_via_jina(&ok).await.as_deref(),
        Some(rendered().as_str())
    );
    assert_eq!(
        fetch_via_jina(&ok).await.as_deref(),
        Some(rendered().as_str())
    );
    assert_eq!(hits(&jina, "ok"), 1, "the second call is a memory hit");
    assert!(doc_cache().has(&format!("jina:{ok}")));
    let first = &jina.seen()[0];
    assert_eq!(first.path, format!("/{ok}"));
    assert_eq!(first.header("x-return-format"), Some("markdown"));
    assert_eq!(
        first.header("x-wait-for-selector"),
        Some("main,article,.docs-content,[role=main]")
    );
    assert!(
        first
            .header("x-exclude-selector")
            .is_some_and(|v| v.starts_with("nav,footer,aside"))
    );

    let started = Instant::now();
    assert_eq!(
        fetch_via_jina(&target("rate-once")).await.as_deref(),
        Some(rendered().as_str())
    );
    assert!(
        started.elapsed() >= Duration::from_millis(1400),
        "waits 1500 ms before the retry"
    );
    assert_eq!(hits(&jina, "rate-once"), 2);
    assert!(!is_circuit_open(&domain));

    // Two 503s are two failures; the third failure (a 500) opens the breaker and later calls never connect.
    assert_eq!(circuit_breaker_threshold() as usize, 3);
    assert_eq!(fetch_via_jina(&target("rate-always")).await, None);
    assert_eq!(hits(&jina, "rate-always"), 2);
    assert!(!is_circuit_open(&domain));
    assert_eq!(fetch_via_jina(&target("server-error")).await, None);
    assert_eq!(hits(&jina, "server-error"), 1);
    assert!(is_circuit_open(&domain));
    let before = jina.seen().len();
    assert_eq!(fetch_via_jina(&target("ok-after-open")).await, None);
    assert_eq!(jina.seen().len(), before);
    reset_all_circuits();

    assert_eq!(fetch_via_jina(&target("short")).await, None);
    let garbage = target("garbage");
    assert_eq!(fetch_via_jina(&garbage).await, None);
    assert!(CHALLENGE.len() >= 100);
    let reason = is_garbage_content(CHALLENGE).reason;
    assert_eq!(
        captured_lines(&garbage),
        [format!(
            "[warn] fetchViaJina.garbage_rejected url={garbage} reason={reason}"
        )]
    );
    assert!(!doc_cache().has(&format!("jina:{garbage}")));
    assert!(!is_circuit_open(&domain), "the target was bad, Jina worked");

    let huge = target("huge");
    assert_eq!(fetch_via_jina(&huge).await, None);
    assert_eq!(
        captured_lines(&huge),
        [format!("[warn] fetchViaJina.body_too_large url={huge}")]
    );
    reset_all_circuits();

    let blocked = "http://10.0.0.1/x";
    let before = jina.seen().len();
    assert_eq!(fetch_via_jina(blocked).await, None);
    assert!(captured_lines(blocked)[0].starts_with(&format!(
        "[warn] fetchViaJina.ssrf_blocked url={blocked} error="
    )));
    let missing = target("missing");
    remember_missing(&missing);
    assert_eq!(fetch_via_jina(&missing).await, None);
    assert_eq!(
        jina.seen().len(),
        before,
        "neither a blocked nor a known-missing URL is sent"
    );

    let slow = target("slow-ok");
    let calls = (0..4).map(|_| fetch_via_jina(&slow));
    let results = futures::future::join_all(calls).await;
    assert!(
        results
            .iter()
            .all(|r| r.as_deref() == Some(rendered().as_str()))
    );
    assert_eq!(hits(&jina, "slow-ok"), 1);
    set_jina_base(None);
}
