//! `src/services/packages.ts` against local stubs: npm and PyPI metadata, devdocs through Jina.

use gt_docs::packages::{fetch_dev_docs_at, fetch_npm_package_at, fetch_pypi_package_at};
use gt_docs::testkit::{hosts, jina_page, prose, stub};
use gt_net::stub::Reply;
use serde_json::{Value, json};

#[tokio::test]
async fn npm_metadata_is_fetched_by_encoded_name_and_cached() {
    let s = stub(|seen| match seen.path.as_str() {
        "/npm/left-pad-x" => Reply::ok(r#"{"name":"left-pad-x","dist-tags":{"latest":"1.3.0"}}"#),
        "/npm/%40scope%2Fpkg-x" => Reply::ok(
            r#"{"name":"@scope/pkg-x","description":"a scoped package with enough text"}"#,
        ),
        "/npm/tiny-x" => Reply::ok(r#"{"name":"tiny-x"}"#),
        _ => Reply::status(404),
    })
    .await;
    let h = hosts(&s);
    let first = fetch_npm_package_at(&h, "left-pad-x").await;
    assert_eq!(
        first,
        json!({"name": "left-pad-x", "dist-tags": {"latest": "1.3.0"}})
    );
    assert_eq!(fetch_npm_package_at(&h, "left-pad-x").await, first);
    assert_eq!(s.seen().len(), 1, "the second call came from the cache");
    let scoped =
        json!({"name": "@scope/pkg-x", "description": "a scoped package with enough text"});
    assert_eq!(fetch_npm_package_at(&h, "@scope/pkg-x").await, scoped);
    assert_eq!(
        fetch_npm_package_at(&h, "tiny-x").await,
        Value::Null,
        "fifty characters or fewer count as no answer"
    );
}

#[tokio::test]
async fn a_missing_or_corrupt_package_is_null_and_not_cached() {
    let s = stub(|seen| {
        if seen.path == "/npm/broken-x" {
            Reply::ok("<html>not json")
        } else {
            Reply::status(404)
        }
    })
    .await;
    let h = hosts(&s);
    assert_eq!(fetch_npm_package_at(&h, "missing-x").await, Value::Null);
    assert_eq!(fetch_npm_package_at(&h, "broken-x").await, Value::Null);
    let before = s.seen().len();
    assert_eq!(fetch_npm_package_at(&h, "broken-x").await, Value::Null);
    assert!(
        s.seen().len() > before,
        "a corrupt answer is asked for again"
    );
}

#[tokio::test]
async fn a_json_null_is_an_answer_that_reads_as_null() {
    let s = stub(|_| Reply::ok("null")).await;
    assert_eq!(
        fetch_npm_package_at(&hosts(&s), "nothing-x").await,
        Value::Null
    );
}

#[tokio::test]
async fn pypi_metadata_lives_under_the_json_path() {
    let s = stub(|seen| {
        if seen.path == "/pypi/requests-x/json" {
            Reply::ok(r#"{"info":{"name":"requests-x","summary":"enough text to be kept"}}"#)
        } else {
            Reply::status(404)
        }
    })
    .await;
    assert_eq!(
        fetch_pypi_package_at(&hosts(&s), "requests-x").await,
        json!({"info": {"name": "requests-x", "summary": "enough text to be kept"}})
    );
}

#[tokio::test]
async fn a_devdocs_root_page_comes_through_jina_and_is_cached() {
    let body = prose("devdocs root", 400);
    jina_page("https://devdocs.io/devdocs-root-a/", &body).await;
    let s = stub(|_| Reply::status(404)).await;
    let h = hosts(&s);
    assert_eq!(
        fetch_dev_docs_at(&h, "DevDocs-Root-A", None)
            .await
            .as_deref(),
        Some(body.as_str())
    );
    jina_page("https://devdocs.io/devdocs-root-a/", "gone").await;
    assert_eq!(
        fetch_dev_docs_at(&h, "devdocs-root-a", None)
            .await
            .as_deref(),
        Some(body.as_str())
    );
}

#[tokio::test]
async fn a_topic_page_comes_first_and_a_thin_one_falls_back_to_the_root() {
    let topic_body = prose("topic page", 300);
    jina_page("https://devdocs.io/devdocs-topic-b/use-state/", "x").await;
    jina_page("https://devdocs.io/devdocs-topic-b/use-state", &topic_body).await;
    let s = stub(|_| Reply::status(404)).await;
    let h = hosts(&s);
    let got = fetch_dev_docs_at(&h, "devdocs-topic-b", Some("Use State!")).await;
    assert_eq!(got.as_deref(), Some(topic_body.as_str()));

    let root = prose("root page", 300);
    jina_page("https://devdocs.io/devdocs-topic-c/hooks", "too short").await;
    jina_page("https://devdocs.io/devdocs-topic-c/", &root).await;
    assert_eq!(
        fetch_dev_docs_at(&h, "devdocs-topic-c", Some("hooks"))
            .await
            .as_deref(),
        Some(root.as_str())
    );
}

#[tokio::test]
async fn nothing_usable_is_none_and_an_error_page_does_not_count() {
    jina_page(
        "https://devdocs.io/devdocs-none-d/",
        &format!("# 404\n\nPage not found\n\n{}", prose("x", 300)),
    )
    .await;
    let s = stub(|_| Reply::status(404)).await;
    assert_eq!(
        fetch_dev_docs_at(&hosts(&s), "devdocs-none-d", None).await,
        None
    );
}

#[tokio::test]
async fn well_known_names_map_to_their_devdocs_slug() {
    let body = prose("python docs", 300);
    jina_page("https://devdocs.io/python~3.12/", &body).await;
    jina_page(
        "https://devdocs.io/function%20Object()%20%7B%20%5Bnative%20code%5D%20%7D/",
        &body,
    )
    .await;
    let s = stub(|_| Reply::status(404)).await;
    let h = hosts(&s);
    assert_eq!(
        fetch_dev_docs_at(&h, "Python", None).await.as_deref(),
        Some(body.as_str())
    );
    assert_eq!(
        fetch_dev_docs_at(&h, "constructor", None).await.as_deref(),
        Some(body.as_str())
    );
}
