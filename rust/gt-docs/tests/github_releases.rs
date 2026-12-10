//! The release notes and example files of `src/services/github.ts` against a local stub.

use gt_docs::github::GitHubApi;
use gt_docs::testkit::{hosts, prose, stub};
use gt_net::logger_capture::captured_lines;
use gt_net::stub::Reply;
use serde_json::json;

fn releases_stub(
    repo: &'static str,
    body: String,
) -> impl Fn(&gt_net::stub::Seen) -> Reply + Send + Sync + 'static {
    move |seen| {
        if seen.path == format!("/api/repos/{repo}/releases?per_page=30") {
            Reply::ok(&body)
        } else {
            Reply::status(404)
        }
    }
}

#[tokio::test]
async fn three_stable_releases_are_rendered_with_dates_and_capped_bodies() {
    let long = "x".repeat(2500);
    let list = json!([
        {"tag_name": "v3.0.0-canary.1", "prerelease": true, "published_at": "2024-03-01T00:00:00Z", "body": "canary"},
        {"tag_name": "v2.1.0", "prerelease": false, "published_at": "2024-02-01T10:20:30Z", "body": "notes 2.1"},
        {"tag_name": "v2.0.1", "draft": true, "body": "draft"},
        {"tag_name": "v2.0.0", "name": "ignored", "published_at": "2024-01-15T00:00:00Z", "body": long},
        {"name": "Named only", "published_at": null, "body": ""},
        {"tag_name": "v1.0.0", "body": "fourth stable one"}
    ]);
    let s = stub(releases_stub("o/rel1", list.to_string())).await;
    let got = GitHubApi::new(&hosts(&s))
        .fetch_releases("https://github.com/o/rel1")
        .await
        .expect("notes");
    let expected = format!(
        "## Recent Releases\n\n### v2.1.0\n_Published: 2024-02-01_\nnotes 2.1\n\n### v2.0.0\n_Published: 2024-01-15_\n{}\n\n### Named only\n",
        "x".repeat(2000)
    );
    assert_eq!(got, expected);
}

#[tokio::test]
async fn with_no_stable_release_the_first_three_non_drafts_are_marked() {
    let list = json!([
        {"tag_name": "v3.0.0-rc.3", "prerelease": true, "body": "three"},
        {"tag_name": "v3.0.0-rc.2", "draft": true, "prerelease": true},
        {"tag_name": "v3.0.0-rc.1", "prerelease": true, "published_at": "2024-03-01T00:00:00Z"},
        {"tag_name": "v3.0.0-beta.9", "prerelease": 1},
        {"tag_name": "v3.0.0-beta.8", "prerelease": true}
    ]);
    let s = stub(releases_stub("o/rel2", list.to_string())).await;
    let got = GitHubApi::new(&hosts(&s))
        .fetch_releases("https://github.com/o/rel2")
        .await
        .expect("notes");
    let expected = "## Recent Releases\n\n### v3.0.0-rc.3 _(prerelease)_\nthree\n\n### v3.0.0-rc.1 _(prerelease)_\n_Published: 2024-03-01_\n\n### v3.0.0-beta.9 _(prerelease)_\n";
    assert_eq!(got, expected);
}

#[tokio::test]
async fn a_release_with_no_tag_or_name_is_called_release() {
    let s = stub(releases_stub(
        "o/rel3",
        json!([{"body": "b"}, {"tag_name": ""}]).to_string(),
    ))
    .await;
    let got = GitHubApi::new(&hosts(&s))
        .fetch_releases("https://github.com/o/rel3")
        .await
        .expect("notes");
    assert_eq!(got, "## Recent Releases\n\n### Release\nb\n\n### \n");
}

#[tokio::test]
async fn nothing_usable_is_no_notes() {
    for (repo, body) in [
        ("o/rel4", "[]"),
        ("o/rel5", "{}"),
        ("o/rel6", ""),
        ("o/rel7", "[{\"draft\": true}]"),
    ] {
        let s = stub(releases_stub(repo, body.to_string())).await;
        let url = format!("https://github.com/{repo}");
        assert_eq!(
            GitHubApi::new(&hosts(&s)).fetch_releases(&url).await,
            None,
            "{repo}"
        );
    }
}

#[tokio::test]
async fn a_body_that_is_not_json_is_logged_and_answers_nothing() {
    let s = stub(releases_stub("o/rel8", "not json".to_string())).await;
    assert_eq!(
        GitHubApi::new(&hosts(&s))
            .fetch_releases("https://github.com/o/rel8")
            .await,
        None
    );
    let lines = captured_lines("o/rel8");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("fetchGitHubReleases.error") && l.contains("repo=o/rel8")),
        "{lines:?}"
    );
}

#[tokio::test]
async fn fields_of_the_wrong_type_throw_like_the_original_and_are_logged() {
    let s = stub(releases_stub(
        "o/rel9",
        json!([{"tag_name": "v1", "published_at": 20240101, "body": "b"}]).to_string(),
    ))
    .await;
    assert_eq!(
        GitHubApi::new(&hosts(&s))
            .fetch_releases("https://github.com/o/rel9")
            .await,
        None
    );
    let lines = captured_lines("o/rel9");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("r.published_at.slice is not a function")),
        "{lines:?}"
    );
}

#[tokio::test]
async fn the_second_call_is_served_from_the_cache() {
    let s = stub(releases_stub(
        "o/rel10",
        json!([{"tag_name": "v1", "body": "b"}]).to_string(),
    ))
    .await;
    let api = GitHubApi::new(&hosts(&s));
    let first = api
        .fetch_releases("https://github.com/o/rel10")
        .await
        .expect("notes");
    let second = api
        .fetch_releases("https://github.com/o/rel10/")
        .await
        .expect("cached notes");
    assert_eq!(first, second);
    assert_eq!(s.seen().len(), 1);
}

#[tokio::test]
async fn examples_come_from_the_first_path_that_has_enough_text() {
    let big = prose("migration", 5000);
    let small = "short ".repeat(40);
    let (b, sm) = (big.clone(), small.clone());
    let s = stub(move |seen| match seen.path.as_str() {
        "/raw/o/ex1/HEAD/CHANGELOG.md" => Reply::ok(&sm),
        "/raw/o/ex1/HEAD/MIGRATION.md" | "/raw/o/ex1/HEAD/docs/patterns.md" => Reply::ok(&b),
        _ => Reply::status(404),
    })
    .await;
    let got = GitHubApi::new(&hosts(&s))
        .fetch_examples("https://github.com/o/ex1")
        .await
        .expect("examples");
    let head: String = big.chars().take(4000).collect();
    assert_eq!(got, format!("## MIGRATION.md (GitHub)\n\n{head}"));
}

#[tokio::test]
async fn examples_look_in_the_second_batch_and_give_up_after_it() {
    let body = prose("patterns", 400);
    let reply = body.clone();
    let s = stub(move |seen| {
        if seen.path == "/raw/o/ex2/HEAD/docs/patterns.md" {
            Reply::ok(&reply)
        } else {
            Reply::status(404)
        }
    })
    .await;
    let got = GitHubApi::new(&hosts(&s))
        .fetch_examples("https://github.com/o/ex2")
        .await
        .expect("examples");
    assert!(got.starts_with("## docs/patterns.md (GitHub)\n\n"));
    let none = stub(|_| Reply::status(404)).await;
    assert_eq!(
        GitHubApi::new(&hosts(&none))
            .fetch_examples("https://github.com/o/ex3")
            .await,
        None
    );
}
