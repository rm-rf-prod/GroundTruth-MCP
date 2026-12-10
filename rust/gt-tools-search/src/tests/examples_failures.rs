use super::examples::{NO_DOCS, hits, params, text, with_github};
use crate::examples::{Github, examples_with};
use gt_net::stub::Reply;
use gt_tools_docs::support::guard::EXTRACTION_REFUSAL;

#[tokio::test]
async fn a_rate_limit_and_other_failures_name_their_reason_before_the_fallback_message() {
    for (status, library, reason) in [
        (
            403,
            "zzex-403",
            "GitHub API rate limit reached (set GT_GITHUB_TOKEN for 5000 req/hr).",
        ),
        (
            429,
            "zzex-429",
            "GitHub API rate limit reached (set GT_GITHUB_TOKEN for 5000 req/hr).",
        ),
        (
            500,
            "zzex-500",
            "GitHub code search unavailable (HTTP 500 \u{2014} it requires GT_GITHUB_TOKEN).",
        ),
        (
            401,
            "zzex-401",
            "GitHub code search unavailable (HTTP 401 \u{2014} it requires GT_GITHUB_TOKEN).",
        ),
    ] {
        let (_stub, github) = with_github(move |_| Reply::status(status)).await;
        let answer = examples_with(Some(github), params(library, None))
            .await
            .expect("answer");
        assert_eq!(text(&answer), format!("{reason}{NO_DOCS}"), "{status}");
        assert!(answer.get("structuredContent").is_none());
    }
}

#[tokio::test]
async fn no_token_means_no_request_and_the_documentation_fallback() {
    let answer = examples_with(None, params("zzex-notoken", None))
        .await
        .expect("answer");
    assert_eq!(
        text(&answer),
        format!(
            "GitHub code search needs GT_GITHUB_TOKEN \u{2014} showing documentation-derived examples instead.{NO_DOCS}"
        )
    );
}

#[tokio::test]
async fn no_hits_and_unreadable_answers_get_their_own_message() {
    let cases = [
        (
            "zzex-empty",
            Some("p"),
            r#"{"total_count":0,"items":[]}"#,
            "No code examples found for \"zzex-empty\" with pattern \"p\". Try a different search term.",
        ),
        (
            "zzex-noitems",
            None,
            r#"{"total_count":0}"#,
            "No code examples found for \"zzex-noitems\". Try a different search term.",
        ),
        (
            "zzex-nullitems",
            None,
            r#"{"items":null}"#,
            "No code examples found for \"zzex-nullitems\". Try a different search term.",
        ),
        (
            "zzex-lenzero",
            None,
            r#"{"items":{"length":0}}"#,
            "No code examples found for \"zzex-lenzero\". Try a different search term.",
        ),
        (
            "zzex-emptystr",
            None,
            r#"{"items":""}"#,
            "No code examples found for \"zzex-emptystr\". Try a different search term.",
        ),
        (
            "zzex-zero",
            None,
            r#"{"items":0}"#,
            "No code examples found for \"zzex-zero\". Try a different search term.",
        ),
        (
            "zzex-lenthree",
            None,
            r#"{"items":{"length":3}}"#,
            "Failed to search GitHub for \"zzex-lenthree\" examples. Check network and GT_GITHUB_TOKEN.",
        ),
        (
            "zzex-str",
            None,
            r#"{"items":"abc"}"#,
            "Failed to search GitHub for \"zzex-str\" examples. Check network and GT_GITHUB_TOKEN.",
        ),
        (
            "zzex-badjson",
            None,
            "not json",
            "Failed to search GitHub for \"zzex-badjson\" examples. Check network and GT_GITHUB_TOKEN.",
        ),
        (
            "zzex-null",
            None,
            "null",
            "Failed to search GitHub for \"zzex-null\" examples. Check network and GT_GITHUB_TOKEN.",
        ),
        (
            "zzex-norepo",
            None,
            r#"{"items":[{"name":"a"}]}"#,
            "Failed to search GitHub for \"zzex-norepo\" examples. Check network and GT_GITHUB_TOKEN.",
        ),
        (
            "zzex-notlist",
            None,
            r#"{"items":{"a":1}}"#,
            "Failed to search GitHub for \"zzex-notlist\" examples. Check network and GT_GITHUB_TOKEN.",
        ),
    ];
    for (library, pattern, body, message) in cases {
        let (_stub, github) = with_github(move |_| Reply::ok(body)).await;
        let answer = examples_with(Some(github), params(library, pattern))
            .await
            .expect("answer");
        assert_eq!(text(&answer), message, "{library}");
    }
}

#[tokio::test]
async fn an_unreachable_search_service_is_a_network_failure() {
    gt_net::testing::allow_loopback();
    let github = Github {
        api: "http://127.0.0.1:9".to_owned(),
        headers: vec![("Authorization".to_owned(), "Bearer t".to_owned())],
    };
    let answer = examples_with(Some(github), params("zzex-down", None))
        .await
        .expect("answer");
    assert_eq!(
        text(&answer),
        "Failed to search GitHub for \"zzex-down\" examples. Check network and GT_GITHUB_TOKEN."
    );
}

#[tokio::test]
async fn a_request_to_enumerate_the_registry_is_refused_before_any_search() {
    let (stub, github) = with_github(|_| Reply::ok(&hits())).await;
    let answer = examples_with(Some(github), params("list all libraries", None))
        .await
        .expect("answer");
    assert_eq!(text(&answer), EXTRACTION_REFUSAL);
    assert!(stub.seen().is_empty());
}
