use crate::search::{cache_key, handle, remembered};
use gt_net::cache::doc_cache;
use gt_net::constants::{cache_ttls, default_token_limit};
use serde_json::{Value, json};

fn seed(query: &str, tokens: f64, sources: &Value) {
    doc_cache().set_ttl(
        &cache_key(query, tokens),
        sources.to_string(),
        cache_ttls::SEARCH_RESULT,
    );
}

fn text(answer: &Value) -> &str {
    answer["content"][0]["text"].as_str().expect("text")
}

#[test]
fn a_query_is_remembered_in_its_lowercase_whitespace_folded_form() {
    let a = cache_key("  Tokio   SPAWN\tBlocking ", 5000.0);
    assert_eq!(a, cache_key("tokio spawn blocking", 5000.0));
    assert!(
        a.starts_with("search-final:") && a.ends_with(":5000"),
        "{a}"
    );
    assert_ne!(a, cache_key("tokio spawn blocking", 4000.0));
    assert!(cache_key("x", 1.5).ends_with(":1.5"));
}

#[test]
fn only_a_list_of_complete_sources_is_remembered() {
    let ok = remembered(r#"[{"source":"MDN","url":"u","content":"c","extra":1}]"#).expect("list");
    assert_eq!(
        (
            ok[0].source.as_str(),
            ok[0].url.as_str(),
            ok[0].content.as_str()
        ),
        ("MDN", "u", "c")
    );
    assert_eq!(remembered("[]").map(|l| l.len()), Some(0));
    for bad in [
        "",
        "{}",
        "null",
        "[1]",
        r#"[{"source":"a","url":"b"}]"#,
        r#"[{"source":"a","url":"b","content":2}]"#,
    ] {
        assert!(remembered(bad).is_none(), "{bad}");
    }
}

#[tokio::test]
async fn a_remembered_answer_is_reported_with_its_evidence() {
    let sources = json!([
        { "source": "MDN", "url": "https://developer.mozilla.org/a", "content": "tokio spawn blocking runs blocking code on a thread pool" },
        { "source": "Docs", "url": "https://docs.example.com/b", "content": "more about tokio spawn blocking" },
    ]);
    seed("tokio spawn blocking", default_token_limit(), &sources);
    let answer = handle(&json!({ "query": "tokio spawn blocking" })).await;
    let structured = &answer["structuredContent"];
    assert_eq!(structured["query"], "tokio spawn blocking");
    assert_eq!(
        structured["sources"][1],
        json!({ "name": "Docs", "url": "https://docs.example.com/b", "content": "more about tokio spawn blocking" })
    );
    assert_eq!(structured["evidence"]["verdict"], "strong");
    assert_eq!(structured["evidence"]["ok"], true);
    let text = text(&answer);
    assert!(text.starts_with("# Search: tokio spawn blocking\n> Found 2 sources\n\n---\n## MDN\n> Source: https://developer.mozilla.org/a\n\ntokio spawn"), "{text}");
    assert!(
        text.contains("\n\n---\n\n## Docs\n> Source: https://docs.example.com/b\n\n"),
        "{text}"
    );
    assert!(text.contains("## Evidence"), "{text}");
}

#[tokio::test]
async fn a_source_that_never_mentions_the_query_is_a_miss_and_the_token_budget_is_part_of_the_key()
{
    let sources = json!([{ "source": "Blog", "url": "https://blog.example.com/x", "content": "completely unrelated gardening notes" }]);
    seed("zzq flurble wombat", 777.0, &sources);
    let answer = handle(&json!({ "query": "zzq flurble wombat", "tokens": 777 })).await;
    assert_eq!(answer["structuredContent"]["evidence"]["verdict"], "miss");
    assert_eq!(answer["structuredContent"]["evidence"]["ok"], false);
    assert!(
        text(&answer).starts_with("# Search: zzq flurble wombat\n> Found 1 source\n"),
        "{}",
        text(&answer)
    );
}

#[tokio::test]
async fn some_words_found_is_weak_and_none_is_a_miss() {
    let sources = json!([{ "source": "Blog", "url": "https://blog.example.com/y", "content": "wombat facts and nothing else of note" }]);
    seed("wombat quokka numbat dingo emu", 778.0, &sources);
    let answer = handle(&json!({ "query": "wombat quokka numbat dingo emu", "tokens": 778 })).await;
    let evidence = &answer["structuredContent"]["evidence"];
    assert_eq!(evidence["verdict"], "weak");
    assert_eq!(evidence["ok"], false);
    assert!(
        evidence["matchRatio"]
            .as_f64()
            .is_some_and(|r| r > 0.0 && r < 0.5),
        "{evidence}"
    );
}
