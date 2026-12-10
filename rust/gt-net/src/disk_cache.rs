//! `src/services/disk-cache.ts`: the persistent cache that survives across runs. Keys are SHA-256
//! hashed into `<hash>.json` files holding `{"data", "expiresAt"}`; writes are atomic and serialized per key.

use crate::clock::now_ms;
use crate::constants::{cache_ttl_ms, swr_stale_ttl_ms};
use crate::logger::{LogEntry, log};
use crate::lru_cache::Hit;
use crate::pending::PendingGuard;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

mod files;
mod prune;

#[derive(Debug)]
struct Inner {
    dir: PathBuf,
    initialized: AtomicBool,
    refused: AtomicBool,
    locks: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

#[derive(Debug, Clone)]
pub struct DiskCache(Arc<Inner>);

/// The hex SHA-256 of a cache key's UTF-8 bytes.
pub fn key_hash(key: &str) -> String {
    Sha256::digest(key.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The `data` and `expiresAt` of an entry file, `None` when it is not a conforming entry.
pub fn read_entry(content: &str) -> Option<(String, f64)> {
    let parsed = gt_core::json_js::parse(content)?;
    let object = parsed.as_object()?;
    let data = object.get("data")?.as_str()?.to_string();
    Some((data, gt_core::js::as_number(object.get("expiresAt")?)?))
}

impl DiskCache {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        DiskCache(Arc::new(Inner {
            dir: dir.into(),
            initialized: AtomicBool::new(false),
            refused: AtomicBool::new(false),
            locks: Mutex::new(HashMap::new()),
        }))
    }

    pub fn dir(&self) -> &std::path::Path {
        &self.0.dir
    }

    /// `keyToPath`.
    pub fn key_to_path(&self, key: &str) -> PathBuf {
        self.0.dir.join(format!("{}.json", key_hash(key)))
    }

    async fn ensure_dir(&self) -> bool {
        if self.0.initialized.load(Ordering::SeqCst) {
            return true;
        }
        if self.0.refused.load(Ordering::SeqCst) {
            return false;
        }
        if !files::own_dir(&self.0.dir).await {
            // Refused once for the run: no retry, no warning on every cache call.
            if !self.0.refused.swap(true, Ordering::SeqCst) {
                log(LogEntry::warn("DiskCache.dir.refused")
                    .field("dir", self.0.dir.display().to_string()));
            }
            return false;
        }
        self.0.initialized.store(true, Ordering::SeqCst);
        true
    }

    /// `get(key)` with the default stale window (GT_SWR_STALE_TTL_MS).
    pub async fn get(&self, key: &str) -> Option<String> {
        self.get_revalidating(key, swr_stale_ttl_ms())
            .await
            .map(|hit| hit.data)
    }

    /// `get(key, { maxStaleMs, onHit })`. A corrupt or too old entry is removed on the spot.
    pub async fn get_revalidating(&self, key: &str, max_stale_ms: f64) -> Option<Hit<String>> {
        if !self.ensure_dir().await {
            return None;
        }
        self.read_path(&self.key_to_path(key), max_stale_ms).await
    }

    /// The read half of `get` on one entry file: a corrupt or too old entry is removed.
    pub async fn read_path(
        &self,
        path: &std::path::Path,
        max_stale_ms: f64,
    ) -> Option<Hit<String>> {
        let bytes = files::read_capped(path).await?;
        let content = String::from_utf8_lossy(&bytes);
        if let Some((data, expires_at)) = read_entry(&content)
            && now_ms() <= expires_at + max_stale_ms
        {
            return Some(Hit { data, expires_at });
        }
        let _ = tokio::fs::remove_file(path).await;
        None
    }

    /// `set`: resolves when the write is done (or failed: a failure is logged, never raised).
    pub async fn set(&self, key: &str, data: String, ttl_ms: f64) {
        let _pending = PendingGuard::new();
        if !self.ensure_dir().await {
            return;
        }
        let lock = {
            let mut locks = self.0.locks.lock().unwrap_or_else(PoisonError::into_inner);
            Arc::clone(locks.entry(key.to_string()).or_default())
        };
        {
            let _held = lock.lock().await;
            self.atomic_write(key, &data, ttl_ms).await;
        }
        let mut locks = self.0.locks.lock().unwrap_or_else(PoisonError::into_inner);
        if Arc::strong_count(&lock) == 2 {
            locks.remove(key);
        }
    }

    /// `void diskDocCache.set(...)`: starts the write on the runtime and returns at once.
    pub fn set_detached(&self, key: &str, data: String, ttl_ms: f64) {
        let (cache, key) = (self.clone(), key.to_string());
        let pending = PendingGuard::new();
        tokio::spawn(async move {
            cache.set(&key, data, ttl_ms).await;
            drop(pending);
        });
    }

    /// `set` with the default TTL (GT_CACHE_TTL_MS).
    pub async fn set_default(&self, key: &str, data: String) {
        self.set(key, data, cache_ttl_ms()).await;
    }

    /// Waits for every write in flight on any instance, including those started meanwhile.
    pub async fn flush() {
        crate::pending::wait_idle().await;
    }

    async fn atomic_write(&self, key: &str, data: &str, ttl_ms: f64) {
        let path = self.key_to_path(key);
        let mut suffix = [0u8; 6];
        if let Err(err) = getrandom::fill(&mut suffix) {
            log(LogEntry::warn("DiskCache.atomicWrite.failed").field("error", err.to_string()));
            return;
        }
        let suffix: String = suffix.iter().map(|b| format!("{b:02x}")).collect();
        let tmp = PathBuf::from(format!("{}.{suffix}.tmp", path.display()));
        let text =
            crate::json_out::stringify(&json!({ "data": data, "expiresAt": now_ms() + ttl_ms }));
        let written = match files::write_new(&tmp, &text).await {
            Ok(()) => tokio::fs::rename(&tmp, &path).await,
            Err(err) => Err(err),
        };
        if let Err(err) = written {
            log(LogEntry::warn("DiskCache.atomicWrite.failed").field("error", err.to_string()));
            let _ = tokio::fs::remove_file(&tmp).await;
        }
    }

    /// `has`: a readable entry within the default stale window; nothing is removed.
    pub async fn has(&self, key: &str) -> bool {
        if !self.ensure_dir().await {
            return false;
        }
        let Some(bytes) = files::read_capped(&self.key_to_path(key)).await else {
            return false;
        };
        let content = String::from_utf8_lossy(&bytes);
        let Some(parsed) = gt_core::json_js::parse(&content) else {
            return false;
        };
        let expires = parsed
            .as_object()
            .and_then(|o| o.get("expiresAt"))
            .and_then(gt_core::js::as_number);
        expires.is_some_and(|e| now_ms() <= e + swr_stale_ttl_ms())
    }
}
