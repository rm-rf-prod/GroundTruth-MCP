//! `fetch_with_timeout` deadlines, call-signal aborts and the body size cap.

use gt_net::call_signal::{CallSignal, run_with_call_signal};
use gt_net::error::AbortReason;
use gt_net::http::body::{MAX_RESPONSE_BYTES, read_body_capped};
use gt_net::http::request::fetch_with_timeout;
use gt_net::stub::{Reply, Stub};

const TEXT: &str = "The quick brown fox jumps over the lazy dog, twice over.";

#[tokio::test]
async fn the_deadline_covers_headers_and_body() {
    let stub = Stub::start(|seen| match seen.path.as_str() {
        "/slow-headers" => Reply {
            delay_ms: 2000,
            ..Reply::ok(TEXT)
        },
        _ => Reply {
            drip: Some((4, 150)),
            ..Reply::ok(TEXT)
        },
    })
    .await;
    let err = fetch_with_timeout(&stub.url("/slow-headers"), 250.0, &[])
        .await
        .err()
        .expect("headers");
    assert_eq!(
        (err.name(), err.message()),
        ("AbortError", "This operation was aborted")
    );
    let mut res = fetch_with_timeout(&stub.url("/drip"), 400.0, &[])
        .await
        .expect("headers arrive");
    let err = res.text().await.expect_err("body is cut by the deadline");
    assert!(err.is_abort_error());
}

#[tokio::test]
async fn the_call_signal_aborts_a_running_request() {
    let stub = Stub::start(|_| Reply {
        delay_ms: 3000,
        ..Reply::ok(TEXT)
    })
    .await;
    let signal = CallSignal::new();
    let trigger = signal.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        trigger.abort_with(AbortReason::new("Error", "client cancelled"));
    });
    let url = stub.url("/slow");
    let started = std::time::Instant::now();
    let err = run_with_call_signal(signal, async move {
        fetch_with_timeout(&url, 10_000.0, &[]).await.err()
    })
    .await
    .expect("aborted");
    assert_eq!((err.name(), err.message()), ("Error", "client cancelled"));
    assert!(started.elapsed().as_millis() < 2000);
}

#[tokio::test]
async fn bodies_are_capped_by_declared_and_streamed_size() {
    let big = vec![b'x'; 64];
    let stub = Stub::start(move |seen| match seen.path.as_str() {
        "/chunked" => Reply {
            status: 200,
            body: big.clone(),
            drip: Some((16, 1)),
            ..Reply::default()
        }
        .header("Transfer-Encoding", "chunked"),
        "/bom" => Reply::ok("\u{feff}hello"),
        "/bad-utf8" => Reply {
            status: 200,
            body: vec![b'a', 0xff, b'b'],
            ..Reply::default()
        },
        "/empty" => Reply::status(204),
        _ => Reply {
            body: big.clone(),
            ..Reply::status(200)
        },
    })
    .await;
    let mut declared = fetch_with_timeout(&stub.url("/declared"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(
        read_body_capped(&mut declared, 32).await.expect("read"),
        None
    );
    let mut streamed = fetch_with_timeout(&stub.url("/chunked"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(
        read_body_capped(&mut streamed, 40).await.expect("read"),
        None
    );
    let mut within = fetch_with_timeout(&stub.url("/chunked"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(
        read_body_capped(&mut within, MAX_RESPONSE_BYTES)
            .await
            .expect("read")
            .map(|t| t.len()),
        Some(64)
    );
    let mut bom = fetch_with_timeout(&stub.url("/bom"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(
        read_body_capped(&mut bom, 100)
            .await
            .expect("read")
            .as_deref(),
        Some("\u{feff}hello")
    );
    let mut bom = fetch_with_timeout(&stub.url("/bom"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(bom.text().await.expect("text"), "hello");
    let mut bad = fetch_with_timeout(&stub.url("/bad-utf8"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(
        read_body_capped(&mut bad, 100)
            .await
            .expect("read")
            .as_deref(),
        Some("a\u{fffd}b")
    );
    let mut none = fetch_with_timeout(&stub.url("/empty"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(
        (none.status, none.read_chunk().await.expect("no body")),
        (204, None)
    );
}
