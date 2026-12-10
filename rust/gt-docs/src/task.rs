//! Detached tasks that keep the tool call's abort scope, as an unawaited promise does in the original.

use gt_net::call_signal::{current_call_signal, run_with_call_signal};
use std::future::Future;
use tokio::task::JoinHandle;

/// Spawns `fut` under the current call's signal (if any). Dropping the handle leaves the task running, which
/// is what a promise nobody awaits does: the work still fills the caches.
pub fn spawn_scoped<T: Send + 'static>(
    fut: impl Future<Output = T> + Send + 'static,
) -> JoinHandle<T> {
    match current_call_signal() {
        Some(signal) => tokio::spawn(run_with_call_signal(signal, fut)),
        None => tokio::spawn(fut),
    }
}
