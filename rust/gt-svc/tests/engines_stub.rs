//! The search engines against a stub: URLs built, answers read, the fallback order, and every failure an empty answer.

mod common;

use common::{count, json, setup, unique};
use gt_net::stub::Reply;
use gt_svc::search::engines::{MdnHit, search_ddg_instant, search_mdn, web_search};
use serde_json::json;

#[tokio::test]
async fn mdn_search_lists_pages_and_remembers_the_answer() {
    let (stub, hosts) = setup(|seen| {
        assert!(seen.path.starts_with("/api/v1/search?q="), "{}", seen.path);
        assert!(seen.path.ends_with("&locale=en-US&size=10"), "{}", seen.path);
        json(&json!({"documents": [
            {"mdn_url": "/en-US/docs/Web/CSS/grid", "title": "grid"},
            {"mdn_url": "/no-title"},
            {"title": "no url"},
            {"mdn_url": "", "title": "empty url"},
            7,
            {"mdn_url": 5, "title": true},
        ]}))
    })
    .await;
    let query = unique("mdn grid & more");
    let want = vec![
        MdnHit { url: format!("{}/en-US/docs/Web/CSS/grid", hosts.mdn), title: "grid".into() },
        MdnHit { url: format!("{}5", hosts.mdn), title: "true".into() },
    ];
    assert_eq!(search_mdn(&hosts, &query).await, want);
    assert_eq!(search_mdn(&hosts, &query).await, want);
    assert_eq!(count(&stub, "/api/v1/search"), 1, "the second answer comes from memory");
    assert!(stub.seen()[0].path.contains("%20") && stub.seen()[0].path.contains("%26"), "{}", stub.seen()[0].path);
}

#[tokio::test]
async fn mdn_search_failures_are_empty_and_not_remembered() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        p if p.contains("status") => Reply::status(500),
        p if p.contains("notjson") => Reply::ok("<html>").header("Content-Type", "text/html"),
        p if p.contains("nulldoc") => json(&json!({"documents": [{"mdn_url": "/a", "title": "a"}, null]})),
        p if p.contains("shape") => json(&json!({"documents": {"a": 1}})),
        _ => json(&json!({"documents": []})),
    })
    .await;
    for tag in ["status", "notjson", "nulldoc", "shape", "none"] {
        assert!(search_mdn(&hosts, &unique(tag)).await.is_empty(), "{tag}");
    }
    let repeat = unique("status");
    search_mdn(&hosts, &repeat).await;
    search_mdn(&hosts, &repeat).await;
    assert_eq!(count(&stub, "/api/v1/search?q=status"), 3, "one from the loop, two more: an empty answer is not remembered");
}

#[tokio::test]
async fn ddg_instant_takes_the_abstract_and_three_of_each_list() {
    let (_stub, hosts) = setup(|seen| {
        assert!(seen.path.starts_with("/ddg-api/?q="), "{}", seen.path);
        assert!(seen.path.ends_with("&format=json&no_html=1&skip_disambig=1"), "{}", seen.path);
        if seen.path.contains("broken") {
            return json(&json!({"AbstractURL": "https://a.dev", "Results": [null]}));
        }
        json(&json!({
            "AbstractURL": "https://abstract.dev",
            "Results": [{"FirstURL": "https://r1.dev"}, {"FirstURL": ""}, {"Text": "x"}, {"FirstURL": "https://r4.dev"}],
            "RelatedTopics": [{"FirstURL": "https://t1.dev"}, {"FirstURL": "https://t2.dev"}, {"FirstURL": "https://t3.dev"}, {"FirstURL": "https://t4.dev"}],
        }))
    })
    .await;
    assert_eq!(
        search_ddg_instant(&hosts, "q").await,
        ["https://abstract.dev", "https://r1.dev", "https://t1.dev", "https://t2.dev", "https://t3.dev"]
    );
    assert!(search_ddg_instant(&hosts, "broken").await.is_empty(), "a null result throws in the original");
}

fn ddg_page(urls: &[&str]) -> String {
    urls.iter().map(|u| format!("<a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg={}&rut=x\">t</a>", urlencoding(u))).collect()
}

fn urlencoding(url: &str) -> String {
    gt_docs::js_uri::encode_uri_component(url)
}

#[tokio::test]
async fn web_search_ranks_the_first_engine_that_answers() {
    let (stub, hosts) = setup(|seen| {
        assert!(seen.path.contains("official%20docs%20documentation%20guide%20reference"), "{}", seen.path);
        assert_eq!(seen.header("accept"), Some("text/html"));
        assert!(seen.header("user-agent").is_some_and(|ua| ua.starts_with("Mozilla/5.0")));
        Reply::ok(&ddg_page(&["https://blog.example.com/post", "https://react.dev/learn/hooks", "https://example.org/x"]))
    })
    .await;
    let query = unique("react hooks");
    let found = web_search(&hosts, &query).await;
    assert_eq!(found.len(), 3);
    assert_eq!(found[0], "https://react.dev/learn/hooks", "the authoritative doc page leads: {found:?}");
    assert_eq!(count(&stub, "/ddg-html/html/?q="), 1);
    assert_eq!(web_search(&hosts, &query).await, found);
    assert_eq!(stub.seen().len(), 1, "remembered");
}

#[tokio::test]
async fn web_search_falls_back_engine_by_engine() {
    let (stub, hosts) = setup(|seen| {
        let p = seen.path.as_str();
        let page = |urls: &[&str]| Reply::ok(&ddg_page(urls));
        if p.contains("q=legacy") && p.starts_with("/ddg-html/") {
            return Reply::ok("<a href=\"https://legacy.example.com/a\">a</a> <a href=\"https://legacy.example.com/b\">b</a>");
        }
        if p.contains("q=lite") && p.starts_with("/ddg-lite/") {
            return page(&["https://lite.example.com/a"]);
        }
        if p.contains("q=searx") && p.starts_with("/searx-b/") {
            let results: Vec<_> = (0..10).map(|i| json!({"url": format!("https://searx.example.com/{i}")})).collect();
            let mut all = vec![json!({"url": "ftp://skip.example.com"}), json!({"title": "no url"})];
            all.extend(results);
            return json(&json!({ "results": all }));
        }
        if p.contains("q=searx") && p.starts_with("/searx-a/") {
            return json(&json!({"results": []}));
        }
        if p.contains("q=mojeek") && p.starts_with("/mojeek/") {
            return Reply::ok("<a href=\"https://mojeek.example.com/m\">m</a>");
        }
        Reply::status(503)
    })
    .await;
    let legacy = web_search(&hosts, &unique("legacy")).await;
    assert_eq!(legacy, ["https://legacy.example.com/a", "https://legacy.example.com/b"]);
    assert_eq!(web_search(&hosts, &unique("lite")).await, ["https://lite.example.com/a"]);
    let searx = web_search(&hosts, &unique("searx")).await;
    assert_eq!(searx.len(), 8, "eight of the instance's results: {searx:?}");
    assert!(searx.iter().all(|u| u.starts_with("https://searx.example.com/")));
    assert_eq!(web_search(&hosts, &unique("mojeek")).await, ["https://mojeek.example.com/m"]);
    assert!(web_search(&hosts, &unique("nothing")).await.is_empty());
    let nothing = stub.seen().iter().filter(|s| s.path.contains("q=nothing")).count();
    assert_eq!(nothing, 5, "ddg html, ddg lite, both searx instances, mojeek");
}
