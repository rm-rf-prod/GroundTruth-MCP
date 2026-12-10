//! `src/services/mdn-bcd.ts` against a local stub: the index.json of a page and the Baseline sentences.

use gt_docs::mdn_bcd::{
    Baseline, MdnDocMeta, doc_index_json_url, fetch_mdn_doc_meta_from, format_baseline,
};
use gt_docs::testkit::stub;
use gt_net::logger_capture::captured;
use gt_net::stub::{Reply, Stub};

fn json(body: &str) -> Reply {
    Reply::ok(body).header("content-type", "application/json")
}

/// A stub that serves one JSON body at `path` and 404 elsewhere.
async fn serving(path: &'static str, body: &'static str) -> Stub {
    stub(move |seen| {
        if seen.path == path {
            json(body)
        } else {
            Reply::status(404)
        }
    })
    .await
}

fn logged_error(needle: &str, msg: &str) -> Vec<String> {
    captured(needle)
        .into_iter()
        .filter(|e| e.msg == msg)
        .filter_map(|e| {
            e.fields
                .iter()
                .find(|(k, _)| k == "error")
                .and_then(|(_, v)| v.as_str().map(str::to_string))
        })
        .collect()
}

#[test]
fn only_mozilla_pages_have_an_index_json() {
    let base = "https://developer.mozilla.org/en-US/docs/Web/API/fetch";
    let want = Some(format!("{base}/index.json"));
    assert_eq!(doc_index_json_url(base), want);
    assert_eq!(doc_index_json_url(&format!("{base}/")), want);
    assert_eq!(doc_index_json_url(&format!("{base}?q=1#top")), want);
    assert_eq!(doc_index_json_url(&format!("{base}/index.json")), want);
    assert_eq!(
        doc_index_json_url("https://mozilla.org/x"),
        Some("https://mozilla.org/x/index.json".to_string())
    );
    for other in [
        "https://evilmozilla.org/x",
        "https://example.com/mozilla.org",
        "nope",
        "",
    ] {
        assert_eq!(doc_index_json_url(other), None, "{other}");
    }
}

#[tokio::test]
async fn the_page_meta_carries_title_summary_compat_paths_and_baseline() {
    let s = serving(
        "/index.json",
        r#"{"doc":{"pageTitle":"fetch()","summary":"Fetches a resource.","browserCompat":["api.fetch",5,"api.Request"],"baseline":{"baseline":"high","baseline_low_date":"2018-03-01","baseline_high_date":"2020-09-01"}}}"#,
    )
    .await;
    let got =
        fetch_mdn_doc_meta_from(&s.url("/index.json"), "https://developer.mozilla.org/x").await;
    assert_eq!(
        got,
        Some(MdnDocMeta {
            title: "fetch()".to_string(),
            summary: "Fetches a resource.".to_string(),
            browser_compat: vec!["api.fetch".to_string(), "api.Request".to_string()],
            baseline: Some(Baseline {
                level: "high".to_string(),
                low_date: Some("2018-03-01".to_string()),
                high_date: Some("2020-09-01".to_string())
            }),
            mdn_url: "https://developer.mozilla.org/x".to_string(),
        })
    );
}

#[tokio::test]
async fn a_sparse_page_gets_empty_strings_and_the_baseline_levels_fold_to_three() {
    let s = serving(
        "/low.json",
        r#"{"doc":{"baseline":{"baseline":"low","baseline_low_date":"2023-01-01"}}}"#,
    )
    .await;
    let low = fetch_mdn_doc_meta_from(&s.url("/low.json"), "u")
        .await
        .expect("meta");
    assert_eq!(
        (
            low.title.as_str(),
            low.summary.as_str(),
            low.browser_compat.len()
        ),
        ("", "", 0)
    );
    assert_eq!(
        low.baseline,
        Some(Baseline {
            level: "low".to_string(),
            low_date: Some("2023-01-01".to_string()),
            high_date: None
        })
    );
    for (body, level) in [
        (r#"{"doc":{"baseline":{"baseline":false}}}"#, "limited"),
        (r#"{"doc":{"baseline":{}}}"#, "limited"),
    ] {
        let t = stub(move |_| json(body)).await;
        let got = fetch_mdn_doc_meta_from(&t.url("/any"), "u")
            .await
            .expect("meta");
        assert_eq!(
            got.baseline.map(|b| b.level),
            Some(level.to_string()),
            "{body}"
        );
    }
    let plain = stub(|_| json(r#"{"doc":{"baseline":false,"browserCompat":"api.fetch"}}"#)).await;
    let got = fetch_mdn_doc_meta_from(&plain.url("/any"), "u")
        .await
        .expect("meta");
    assert_eq!((got.baseline, got.browser_compat.len()), (None, 0));
}

#[tokio::test]
async fn a_page_without_a_doc_or_an_unreadable_answer_is_none_and_the_failures_are_logged() {
    for body in [r#"{}"#, r#"{"doc":"text"}"#, r#"{"doc":null}"#, "[]"] {
        let s = stub(move |_| json(body)).await;
        assert_eq!(
            fetch_mdn_doc_meta_from(&s.url("/any"), "u").await,
            None,
            "{body}"
        );
    }
    let null = stub(|_| json("null")).await;
    assert_eq!(fetch_mdn_doc_meta_from(&null.url("/null"), "u").await, None);
    assert_eq!(
        logged_error(&null.url("/null"), "mdn-bcd.doc_meta_failed"),
        ["Cannot read properties of null (reading 'doc')"]
    );
    let gone = stub(|_| Reply::status(404)).await;
    assert_eq!(fetch_mdn_doc_meta_from(&gone.url("/gone"), "u").await, None);
    assert_eq!(
        logged_error(&gone.url("/gone"), "mdn-bcd.doc_meta_failed"),
        [format!("HTTP 404 for {}", gone.url("/gone"))]
    );
}

#[test]
fn baseline_sentences() {
    let level = |level: &str, low: Option<&str>, high: Option<&str>| {
        format_baseline(Some(&Baseline {
            level: level.to_string(),
            low_date: low.map(str::to_string),
            high_date: high.map(str::to_string),
        }))
    };
    assert_eq!(format_baseline(None), "");
    assert_eq!(
        level("high", None, Some("2020-07-01")),
        "Baseline: Widely available since 2020-07-01 (supported across all major browsers)."
    );
    assert_eq!(
        level("high", None, None),
        "Baseline: Widely available (supported across all major browsers)."
    );
    assert_eq!(
        level("high", None, Some("")),
        "Baseline: Widely available (supported across all major browsers)."
    );
    assert_eq!(
        level("low", Some("2023-01-01"), Some("x")),
        "Baseline: Newly available since 2023-01-01 (recently reached cross-browser support)."
    );
    assert_eq!(
        level("low", None, None),
        "Baseline: Newly available (recently reached cross-browser support)."
    );
    assert_eq!(
        level("limited", None, None),
        "Baseline: Limited availability (not yet supported in all major browsers)."
    );
    assert_eq!(
        level("weird", Some("a"), Some("b")),
        "Baseline: Limited availability (not yet supported in all major browsers)."
    );
}
