//! `prune`: orphaned temp files and the oldest entries over the cap.

use super::DiskCache;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// A `.tmp` file older than this was orphaned by a killed process.
const ORPHAN_TMP_AGE_MS: f64 = 10.0 * 60.0 * 1000.0;

impl DiskCache {
    /// `prune(maxEntries)`: removes orphaned temp files and, over the cap, the oldest entries.
    pub async fn prune(&self, max_entries: usize) -> usize {
        if !self.ensure_dir().await {
            return 0;
        }
        let Ok(mut dir) = tokio::fs::read_dir(&self.0.dir).await else {
            return 0;
        };
        let (mut tmp_files, mut json_files) = (Vec::new(), Vec::new());
        while let Ok(Some(entry)) = dir.next_entry().await {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".tmp") {
                tmp_files.push(entry.path());
            } else if name.ends_with(".json") {
                json_files.push(entry.path());
            }
        }
        let mut removed = remove_orphaned_tmp(&tmp_files).await;
        if json_files.len() <= max_entries {
            return removed;
        }
        let mut dated = Vec::new();
        for path in json_files {
            if let Ok(modified) = tokio::fs::metadata(&path).await.and_then(|m| m.modified()) {
                dated.push((modified, path));
            }
        }
        dated.sort_by_key(|(modified, _)| *modified);
        let excess = dated.len().saturating_sub(max_entries);
        for (_, path) in dated.into_iter().take(excess) {
            let _ = tokio::fs::remove_file(path).await;
            removed += 1;
        }
        removed
    }
}

async fn remove_orphaned_tmp(files: &[PathBuf]) -> usize {
    let cutoff = SystemTime::now() - Duration::from_millis(ORPHAN_TMP_AGE_MS as u64);
    let mut removed = 0;
    for path in files {
        let Ok(modified) = tokio::fs::metadata(path).await.and_then(|m| m.modified()) else {
            continue;
        };
        if modified >= cutoff {
            continue;
        }
        if tokio::fs::remove_file(path).await.is_ok() {
            removed += 1;
        }
    }
    removed
}
