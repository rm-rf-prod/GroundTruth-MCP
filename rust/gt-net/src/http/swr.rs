//! `src/services/http/swr.ts`: stale-while-revalidate reads of a cached doc.

use super::request::in_flight_requests;
use super::single_flight::single_flight;
use crate::cache::{disk_doc_cache, doc_cache};
use crate::clock::now_ms;
use crate::constants::stale_revalidate_max_ms;
use std::future::Future;
use std::sync::Arc;

/// Memory first, then disk. A disk hit is promoted to memory with the entry's own expiry, not a fresh TTL.
/// An expired entry up to STALE_REVALIDATE_MAX_MS old is returned at once while `refresh` replaces it in the
/// background; `refresh` must be single-flight per key and write the cache itself.
pub async fn read_cached<F, Fut>(key: &str, refresh: F) -> Option<String>
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future + Send + 'static,
{
    let max_stale = stale_revalidate_max_ms();
    let hit = match doc_cache().get_revalidating(key, max_stale) {
        Some(hit) => hit,
        None => {
            let hit = disk_doc_cache().get_revalidating(key, max_stale).await?;
            doc_cache().set_ttl(key, hit.data.clone(), hit.expires_at - now_ms());
            hit
        }
    };
    if hit.expires_at < now_ms() {
        // Detached: the refresh outlives this call, so its cancellation must not cut it short.
        tokio::spawn(async move {
            let _ = refresh().await;
        });
    }
    Some(hit.data)
}

type Parts<F, S> = Arc<(F, S, String)>;

async fn run_flight<F, Fut, S>(parts: Parts<F, S>) -> Option<String>
where
    F: Fn() -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Option<String>> + Send + 'static,
    S: Fn(&str) + Send + Sync + 'static,
{
    let key = parts.2.clone();
    single_flight(in_flight_requests(), &key, move || async move {
        let value = (parts.0)().await;
        if let Some(text) = value.as_deref().filter(|t| !t.is_empty()) {
            (parts.1)(text);
        }
        value
    })
    .await
}

/// `readCached`, else `fetch_fresh`: single-flight per key, also as the stale entry's background refresh.
/// A non-empty value it returns is persisted by `store`.
pub async fn read_through<F, Fut, S>(key: &str, fetch_fresh: F, store: S) -> Option<String>
where
    F: Fn() -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Option<String>> + Send + 'static,
    S: Fn(&str) + Send + Sync + 'static,
{
    let parts = Arc::new((fetch_fresh, store, key.to_string()));
    let refresher = Arc::clone(&parts);
    match read_cached(key, move || run_flight(refresher)).await {
        Some(data) => Some(data),
        None => run_flight(parts).await,
    }
}
