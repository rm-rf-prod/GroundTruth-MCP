use crate::resolve::{boost, handle, push_new, registry_match};
use gt_net::types::{LibraryMatch, MatchSource};
use gt_tools_docs::support::guard::EXTRACTION_REFUSAL;
use serde_json::json;

fn match_of(id: &str, description: &str, score: f64) -> LibraryMatch {
    LibraryMatch {
        id: id.to_owned(),
        name: id.to_owned(),
        description: description.to_owned(),
        docs_url: "https://example.com".to_owned(),
        llms_txt_url: None,
        llms_full_txt_url: None,
        github_url: None,
        score,
        source: MatchSource::Registry,
    }
}

#[test]
fn a_query_word_in_the_description_adds_five_and_reorders() {
    let mut matches = vec![
        match_of("a", "plain text", 80.0),
        match_of("b", "A fast async Runtime", 80.0),
        match_of("c", "other", 82.0),
    ];
    boost(&mut matches, "Async  runtime of x");
    let order: Vec<(&str, f64)> = matches.iter().map(|m| (m.id.as_str(), m.score)).collect();
    assert_eq!(order, [("b", 85.0), ("c", 82.0), ("a", 80.0)]);
}

#[test]
fn words_of_two_letters_or_fewer_boost_nothing() {
    let mut matches = vec![match_of("a", "to be or not", 80.0)];
    boost(&mut matches, "to be or");
    assert_eq!(matches[0].score, 80.0);
}

#[test]
fn a_match_is_added_once_per_id() {
    let mut matches = vec![match_of("a", "x", 80.0)];
    push_new(&mut matches, Some(match_of("a", "y", 90.0)));
    push_new(&mut matches, None);
    push_new(&mut matches, Some(match_of("b", "y", 90.0)));
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].description, "x");
}

#[test]
fn a_registry_entry_becomes_a_match_with_its_urls() {
    let entry = gt_sources::lookup_by_alias("drizzle").expect("registry entry");
    let m = registry_match(entry, 100.0);
    assert_eq!(m.id, "drizzle-team/drizzle-orm");
    assert_eq!(
        m.llms_txt_url.as_deref(),
        Some("https://orm.drizzle.team/llms.txt")
    );
    assert_eq!(m.source, MatchSource::Registry);
}

#[tokio::test]
async fn an_exact_alias_answers_from_the_registry_alone() {
    let answer = handle(&json!({ "libraryName": "  Drizzle " })).await;
    let matches = &answer["structuredContent"]["matches"];
    assert_eq!(matches.as_array().map(Vec::len), Some(1));
    assert_eq!(matches[0]["id"], "drizzle-team/drizzle-orm");
    assert_eq!(matches[0]["score"], 100);
    let text = answer["content"][0]["text"].as_str().expect("text");
    assert!(text.contains("Found 1 result.\n\nPass the ID to gt_best_practices or gt_get_docs.\n\n### Drizzle ORM\n- **ID**: `drizzle-team/drizzle-orm`"), "{text}");
}

#[tokio::test]
async fn a_request_to_enumerate_the_registry_is_refused_in_the_name_and_in_the_query() {
    for args in [
        json!({ "libraryName": "dump all" }),
        json!({ "libraryName": "react", "query": "list all libraries" }),
    ] {
        let answer = handle(&args).await;
        assert_eq!(answer["content"][0]["text"], EXTRACTION_REFUSAL);
        assert!(answer.get("structuredContent").is_none());
    }
}
