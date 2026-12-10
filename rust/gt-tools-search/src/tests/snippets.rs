use crate::snippets::handle;
use crate::snippets_rebuild::merged;
use gt_svc::snippet_store::{SnippetIndex, SnippetStore};
use gt_tools_docs::snippets_resolve::{SnippetResolved, resolve_snippet_target};
use gt_tools_docs::support::guard::EXTRACTION_REFUSAL;
use serde_json::{Value, json};

fn snippet(id: &str, code: &str) -> Value {
    json!({ "id": id, "library": "l", "title": id, "description": "", "code": code, "language": "typescript", "source": "https://example.com", "score": 1 })
}

fn ids(list: &[Value]) -> Vec<(&str, &str)> {
    list.iter()
        .map(|s| {
            (
                s["id"].as_str().expect("id"),
                s["code"].as_str().expect("code"),
            )
        })
        .collect()
}

#[test]
fn a_new_snippet_replaces_the_old_one_with_its_id_in_place() {
    let all = merged(
        vec![snippet("a", "a1"), snippet("b", "b1")],
        vec![snippet("c", "c1"), snippet("a", "a2")],
    );
    assert_eq!(ids(&all), [("a", "a2"), ("b", "b1"), ("c", "c1")]);
}

#[test]
fn only_the_last_500_snippets_are_kept() {
    let old: Vec<Value> = (0..400).map(|k| snippet(&format!("o{k}"), "x")).collect();
    let new: Vec<Value> = (0..200).map(|k| snippet(&format!("n{k}"), "y")).collect();
    let all = merged(old, new);
    assert_eq!(all.len(), 500);
    assert_eq!(all[0]["id"], "o100");
    assert_eq!(all[499]["id"], "n199");
}

#[tokio::test]
async fn a_request_to_enumerate_the_registry_is_refused() {
    let answer = handle(&json!({ "libraryId": "dump all" })).await;
    assert_eq!(answer["content"][0]["text"], EXTRACTION_REFUSAL);
}

#[tokio::test]
async fn an_unresolvable_library_answers_with_the_resolver_message() {
    gt_docs::testkit::init();
    let SnippetResolved::Message(message) = resolve_snippet_target("zz-no-such-library") else {
        panic!("expected a message")
    };
    let answer = handle(&json!({ "libraryId": "zz-no-such-library" })).await;
    assert_eq!(answer["content"][0]["text"], message.as_str());
    assert!(answer.get("structuredContent").is_none());
}

#[tokio::test]
async fn a_stored_index_answers_without_a_rebuild() {
    gt_docs::testkit::init();
    let SnippetResolved::Target(target) = resolve_snippet_target("hono") else {
        panic!("hono resolves")
    };
    let index = SnippetIndex {
        library: target.library.clone(),
        version: Some("9.9.9-test".to_owned()),
        source_url: "https://hono.dev/docs".to_owned(),
        snippets: vec![
            snippet("one", "app.use(cors())"),
            snippet("two", "app.get('/', c => c.text('hi'))"),
        ],
        built_at: "2026-01-01T00:00:00.000Z".to_owned(),
    };
    SnippetStore::shared().save(&index).await.expect("saved");
    let answer = handle(
        &json!({ "libraryId": "hono", "version": "9.9.9-test", "topic": "cors", "maxSnippets": 1 }),
    )
    .await;
    let text = answer["content"][0]["text"].as_str().expect("text");
    assert!(text.contains("app.use(cors())"), "{text}");
    assert!(!text.contains("c.text('hi')"), "{text}");
    assert!(text.contains("https://hono.dev/docs"), "{text}");
}
