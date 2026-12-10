//! The winner of `fetchFirstSuccessful`'s `Promise.any` race.

use futures::StreamExt;
use futures::stream::FuturesUnordered;

/// How long a hit waits for earlier URLs that are still loading. Observed offline (bp-rs escalateWeakEvidence,
/// nextjs caching): of pages that load at about the same time the original settled on the earlier URL, while
/// Rust converts pages in parallel and they can finish out of order.
const TIE_GRACE: std::time::Duration = std::time::Duration::from_millis(50);

/// The hit `Promise.any` would settle with, from `(input index, result)` futures: the first hit, or an earlier
/// URL's hit that lands within TIE_GRACE after it.
pub(super) async fn first_hit<T, F: Future<Output = (usize, Option<T>)>>(
    mut pending: FuturesUnordered<F>,
) -> Option<T> {
    let mut done = vec![false; pending.len()];
    let mut best: Option<(usize, T)> = None;
    let mut deadline = None;
    loop {
        let next = match deadline {
            None => pending.next().await,
            Some(at) => match tokio::time::timeout_at(at, pending.next()).await {
                Ok(next) => next,
                Err(_) => break,
            },
        };
        let Some((index, hit)) = next else { break };
        done[index] = true;
        if let Some(found) = hit
            && best.as_ref().is_none_or(|(b, _)| index < *b)
        {
            best = Some((index, found));
            deadline.get_or_insert_with(|| tokio::time::Instant::now() + TIE_GRACE);
        }
        if best
            .as_ref()
            .is_some_and(|(b, _)| done[..*b].iter().all(|d| *d))
        {
            break;
        }
    }
    best.map(|(_, found)| found)
}

#[cfg(test)]
mod tests {
    use super::first_hit;
    use futures::stream::FuturesUnordered;
    use std::time::{Duration, Instant};

    async fn after(
        ms: u64,
        index: usize,
        hit: Option<&'static str>,
    ) -> (usize, Option<&'static str>) {
        tokio::time::sleep(Duration::from_millis(ms)).await;
        (index, hit)
    }

    #[tokio::test]
    async fn an_earlier_url_landing_just_after_the_first_hit_wins() {
        let pending: FuturesUnordered<_> = [
            after(0, 2, Some("c")),
            after(0, 1, None),
            after(5, 0, Some("a")),
        ]
        .into_iter()
        .collect();
        assert_eq!(first_hit(pending).await, Some("a"));
    }

    #[tokio::test]
    async fn a_slow_earlier_url_does_not_hold_the_hit_back() {
        let started = Instant::now();
        let pending: FuturesUnordered<_> = [after(3000, 0, Some("a")), after(0, 1, Some("b"))]
            .into_iter()
            .collect();
        assert_eq!(first_hit(pending).await, Some("b"));
        assert!(started.elapsed() < Duration::from_millis(1500));
        let misses: FuturesUnordered<_> =
            [after(0, 0, None), after(0, 1, None)].into_iter().collect();
        assert_eq!(first_hit(misses).await, None);
    }
}
