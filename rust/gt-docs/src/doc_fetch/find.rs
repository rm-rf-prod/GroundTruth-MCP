//! The search half of `src/services/doc-fetch.ts`: the registry's llms files, a GitHub file, or the page raced
//! against a discovered llms file.

use super::{Refresh, filled};
use crate::doc_fetch_sources::{LlmsDocs, fetch_llms_docs, fetch_page};
use crate::github::is_github_host;
use crate::github_url::git_hub_doc_file;
use crate::llms_probe::probe_llms_txt;
use crate::task::spawn_scoped;
use futures::FutureExt;
use gt_net::constants::cache_ttls;
use gt_net::types::LlmsProbe;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const PROBE_GRACE_MS: u64 = 300;

pub(super) struct Found {
    pub(super) docs: LlmsDocs,
    pub(super) ttl: f64,
}

pub(super) async fn find_docs(job: &Refresh) -> Option<Found> {
    let docs_url = job.docs_url.as_str();
    // 1. The registry's own llms files.
    let (txt, full) = (
        job.llms_txt_url.as_deref(),
        job.llms_full_txt_url.as_deref(),
    );
    if (filled(txt).is_some() || filled(full).is_some())
        && let Some(docs) = fetch_llms_docs(docs_url, txt, full).await
    {
        return Some(Found {
            docs,
            ttl: cache_ttls::LLMS_TXT,
        });
    }
    // GitHub-hosted docs: the repo page renders as navigation chrome and the origin llms.txt is GitHub's own, so
    // read the repo file raw instead. Anonymous: docsUrl may be caller-supplied, and must not borrow the
    // operator token.
    if let Some(file) = git_hub_doc_file(docs_url)
        && let Some(main) = job
            .github
            .fetch_content(&file.repo_url, &file.path, false)
            .await
    {
        return Some(Found {
            docs: LlmsDocs { main, index: None },
            ttl: cache_ttls::GITHUB_README,
        });
    }
    // 2. Discover llms files while the page itself is already on its way, instead of probing first: a discovered
    // llms file still wins over the page, unless the probe is still out PROBE_GRACE_MS after the page arrived
    // (tailwindcss.com takes 0.5-1.6 s to 404 /llms.txt). Its answer is persisted for the next fetch.
    let settled = Arc::new(AtomicBool::new(false));
    let page = {
        let (url, flag) = (docs_url.to_string(), Arc::clone(&settled));
        let task =
            spawn_scoped(
                async move { fetch_page(&url, move || flag.load(Ordering::SeqCst)).await },
            );
        async move { task.await.unwrap_or(None) }.boxed().shared()
    };
    // Never on github.com: its root llms.txt is GitHub's own product index.
    let probe = {
        let url = docs_url.to_string();
        let task = spawn_scoped(async move {
            if is_github_host(&url) {
                LlmsProbe::default()
            } else {
                probe_llms_txt(&url).await
            }
        });
        async move { task.await.unwrap_or_default() }
            .boxed()
            .shared()
    };
    let after_page = {
        let (page, probe) = (page.clone(), probe.clone());
        async move {
            if page.await.is_some() {
                tokio::time::sleep(Duration::from_millis(PROBE_GRACE_MS)).await;
                LlmsProbe::default()
            } else {
                probe.await
            }
        }
    };
    let probed = tokio::select! {
        biased;
        found = probe.clone() => found,
        found = after_page => found,
    };
    if filled(probed.llms_txt_url.as_deref()).is_some()
        || filled(probed.llms_full_txt_url.as_deref()).is_some()
    {
        let found = fetch_llms_docs(
            docs_url,
            probed.llms_txt_url.as_deref(),
            probed.llms_full_txt_url.as_deref(),
        )
        .await;
        if let Some(docs) = found {
            settled.store(true, Ordering::SeqCst);
            return Some(Found {
                docs,
                ttl: cache_ttls::LLMS_TXT,
            });
        }
    }
    let main = page.await;
    settled.store(true, Ordering::SeqCst);
    main.map(|main| Found {
        docs: LlmsDocs { main, index: None },
        ttl: cache_ttls::DOCS_PAGE,
    })
}
