//! Library resolution against local stubs: npm, PyPI, crates.io, Go, the npm and GitHub searches, and the routing of
//! a dynamic library id. The registries' answers are cached, so each test asks for names no other test uses.

mod common;

use common::{count, json, setup};
use gt_net::stub::Reply;
use gt_net::types::MatchSource;
use gt_svc::resolve::registries::{extract_github_url, resolve_from_crates, resolve_from_go, resolve_from_npm, resolve_from_pypi};
use gt_svc::resolve::resolve_dynamic;
use gt_svc::resolve::search::{search_github, search_npm};
use serde_json::{Value, json};

fn host(seen: &gt_net::stub::Seen) -> String {
    seen.header("host").unwrap_or_default().to_string()
}

#[test]
fn the_repository_field_loses_its_git_prefix_and_suffix() {
    assert_eq!(extract_github_url(&json!("git+https://github.com/o/r.git")).as_deref(), Some("https://github.com/o/r"));
    assert_eq!(
        extract_github_url(&json!({"url": "git+https://github.com/o/r.git", "type": "git"})).as_deref(),
        Some("https://github.com/o/r")
    );
    assert_eq!(extract_github_url(&json!({"url": 5})), None);
    assert_eq!(extract_github_url(&json!({"type": "git"})), None);
    assert_eq!(extract_github_url(&json!(5)), None);
    assert_eq!(extract_github_url(&Value::Null), None);
}

#[tokio::test]
async fn npm_is_resolved_with_its_llms_files_and_remembered() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/npm/zorpone" => json(&json!({
            "name": "zorpone", "description": "A plain description of the package", "homepage": format!("http://{}/site//", host(seen)),
            "repository": {"type": "git", "url": "git+https://github.com/o/zorpone.git"}, "versions": {"1.0.0": {}, "1.1.0": {}},
        })),
        "/npm/zortwo" => {
            json(&json!({"name": "zortwo", "description": "No homepage on this package at all, padded out", "versions": {"1": {}}}))
        }
        "/npm/zorbad" => json(&json!({"description": "no name in this answer, padded out to pass the length bar", "versions": {"1": {}}})),
        "/site/llms.txt" => Reply::ok("# Docs").header("content-type", "text/plain"),
        _ => Reply::status(404),
    })
    .await;
    let found = resolve_from_npm(&hosts, "zorpone").await.expect("no error").expect("resolved");
    let site = stub.url("/site");
    assert_eq!((found.id.as_str(), found.name.as_str(), found.score, found.source), ("npm:zorpone", "zorpone", 70.0, MatchSource::Npm));
    assert_eq!(found.docs_url, site);
    assert_eq!(found.github_url.as_deref(), Some("https://github.com/o/zorpone"));
    assert_eq!(found.llms_txt_url, Some(format!("{site}/llms.txt")));
    assert_eq!(found.description, "A plain description of the package");
    let before = stub.seen().len();
    assert_eq!(resolve_from_npm(&hosts, "zorpone").await, Ok(Some(found)));
    assert_eq!(stub.seen().len(), before, "the second answer comes from the cache");
    let bare = resolve_from_npm(&hosts, "zortwo").await.expect("no error").expect("resolved");
    assert_eq!(bare.docs_url, "https://www.npmjs.com/package/zortwo");
    assert_eq!((bare.llms_txt_url, bare.github_url), (None, None));
    assert_eq!(resolve_from_npm(&hosts, "zorbad").await, Ok(None));
    assert_eq!(resolve_from_npm(&hosts, "zormissing").await, Ok(None));
}

