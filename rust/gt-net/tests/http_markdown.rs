//! `docsifyToRaw`, `directToMarkdown` and `hashContent` against the original's output
//! (tests/data/markdown-expected.json, made by tools/gen-markdown-expected.mts).

use gt_net::http::markdown::{
    DirectMd, convert_direct, direct_to_markdown, docsify_to_raw, full_direct,
};
use gt_net::http::request::hash_content;
use gt_net::http::try_fetch::FetchedText;
use serde_json::Value;

fn expected() -> Value {
    serde_json::from_str(include_str!("data/markdown-expected.json")).expect("expected data")
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().expect("string field")
}

#[test]
fn docsify_to_raw_matches_the_original() {
    let data = expected();
    let rows = data["docsify"].as_array().expect("docsify rows");
    assert!(rows.len() >= 20);
    for row in rows {
        let url = row[0].as_str().expect("url");
        assert_eq!(
            docsify_to_raw(url).as_deref(),
            row[1].as_str(),
            "docsifyToRaw({url:?})"
        );
    }
}

#[test]
fn direct_to_markdown_matches_the_original() {
    let data = expected();
    let rows = data["direct"].as_array().expect("direct rows");
    let (mut hits, mut thin) = (0, 0);
    for (i, row) in rows.iter().enumerate() {
        let page = FetchedText {
            text: text(row, "text").to_string(),
            content_type: text(row, "contentType").to_string(),
        };
        assert_eq!(
            direct_to_markdown(&page).as_deref(),
            row["md"].as_str(),
            "directToMarkdown, page {i}"
        );
        if row["md"].is_string() {
            hits += 1;
        }
        if row["thin"].as_bool() == Some(true) {
            thin += 1;
            let direct = convert_direct(&page).expect("a thin page still converts");
            assert!(direct.thin, "page {i} is thin");
            assert_eq!(Some(direct.md.as_str()), row["converted"].as_str());
            assert_eq!(full_direct(&Some(direct)), None);
        }
    }
    assert_eq!((hits, thin), (6, 2));
}

#[test]
fn full_direct_hands_thin_conversions_to_jina() {
    let usable = Some(DirectMd {
        md: "x".into(),
        thin: false,
    });
    let thin = Some(DirectMd {
        md: "x".into(),
        thin: true,
    });
    assert_eq!(full_direct(&usable).as_deref(), Some("x"));
    assert_eq!(full_direct(&thin), None);
    assert_eq!(full_direct(&None), None);
}

#[test]
fn hash_content_matches_the_original() {
    let data = expected();
    let rows = data["hashes"].as_array().expect("hash rows");
    assert_eq!(rows.len(), 5);
    for row in rows {
        let input = row[0].as_str().expect("input");
        assert_eq!(
            hash_content(input),
            row[1].as_str().expect("hash"),
            "{input:?}"
        );
    }
}
