//! `src/services/deep-fetch.ts` against a local stub: the order of the sources, the early exits, the time budget.

use gt_docs::deep_fetch::deep_fetch_for_topic;
use gt_docs::deep_fetch_pages::{Page, assemble_pages};
use gt_docs::links::{build_topic_urls, score_topic_relevance};
use gt_docs::llms_index::rank_index_links;
use gt_docs::testkit::{prose, stub};
use gt_net::stub::{Reply, Stub};
use gt_net::types::{FetchResult, SourceType};
use std::collections::HashMap;

fn initial(content: &str, url: &str, source_type: SourceType) -> FetchResult {
    FetchResult {
        content: content.to_string(),
        url: url.to_string(),
        source_type,
        content_hash: None,
        fetched_at: None,
    }
}

/// A stub that answers the given paths with markdown and everything else with 404.
async fn site(pages: &[(&str, &str)]) -> Stub {
    let map: HashMap<String, String> = pages
        .iter()
        .map(|(p, b)| (p.to_string(), b.to_string()))
        .collect();
    stub(move |seen| match map.get(&seen.path) {
        Some(body) => Reply::ok(body).header("content-type", "text/markdown"),
        None => Reply::status(404),
    })
    .await
}

fn page(s: &Stub, path: &str, content: &str) -> Page {
    Page {
        content: content.to_string(),
        url: s.url(path),
    }
}

#[tokio::test]
async fn a_page_that_already_covers_the_topic_is_returned_as_it_is() {
    let content = "useState hook: the useState hook keeps state. ".repeat(20);
    assert!(score_topic_relevance(&content, "useState hook").expect("score") >= 0.3);
    let start = initial(&content, "https://x.dev/docs", SourceType::Direct);
    assert_eq!(
        deep_fetch_for_topic(
            &start,
            "useState hook",
            "https://x.dev/docs",
            None,
            None,
            false
        )
        .await
        .expect("result"),
        start
    );
}

#[tokio::test]
async fn a_blank_topic_returns_the_initial_result() {
    let start = initial("anything", "https://x.dev/docs", SourceType::Direct);
    for topic in ["", "  \t\n"] {
        assert_eq!(
            deep_fetch_for_topic(&start, topic, "https://x.dev/docs", None, None, false)
                .await
                .expect("result"),
            start
        );
    }
}

#[tokio::test]
async fn index_links_come_first_and_their_pages_are_assembled_in_ranked_order() {
    let (a, b) = (prose("hooks guide", 400), prose("hooks reference", 400));
    let s = site(&[("/docs/hooks-guide", &a), ("/docs/api/reference", &b)]).await;
    let index = "# Docs\n\n- [React hooks guide](/docs/hooks-guide)\n- [Hooks reference](/docs/api/reference)\n- [Routing](/docs/routing)\n- [Styling](/docs/styling)\n- [Testing](/docs/testing)\n- [Deploying](/docs/deploy)\n";
    let start = initial(index, &s.url("/llms.txt"), SourceType::LlmsTxt);
    let ranked = rank_index_links(
        index,
        "hooks",
        Some(&s.url("/llms.txt")),
        Some(&s.url("/docs")),
    )
    .expect("ranked");
    assert_eq!(ranked.len(), 2, "{ranked:?}");
    let by_url = |url: &str| {
        if url.ends_with("hooks-guide") {
            page(&s, "/docs/hooks-guide", &a)
        } else {
            page(&s, "/docs/api/reference", &b)
        }
    };
    let expected: Vec<Page> = ranked.iter().map(|u| by_url(u)).collect();
    let got = deep_fetch_for_topic(&start, "hooks", &s.url("/docs"), None, None, false)
        .await
        .expect("result");
    assert_eq!(got.content, assemble_pages(&expected));
    assert_eq!(
        (got.url.as_str(), got.source_type),
        (ranked[0].as_str(), SourceType::DeepFetch)
    );
}

#[tokio::test]
async fn links_inside_the_page_come_next() {
    let linked = prose("effects page", 400);
    let s = site(&[("/docs/effects", &linked)]).await;
    let content = format!(
        "{}\nSee [Effects guide](/docs/effects) and [Other](/docs/other).\n",
        prose("intro", 400)
    );
    let start = initial(&content, &s.url("/docs"), SourceType::LlmsFullTxt);
    let got = deep_fetch_for_topic(&start, "effects", &s.url("/docs"), None, None, false)
        .await
        .expect("result");
    assert_eq!(
        got.content,
        assemble_pages(&[page(&s, "/docs/effects", &linked)])
    );
    assert_eq!(got.source_type, SourceType::DeepFetch);
}

#[tokio::test]
async fn guessed_slugs_are_tried_when_no_link_leads_anywhere() {
    let guessed = build_topic_urls("http://127.0.0.2:1/docs", "hooks", None);
    let path = guessed[1]
        .strip_prefix("http://127.0.0.2:1")
        .expect("same origin")
        .to_string();
    let body = prose("guessed page", 400);
    let s = site(&[(path.as_str(), &body)]).await;
    let start = initial(
        "Nothing linked here.",
        &s.url("/llms.txt"),
        SourceType::LlmsTxt,
    );
    let got = deep_fetch_for_topic(&start, "hooks", &s.url("/docs"), None, None, false)
        .await
        .expect("result");
    assert_eq!(
        (got.content.as_str(), got.url.as_str(), got.source_type),
        (body.as_str(), s.url(&path).as_str(), SourceType::DeepFetch)
    );
}

#[tokio::test]
async fn the_sitemap_is_the_last_resort() {
    let body = prose("sitemap page", 400);
    let page_body = body.clone();
    let s = stub(move |seen| match seen.path.as_str() {
        "/sitemap.xml" => {
            let host = seen.header("host").unwrap_or_default();
            Reply::ok(&format!(
                "<urlset><url><loc>http://{host}/docs/hooks-deep-dive</loc></url><url><loc>http://{host}/docs/other</loc></url></urlset>"
            ))
        }
        "/docs/hooks-deep-dive" => Reply::ok(&page_body).header("content-type", "text/markdown"),
        _ => Reply::status(404),
    })
    .await;
    let start = initial(
        "Nothing linked here.",
        &s.url("/llms.txt"),
        SourceType::LlmsTxt,
    );
    let got = deep_fetch_for_topic(&start, "hooks", &s.url("/docs"), None, None, false)
        .await
        .expect("result");
    assert_eq!(
        got.content,
        assemble_pages(&[page(&s, "/docs/hooks-deep-dive", &body)])
    );
    assert_eq!(got.source_type, SourceType::DeepFetch);
}
