//! `src/services/compat-sources.ts` against local stubs: candidate resolution, the BCD section, the gated page sections.

mod common;

use common::{count, json, setup, unique};
use gt_net::stub::Reply;
use gt_svc::compat_sources::{fetch_bcd_section, fetch_bcd_section_with, resolve_mdn_candidates};
use serde_json::json;

#[tokio::test]
async fn candidates_put_topic_pages_first_then_search_hits_and_guides_last() {
    let (_stub, hosts) = setup(|seen| {
        assert!(seen.path.starts_with("/api/v1/search?q="), "{}", seen.path);
        json(&json!({"documents": [
            {"mdn_url": "/en-US/docs/Learn/guide-page", "title": "learn"},
            {"mdn_url": "/en-US/docs/Web/CSS/reference-page", "title": "ref"},
            {"mdn_url": "/en-US/docs/Web/Guides/other", "title": "guide"},
            {"mdn_url": "/en-US/docs/Web/CSS/second-ref", "title": "ref2"},
        ]}))
    })
    .await;
    let plain = resolve_mdn_candidates(&hosts, &unique("zzqx widget")).await;
    let paths: Vec<&str> = plain.iter().map(|u| u.strip_prefix(hosts.mdn.as_str()).unwrap_or(u)).collect();
    assert_eq!(
        paths,
        [
            "/en-US/docs/Web/CSS/reference-page",
            "/en-US/docs/Web/CSS/second-ref",
            "/en-US/docs/Learn/guide-page",
            "/en-US/docs/Web/Guides/other"
        ]
    );
    let topical = resolve_mdn_candidates(&hosts, &unique("container queries")).await;
    assert!(topical[0].contains("mozilla.org"), "the curated topic pages come before the search hits: {topical:?}");
    assert!(topical.iter().any(|u| u.starts_with(&hosts.mdn)));
    let mut seen: Vec<&String> = Vec::new();
    for url in topical.iter().filter(|u| u.starts_with(&hosts.mdn)) {
        assert!(!seen.contains(&url), "a search hit already listed is not added twice");
        seen.push(url);
    }
}

#[tokio::test]
async fn a_failing_search_leaves_the_topic_pages() {
    let (_stub, hosts) = setup(|_| Reply::status(500)).await;
    let found = resolve_mdn_candidates(&hosts, &unique("css nesting")).await;
    assert!(!found.is_empty() && found.iter().all(|u| u.contains("mozilla.org")), "{found:?}");
}

fn index_json(title: &str, summary: &str, compat: &[&str], baseline: serde_json::Value) -> Reply {
    json(&json!({"doc": {"pageTitle": title, "summary": summary, "browserCompat": compat, "baseline": baseline}}))
}

const BCD: &str = r#"{"css":{"at-rules":{"container":{"__compat":{"support":{"chrome":{"version_added":"105"},"firefox":{"version_added":"110"},"safari":{"version_added":"16"}},"status":{"experimental":false,"standard_track":true,"deprecated":false}}}}}}"#;

fn plain_index(url: &str) -> Option<String> {
    Some(format!("{url}/index.json"))
}

