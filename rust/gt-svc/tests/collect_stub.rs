//! Fetching candidate pages and the sourcing pipeline of gt_search against a stub: what each stage keeps, the order of
//! the stages and where they stop. Run offline too (`bwrap --dev-bind / / --unshare-net cargo test`): no real host is
//! asked, the fixed ones are primed in the cache.

mod common;

use common::{count, json, setup};
use gt_docs::testkit::{jina_page, prose};
use gt_net::cache::doc_cache;
use gt_net::stub::Reply;
use gt_svc::search::collect::collect_search_sources;
use gt_svc::search::fetch_topic::{SearchSource, absorb, add_web_search_sources, fetch_all, fetch_topic_content};
use serde_json::json;

/// A query of three substantive words no registry entry, topic or doc keyword knows.
fn query(tag: &str) -> String {
    format!("{tag}zorp flibbertigibbet quuxwidget")
}

fn page_about(query: &str) -> String {
    prose(query, 3000)
}

fn prime(url: &str, body: &str) {
    doc_cache().set_ttl(&format!("md:{url}"), body.to_string(), 600_000.0);
}

#[tokio::test]
async fn a_page_is_kept_when_it_covers_the_query_and_remembered() {
    let q = query("keep");
    let body = page_about(&q);
    let (stub, _hosts) = setup(move |seen| match seen.path.as_str() {
        "/good" => Reply::ok(&body),
        "/short" => Reply::ok("tiny page"),
        "/offtopic" => Reply::ok(&prose("gardening tomatoes and compost", 3000)),
        _ => Reply::status(404),
    })
    .await;
    let text = fetch_topic_content(&stub.url("/good"), &q, 2000.0, 0.0).await.expect("fetched");
    assert!(text.chars().count() > 200 && text.contains("flibbertigibbet"), "{}", &text[..text.len().min(200)]);
    assert_eq!(fetch_topic_content(&stub.url("/good"), &q, 2000.0, 0.0).await.as_deref(), Ok(text.as_str()));
    assert_eq!(count(&stub, "/good"), 1, "evidence-checked text is cached under the query");
    for path in ["/short", "/offtopic", "/missing"] {
        assert_eq!(fetch_topic_content(&stub.url(path), &q, 2000.0, 0.0).await.as_deref(), Ok(""), "{path}");
    }
    // a secondary source must cover most of the query
    let partial = prose("zorp widgets only", 3000);
    let (stub2, _hosts) = setup(move |_| Reply::ok(&partial)).await;
    let q2 = "partialzorp flibbertigibbet quuxwidget";
    assert_eq!(fetch_topic_content(&stub2.url("/p"), q2, 2000.0, 0.99).await.as_deref(), Ok(""));
}

#[tokio::test]
async fn absorb_stops_at_the_limit_and_skips_known_urls() {
    let src = |n: u32| SearchSource { source: format!("s{n}"), url: format!("https://e.dev/{}", n % 3), content: "c".into() };
    let mut results = vec![src(0)];
    absorb(vec![src(3), src(1), src(2), src(4)], &mut results, 3);
    assert_eq!(results.iter().map(|r| r.url.as_str()).collect::<Vec<_>>(), ["https://e.dev/0", "https://e.dev/1", "https://e.dev/2"]);
}

#[tokio::test]
async fn fetch_all_keeps_only_pages_with_real_content_in_input_order() {
    let q = query("all");
    let body = page_about(&q);
    let (stub, _) = setup(move |seen| if seen.path.starts_with("/ok") { Reply::ok(&body) } else { Reply::status(500) }).await;
    let candidates: Vec<(String, String)> = ["/ok-a", "/bad", "/ok-b"].iter().map(|p| (stub.url(p), format!("src{p}"))).collect();
    let got = fetch_all(&candidates, &q, 2000.0, 0.0).await;
    assert_eq!(got.iter().map(|s| s.source.as_str()).collect::<Vec<_>>(), ["src/ok-a", "src/ok-b"]);
}

#[tokio::test]
async fn web_search_sources_skip_known_urls_and_cap_the_results() {
    let q = query("web");
    let body = page_about(&q);
    let (stub, hosts) = setup(move |seen| {
        if seen.path.starts_with("/ddg-html/") {
            let links: String =
                (1..=5).map(|i| format!("<a href=\"//duckduckgo.com/l/?uddg=http%3A%2F%2F{{HOST}}%2Fp{i}&rut=x\">t</a>")).collect();
            return Reply::ok(&links.replace("{HOST}", seen.header("host").unwrap_or_default()));
        }
        Reply::ok(&body)
    })
    .await;
    let known = SearchSource { source: "known".into(), url: stub.url("/p1"), content: "c".into() };
    let mut results = vec![known];
    add_web_search_sources(&hosts, &q, &mut results, 2000.0, 3, 3).await;
    let urls: Vec<&str> = results.iter().map(|r| r.url.as_str()).collect();
    assert_eq!(results.len(), 3, "capped at max_results: {urls:?}");
    assert_eq!(results[0].source, "known");
    assert!(results[1..].iter().all(|r| r.source == stub.addr.ip().to_string()), "{results:?}");
    assert!(!urls[1..].contains(&stub.url("/p1").as_str()));
}

