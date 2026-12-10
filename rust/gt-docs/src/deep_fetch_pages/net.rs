//! The fetching half of `src/services/deep-fetch-pages.ts`.

use super::first_hit::first_hit;
use super::{PAGE_GRACE_MS, Page, settle_with_grace};
use crate::links::Link;
use crate::task::spawn_scoped;
use futures::stream::FuturesUnordered;
use gt_core::html_links::{normalize_href, strip_tags};
use gt_core::jsval::slice_end;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_net::http::markdown::fetch_as_markdown_race;
use gt_net::http::try_fetch::try_fetch;
use gt_net::types::{FetchResult, SourceType};
use gt_net::utils_bridge::looks_like_html;
use std::sync::LazyLock;
use url::Url;

fn js_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// A page as markdown that holds at least `min_length` UTF-16 units.
async fn page_markdown(url: String, min_length: usize) -> Option<String> {
    fetch_as_markdown_race(&url)
        .await
        .filter(|content| !content.is_empty() && js_len(content) >= min_length)
}

/// `fetchFirstSuccessful`: the first of `urls` to answer with enough content; the others keep going in the
/// background, as unawaited promises do.
pub async fn fetch_first_successful(urls: &[String], min_length: usize) -> Option<FetchResult> {
    let pending: FuturesUnordered<_> = urls
        .iter()
        .cloned()
        .enumerate()
        .map(|(index, url)| {
            let task = spawn_scoped(async move {
                page_markdown(url.clone(), min_length)
                    .await
                    .map(|content| FetchResult {
                        content,
                        url,
                        source_type: SourceType::DeepFetch,
                        content_hash: None,
                        fetched_at: None,
                    })
            });
            async move { (index, task.await.ok().flatten()) }
        })
        .collect();
    first_hit(pending).await
}

/// `fetchMultiplePages`: the first `max_pages` URLs (`slice(0, maxPages)`) fetched at once, kept in input
/// order, until every one settled or PAGE_GRACE_MS after the first landed.
pub async fn fetch_multiple_pages(urls: &[String], max_pages: f64) -> Vec<Page> {
    let batch = &urls[..slice_end(urls.len(), max_pages)];
    let tasks = batch
        .iter()
        .cloned()
        .map(|url| {
            let task = spawn_scoped(async move {
                page_markdown(url.clone(), 300)
                    .await
                    .map(|content| Page { content, url })
            });
            async move { task.await.ok().flatten() }
        })
        .collect();
    settle_with_grace(tasks, PAGE_GRACE_MS).await
}

// Bounded runs keep an unclosed <a> from scanning the rest of the page.
static ANCHOR: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r#"<a\s[^>]{0,2000}?href="([^"]+)"[^>]{0,2000}>([\s\S]{0,2000}?)<\/a>"#,
        "gi",
    )
});
static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", "g"));

/// `pageNavLinks`: same-origin links of the HTML page at `url`, relative hrefs resolved, the page itself left
/// out. The markdown conversion drops the sidebar, and with it the only links to sibling pages
/// (tailwindcss.com/docs/theme, Spring's actuator/endpoints.html).
pub async fn page_nav_links(url: &str) -> Vec<Link> {
    let Some(html) = try_fetch(url, 0, &[]).await.filter(|html| !html.is_empty()) else {
        return Vec::new();
    };
    if !looks_like_html(&html, "") {
        return Vec::new();
    }
    let Ok(page) = Url::parse(url) else {
        return Vec::new();
    };
    let origin = page.origin().ascii_serialization();
    let mut seen = vec![
        page.as_str()
            .split('#')
            .next()
            .unwrap_or_default()
            .to_string(),
    ];
    let units = u(&html);
    let mut links = Vec::new();
    for m in ANCHOR.all(&units) {
        let href = m.get(&units, 1).unwrap_or(&[]);
        let Ok(href) = normalize_href(href) else {
            continue;
        };
        let Ok(mut target) = Url::options()
            .base_url(Some(&page))
            .parse(&s16::string(&href))
        else {
            continue;
        };
        target.set_fragment(None);
        let inner = strip_tags(m.get(&units, 2).unwrap_or(&[]));
        let text = s16::string(s16::trim(&SPACES.replace_all_lit(&inner, &u(" "))));
        if target.origin().ascii_serialization() != origin
            || text.is_empty()
            || seen.contains(&target.to_string())
        {
            continue;
        }
        seen.push(target.to_string());
        links.push(Link {
            url: target.to_string(),
            text,
        });
    }
    links
}
