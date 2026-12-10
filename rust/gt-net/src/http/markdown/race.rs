//! The hedged race of `fetchAsMarkdownRace`.

use super::{Direct, JINA_HEDGE_MS, fetch_direct, fetch_jina, full_direct, hedge};
use crate::call_signal::{current_call_signal, run_with_call_signal};
use futures::FutureExt;
use futures::future::{BoxFuture, Shared};
use std::future::Future;
use tokio::task::JoinHandle;

fn spawn_scoped<T: Send + 'static>(fut: impl Future<Output = T> + Send + 'static) -> JoinHandle<T> {
    match current_call_signal() {
        Some(signal) => tokio::spawn(run_with_call_signal(signal, fut)),
        None => tokio::spawn(fut),
    }
}

pub(super) async fn race(url: String) -> Option<String> {
    let task = spawn_scoped({
        let url = url.clone();
        async move { fetch_direct(&url, 0).await }
    });
    let direct: Shared<BoxFuture<'static, Direct>> =
        async move { task.await.unwrap_or(None) }.boxed().shared();
    let full: Shared<BoxFuture<'static, Option<String>>> = {
        let direct = direct.clone();
        async move { full_direct(&direct.await) }.boxed().shared()
    };
    let mut jina = spawn_scoped({
        let (full, url) = (full.clone(), url);
        async move {
            if hedge(full, JINA_HEDGE_MS).await {
                None
            } else {
                fetch_jina(&url).await
            }
        }
    });
    let mut full_wait = full;
    let (mut full_done, mut jina_done) = (false, false);
    let winner = loop {
        if full_done && jina_done {
            break None;
        }
        tokio::select! {
            md = &mut full_wait, if !full_done => {
                if md.is_some() {
                    break md;
                }
                full_done = true;
            }
            md = &mut jina, if !jina_done => {
                if let Ok(Some(md)) = md {
                    break Some(md);
                }
                jina_done = true;
            }
        }
    };
    match winner {
        Some(md) => Some(md),
        None => direct.await.map(|d| d.md),
    }
}
