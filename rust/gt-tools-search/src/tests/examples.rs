use crate::examples::{Github, Params, build_query, examples_with};
use gt_docs::testkit::stub;
use gt_net::stub::{Reply, Seen, Stub};
use serde_json::{Value, json};

pub(super) fn params(library: &str, pattern: Option<&str>) -> Params {
    Params {
        library: library.to_owned(),
        pattern: pattern.map(str::to_owned),
        language: None,
        max_results: 5.0,
    }
}

pub(super) async fn with_github(
    reply: impl Fn(&Seen) -> Reply + Send + Sync + 'static,
) -> (Stub, Github) {
    let stub = stub(reply).await;
    let github = Github {
        api: format!("http://{}", stub.addr),
        headers: vec![("Authorization".to_owned(), "Bearer test-token".to_owned())],
    };
    (stub, github)
}

pub(super) fn text(answer: &Value) -> &str {
    answer["content"][0]["text"].as_str().expect("text")
}

pub(super) const NO_DOCS: &str = " No documentation-based examples found either \u{2014} try gt_snippets with a registry libraryId, or set GT_GITHUB_TOKEN.";

pub(super) fn hits() -> String {
    json!({ "total_count": 1, "items": [{
        "name": "a.ts", "path": "src/a.ts", "html_url": "https://github.com/o/r/blob/x/src/a.ts",
        "repository": { "full_name": "o/r", "stargazers_count": 12, "description": "d" },
        "text_matches": [{ "fragment": "import thing from 'lib'" }],
    }] })
    .to_string()
}

#[test]
fn the_query_excludes_tests_and_documentation_files() {
    let tail = "-path:test -path:__test__ -path:spec -path:node_modules -path:.next -extension:md -extension:mdx -extension:markdown -extension:rst -extension:txt";
    assert_eq!(build_query("lib", None, None), format!("import lib {tail}"));
    assert_eq!(
        build_query("lib", Some("hooks"), Some("ts")),
        format!("lib hooks language:ts {tail}")
    );
    assert_eq!(
        build_query("lib", Some(""), Some("")),
        format!("import lib {tail}")
    );
}

#[tokio::test]
async fn a_search_with_a_token_renders_the_hits_then_answers_a_repeat_from_the_cache() {
    let (stub, github) = with_github(|_| Reply::ok(&hits())).await;
    let first = examples_with(Some(github.clone()), params("zzex-ok", Some("useThing")))
        .await
        .expect("answer");
    assert_eq!(
        first["structuredContent"]["results"][0],
        json!({ "repo": "o/r", "file": "src/a.ts", "url": "https://github.com/o/r/blob/x/src/a.ts", "stars": 12 })
    );
    assert_eq!(first["structuredContent"]["totalCount"], 1);
    assert!(
        text(&first).contains("## o/r (12 stars)"),
        "{}",
        text(&first)
    );
    let seen = stub.seen();
    assert_eq!(seen.len(), 1);
    assert!(
        seen[0]
            .path
            .starts_with("/search/code?q=zzex-ok%20useThing%20-path%3Atest"),
        "{}",
        seen[0].path
    );
    assert!(
        seen[0].path.ends_with("&per_page=5&sort=indexed"),
        "{}",
        seen[0].path
    );
    assert_eq!(seen[0].header("authorization"), Some("Bearer test-token"));
    assert_eq!(
        seen[0].header("accept"),
        Some("application/vnd.github.text-match+json")
    );
    let again = examples_with(Some(github), params("zzex-ok", Some("useThing")))
        .await
        .expect("answer");
    assert_eq!(text(&again), text(&first));
    assert!(again.get("structuredContent").is_none());
    assert_eq!(stub.seen().len(), 1);
}
