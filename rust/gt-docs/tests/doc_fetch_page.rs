//! The page-and-probe race of `fetchDocs` against local stubs: direct page, discovered llms files, Jina.

use gt_docs::doc_fetch::fetch_docs_with;
use gt_docs::github::GitHubApi;
use gt_docs::testkit::{hosts, jina_page, jina_requests, prose, stub};
use gt_net::stub::{Reply, Stub};
use gt_net::types::SourceType;
use std::time::Duration;

/// What a client-rendered page answers before its script runs: no content, no 404.
fn shell() -> Reply {
    Reply::ok(r#"<html><head><title>App</title></head><body><div id="root"></div><script src="/app.js"></script></body></html>"#).header("content-type", "text/html")
}

fn markdown(body: &str) -> Reply {
    Reply::ok(body).header("content-type", "text/markdown")
}

async fn docs(s: &Stub, path: &str) -> gt_net::types::FetchResult {
    fetch_docs_with(&GitHubApi::new(&hosts(s)), &s.url(path), None, None, None)
        .await
        .expect("docs")
}

#[tokio::test]
async fn the_page_itself_answers_when_no_llms_file_exists() {
    let body = prose("page", 600);
    let reply = body.clone();
    let s = stub(move |seen| {
        if seen.path == "/docs" {
            markdown(&reply)
        } else {
            Reply::status(404)
        }
    })
    .await;
    let got = docs(&s, "/docs").await;
    assert_eq!(
        (got.content.as_str(), got.url.as_str(), got.source_type),
        (body.as_str(), s.url("/docs").as_str(), SourceType::Direct)
    );
}

#[tokio::test]
async fn a_discovered_llms_file_wins_over_the_page() {
    let (page, index) = (prose("page", 600), prose("discovered index", 600));
    let (p, i) = (page.clone(), index.clone());
    let s = stub(move |seen| match seen.path.as_str() {
        "/docs" => markdown(&p),
        "/docs/llms.txt" => Reply::ok(&i).header("content-type", "text/plain"),
        _ => Reply::status(404),
    })
    .await;
    let got = docs(&s, "/docs").await;
    assert_eq!(
        (got.content.as_str(), got.url.as_str(), got.source_type),
        (
            index.as_str(),
            s.url("/docs/llms.txt").as_str(),
            SourceType::LlmsTxt
        )
    );
}

#[tokio::test]
async fn a_probe_that_is_still_out_after_the_grace_is_not_waited_for() {
    let page = prose("fast page", 600);
    let p = page.clone();
    let s = stub(move |seen| match seen.path.as_str() {
        "/slow" => markdown(&p),
        path if path.ends_with("llms.txt") => Reply {
            delay_ms: 1500,
            ..Reply::ok("# late index\n")
        },
        _ => Reply::status(404),
    })
    .await;
    let started = std::time::Instant::now();
    let got = docs(&s, "/slow").await;
    assert_eq!(
        (got.content.as_str(), got.source_type),
        (page.as_str(), SourceType::Direct)
    );
    assert!(
        started.elapsed() < Duration::from_millis(1400),
        "took {:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn jina_answers_when_the_direct_fetch_has_nothing() {
    let body = prose("rendered", 500);
    let s = stub(|seen| {
        if seen.path == "/spa" {
            shell()
        } else {
            Reply::status(404)
        }
    })
    .await;
    jina_page(&s.url("/spa"), &body).await;
    let got = docs(&s, "/spa").await;
    assert_eq!(
        (got.content.as_str(), got.url.as_str(), got.source_type),
        (body.as_str(), s.url("/spa").as_str(), SourceType::Jina)
    );
}

#[tokio::test]
async fn jina_starts_after_the_hedge_and_wins_over_a_slow_direct_fetch() {
    let (page, rendered) = (prose("slow direct", 600), prose("jina render", 600));
    let p = page.clone();
    let s = stub(move |seen| {
        if seen.path == "/hedged" {
            Reply {
                delay_ms: 3500,
                ..markdown(&p)
            }
        } else {
            Reply::status(404)
        }
    })
    .await;
    jina_page(&s.url("/hedged"), &rendered).await;
    let got = docs(&s, "/hedged").await;
    assert_eq!(
        (got.content.as_str(), got.source_type),
        (rendered.as_str(), SourceType::Jina)
    );
}

#[tokio::test]
async fn jina_is_never_asked_once_another_source_answered() {
    let (page, index) = (prose("slow page", 600), prose("quick index", 600));
    let (p, i) = (page.clone(), index.clone());
    let s = stub(move |seen| match seen.path.as_str() {
        "/stopped" => Reply {
            delay_ms: 2500,
            ..markdown(&p)
        },
        "/stopped/llms.txt" => Reply::ok(&i).header("content-type", "text/plain"),
        _ => Reply::status(404),
    })
    .await;
    jina_page(&s.url("/stopped"), "should not be asked for").await;
    let got = docs(&s, "/stopped").await;
    assert_eq!(got.source_type, SourceType::LlmsTxt);
    tokio::time::sleep(Duration::from_millis(2000)).await;
    assert!(
        !jina_requests().contains(&s.url("/stopped")),
        "{:?}",
        jina_requests()
    );
}