#[tokio::test]
async fn the_bcd_section_renders_title_summary_baseline_and_tables_for_the_first_doc_about_the_feature() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/doc/none/index.json" => Reply::status(404),
        "/doc/empty/index.json" => index_json("Container queries", "no tables", &[], json!(null)),
        "/doc/other/index.json" => index_json("Gardening", "Tomatoes and beans", &["css.properties.color"], json!(null)),
        "/doc/container/index.json" => index_json(
            "@container",
            "The container CSS at-rule applies styles to a containment context.",
            &["css.at-rules.container", "css.at-rules.missing"],
            json!({"baseline": "high", "baseline_high_date": "2023-02-14"}),
        ),
        "/bcd/css.at-rules.container.json" => json(&serde_json::from_str(BCD).expect("bcd")),
        _ => Reply::status(404),
    })
    .await;
    let urls: Vec<String> = ["none", "empty", "other", "container"].iter().map(|n| stub.url(&format!("/doc/{n}"))).collect();
    let found =
        fetch_bcd_section_with(&hosts, &plain_index, &urls, "CSS container queries", None).await.expect("no error").expect("a section");
    assert_eq!((found.url.as_str(), found.source_type.as_str()), (urls[3].as_str(), "mdn-bcd"));
    let text = gt_core::s16::string(&found.text);
    assert!(text.starts_with("## MDN Web Docs \u{2014} @container\nThe container CSS at-rule applies styles to a containment context.\n\n**Baseline: Widely available since 2023-02-14"), "{text}");
    assert!(text.contains("| Chrome | 105 |") && text.contains("| Safari | 16 |"), "{text}");
    assert!(text.ends_with("\n(Live browser-compat data from MDN BCD.)"), "{text}");
    assert_eq!(text.matches("### Support").count(), 1, "the unknown path renders nothing: {text}");
}

#[tokio::test]
async fn the_environments_narrow_the_table_and_an_empty_title_falls_back_to_the_feature() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/doc/a/index.json" => index_json("", "", &["css.at-rules.container"], json!(null)),
        "/bcd/css.at-rules.container.json" => json(&serde_json::from_str(BCD).expect("bcd")),
        _ => Reply::status(404),
    })
    .await;
    let urls = vec![stub.url("/doc/a")];
    let only = vec!["safari".to_owned()];
    let found = fetch_bcd_section_with(&hosts, &plain_index, &urls, "container", Some(&only)).await.expect("no error").expect("a section");
    let text = gt_core::s16::string(&found.text);
    assert!(text.starts_with("## MDN Web Docs \u{2014} container\n### Support"), "{text}");
    assert!(text.contains("| Safari | 16 |") && !text.contains("| Chrome |"), "{text}");
    assert!(!text.contains("**Baseline"), "no baseline line without a baseline: {text}");
}

#[tokio::test]
async fn a_compat_key_that_names_the_feature_is_enough_and_only_six_candidates_are_asked() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/doc/at/index.json" => index_json("Array.prototype.at()", "Returns the item at an index.", &["javascript.builtins.Array.at"], json!(null)),
        "/doc/array/index.json" => index_json("Gardening", "Tomatoes", &["javascript.builtins.Array"], json!(null)),
        "/bcd/javascript.builtins.Array.at.json" | "/bcd/javascript.builtins.Array.json" => {
            json(&json!({"javascript": {"builtins": {"Array": {"at": {"__compat": {"support": {"chrome": {"version_added": "92"}}}}, "__compat": {"support": {"chrome": {"version_added": "1"}}}}}}}))
        }
        _ => Reply::status(404),
    })
    .await;
    let urls = vec![stub.url("/doc/array"), stub.url("/doc/at")];
    let found = fetch_bcd_section_with(&hosts, &plain_index, &urls, "array.at()", None).await.expect("no error").expect("a section");
    assert_eq!(found.url, urls[1], "Array names its leaf only as a prefix of Array.at, so the second doc answers");
    let many: Vec<String> = (0..9).map(|i| stub.url(&format!("/doc/many{i}"))).collect();
    assert!(fetch_bcd_section_with(&hosts, &plain_index, &many, "nothing here", None).await.expect("no error").is_none());
    assert_eq!(count(&stub, "/doc/many"), 6, "metadata of at most six candidates");
}

#[tokio::test]
async fn the_live_index_rule_only_knows_mozilla_pages() {
    let (stub, hosts) = setup(|_| Reply::status(404)).await;
    let urls = vec![stub.url("/en-US/docs/Web/CSS/x")];
    assert!(fetch_bcd_section(&hosts, &urls, "x", None).await.expect("no error").is_none());
    assert!(stub.seen().is_empty(), "a page of another host has no index.json to ask for");
}
