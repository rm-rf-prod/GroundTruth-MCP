use super::*;
use gt_core::js::undefined;
use serde_json::json;

fn ids(found: Vec<Value>) -> Vec<String> {
    found
        .iter()
        .map(|e| e["id"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn search(query: Value, limit: Value, min: Value) -> Vec<String> {
    ids(fuzzy_search(query, limit, min).unwrap())
}

#[test]
fn lookup_by_id_takes_any_key_like_map_get() {
    assert_eq!(
        lookup_by_id(json!("facebook/react")).unwrap().unwrap()["name"],
        "React"
    );
    for key in [
        json!("Facebook/React"),
        json!("react"),
        json!(""),
        json!(5),
        json!(null),
        undefined(),
        json!(["react"]),
        json!({"id": "react"}),
    ] {
        assert!(lookup_by_id(key).unwrap().is_none());
    }
}

#[test]
fn lookup_by_alias_lowercases_a_string_and_throws_on_the_rest() {
    let found = lookup_by_alias(json!("REACT")).unwrap().unwrap();
    assert_eq!(found["id"], "facebook/react");
    assert!(lookup_by_alias(json!("no such library")).unwrap().is_none());
    assert_eq!(
        lookup_by_alias(undefined()).unwrap_err(),
        "TypeError: Cannot read properties of undefined (reading 'toLowerCase')"
    );
    assert_eq!(
        lookup_by_alias(json!(null)).unwrap_err(),
        "TypeError: Cannot read properties of null (reading 'toLowerCase')"
    );
    for wrong in [json!(7), json!(true), json!([]), json!({})] {
        assert_eq!(
            lookup_by_alias(wrong).unwrap_err(),
            "TypeError: name.toLowerCase is not a function"
        );
    }
}

#[test]
fn fuzzy_search_throws_like_the_original_on_a_wrong_query() {
    assert_eq!(
        fuzzy_search(undefined(), undefined(), undefined()).unwrap_err(),
        "TypeError: Cannot read properties of undefined (reading 'toLowerCase')"
    );
    assert_eq!(
        fuzzy_search(json!(3), undefined(), undefined()).unwrap_err(),
        "TypeError: query.toLowerCase is not a function"
    );
}

#[test]
fn fuzzy_search_defaults_to_five_results() {
    let all = search(json!("a"), undefined(), undefined());
    assert_eq!(all.len(), 5);
    assert_eq!(
        search(json!("react"), undefined(), undefined())[0],
        "facebook/react"
    );
}

#[test]
fn limit_is_read_as_a_javascript_number() {
    let n = |limit: Value| search(json!("a"), limit, undefined()).len();
    assert_eq!(n(json!(2)), 2);
    assert_eq!(n(json!("3")), 3);
    assert_eq!(n(json!(2.9)), 2);
    assert_eq!(n(json!(true)), 1);
    for zero in [
        json!(null),
        json!(0),
        json!([]),
        json!(""),
        json!({}),
        json!("x"),
        json!(-0.5),
    ] {
        assert_eq!(n(zero), 0);
    }
    let every = n(json!(100_000));
    assert!(every > 100);
    assert_eq!((n(json!(-1)), n(json!(-2))), (every - 1, every - 2));
}

#[test]
fn min_score_is_read_as_a_javascript_number() {
    let n = |min: Value| search(json!("react"), json!(10_000), min).len();
    let normal = n(undefined());
    assert!(normal > 1);
    assert_eq!(n(json!(null)), n(json!(0)));
    assert!(n(json!(0)) >= normal);
    assert_eq!(n(json!("1")), normal);
    assert!(n(json!(100)) < normal);
    assert_eq!(n(json!(1e9)), 0);
    assert_eq!(n(json!({})), 0);
}

#[test]
fn version_doc_suffixes_drops_one_leading_v_and_throws_on_a_non_string() {
    let found = version_doc_suffixes(json!("v2.1")).unwrap();
    assert_eq!(found.len(), 5);
    assert_eq!(found, version_doc_suffixes(json!("2.1")).unwrap());
    assert_eq!(
        version_doc_suffixes(undefined()).unwrap_err(),
        "TypeError: Cannot read properties of undefined (reading 'replace')"
    );
    assert_eq!(
        version_doc_suffixes(json!(2)).unwrap_err(),
        "TypeError: toVersion.replace is not a function"
    );
}