#[tokio::test]
async fn pypi_takes_the_documentation_link_before_the_homepage() {
    let (stub, hosts) = setup(|seen| {
        let site = format!("http://{}/pysite/", host(seen));
        match seen.path.as_str() {
            "/pypi/zorpy/json" => json(&json!({"info": {
                "name": "zorpy", "summary": "A python package summary that is long enough", "home_page": null,
                "project_urls": {"Homepage": "https://example.invalid/home", "Documentation": site, "Source": "https://github.com/o/zorpy"},
            }})),
            "/pypi/zorhome/json" => json(&json!({"info": {
                "name": "zorhome", "summary": "A python package summary that is long enough", "home_page": site, "project_urls": null}})),
            "/pypi/zornoinfo/json" => {
                json(&json!({"data": {"name": "zornoinfo", "padding": "padding to get over the fifty character bar"}}))
            }
            _ => Reply::status(404),
        }
    })
    .await;
    let found = resolve_from_pypi(&hosts, "zorpy").await.expect("no error").expect("resolved");
    assert_eq!((found.id.as_str(), found.score, found.source), ("pypi:zorpy", 65.0, MatchSource::Pypi));
    assert_eq!(found.docs_url, stub.url("/pysite"));
    assert_eq!(found.github_url.as_deref(), Some("https://github.com/o/zorpy"));
    let home = resolve_from_pypi(&hosts, "zorhome").await.expect("no error").expect("resolved");
    assert_eq!((home.docs_url, home.github_url), (stub.url("/pysite"), None));
    assert_eq!(resolve_from_pypi(&hosts, "zornoinfo").await, Ok(None));
}

#[tokio::test]
async fn crates_resolves_and_every_failure_is_no_match() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/crates/api/v1/crates/zorcrate" => json(&json!({"crate": {"name": "zorcrate", "description": "A crate", "documentation": "https://docs.rs/zorcrate/", "repository": "https://github.com/o/zorcrate", "homepage": "https://x.test"}})),
        "/crates/api/v1/crates/zorbare" => json(&json!({"crate": {"name": "zorbare"}})),
        "/crates/api/v1/crates/zorgit" => json(&json!({"crate": {"name": "zorgit", "repository": "https://gitlab.com/o/zorgit"}})),
        "/crates/api/v1/crates/zorodd" => json(&json!({"crate": {"name": "zorodd", "documentation": 5}})),
        "/crates/api/v1/crates/zorjson" => Reply::ok("<html>"),
        _ => Reply::status(404),
    })
    .await;
    let found = resolve_from_crates(&hosts, "zorcrate").await.expect("resolved");
    assert_eq!(
        (found.id.as_str(), found.docs_url.as_str(), found.score, found.source),
        ("crates:zorcrate", "https://docs.rs/zorcrate", 60.0, MatchSource::Crates)
    );
    assert_eq!(found.github_url.as_deref(), Some("https://github.com/o/zorcrate"));
    let bare = resolve_from_crates(&hosts, "zorbare").await.expect("resolved");
    assert_eq!((bare.docs_url, bare.github_url), (format!("http://{}/crates/crates/zorbare", stub.addr), None));
    let git = resolve_from_crates(&hosts, "zorgit").await.expect("resolved");
    assert_eq!((git.docs_url, git.github_url), ("https://gitlab.com/o/zorgit".to_string(), None), "only a GitHub repository is kept");
    for name in ["zorodd", "zorjson", "zormissing"] {
        assert_eq!(resolve_from_crates(&hosts, name).await, None, "{name}");
    }
}

#[tokio::test]
async fn go_reads_the_package_page_and_rejects_the_soft_404() {
    let page = "Documentation of the zorgo module that is long enough to count as a page\n\nMore text follows here so the page passes the guards of the fetcher.";
    let (_stub, hosts) = setup(move |seen| match seen.path.as_str() {
        "/go/github.com/o/zorgo" => Reply::ok(page),
        "/go/example.test/zorgone" => {
            Reply::ok("title: 404 Not Found - Go Packages\n\nThis page could not be found on pkg.go.dev and the text goes on a while")
        }
        _ => Reply::status(404),
    })
    .await;
    let found = resolve_from_go(&hosts, "github.com/o/zorgo").await.expect("no error").expect("resolved");
    assert_eq!((found.id.as_str(), found.score, found.source), ("go:github.com/o/zorgo", 55.0, MatchSource::Go));
    assert_eq!(found.description, "Documentation of the zorgo module that is long enough to count as a page");
    assert_eq!(found.github_url.as_deref(), Some("https://github.com/o/zorgo"));
    assert_eq!(resolve_from_go(&hosts, "example.test/zorgone").await, Ok(None));
    assert_eq!(resolve_from_go(&hosts, "example.test/zormissing").await, Ok(None));
}

