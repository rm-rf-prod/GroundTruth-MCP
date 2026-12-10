//! `src/services/doc-fetch.ts` against a local stub: single flight per key and the entries of older caches.

use gt_docs::doc_fetch::fetch_docs_with;
use gt_docs::github::GitHubApi;
use gt_docs::testkit::{hosts, prose, stub};
use gt_net::cache::doc_cache;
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
async fn concurrent_calls_for_one_key_share_one_fetch() {
    let body = prose("shared", 500);
    let reply = body.clone();
    let s = stub(move |seen| {
        if seen.path == "/llms.txt" {
            text(&reply).clone()
        } else {
            Reply::status(404)
        }
    })
    .await;
    let (docs, llms) = (s.url("/shared"), s.url("/llms.txt"));
    let gh = api(&s);
    let (a, b) = tokio::join!(
        fetch_docs_with(&gh, &docs, Some(&llms), None, None),
        fetch_docs_with(&gh, &docs, Some(&llms), None, None)
    );
    assert_eq!(a.expect("a").content, b.expect("b").content);
    assert_eq!(count(&s, "/llms.txt"), 1);
}

#[tokio::test]
async fn an_entry_without_companions_reads_as_llms_txt_under_the_docs_url() {
    let s = stub(|_| Reply::status(404)).await;
    let docs = s.url("/legacy");
    doc_cache().set_ttl(&format!("docs:{docs}"), "old entry".to_string(), 60_000.0);
    let got = fetch_docs_with(&api(&s), &docs, None, None, None)
        .await
        .expect("cached");
    assert_eq!(
        (got.content.as_str(), got.url.as_str(), got.source_type),
        ("old entry", docs.as_str(), SourceType::LlmsTxt)
    );
    doc_cache().set_ttl(
        &format!("docs:{docs}:sourceType"),
        "weird".to_string(),
        60_000.0,
    );
    let odd = fetch_docs_with(&api(&s), &docs, None, None, None)
        .await
        .expect("cached");
    assert_eq!(odd.source_type, SourceType::LlmsTxt);
    doc_cache().set_ttl(
        &format!("docs:{docs}:sourceType"),
        "jina".to_string(),
        60_000.0,
    );
    assert_eq!(
        fetch_docs_with(&api(&s), &docs, None, None, None)
            .await
            .expect("cached")
            .source_type,
        SourceType::Jina
    );
    assert!(s.seen().is_empty());
}
