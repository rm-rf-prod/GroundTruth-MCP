//! The fetching functions of `src/services/deep-fetch-pages.ts` against a local stub.

use gt_docs::deep_fetch_pages::{
    Page, fetch_first_successful, fetch_multiple_pages, page_nav_links,
};
use gt_docs::testkit::{prose, stub};
use gt_net::stub::{Reply, Stub};
use gt_net::types::SourceType;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// A stub that answers the given paths with markdown after the given delay and everything else with 404.
async fn site(pages: &[(&str, &str, u64)]) -> Stub {
    let map: HashMap<String, (String, u64)> = pages
        .iter()
        .map(|(p, b, d)| (p.to_string(), (b.to_string(), *d)))
        .collect();
    stub(move |seen| match map.get(&seen.path) {
        Some((body, delay_ms)) => Reply {
            delay_ms: *delay_ms,
            ..Reply::ok(body).header("content-type", "text/markdown")
        },
        None => Reply::status(404),
    })
    .await
}

fn urls(s: &Stub, paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| s.url(p)).collect()
}

#[tokio::test]
async fn the_first_page_with_enough_content_wins_and_is_reported_as_a_deep_fetch() {
    let (slow, quick) = (prose("slow page", 500), prose("quick page", 500));
    let s = site(&[("/slow", &slow, 600), ("/quick", &quick, 0)]).await;
    let got = fetch_first_successful(&urls(&s, &["/gone", "/slow", "/quick"]), 300)
        .await
        .expect("a page");
    assert_eq!(
        (got.content.as_str(), got.url.as_str(), got.source_type),
        (
            quick.as_str(),
            s.url("/quick").as_str(),
            SourceType::DeepFetch
        )
    );
    assert_eq!((got.content_hash, got.fetched_at), (None, None));
}

#[tokio::test]
async fn a_page_shorter_than_the_minimum_does_not_count_and_nothing_is_none() {
    let short = prose("short page", 150);
    let s = site(&[("/short", &short, 0)]).await;
    let list = urls(&s, &["/short", "/gone"]);
    assert_eq!(fetch_first_successful(&list, 300).await, None);
    assert_eq!(
        fetch_first_successful(&list, 100).await.map(|r| r.url),
        Some(s.url("/short"))
    );
    assert_eq!(fetch_first_successful(&[], 300).await, None);
}

#[tokio::test]
async fn a_fan_out_keeps_the_pages_that_landed_within_the_grace_in_input_order() {
    let (a, c, d) = (
        prose("page a", 500),
        prose("page c", 500),
        prose("page d", 500),
    );
    let s = site(&[("/a", &a, 0), ("/c", &c, 300), ("/d", &d, 2500)]).await;
    let list = urls(&s, &["/a", "/b", "/c", "/d"]);
    let started = Instant::now();
    let got = fetch_multiple_pages(&list, 4.0).await;
    assert_eq!(
        got.iter().map(|p| p.url.clone()).collect::<Vec<_>>(),
        [s.url("/a"), s.url("/c")]
    );
    assert_eq!(
        (got[0].content.as_str(), got[1].content.as_str()),
        (a.as_str(), c.as_str())
    );
    assert!(
        started.elapsed() < Duration::from_millis(2000),
        "took {:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn only_the_first_max_pages_urls_are_fetched_and_a_negative_count_counts_from_the_end() {
    let (a, b, c) = (
        prose("page a", 400),
        prose("page b", 400),
        prose("page c", 400),
    );
    let s = site(&[("/a", &a, 0), ("/b", &b, 0), ("/c", &c, 0)]).await;
    let list = urls(&s, &["/a", "/b", "/c"]);
    let root = s.url("");
    let paths = |pages: Vec<Page>| {
        pages
            .into_iter()
            .map(|p| p.url.replace(&root, ""))
            .collect::<Vec<_>>()
    };
    assert_eq!(paths(fetch_multiple_pages(&list, 2.0).await), ["/a", "/b"]);
    assert_eq!(paths(fetch_multiple_pages(&list, 2.9).await), ["/a", "/b"]);
    assert_eq!(paths(fetch_multiple_pages(&list, -1.0).await), ["/a", "/b"]);
    assert!(fetch_multiple_pages(&list, 0.0).await.is_empty());
    assert!(fetch_multiple_pages(&list, f64::NAN).await.is_empty());
    assert_eq!(
        paths(fetch_multiple_pages(&list, f64::INFINITY).await),
        ["/a", "/b", "/c"]
    );
}

#[tokio::test]
async fn nav_links_are_the_same_origin_anchors_with_text_resolved_and_deduplicated() {
    let s = stub(|seen| {
        if seen.path != "/docs/page" {
            return Reply::status(404);
        }
        let host = seen.header("host").unwrap_or_default().to_string();
        Reply::ok(&format!(
            concat!(
                "<!doctype html><html><body><nav>\n",
                "<a href=\"/docs/theme\">Theme</a>\n",
                "<a href=\"colors#top\" class=\"x\">Colors <b>and</b>   shades</a>\n",
                "<a href=\"http://{host}/docs/page#frag\">Self</a>\n",
                "<a href=\"https://other.example/docs\">Elsewhere</a>\n",
                "<a href=\"/docs/theme\">Theme again</a>\n",
                "<a href=\"/docs/empty\"><img src=\"x.png\"></a>\n",
                "<a href=\"/docs/a?x=1&amp;y=2\">Query</a>\n",
                "<a href=\"javascript:void(0)\">Script</a>\n",
                "<a href=\"  /docs/spaced  \">Spaced</a>\n",
                "</nav></body></html>"
            ),
            host = host
        ))
        .header("content-type", "text/html")
    })
    .await;
    let got = page_nav_links(&s.url("/docs/page")).await;
    let pairs: Vec<(String, String)> = got.into_iter().map(|l| (l.url, l.text)).collect();
    let want = [
        ("/docs/theme", "Theme"),
        ("/docs/colors", "Colors and shades"),
        ("/docs/a?x=1&y=2", "Query"),
        ("/docs/spaced", "Spaced"),
    ]
    .map(|(path, text)| (s.url(path), text.to_string()));
    assert_eq!(pairs, want);
}

#[tokio::test]
async fn a_page_that_is_not_html_or_not_there_has_no_nav_links() {
    let md = prose("markdown page", 400);
    let s = site(&[("/md", &md, 0)]).await;
    assert!(page_nav_links(&s.url("/md")).await.is_empty());
    assert!(page_nav_links(&s.url("/gone")).await.is_empty());
    assert!(page_nav_links("not a url").await.is_empty());
}