#[tokio::test]
async fn the_searches_take_the_first_hit() {
    let (stub, hosts) = setup(|seen| {
        let p = seen.path.as_str();
        if p.starts_with("/npm/-/v1/search?text=zorsearch&size=3") {
            return json(&json!({"objects": [{"package": {"name": "zorsearch", "description": "found by text", "links": {"homepage": "https://zorsearch.test/", "repository": "https://github.com/o/zorsearch"}}}, {"package": {"name": "other"}}]}));
        }
        if p.starts_with("/api/search/repositories?q=zorsearch&sort=stars&per_page=3") {
            assert_eq!(seen.header("accept"), Some("application/vnd.github.v3+json"));
            return json(&json!({"items": [{"full_name": "o/zorsearch", "description": "a repo", "homepage": "", "html_url": "https://github.com/o/zorsearch", "stargazers_count": 5}]}));
        }
        json(&json!({"objects": [], "items": []}))
    })
    .await;
    let npm = search_npm(&hosts, "zorsearch").await.expect("hit");
    assert_eq!(
        (npm.id.as_str(), npm.docs_url.as_str(), npm.score, npm.description.as_str()),
        ("npm:zorsearch", "https://zorsearch.test", 65.0, "found by text")
    );
    assert_eq!(npm.github_url.as_deref(), Some("https://github.com/o/zorsearch"));
    let repo = search_github(&hosts, "zorsearch").await.expect("hit");
    assert_eq!(
        (repo.id.as_str(), repo.name.as_str(), repo.docs_url.as_str(), repo.score),
        ("github:o/zorsearch", "zorsearch", "https://github.com/o/zorsearch", 55.0)
    );
    assert!(search_npm(&hosts, "zornothing").await.is_none() && search_github(&hosts, "zornothing").await.is_none());
    assert_eq!(count(&stub, "/npm/-/v1/search?text=zorsearch"), 1);
}

#[tokio::test]
async fn a_dynamic_id_routes_by_its_prefix_and_a_bare_name_tries_each_registry() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/npm/zordyn" => json(&json!({"name": "zordyn", "description": "padding padding padding padding padding", "versions": {"1": {}}})),
        "/crates/api/v1/crates/zorcratesonly" => {
            json(&json!({"crate": {"name": "zorcratesonly", "documentation": "https://docs.rs/zorcratesonly"}}))
        }
        "/site/llms-full.txt" => Reply::ok("# x").header("content-type", "text/plain"),
        _ => Reply::status(404),
    })
    .await;
    let got = resolve_dynamic(&hosts, "npm:zordyn").await.expect("no error").expect("resolved");
    assert_eq!((got.display_name.as_str(), got.docs_url.as_str()), ("zordyn", "https://www.npmjs.com/package/zordyn"));
    assert_eq!(
        serde_json::to_string(&got).unwrap_or_default(),
        r#"{"docsUrl":"https://www.npmjs.com/package/zordyn","displayName":"zordyn"}"#
    );
    let crates = resolve_dynamic(&hosts, "zorcratesonly").await.expect("no error").expect("resolved");
    assert_eq!(crates.docs_url, "https://docs.rs/zorcratesonly");
    assert!(count(&stub, "/npm/zorcratesonly") == 1 && count(&stub, "/pypi/zorcratesonly") == 1 && count(&stub, "/api/search") == 0);
    let url = stub.url("/site/");
    let site = resolve_dynamic(&hosts, &url).await.expect("no error").expect("resolved");
    assert_eq!((site.docs_url.as_str(), site.display_name.as_str()), (url.as_str(), stub.addr.ip().to_string().as_str()));
    assert_eq!(site.llms_full_txt_url, Some(stub.url("/site/llms-full.txt")));
    assert_eq!(resolve_dynamic(&hosts, "169.254.169.254").await, Ok(None), "a private address is refused");
    assert_eq!(resolve_dynamic(&hosts, "http://localhost/x").await, Ok(None));
    assert_eq!(resolve_dynamic(&hosts, "zorabsent").await, Ok(None));
}
