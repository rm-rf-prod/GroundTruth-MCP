//! `src/services/github.ts` against a local stub: README and file reads, the API fallback, the rate-limit pause.

use gt_docs::github::GitHubApi;
use gt_docs::testkit::{hosts, prose, stub};
use gt_net::stub::Reply;
use gt_net::types::SourceType;

#[tokio::test]
async fn a_readme_is_read_raw_from_head_and_reports_its_raw_url() {
    let body = prose("readme", 400);
    let reply = body.clone();
    let s = stub(move |seen| {
        if seen.path == "/raw/o/r/HEAD/README.md" {
            Reply::ok(&reply)
        } else {
            Reply::status(404)
        }
    })
    .await;
    let api = GitHubApi::new(&hosts(&s));
    let got = api
        .fetch_content("https://github.com/o/r#readme", "README.md", false)
        .await
        .expect("a result");
    assert_eq!(got.content, body);
    assert_eq!(got.url, s.url("/raw/o/r/HEAD/README.md"));
    assert_eq!(got.source_type, SourceType::GithubReadme);
    assert_eq!(s.seen().len(), 1);
}

#[tokio::test]
async fn a_repo_url_with_a_dot_git_suffix_and_a_query_names_the_same_repo() {
    let body = prose("dot git readme", 300);
    let reply = body.clone();
    let s = stub(move |seen| {
        if seen.path == "/raw/o/r2/HEAD/README.md" {
            Reply::ok(&reply)
        } else {
            Reply::status(404)
        }
    })
    .await;
    let api = GitHubApi::new(&hosts(&s));
    let got = api
        .fetch_content("https://github.com/o/r2.git?tab=readme", "README.md", false)
        .await;
    assert_eq!(got.expect("a result").content, body);
}

#[tokio::test]
async fn the_api_answers_when_raw_does_not_and_its_readme_endpoint_is_used_for_readmes() {
    let s = stub(|seen| match seen.path.as_str() {
        "/api/repos/o/r3/readme" => Reply::ok("from the api"),
        _ => Reply::status(404),
    })
    .await;
    let api = GitHubApi::new(&hosts(&s));
    let got = api
        .fetch_content("https://github.com/o/r3", "README.md", false)
        .await
        .expect("a result");
    assert_eq!(got.content, "from the api");
    assert_eq!(got.url, s.url("/api/repos/o/r3/readme"));
    let seen = s.seen();
    let api_call = seen
        .iter()
        .find(|r| r.path.starts_with("/api"))
        .expect("an api call");
    assert_eq!(
        api_call.header("accept"),
        Some("application/vnd.github.raw+json")
    );
}

#[tokio::test]
async fn other_files_use_the_contents_endpoint() {
    let s = stub(|seen| {
        if seen.path == "/api/repos/o/r4/contents/docs/a.md" {
            Reply::ok("file")
        } else {
            Reply::status(404)
        }
    })
    .await;
    let api = GitHubApi::new(&hosts(&s));
    let got = api
        .fetch_content("https://github.com/o/r4", "docs/a.md", false)
        .await;
    assert_eq!(
        got.expect("a result").url,
        s.url("/api/repos/o/r4/contents/docs/a.md")
    );
}

#[tokio::test]
async fn nothing_is_fetched_for_a_dot_segment_or_a_foreign_host() {
    let s = stub(|_| Reply::ok("never")).await;
    let api = GitHubApi::new(&hosts(&s));
    assert!(
        api.fetch_content("https://github.com/o/r5", "../secret", false)
            .await
            .is_none()
    );
    assert!(
        api.fetch_content("https://github.com/o/../r5", "README.md", false)
            .await
            .is_none()
    );
    assert!(
        api.fetch_content("https://example.com/o/r5", "README.md", false)
            .await
            .is_none()
    );
    assert!(s.seen().is_empty());
}

#[tokio::test]
async fn an_empty_answer_is_no_result() {
    let s = stub(|_| Reply::ok("")).await;
    let api = GitHubApi::new(&hosts(&s));
    assert!(
        api.fetch_content("https://github.com/o/r6", "README.md", false)
            .await
            .is_none()
    );
}

#[tokio::test]
async fn anonymous_and_authenticated_reads_do_not_share_a_cache_entry() {
    let body = prose("cache keys", 300);
    let s = stub(move |_| Reply::ok(&body)).await;
    let api = GitHubApi::new(&hosts(&s));
    api.fetch_content("https://github.com/o/r7", "README.md", true)
        .await
        .expect("first");
    api.fetch_content("https://github.com/o/r7", "README.md", true)
        .await
        .expect("cached");
    assert_eq!(s.seen().len(), 1);
    api.fetch_content("https://github.com/o/r7", "README.md", false)
        .await
        .expect("anonymous");
    assert_eq!(s.seen().len(), 2);
}
