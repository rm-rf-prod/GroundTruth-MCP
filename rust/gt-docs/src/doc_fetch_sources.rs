//! `src/services/doc-fetch-sources.ts`: where a docs result comes from, the llms files or the page itself.

use crate::llms_index::follow_nested_llms_index;
use crate::task::spawn_scoped;
use futures::FutureExt;
use futures::future::select_ok;
use gt_net::http::jina::fetch_via_jina;
use gt_net::http::markdown::{JINA_HEDGE_MS, fetch_direct, full_direct, hedge};
use gt_net::http::try_fetch::try_fetch;
use gt_net::types::{FetchResult, SourceType};

/// `MAX_SANITIZE_LENGTH` of `src/utils/sanitize.ts`.
const MAX_SANITIZE_LENGTH: usize = 512_000;

/// What the llms files gave.
#[derive(Debug, Clone, PartialEq)]
pub struct LlmsDocs {
    pub main: FetchResult,
    /// The llms.txt index, kept when llms-full.txt is too large to survive sanitizing whole.
    pub index: Option<FetchResult>,
}

fn js_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

async fn fetch_opt(url: Option<&str>) -> Option<String> {
    try_fetch(url.filter(|u| !u.is_empty())?, 1, &[]).await
}

fn result(content: String, url: &str, source_type: SourceType) -> FetchResult {
    FetchResult {
        content,
        url: url.to_string(),
        source_type,
        content_hash: None,
        fetched_at: None,
    }
}

/// `fetchLlmsDocs`: llms-full.txt, else llms.txt (one hop into a nested index that matches the docs path). Both
/// are fetched in parallel. A topic query on an llms-full.txt past the sanitize window would only ever see its
/// first ~10% of sections, so the index comes back too: deep fetch can follow it to any page.
pub async fn fetch_llms_docs(
    docs_url: &str,
    llms_txt_url: Option<&str>,
    llms_full_txt_url: Option<&str>,
) -> Option<LlmsDocs> {
    let (full, txt) = futures::join!(fetch_opt(llms_full_txt_url), fetch_opt(llms_txt_url));
    let index = || async {
        let (txt, url) = (
            txt.as_deref().filter(|t| !t.is_empty())?,
            llms_txt_url.filter(|u| !u.is_empty())?,
        );
        Some(
            match follow_nested_llms_index(txt, url, Some(docs_url)).await {
                Some(nested) => result(nested.content, &nested.url, SourceType::LlmsTxt),
                None => result(txt.to_string(), url, SourceType::LlmsTxt),
            },
        )
    };
    if let (Some(full), Some(url)) = (
        full.filter(|f| !f.is_empty()),
        llms_full_txt_url.filter(|u| !u.is_empty()),
    ) {
        let oversized = js_len(&full) > MAX_SANITIZE_LENGTH;
        let main = result(full, url, SourceType::LlmsFullTxt);
        let index = if oversized { index().await } else { None };
        return Some(LlmsDocs { main, index });
    }
    index().await.map(|main| LlmsDocs { main, index: None })
}

/// `fetchPage`: the docs page itself: direct fetch (server markdown, or converted HTML), with Jina hedged behind
/// it. Jina starts only once direct came back empty or after JINA_HEDGE_MS, and never once `stop()` says another
/// source already answered.
pub async fn fetch_page(
    docs_url: &str,
    stop: impl Fn() -> bool + Send + Sync + 'static,
) -> Option<FetchResult> {
    let url = docs_url.to_string();
    // Every step runs detached, as the promises of the original do: the loser keeps filling the caches.
    let direct = {
        let url = url.clone();
        let task = spawn_scoped(async move { fetch_direct(&url, 0).await });
        async move { task.await.unwrap_or(None) }.boxed().shared()
    };
    let full = direct.clone().map(|d| full_direct(&d)).boxed().shared();
    let jina = {
        let (full, url) = (full.clone(), url.clone());
        spawn_scoped(async move {
            if hedge(full, JINA_HEDGE_MS).await || stop() {
                None
            } else {
                fetch_via_jina(&url).await
            }
        })
    };
    let as_result = |content: Option<String>, source_type| {
        content
            .filter(|c| !c.is_empty())
            .map(|c| result(c, docs_url, source_type))
            .ok_or(())
    };
    let direct_page = full.map(|c| as_result(c, SourceType::Direct));
    let jina_page = async { as_result(jina.await.unwrap_or(None), SourceType::Jina) };
    if let Ok((page, _)) = select_ok([direct_page.boxed(), jina_page.boxed()]).await {
        return Some(page);
    }
    // A thin conversion still beats nothing when Jina came back empty.
    as_result(direct.await.map(|d| d.md), SourceType::Direct).ok()
}
