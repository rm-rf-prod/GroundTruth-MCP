//! `read_cached` and `read_through`: memory then disk, stale entries served while they refresh, one flight per key.

use gt_net::cache::{disk_doc_cache, doc_cache};
use gt_net::constants::set_disk_cache_dir_for_tests;
use gt_net::http::swr::{read_cached, read_through};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const DAY_MS: f64 = 86_400_000.0;

fn setup() {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(set_disk_cache_dir_for_tests(
            dir.path().to_str().expect("utf-8 path")
        ));
        dir
    });
}

fn counter() -> (
    Arc<AtomicUsize>,
    impl FnOnce() -> std::future::Ready<()> + Send + 'static,
) {
    let runs = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&runs);
    (runs, move || {
        seen.fetch_add(1, Ordering::SeqCst);
        std::future::ready(())
    })
}

/// Waits up to 10 s: the refresh runs on another task, which a loaded machine can start late.
async fn until(runs: &AtomicUsize, want: usize) {
    for _ in 0..1000 {
        if runs.load(Ordering::SeqCst) >= want {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn a_fresh_entry_is_returned_without_a_refresh() {
    setup();
    doc_cache().set_ttl("swr:fresh", "v1".into(), 60_000.0);
    let (runs, refresh) = counter();
    assert_eq!(
        read_cached("swr:fresh", refresh).await.as_deref(),
        Some("v1")
    );
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(runs.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_expired_entry_is_served_while_it_refreshes_once() {
    setup();
    doc_cache().set_ttl("swr:stale", "v2".into(), -1000.0);
    let (runs, refresh) = counter();
    assert_eq!(
        read_cached("swr:stale", refresh).await.as_deref(),
        Some("v2")
    );
    until(&runs, 1).await;
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn an_entry_beyond_the_stale_window_is_a_miss() {
    setup();
    doc_cache().set_ttl("swr:ancient", "v3".into(), -30.0 * DAY_MS);
    let (runs, refresh) = counter();
    assert_eq!(read_cached("swr:ancient", refresh).await, None);
    assert_eq!(read_cached("swr:never-stored", || async {}).await, None);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(runs.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_disk_hit_is_promoted_with_its_own_expiry() {
    setup();
    disk_doc_cache()
        .set("swr:disk", "d1".into(), 60_000.0)
        .await;
    assert!(!doc_cache().has("swr:disk"));
    let (runs, refresh) = counter();
    assert_eq!(
        read_cached("swr:disk", refresh).await.as_deref(),
        Some("d1")
    );
    let on_disk = disk_doc_cache()
        .get_revalidating("swr:disk", 0.0)
        .await
        .expect("disk entry");
    let in_memory = doc_cache()
        .get_revalidating("swr:disk", 0.0)
        .expect("promoted");
    assert_eq!(in_memory.data, "d1");
    assert!((in_memory.expires_at - on_disk.expires_at).abs() < 50.0);
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert_eq!(runs.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_expired_disk_entry_refreshes_too() {
    setup();
    disk_doc_cache()
        .set("swr:disk-stale", "d2".into(), -1000.0)
        .await;
    let (runs, refresh) = counter();
    assert_eq!(
        read_cached("swr:disk-stale", refresh).await.as_deref(),
        Some("d2")
    );
    until(&runs, 1).await;
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn read_through_runs_one_fetch_for_concurrent_callers_and_stores_its_value() {
    setup();
    let (fetches, stored) = (
        Arc::new(AtomicUsize::new(0)),
        Arc::new(Mutex::new(Vec::new())),
    );
    let call = || {
        let (fetches, stored) = (Arc::clone(&fetches), Arc::clone(&stored));
        read_through(
            "swr:through",
            move || {
                let fetches = Arc::clone(&fetches);
                async move {
                    fetches.fetch_add(1, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(60)).await;
                    Some("fresh".to_string())
                }
            },
            move |text| stored.lock().expect("stored").push(text.to_string()),
        )
    };
    let results = futures::future::join_all((0..4).map(|_| call())).await;
    assert!(results.iter().all(|r| r.as_deref() == Some("fresh")));
    assert_eq!(fetches.load(Ordering::SeqCst), 1);
    assert_eq!(*stored.lock().expect("stored"), vec!["fresh".to_string()]);
}

#[tokio::test]
async fn read_through_stores_neither_empty_nor_missing_values() {
    setup();
    let stored = Arc::new(AtomicUsize::new(0));
    for (key, value) in [("swr:empty", Some(String::new())), ("swr:none", None)] {
        let counted = Arc::clone(&stored);
        let got = read_through(
            key,
            move || {
                let value = value.clone();
                async move { value }
            },
            move |_| {
                counted.fetch_add(1, Ordering::SeqCst);
            },
        )
        .await;
        assert_eq!(got.is_some(), key == "swr:empty");
    }
    assert_eq!(stored.load(Ordering::SeqCst), 0);
}
