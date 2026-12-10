//! Port of `src/cli/flush.ts`: the CLI exits right after the command, so disk-cache writes in flight are awaited.

use std::sync::Mutex;
use std::time::Duration;

use gt_net::cache::disk_doc_cache;
use gt_net::disk_cache::DiskCache;
use tokio::task::JoinHandle;

static PRUNING: Mutex<Option<JoinHandle<usize>>> = Mutex::new(None);

/// Trim the disk cache alongside the command; `flush_disk_writes` lets it finish within the same cap.
pub fn prune_in_background() {
    let handle = tokio::spawn(async { disk_doc_cache().prune(1000).await });
    if let Ok(mut slot) = PRUNING.lock() {
        *slot = Some(handle);
    }
}

/// Wait for in-flight disk-cache writes and the prune, at most `cap` so a stuck disk cannot hang the CLI.
pub async fn flush_disk_writes(cap: Duration) {
    let pruning = PRUNING.lock().ok().and_then(|mut s| s.take());
    let all = async {
        DiskCache::flush().await;
        if let Some(p) = pruning {
            let _ = p.await;
        }
    };
    let _ = tokio::time::timeout(cap, all).await;
}
