//! The deliberate fix of ADR-002: GT_GITHUB_TOKEN authenticates a best-practices GitHub read only for a registry target.
//! A target named by a URL or a package repository field is read anonymously, so a token read of a private repo never
//! reaches an HTTP client. The token is an environment variable, so each case runs in a child process of this binary
//! that has one: a stub on 127.0.0.1 records which requests carried an Authorization header.

mod common;

use common::{json, setup};
use gt_net::stub::{Reply, Stub};
use gt_svc::best_practices::discovery::fetch_from_github;
use gt_svc::best_practices::fetch::fetch_best_practices_content;
use gt_svc::best_practices::target::resolve_best_practices_target;
use serde_json::{Value, json};
use std::process::Command;

const MARK: &str = "BP_AUTH:";
const TOKEN: &str = "ghp_bp_test_token";

fn guide() -> String {
    format!("# Patterns\n\n{}", "Use composables to share state between components. ".repeat(30))
}

/// Who carried the token: the GitHub raw and API requests, and every other request.
fn tally(stub: &Stub) -> Value {
    let (mut github, mut github_auth, mut other_auth) = (0, 0, 0);
    for seen in stub.seen() {
        let token = seen.header("authorization").is_some_and(|v| v == format!("Bearer {TOKEN}"));
        if seen.path.starts_with("/raw/") || seen.path.starts_with("/api/") {
            github += 1;
            github_auth += usize::from(token);
        } else {
            other_auth += usize::from(seen.header("authorization").is_some());
        }
    }
    json!({ "github": github, "githubAuth": github_auth, "otherAuth": other_auth })
}

async fn dynamic(path: &'static str) -> Value {
    let (stub, hosts) = setup(move |seen| match seen.path.as_str() {
        "/npm/bpauthdyn" => json(&json!({
            "name": "bpauthdyn", "description": "A plain description of the package", "homepage": format!("http://{}/site", seen.header("host").unwrap_or_default()),
            "repository": {"type": "git", "url": "git+https://github.com/o/bpauthdyn.git"}, "versions": {"1.0.0": {}},
        })),
        p if p == path => Reply::ok(&guide()),
        _ => Reply::status(404),
    })
    .await;
    let target = resolve_best_practices_target(&hosts, "npm:bpauthdyn").await.expect("no error").expect("a target");
    let request = target.request("composables", 2000.0);
    let got = fetch_best_practices_content(&hosts, &request).await.expect("no error");
    let mut counted = tally(&stub);
    counted["authenticated"] = json!(request.authenticated);
    counted["sourceType"] = json!(got.source_type);
    counted
}

async fn registry(path: &'static str) -> Value {
    let (stub, hosts) = setup(move |seen| if seen.path == path { Reply::ok(&guide()) } else { Reply::status(404) }).await;
    let target = resolve_best_practices_target(&hosts, "vercel/next.js").await.expect("no error").expect("a target");
    let found =
        fetch_from_github(&hosts, "https://github.com/o/bpauthreg", "composables", 2000.0, target.request("", 1000.0).authenticated).await;
    let mut counted = tally(&stub);
    counted["authenticated"] = json!(target.request("", 1000.0).authenticated);
    counted["found"] = json!(found.expect("no error").is_some());
    counted
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "runs inside a child process of the tests below"]
async fn child_case() {
    let Ok(case) = std::env::var("GT_BP_CASE") else { return };
    let got = match case.as_str() {
        "dynamic-examples" => dynamic("/raw/o/bpauthdyn/HEAD/docs/best-practices.md").await,
        "dynamic-files" => dynamic("/raw/o/bpauthdyn/HEAD/CONTRIBUTING.md").await,
        "registry-examples" => registry("/raw/o/bpauthreg/HEAD/docs/best-practices.md").await,
        "registry-files" => registry("/raw/o/bpauthreg/HEAD/CONTRIBUTING.md").await,
        other => panic!("unknown case {other}"),
    };
    println!("{MARK}{got}");
}

fn child(case: &str, token: Option<&str>) -> Value {
    let mut cmd = Command::new(std::env::current_exe().expect("test binary"));
    cmd.args(["--ignored", "--exact", "child_case", "--nocapture", "--test-threads=1"])
        .env("GT_BP_CASE", case)
        .env_remove("GT_GITHUB_TOKEN");
    if let Some(token) = token {
        cmd.env("GT_GITHUB_TOKEN", token);
    }
    let out = cmd.output().expect("child");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = text.lines().find_map(|l| l.split_once(MARK).map(|(_, rest)| rest.to_owned()));
    serde_json::from_str(&line.unwrap_or_else(|| panic!("{case}: no result: {text}{}", String::from_utf8_lossy(&out.stderr))))
        .expect("json")
}

#[test]
fn a_target_that_is_not_in_the_registry_is_read_without_the_token() {
    for case in ["dynamic-examples", "dynamic-files"] {
        let got = child(case, Some(TOKEN));
        assert_eq!(got["authenticated"], json!(false), "{case}: {got}");
        assert_eq!(got["sourceType"], json!("github-readme"), "{case}: the repo was read: {got}");
        assert!(got["github"].as_u64().unwrap_or(0) >= 1, "{case}: GitHub was asked: {got}");
        assert_eq!(
            (got["githubAuth"].as_u64(), got["otherAuth"].as_u64()),
            (Some(0), Some(0)),
            "{case}: no request carried the token: {got}"
        );
    }
}

#[test]
fn a_registry_target_is_read_with_the_token() {
    for case in ["registry-examples", "registry-files"] {
        let got = child(case, Some(TOKEN));
        assert_eq!((got["authenticated"].as_bool(), got["found"].as_bool()), (Some(true), Some(true)), "{case}: {got}");
        let (github, with) = (got["github"].as_u64().unwrap_or(0), got["githubAuth"].as_u64().unwrap_or(0));
        assert!(github >= 1 && github == with, "{case}: every GitHub request carried the token: {got}");
        assert_eq!(got["otherAuth"], json!(0), "{case}: {got}");
    }
}

#[test]
fn without_a_token_nothing_carries_one() {
    for case in ["dynamic-examples", "registry-files"] {
        let got = child(case, None);
        assert_eq!((got["githubAuth"].as_u64(), got["otherAuth"].as_u64()), (Some(0), Some(0)), "{case}: {got}");
    }
}
