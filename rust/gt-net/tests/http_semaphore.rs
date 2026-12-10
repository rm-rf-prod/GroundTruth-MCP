//! The fetch semaphore and the per-host bulkheads: limits, FIFO order, cancellation while queued.

use gt_net::call_signal::CallSignal;
use gt_net::constants::max_concurrent_fetches;
use gt_net::error::AbortReason;
use gt_net::http::semaphore::{FetchSemaphore, fetch_semaphore, host_semaphore};
use std::sync::{Arc, Mutex};
use std::time::Duration;

async fn until_pending(sem: &FetchSemaphore, want: usize) {
    for _ in 0..500 {
        if sem.pending() == want {
            return;
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    panic!("pending never reached {want}, it is {}", sem.pending());
}

#[tokio::test]
async fn caps_concurrency_and_serves_waiters_in_order() {
    let sem = FetchSemaphore::new(2);
    let first = sem.acquire(None).await.expect("slot");
    let second = sem.acquire(None).await.expect("slot");
    assert_eq!((sem.running(), sem.pending()), (2, 0));
    let order = Arc::new(Mutex::new(Vec::new()));
    let mut waiters = Vec::new();
    for n in 0..3 {
        let (waiting, order) = (Arc::clone(&sem), Arc::clone(&order));
        waiters.push(tokio::spawn(async move {
            let permit = waiting.acquire(None).await.expect("slot");
            order.lock().expect("order").push(n);
            tokio::time::sleep(Duration::from_millis(10)).await;
            drop(permit);
        }));
        until_pending(&sem, n + 1).await;
    }
    assert_eq!((sem.running(), sem.pending()), (2, 3));
    drop(first);
    drop(second);
    for waiter in waiters {
        waiter.await.expect("waiter");
    }
    assert_eq!(*order.lock().expect("order"), vec![0, 1, 2]);
    assert_eq!((sem.running(), sem.pending()), (0, 0));
}

#[tokio::test]
async fn an_aborted_signal_rejects_with_its_reason_even_with_a_free_slot() {
    let sem = FetchSemaphore::new(1);
    let signal = CallSignal::new();
    signal.abort_with(AbortReason::new("TimeoutError", "The operation timed out."));
    let err = sem.acquire(Some(&signal)).await.err().expect("rejected");
    assert_eq!(
        (err.name(), err.message()),
        ("TimeoutError", "The operation timed out.")
    );
    assert_eq!((sem.running(), sem.pending()), (0, 0));
}

#[tokio::test]
async fn a_cancelled_call_leaves_the_line() {
    let sem = FetchSemaphore::new(1);
    let held = sem.acquire(None).await.expect("slot");
    let signal = CallSignal::new();
    let queued = {
        let (sem, signal) = (Arc::clone(&sem), signal.clone());
        tokio::spawn(async move { sem.acquire(Some(&signal)).await.err() })
    };
    let patient = {
        let sem = Arc::clone(&sem);
        tokio::spawn(async move { sem.acquire(None).await.map(|_| ()) })
    };
    until_pending(&sem, 2).await;
    signal.abort();
    let err = queued.await.expect("task").expect("rejected");
    assert!(err.is_abort_error());
    assert_eq!(sem.pending(), 1);
    drop(held);
    patient
        .await
        .expect("task")
        .expect("the next in line got the slot");
    assert_eq!((sem.running(), sem.pending()), (0, 0));
}

#[tokio::test]
async fn a_dropped_acquire_future_keeps_no_slot() {
    let sem = FetchSemaphore::new(1);
    let held = sem.acquire(None).await.expect("slot");
    let gave_up = tokio::time::timeout(Duration::from_millis(30), sem.acquire(None)).await;
    assert!(gave_up.is_err());
    assert_eq!(sem.pending(), 0);
    drop(held);
    assert_eq!(sem.running(), 0);
    let again = tokio::time::timeout(Duration::from_millis(100), sem.acquire(None)).await;
    assert!(again.is_ok_and(|r| r.is_ok()));
}

#[tokio::test]
async fn a_grant_that_lands_with_the_abort_stands() {
    let sem = FetchSemaphore::new(1);
    let held = sem.acquire(None).await.expect("slot");
    let signal = CallSignal::new();
    let mut acquire = Box::pin(sem.acquire(Some(&signal)));
    assert!(futures::poll!(acquire.as_mut()).is_pending());
    drop(held);
    signal.abort();
    let permit = acquire.await.expect("the slot was already granted");
    assert_eq!(sem.running(), 1);
    drop(permit);
    assert_eq!(sem.running(), 0);
}

#[tokio::test]
async fn host_bulkheads_are_per_hostname_and_a_third_of_the_budget() {
    let a = host_semaphore("http://bulkhead-a.test:8080/x").expect("parses");
    let same = host_semaphore("https://bulkhead-a.test/other").expect("parses");
    let other = host_semaphore("http://bulkhead-b.test/x").expect("parses");
    assert!(Arc::ptr_eq(&a, &same) && !Arc::ptr_eq(&a, &other));
    assert!(host_semaphore("not a url").is_none());
    let limit = ((max_concurrent_fetches() / 3.0).floor() as usize).max(2);
    let mut permits = Vec::new();
    for _ in 0..limit {
        permits.push(a.acquire(None).await.expect("slot"));
    }
    let over = tokio::time::timeout(Duration::from_millis(30), a.acquire(None)).await;
    assert!(over.is_err(), "limit {limit} reached");
    assert_eq!(other.running(), 0);
}

#[tokio::test]
async fn the_global_semaphore_is_one_shared_instance() {
    assert!(std::ptr::eq(fetch_semaphore(), fetch_semaphore()));
    let before = fetch_semaphore().running();
    let permit = fetch_semaphore().acquire(None).await.expect("slot");
    assert_eq!(fetch_semaphore().running(), before + 1);
    drop(permit);
}
