//! `with_tool_timeout`: the caller stops waiting at the deadline, the work does not stop.

use gt_net::call_signal::{CallSignal, current_call_signal, run_with_call_signal};
use gt_net::guard::with_tool_timeout;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[tokio::test]
async fn work_that_finishes_in_time_returns_its_value() {
    assert_eq!(with_tool_timeout(|| async { 7 }, 0, Some(1000.0)).await, 7);
    assert_eq!(
        with_tool_timeout(|| async { "ok" }, "late", None).await,
        "ok"
    );
}

#[tokio::test]
async fn a_late_answer_yields_the_fallback_while_the_work_runs_on() {
    let done = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&done);
    let started = Instant::now();
    let value = with_tool_timeout(
        move || async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            flag.store(true, Ordering::SeqCst);
            "finished"
        },
        "fallback",
        Some(50.0),
    )
    .await;
    assert_eq!(value, "fallback");
    assert!(started.elapsed() < Duration::from_millis(250));
    assert!(!done.load(Ordering::SeqCst));
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(done.load(Ordering::SeqCst), "the work was not cancelled");
}

#[tokio::test]
async fn the_work_sees_the_calls_abort_signal() {
    assert!(
        with_tool_timeout(
            || async { current_call_signal().is_none() },
            false,
            Some(1000.0)
        )
        .await
    );
    let signal = CallSignal::new();
    let inside = run_with_call_signal(signal.clone(), async {
        with_tool_timeout(
            || async { current_call_signal().is_some_and(|s| !s.is_aborted()) },
            false,
            Some(1000.0),
        )
        .await
    })
    .await;
    assert!(inside);
}

#[tokio::test]
async fn work_that_panics_answers_the_fallback() {
    let value = with_tool_timeout(
        || async {
            panic!("tool failed");
            #[expect(unreachable_code, reason = "gives the async block its output type")]
            1
        },
        -1,
        Some(1000.0),
    )
    .await;
    assert_eq!(value, -1);
}
