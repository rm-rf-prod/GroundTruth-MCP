//! `src/services/deep-fetch.ts` against a local stub: nothing found, the forced search, the time budget.

use gt_docs::deep_fetch::{deep_fetch_for_topic, deep_fetch_for_topic_within, split_topics};
use gt_docs::testkit::stub;
use gt_net::logger_capture::captured_lines;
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

#[tokio::test]
async fn nothing_found_returns_the_initial_result_and_force_skips_the_early_exit() {
    let s = site(&[]).await;
    let start = initial(
        "Nothing linked here.",
        &s.url("/llms.txt"),
        SourceType::LlmsTxt,
    );
    assert_eq!(
        deep_fetch_for_topic(&start, "hooks", &s.url("/docs"), None, None, false)
            .await
            .expect("result"),
        start
    );
    let content = "hooks hooks hooks ".repeat(40);
    let covered = initial(&content, &s.url("/llms.txt"), SourceType::LlmsTxt);
    let before = s.seen().len();
    assert_eq!(
        deep_fetch_for_topic(&covered, "hooks", &s.url("/docs"), None, None, false)
            .await
            .expect("result"),
        covered
    );
    assert_eq!(s.seen().len(), before, "no request for a covered page");
    deep_fetch_for_topic(&covered, "hooks", &s.url("/forced"), None, None, true)
        .await
        .expect("result");
    assert!(s.seen().len() > before, "force searched anyway");
}

#[tokio::test]
async fn a_pipeline_over_its_budget_gives_the_initial_result_and_a_warning() {
    let s = stub(|_| Reply {
        delay_ms: 1500,
        ..Reply::status(404)
    })
    .await;
    let start = initial(
        "Nothing linked here.",
        &s.url("/llms.txt"),
        SourceType::LlmsTxt,
    );
    let docs = s.url("/docs");
    let started = std::time::Instant::now();
    let got = deep_fetch_for_topic_within(300.0, &start, "hooks", &docs, None, None, false)
        .await
        .expect("result");
    assert_eq!(got, start);
    assert!(started.elapsed() < std::time::Duration::from_millis(1200));
    let lines = captured_lines(&docs);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("deep-fetch-timeout") && l.contains("timeoutMs=25000")),
        "{lines:?}"
    );
}

#[test]
fn topics_split_on_conjunctions_and_short_parts_are_dropped() {
    assert_eq!(split_topics("hooks and effects"), ["hooks", "effects"]);
    assert_eq!(
        split_topics("ssr & ssg vs. csr or isr"),
        ["ssr", "ssg", "csr", "isr"]
    );
    assert_eq!(split_topics("a and bcd"), ["bcd"]);
    assert_eq!(split_topics("plain topic"), ["plain topic"]);
    assert_eq!(split_topics("understand android"), ["understand android"]);
}
