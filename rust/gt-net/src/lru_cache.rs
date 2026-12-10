//! `src/services/lru-cache.ts`: an insertion-ordered LRU with an entry cap and a budget over the summed
//! length (UTF-16 units) of string values, serving expired entries within a stale window.

use crate::clock::now_ms;
use crate::constants::{cache_ttl_ms, swr_stale_ttl_ms};
use crate::types::{CacheEntry, LibraryMatch, LlmsProbe};
use indexmap::IndexMap;
use std::sync::{Mutex, PoisonError};

/// What a value counts against the character budget: its `.length` when it is a string, else 0.
pub trait JsLen {
    fn js_len(&self) -> usize {
        0
    }
}

impl JsLen for String {
    fn js_len(&self) -> usize {
        self.encode_utf16().count()
    }
}

impl JsLen for LibraryMatch {}
impl JsLen for LlmsProbe {}

/// A hit: the value and the epoch millisecond it expires at (`RevalidatingRead.onHit`).
#[derive(Debug, Clone, PartialEq)]
pub struct Hit<T> {
    pub data: T,
    pub expires_at: f64,
}

#[derive(Debug)]
pub struct LruCache<T> {
    store: IndexMap<String, CacheEntry<T>>,
    max_size: usize,
    max_chars: usize,
    chars: usize,
}

impl<T: Clone + JsLen> LruCache<T> {
    pub fn new(max_size: usize, max_chars: usize) -> Self {
        LruCache {
            store: IndexMap::new(),
            max_size,
            max_chars,
            chars: 0,
        }
    }

    /// `get`: an entry older than its expiry plus `max_stale_ms` is dropped; a hit becomes the newest.
    pub fn get_at(&mut self, key: &str, now: f64, max_stale_ms: f64) -> Option<Hit<T>> {
        let expires_at = self.store.get(key)?.expires_at;
        if now > expires_at + max_stale_ms {
            self.evict(key);
            return None;
        }
        let entry = self.store.shift_remove(key)?;
        let hit = Hit {
            data: entry.data.clone(),
            expires_at: entry.expires_at,
        };
        self.store.insert(key.to_string(), entry);
        Some(hit)
    }

    /// `set`: replaces the key, then drops the oldest entries until count and budget fit.
    pub fn set_at(&mut self, key: &str, data: T, ttl_ms: f64, now: f64) {
        self.evict(key);
        let size = data.js_len();
        if size > self.max_chars {
            return;
        }
        while !(self.store.len() < self.max_size && self.chars + size <= self.max_chars) {
            let Some(oldest) = self.store.keys().next().cloned() else {
                break;
            };
            self.evict(&oldest);
        }
        self.store.insert(
            key.to_string(),
            CacheEntry {
                data,
                expires_at: now + ttl_ms,
            },
        );
        self.chars += size;
    }

    pub fn clear(&mut self) {
        self.store.clear();
        self.chars = 0;
    }

    pub fn size(&self) -> usize {
        self.store.len()
    }

    fn evict(&mut self, key: &str) {
        if let Some(entry) = self.store.shift_remove(key) {
            self.chars -= entry.data.js_len();
        }
    }
}

/// A process-wide cache: `LRUCache` behind a lock, with the original's default TTL and stale window.
#[derive(Debug)]
pub struct SharedLru<T>(Mutex<LruCache<T>>);

impl<T: Clone + JsLen> SharedLru<T> {
    pub fn new(max_size: usize, max_chars: usize) -> Self {
        SharedLru(Mutex::new(LruCache::new(max_size, max_chars)))
    }

    fn cache(&self) -> std::sync::MutexGuard<'_, LruCache<T>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn get(&self, key: &str) -> Option<T> {
        self.get_revalidating(key, swr_stale_ttl_ms())
            .map(|hit| hit.data)
    }

    /// `get(key, { maxStaleMs, onHit })`: the value and its expiry.
    pub fn get_revalidating(&self, key: &str, max_stale_ms: f64) -> Option<Hit<T>> {
        self.cache().get_at(key, now_ms(), max_stale_ms)
    }

    /// `set(key, data)` with the default TTL (GT_CACHE_TTL_MS).
    pub fn set(&self, key: &str, data: T) {
        self.set_ttl(key, data, cache_ttl_ms());
    }

    pub fn set_ttl(&self, key: &str, data: T, ttl_ms: f64) {
        self.cache().set_at(key, data, ttl_ms, now_ms());
    }

    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn clear(&self) {
        self.cache().clear();
    }

    pub fn size(&self) -> usize {
        self.cache().size()
    }
}
