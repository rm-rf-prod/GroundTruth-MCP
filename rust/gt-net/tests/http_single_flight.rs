//! `single_flight`: one task per key, joined by concurrent callers, immune to a caller giving up.

use gt_net::http::single_flight::{FlightMap, single_flight};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

type Map = FlightMap<Option<String>>;

fn leak() -> &'static Map {
    Box::leak(Box::new(Map::new()))
}

async fn slow(runs: &'static AtomicUsize, value: &'static str, ms: u64) -> Option<String> {
    runs.fetch_add(1, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(ms)).await;
    Some(value.to_string())
}

#[tokio::test]
async fn concurrent_callers_share_one_run() {
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let map = leak();
    let calls = (0..5).map(|_| single_flight(map, "k", || slow(&RUNS, "v", 60)));
    let results = futures::future::join_all(calls).await;
    assert!(results.iter().all(|r| r.as_deref() == Some("v")));
    assert_eq!(RUNS.load(Ordering::SeqCst), 1);
    assert!(map.is_empty());
    assert_eq!(
        single_flight(map, "k", || slow(&RUNS, "w", 1))
            .await
            .as_deref(),
        Some("w")
    );
    assert_eq!(RUNS.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn keys_run_apart() {
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let map = leak();
    let (a, b) = tokio::join!(
        single_flight(map, "a", || slow(&RUNS, "A", 20)),
        single_flight(map, "b", || slow(&RUNS, "B", 20)),
    );
    assert_eq!((a.as_deref(), b.as_deref()), (Some("A"), Some("B")));
    assert_eq!(RUNS.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_caller_giving_up_does_not_cancel_the_task_for_the_others() {
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    static DONE: AtomicUsize = AtomicUsize::new(0);
    let map = leak();
    let work = || async {
        let value = slow(&RUNS, "kept", 100).await;
        DONE.fetch_add(1, Ordering::SeqCst);
        value
    };
    let first =
        tokio::time::timeout(Duration::from_millis(20), single_flight(map, "k", work)).await;
    assert!(first.is_err(), "the first caller gave up");
    assert_eq!(single_flight(map, "k", work).await.as_deref(), Some("kept"));
    assert_eq!(
        (RUNS.load(Ordering::SeqCst), DONE.load(Ordering::SeqCst)),
        (1, 1)
    );
}

#[tokio::test]
async fn an_abandoned_flight_still_finishes_and_leaves_the_map() {
    static DONE: AtomicUsize = AtomicUsize::new(0);
    static MAP: LazyLock<Map> = LazyLock::new(Map::new);
    let abandoned = tokio::time::timeout(
        Duration::from_millis(10),
        single_flight(&MAP, "k", || async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            DONE.fetch_add(1, Ordering::SeqCst);
            Some("late".to_string())
        }),
    )
    .await;
    assert!(abandoned.is_err() && MAP.len() == 1);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(DONE.load(Ordering::SeqCst), 1);
    assert!(MAP.is_empty());
}

#[tokio::test]
async fn a_panicking_task_answers_nothing_and_frees_its_key() {
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let map = leak();
    let (a, b) = tokio::join!(
        single_flight(map, "k", || async {
            RUNS.fetch_add(1, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(10)).await;
            panic!("task failed");
            #[expect(unreachable_code, reason = "gives the async block its output type")]
            None::<String>
        }),
        single_flight(map, "k", || slow(&RUNS, "never", 1)),
    );
    assert_eq!((a, b), (None, None));
    assert!(map.is_empty());
    assert_eq!(
        single_flight(map, "k", || slow(&RUNS, "again", 1))
            .await
            .as_deref(),
        Some("again")
    );
    assert_eq!(RUNS.load(Ordering::SeqCst), 2);
}
