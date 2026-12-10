//! `src/services/deep-fetch-pages.ts`: fetching a topic's pages in parallel and assembling them into one text.
//! The fetching half (`net.rs`) needs the markdown converter; the rest does not.

mod assemble;
#[cfg(feature = "utils")]
mod first_hit;
mod net;

pub use assemble::assemble_pages;

#[cfg(feature = "utils")]
pub use net::{fetch_first_successful, fetch_multiple_pages, page_nav_links};

use futures::StreamExt;
use futures::stream::FuturesUnordered;
use std::collections::BTreeMap;
use std::future::Future;
use std::time::Duration;
use tokio::time::{Instant, sleep};

/// How long a fan-out keeps waiting for more pages once the first one landed. Waiting for every page let one
/// slow Jina render (up to 25 s) hold back pages that were ready in under a second.
pub const PAGE_GRACE_MS: u64 = 750;

/// A fetched page and the URL it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub content: String,
    pub url: String,
}

/// `settleWithGrace`: the values of the futures that produced one (`None` is a rejection), in input order,
/// collected until every future settled or `grace_ms` after the first value.
pub async fn settle_with_grace<T, F>(futures: Vec<F>, grace_ms: u64) -> Vec<T>
where
    F: Future<Output = Option<T>>,
{
    let mut pending: FuturesUnordered<_> = futures
        .into_iter()
        .enumerate()
        .map(|(index, fut)| async move { (index, fut.await) })
        .collect();
    let mut values: BTreeMap<usize, T> = BTreeMap::new();
    let grace = Duration::from_millis(grace_ms);
    let timer = sleep(grace);
    tokio::pin!(timer);
    let mut armed = false;
    loop {
        let next = if armed {
            tokio::select! {
                next = pending.next() => Some(next),
                () = &mut timer => None,
            }
        } else {
            Some(pending.next().await)
        };
        match next {
            None | Some(None) => break,
            Some(Some((index, Some(value)))) => {
                values.insert(index, value);
                if !armed {
                    timer.as_mut().reset(Instant::now() + grace);
                    armed = true;
                }
            }
            Some(Some((_, None))) => {}
        }
    }
    values.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn settle_keeps_input_order_and_stops_a_grace_after_the_first_value() {
        let fast = |ms: u64, v: Option<u32>| async move {
            sleep(Duration::from_millis(ms)).await;
            v
        };
        let all = settle_with_grace(
            vec![fast(40, Some(1)), fast(5, None), fast(10, Some(3))],
            500,
        )
        .await;
        assert_eq!(all, [1, 3]);
        let started = std::time::Instant::now();
        let cut = settle_with_grace(vec![fast(5, Some(1)), fast(2_000, Some(2))], 60).await;
        assert_eq!(cut, [1]);
        assert!(started.elapsed() < Duration::from_millis(1_000));
        assert!(
            settle_with_grace(Vec::<std::future::Ready<Option<u8>>>::new(), 10)
                .await
                .is_empty()
        );
    }
}
