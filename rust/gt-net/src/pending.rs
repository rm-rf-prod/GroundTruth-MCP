//! Counts the writes in flight so a short-lived process can wait for them before it exits.

use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::Notify;

static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
static IDLE: Notify = Notify::const_new();

/// Holds one write in flight until dropped.
#[derive(Debug)]
pub struct PendingGuard;

impl PendingGuard {
    pub fn new() -> Self {
        IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
        PendingGuard
    }
}

impl Default for PendingGuard {
    fn default() -> Self {
        PendingGuard::new()
    }
}

impl Drop for PendingGuard {
    fn drop(&mut self) {
        IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
        IDLE.notify_waiters();
    }
}

/// Resolves once no write is in flight.
pub async fn wait_idle() {
    loop {
        let notified = IDLE.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if IN_FLIGHT.load(Ordering::SeqCst) == 0 {
            return;
        }
        notified.await;
    }
}
