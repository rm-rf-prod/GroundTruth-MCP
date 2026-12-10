//! The authenticated flag of `fetch_examples_as` (the deliberate fix of ADR-002): an anonymous read leaves GT_GITHUB_TOKEN off
//! the request and has its own cache key, the default read (`fetch_examples`) still carries the token. The token is an
//! environment variable, so the case runs in a child process of this binary that has one.

use gt_docs::github::GitHubApi;
use gt_docs::testkit::{hosts, prose, stub};
use gt_net::stub::Reply;
use serde_json::{Value, json};
use std::process::Command;

const MARK: &str = "EXAMPLES_AUTH:";
const TOKEN: &str = "ghp_examples_test_token";
const PATH: &str = "/raw/o/exauth/HEAD/CHANGELOG.md";
const URL: &str = "https://github.com/o/exauth";

#[tokio::test]
#[ignore = "runs inside a child process of the tests below"]
async fn child_case() {
    if std::env::var("GT_EXAMPLES_CASE").is_err() {
        return;
    }
    let body = prose("changes", 600);
    let s = stub(move |seen| {
        if seen.path == PATH {
            Reply::ok(&body)
        } else {
            Reply::status(404)
        }
    })
    .await;
    let api = GitHubApi::new(&hosts(&s));
    let count = || {
        let seen: Vec<_> = s.seen().into_iter().filter(|r| r.path == PATH).collect();
        let with = seen
            .iter()
            .filter(|r| r.header("authorization") == Some(&format!("Bearer {TOKEN}")))
            .count();
        json!([seen.len(), with])
    };
    let anon = api.fetch_examples_as(URL, false).await.is_some();
    let after_anon = count();
    let anon_again = api.fetch_examples_as(URL, false).await.is_some();
    let after_anon_again = count();
    let default = api.fetch_examples(URL).await.is_some();
    let after_default = count();
    let default_again = api.fetch_examples_as(URL, true).await.is_some();
    let after_default_again = count();
    let all = json!({ "found": [anon, anon_again, default, default_again], "counts": [after_anon, after_anon_again, after_default, after_default_again] });
    println!("{MARK}{all}");
}

fn child(token: Option<&str>) -> Value {
    let mut cmd = Command::new(std::env::current_exe().expect("test binary"));
    cmd.args([
        "--ignored",
        "--exact",
        "child_case",
        "--nocapture",
        "--test-threads=1",
    ])
    .env("GT_EXAMPLES_CASE", "1")
    .env_remove("GT_GITHUB_TOKEN");
    if let Some(token) = token {
        cmd.env("GT_GITHUB_TOKEN", token);
    }
    let out = cmd.output().expect("child");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = text
        .lines()
        .find_map(|l| l.split_once(MARK).map(|(_, rest)| rest.to_owned()));
    serde_json::from_str(
        &line
            .unwrap_or_else(|| panic!("no result: {text}{}", String::from_utf8_lossy(&out.stderr))),
    )
    .expect("json")
}

#[test]
fn an_anonymous_read_has_no_token_and_its_own_cache_key() {
    let got = child(Some(TOKEN));
    assert_eq!(got["found"], json!([true, true, true, true]), "{got}");
    // [requests for the file, requests that carried the token] after each call
    assert_eq!(
        got["counts"],
        json!([[1, 0], [1, 0], [2, 1], [2, 1]]),
        "anonymous read: no token; its repeat: cached; default read: a new request with the token, then cached: {got}"
    );
}

#[test]
fn without_a_token_nothing_carries_one() {
    let got = child(None);
    assert_eq!(
        got["counts"],
        json!([[1, 0], [1, 0], [2, 0], [2, 0]]),
        "{got}"
    );
}
