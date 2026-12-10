//! `src/services/doc-fetch.ts` against a local stub: the llms files, the GitHub file, the cache.

use gt_docs::doc_fetch::fetch_docs_with;
use gt_docs::github::GitHubApi;
use gt_docs::testkit::{hosts, prose, stub};
use gt_net::cache::doc_cache;
use gt_net::http::request::hash_content;
use gt_net::stub::{Reply, Stub};
use gt_net::types::SourceType;
use std::sync::Arc;

fn text(body: &str) -> Reply {
    Reply::ok(body).header("content-type", "text/plain")
}

fn count(s: &Stub, path: &str) -> usize {
    s.seen().iter().filter(|r| r.path == path).count()
}

fn api(s: &Stub) -> Arc<GitHubApi> {
    GitHubApi::new(&hosts(s))
}

#[tokio::test]
async fn the_registrys_llms_txt_is_the_docs_and_a_warm_call_reports_the_same_source() {
    let body = prose("llms index", 600);
    let reply = body.clone();
    let s = stub(move |seen| {
        if seen.path == "/llms.txt" {
            text(&reply)
        } else {
            Reply::status(404)
        }
    })
    .await;
    let (docs, llms) = (s.url("/docs"), s.url("/llms.txt"));
    let cold = fetch_docs_with(&api(&s), &docs, Some(&llms), None, None)
        .await
        .expect("docs");
    assert_eq!(
        (cold.content.as_str(), cold.url.as_str(), cold.source_type),
        (body.as_str(), llms.as_str(), SourceType::LlmsTxt)
    );
    assert_eq!(
        cold.content_hash.as_deref(),
        Some(hash_content(&body).as_str())
    );
    assert!(
        cold.fetched_at
            .as_deref()
            .is_some_and(|t| t.ends_with('Z') && t.len() == 24)
    );
    let warm = fetch_docs_with(&api(&s), &docs, Some(&llms), None, None)
        .await
        .expect("warm docs");
    assert_eq!(
        (warm.url.as_str(), warm.source_type),
        (llms.as_str(), SourceType::LlmsTxt)
    );
    assert_eq!(count(&s, "/llms.txt"), 1);
}

#[tokio::test]
async fn llms_full_txt_wins_over_the_index_and_is_reported_as_such() {
    let (full, index) = (prose("full text", 800), prose("index", 400));
    let (f, i) = (full.clone(), index.clone());
    let s = stub(move |seen| match seen.path.as_str() {
        "/llms-full.txt" => text(&f),
        "/llms.txt" => text(&i),
        _ => Reply::status(404),
    })
    .await;
    let (docs, txt, big) = (s.url("/docs"), s.url("/llms.txt"), s.url("/llms-full.txt"));
    let got = fetch_docs_with(&api(&s), &docs, Some(&txt), Some(&big), Some("hooks"))
        .await
        .expect("docs");
    assert_eq!(
        (got.content.as_str(), got.source_type),
        (full.as_str(), SourceType::LlmsFullTxt)
    );
    assert_eq!(got.url, big);
}

#[tokio::test]
async fn an_oversized_llms_full_txt_keeps_the_index_for_topic_questions() {
    let (full, index) = (prose("huge", 520_000), prose("index of the huge one", 400));
    let (f, i) = (full.clone(), index.clone());
    let s = stub(move |seen| match seen.path.as_str() {
        "/llms-full.txt" => text(&f),
        "/llms.txt" => text(&i),
        _ => Reply::status(404),
    })
    .await;
    let (docs, txt, big) = (s.url("/docs"), s.url("/llms.txt"), s.url("/llms-full.txt"));
    let topical = fetch_docs_with(&api(&s), &docs, Some(&txt), Some(&big), Some("hooks"))
        .await
        .expect("docs");
    assert_eq!(
        (
            topical.content.as_str(),
            topical.url.as_str(),
            topical.source_type
        ),
        (index.as_str(), txt.as_str(), SourceType::LlmsTxt)
    );
    let whole = fetch_docs_with(&api(&s), &docs, Some(&txt), Some(&big), None)
        .await
        .expect("docs");
    assert_eq!(
        (whole.url.as_str(), whole.source_type),
        (big.as_str(), SourceType::LlmsFullTxt)
    );
    let again = fetch_docs_with(&api(&s), &docs, Some(&txt), Some(&big), Some("hooks"))
        .await
        .expect("warm docs");
    assert_eq!(
        (again.url.as_str(), again.source_type),
        (txt.as_str(), SourceType::LlmsTxt)
    );
    assert_eq!(count(&s, "/llms-full.txt"), 1);
}

#[tokio::test]
async fn a_github_docs_url_reads_the_repo_file_raw_and_anonymously() {
    let body = prose("repo file", 500);
    let reply = body.clone();
    let s = stub(move |seen| {
        if seen.path == "/raw/o/docs1/HEAD/docs/guide.md" {
            text(&reply)
        } else {
            Reply::status(404)
        }
    })
    .await;
    let got = fetch_docs_with(
        &api(&s),
        "https://github.com/o/docs1/blob/main/docs/guide.md",
        None,
        None,
        None,
    )
    .await
    .expect("docs");
    assert_eq!(
        (got.content.as_str(), got.source_type),
        (body.as_str(), SourceType::GithubReadme)
    );
    assert_eq!(got.url, s.url("/raw/o/docs1/HEAD/docs/guide.md"));
    assert!(s.seen().iter().all(|r| r.header("authorization").is_none()));
}

#[tokio::test]
async fn nothing_to_fetch_is_the_originals_error_and_is_not_cached() {
    let s = stub(|_| Reply::status(404)).await;
    gt_docs::testkit::jina_page(&s.url("/nothing"), "none").await;
    let docs = s.url("/nothing");
    let err = fetch_docs_with(&api(&s), &docs, None, None, None)
        .await
        .expect_err("no docs");
    assert_eq!(err, format!("Failed to fetch documentation from {docs}"));
    assert_eq!(doc_cache().get(&format!("docs:{docs}")), None);
    fetch_docs_with(&api(&s), &docs, None, None, None)
        .await
        .expect_err("still no docs");
}