#[tokio::test]
async fn the_pipeline_takes_two_pages_from_the_mdn_search() {
    let q = query("mdn");
    let body = page_about(&q);
    let (stub, hosts) = setup(move |seen| {
        if seen.path.starts_with("/api/v1/search") {
            return json(&json!({"documents": [
                {"mdn_url": "/doc/a", "title": "A"}, {"mdn_url": "/doc/b", "title": "B"}, {"mdn_url": "/doc/c", "title": "C"}]}));
        }
        if seen.path.starts_with("/doc/") { Reply::ok(&body) } else { Reply::status(404) }
    })
    .await;
    let (results, searched) = collect_search_sources(&hosts, &q, 4000.0).await.expect("collected");
    assert!(!searched);
    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|r| r.source.starts_with("MDN: ")), "{results:?}");
    assert_eq!(count(&stub, "/ddg-api"), 0, "later stages do not run once two sources are in");
}

#[tokio::test]
async fn the_pipeline_falls_back_to_the_ddg_instant_answer() {
    let q = query("fall");
    let body = page_about(&q);
    let (stub, hosts) = setup(move |seen| {
        let p = seen.path.as_str();
        if p.starts_with("/ddg-api/") && p.contains("q=fallzorp") {
            return json(&json!({ "AbstractURL": format!("http://{}/doc/abstract", seen.header("host").unwrap_or_default()) }));
        }
        if p.starts_with("/doc/") { Reply::ok(&body) } else { Reply::status(404) }
    })
    .await;
    let (results, searched) = collect_search_sources(&hosts, &q, 4000.0).await.expect("collected");
    assert!(!searched);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].source, stub.addr.ip().to_string());
    assert!(results[0].url.ends_with("/doc/abstract"));
}

#[tokio::test]
async fn the_pipeline_ends_in_the_weak_evidence_fallbacks() {
    let q = query("last");
    // nothing answers; the fixed Jina search pages are primed with text too short to count
    for base in ["https://web.dev/search?q=", "https://developers.google.com/search?q="] {
        prime(&format!("{base}{}", gt_docs::js_uri::encode_uri_component(&q)), "no results");
    }
    let (stub, hosts) = setup(|_| Reply::status(404)).await;
    jina_page("https://devdocs.io/lastzorp/", "none").await;
    let (results, searched) = collect_search_sources(&hosts, &q, 4000.0).await.expect("collected");
    assert!(searched, "step 5 ran");
    assert!(results.is_empty());
    assert!(count(&stub, "/en-US/search?q=") >= 1, "step 8 asked the MDN search page");
}
#[tokio::test]
async fn the_pipeline_searches_the_web_when_no_api_answers() {
    let q = query("pipeweb");
    let body = page_about(&q);
    let (stub, hosts) = setup(move |seen| {
        let p = seen.path.as_str();
        if p.starts_with("/ddg-html/") {
            let host = seen.header("host").unwrap_or_default();
            let link = |n: u32| format!("<a href=\"//duckduckgo.com/l/?uddg=http%3A%2F%2F{host}%2Fdoc%2F{n}&rut=x\">t</a>");
            return Reply::ok(&(1..=3).map(link).collect::<String>());
        }
        if p.starts_with("/doc/") { Reply::ok(&body) } else { Reply::status(404) }
    })
    .await;
    let (results, searched) = collect_search_sources(&hosts, &q, 4000.0).await.expect("collected");
    assert!(searched);
    assert_eq!(results.len(), 2, "web search keeps at most two pages: {results:?}");
    assert!(count(&stub, "/doc/") >= 2);
}

#[tokio::test]
async fn the_pipeline_uses_devdocs_when_the_web_gave_nothing() {
    let q = query("dev");
    let (_stub, hosts) = setup(|_| Reply::status(404)).await;
    jina_page("https://devdocs.io/devzorp/", &page_about(&q)).await;
    let (results, searched) = collect_search_sources(&hosts, &q, 4000.0).await.expect("collected");
    assert!(searched);
    assert_eq!(results.len(), 1, "{results:?}");
    assert_eq!(results[0].source, "DevDocs (devzorp)");
    assert_eq!(results[0].url, "https://devdocs.io/devzorp/");
}
