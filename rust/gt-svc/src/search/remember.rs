//! `src/services/search/remember.ts`: a search engine's URL list memoised in memory.

use gt_net::cache::doc_cache;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::future::Future;

/// Memoise a search engine's list for `ttl_ms`. Empty answers are not remembered: they may be an outage, and a
/// repeat should try again. An unreadable entry is searched again.
pub async fn remembered<T, F, Fut>(key: &str, ttl_ms: f64, search: F) -> Vec<T>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> Fut,
    Fut: Future<Output = Vec<T>>,
{
    if let Some(cached) = doc_cache().get(key)
        && let Ok(found) = serde_json::from_str::<Vec<T>>(&cached)
    {
        return found;
    }
    let found = search().await;
    if !found.is_empty()
        && let Ok(text) = serde_json::to_string(&found)
    {
        doc_cache().set_ttl(key, text, ttl_ms);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[tokio::test]
    async fn answers_repeat_from_the_cache_and_empty_ones_do_not() {
        let calls = AtomicUsize::new(0);
        let run = |key: &'static str, answer: Vec<String>| {
            let calls = &calls;
            async move {
                remembered(key, 60_000.0, || async {
                    calls.fetch_add(1, Ordering::SeqCst);
                    answer
                })
                .await
            }
        };
        assert_eq!(run("remember-test-a", vec!["x".into()]).await, ["x"]);
        assert_eq!(run("remember-test-a", vec!["y".into()]).await, ["x"]);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(run("remember-test-b", vec![]).await.is_empty());
        assert_eq!(run("remember-test-b", vec!["z".into()]).await, ["z"]);
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn an_unreadable_entry_is_searched_again() {
        doc_cache().set_ttl("remember-test-c", "not json".into(), 60_000.0);
        let found: Vec<String> = remembered("remember-test-c", 60_000.0, || async { vec!["fresh".to_string()] }).await;
        assert_eq!(found, ["fresh"]);
    }
}
