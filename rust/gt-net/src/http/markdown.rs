//! `src/services/http/markdown.ts`: a URL as markdown, by direct HTML extraction first (fast, no Jina)
//! and Jina Reader for JS-rendered pages.

mod race;

pub use super::direct::{Direct, DirectMd, docsify_to_raw, full_direct};
use super::jina::fetch_via_jina;
use super::request::cache_doc;
use super::swr::read_through;
use super::try_fetch::{FetchedText, try_fetch, try_fetch_page};
use crate::constants::cache_ttls;
use crate::content_guards::is_garbage_content;
use crate::utils_bridge::{convert_html_to_markdown, looks_like_html, visible_text_length};
use std::future::Future;
use std::time::Duration;

/// In the race, Jina starts once the direct path came back empty or after this long.
pub const JINA_HEDGE_MS: u64 = 1500;

fn js_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

pub fn convert_direct(page: &FetchedText) -> Direct {
    if !looks_like_html(&page.text, &page.content_type) {
        let usable = js_len(&page.text) > 100 && !is_garbage_content(&page.text).garbage;
        return usable.then(|| DirectMd {
            md: page.text.clone(),
            thin: false,
        });
    }
    let md = convert_html_to_markdown(&page.text);
    if js_len(&md) < 200 || is_garbage_content(&md).garbage {
        return None;
    }
    let thin = ((js_len(&md) * 20) as f64) < visible_text_length(&page.text);
    Some(DirectMd { md, thin })
}

/// `directToMarkdown`: usable markdown from a direct fetch, `None` for a thin conversion.
pub fn direct_to_markdown(page: &FetchedText) -> Option<String> {
    full_direct(&convert_direct(page))
}

/// `fetchDirect`: the fast, Jina-free path. Docsify hash routes read the raw .md instead.
pub async fn fetch_direct(url: &str, retries: u32) -> Direct {
    if let Some(raw) = docsify_to_raw(url) {
        let md = try_fetch(&raw, retries, &[]).await?;
        return (js_len(&md) >= 200 && !is_garbage_content(&md).garbage)
            .then_some(DirectMd { md, thin: false });
    }
    convert_direct(&try_fetch_page(url, retries).await?)
}

async fn fetch_jina(url: &str) -> Option<String> {
    fetch_via_jina(url).await.filter(|md| js_len(md) >= 100)
}

/// `hedge`: true once `direct` produced content, false when it came back empty or `ms` passed first.
pub async fn hedge(direct: impl Future<Output = Option<String>>, ms: u64) -> bool {
    tokio::select! {
        value = direct => value.is_some(),
        () = tokio::time::sleep(Duration::from_millis(ms)) => false,
    }
}

/// Cached `md:` entry (stale ones revalidate in the background), else `fetch_fresh`, single-flight per URL.
async fn cached_markdown<F, Fut>(url: &str, fetch_fresh: F) -> Option<String>
where
    F: Fn() -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Option<String>> + Send + 'static,
{
    let key = format!("md:{url}");
    let store_key = key.clone();
    read_through(&key, fetch_fresh, move |md| {
        cache_doc(&store_key, md, cache_ttls::DOCS_PAGE)
    })
    .await
}

/// `fetchAsMarkdown`: direct extraction first, then Jina Reader for JS-rendered pages.
pub async fn fetch_as_markdown(url: &str) -> Option<String> {
    let owned = url.to_string();
    cached_markdown(url, move || {
        let url = owned.clone();
        async move {
            let direct = fetch_direct(&url, 1).await;
            if let Some(md) = full_direct(&direct) {
                return Some(md);
            }
            match fetch_jina(&url).await {
                Some(md) => Some(md),
                None => direct.map(|d| d.md),
            }
        }
    })
    .await
}

/// `fetchAsMarkdownRace`: direct extraction first, Jina hedged behind it; the first good result wins.
pub async fn fetch_as_markdown_race(url: &str) -> Option<String> {
    let owned = url.to_string();
    cached_markdown(url, move || race::race(owned.clone())).await
}
