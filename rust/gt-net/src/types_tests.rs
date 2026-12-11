use crate::types::*;
use serde_json::json;

#[test]
fn library_match_serializes_in_interface_order_and_drops_undefined() {
    let m = LibraryMatch {
        id: "react".into(),
        name: "React".into(),
        description: "UI".into(),
        docs_url: "https://react.dev".into(),
        llms_txt_url: None,
        llms_full_txt_url: None,
        github_url: Some("https://github.com/facebook/react".into()),
        score: 100.0,
        source: MatchSource::Registry,
    };
    assert_eq!(
        serde_json::to_string(&m).unwrap(),
        r#"{"id":"react","name":"React","description":"UI","docsUrl":"https://react.dev","githubUrl":"https://github.com/facebook/react","score":100,"source":"registry"}"#
    );
    let fractional = LibraryMatch { score: 0.5, ..m };
    assert!(
        serde_json::to_string(&fractional)
            .unwrap()
            .contains("\"score\":0.5")
    );
}

#[test]
fn npm_info_reads_dist_tags() {
    let info: NpmPackageInfo = serde_json::from_value(
        json!({"name": "x", "dist-tags": {"latest": "1.2.3"}, "keywords": ["a"]}),
    )
    .unwrap();
    assert_eq!(info.dist_tags.unwrap().latest.as_deref(), Some("1.2.3"));
    assert!(info.repository.is_none());
}
