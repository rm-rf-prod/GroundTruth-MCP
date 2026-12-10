//! The stages of `fetch_best_practices_content` against a stub, in the order the original tries them: known URLs, the topic
//! slug, generic paths, the sitemap, docs-scoped llms.txt, the main docs, GitHub, the deferred known URLs, the miss text.

mod common;

use common::{count, setup};
use gt_core::s16;
use gt_docs::testkit::prose;
use gt_net::stub::{Reply, Stub};
use gt_svc::best_practices::fetch::{BestPracticesContent, FetchRequest, fetch_best_practices_content};

const PERF: &str = "/guide/best-practices/performance";

fn page(heading: &str, sentence: &str, times: usize) -> String {
    format!("# {heading}\n\n{}", sentence.repeat(times))
}

fn on_topic() -> String {
    page("Composables", "A composable is a function that uses composables state. ", 15)
}

fn off_topic() -> String {
    page("Introduction", "This framework renders user interfaces with a reactive core. ", 15)
}

async fn run(stub: &Stub, hosts: &gt_svc::hosts::Hosts, id: &str, topic: &str, github: Option<&str>) -> BestPracticesContent {
    let docs = stub.url("/guide");
    let paths = [PERF.to_owned()];
    let req = FetchRequest {
        library_id: id,
        docs_url: &docs,
        llms_txt_url: None,
        llms_full_txt_url: None,
        github_url: github,
        topic,
        tokens: 2000.0,
        best_practices_paths: Some(&paths),
        url_patterns: None,
        authenticated: true,
    };
    fetch_best_practices_content(hosts, &req).await.expect("no error")
}

#[tokio::test]
async fn a_known_page_whose_url_names_the_topic_answers_first() {
    let body = page("Performance", "Performance tuning means measuring first and caching later. ", 15);
    let (stub, hosts) = setup(move |seen| if seen.path == PERF { Reply::ok(&body) } else { Reply::status(404) }).await;
    let got = run(&stub, &hosts, "x/known", "performance", None).await;
    assert_eq!((got.source_url.as_str(), got.source_type.as_str()), (stub.url(PERF).as_str(), "direct"));
    assert!(s16::string(&got.text).contains("Performance") && got.extra_sources.is_empty() && !got.truncated);
    assert_eq!(count(&stub, "/docs/"), 0, "nothing else is tried");
}

#[tokio::test]
async fn a_known_page_off_the_topic_is_deferred_behind_the_topic_slug() {
    let (known, topic) = (off_topic(), on_topic());
    let (stub, hosts) = setup(move |seen| match seen.path.as_str() {
        PERF => Reply::ok(&known),
        "/docs/guides/composables" => Reply::ok(&topic),
        _ => Reply::status(404),
    })
    .await;
    let got = run(&stub, &hosts, "x/deferred", "composables", None).await;
    assert_eq!(got.source_url, stub.url("/docs/guides/composables"));
    assert_eq!(count(&stub, PERF), 0, "the curated page is a last resort");
}

#[tokio::test]
async fn a_generic_path_must_cover_the_topic_and_the_sitemap_is_next() {
    let (generic, topic) = (off_topic(), on_topic());
    let (stub, hosts) = setup(move |seen| match seen.path.as_str() {
        "/docs/guide" => Reply::ok(&generic),
        "/sitemap.xml" => {
            let host = seen.header("host").unwrap_or_default();
            Reply::ok(&format!("<urlset><url><loc>http://{host}/guide/composables-patterns</loc></url></urlset>"))
                .header("content-type", "application/xml")
        }
        "/guide/composables-patterns" => Reply::ok(&topic),
        _ => Reply::status(404),
    })
    .await;
    let got = run(&stub, &hosts, "x/generic", "composables", None).await;
    assert_eq!(got.source_url, stub.url("/guide/composables-patterns"));
    assert!(count(&stub, "/docs/guide") >= 1, "the generic page was fetched and judged");
    let untargeted = run(&stub, &hosts, "x/generic-plain", "", None).await;
    assert!(untargeted.source_url.starts_with(&stub.url("/")), "without a topic the first generic page is taken");
}

#[tokio::test]
async fn docs_scoped_llms_txt_then_the_main_docs() {
    let (llms, docs) = (prose("composables guide", 900), on_topic());
    let (stub, hosts) = setup(move |seen| match seen.path.as_str() {
        "/guide/llms.txt" => Reply::ok(&llms),
        _ => Reply::status(404),
    })
    .await;
    let got = run(&stub, &hosts, "x/llms", "composables", None).await;
    assert_eq!((got.source_type.as_str(), got.source_url.as_str()), ("llms-txt", stub.url("/guide/llms.txt").as_str()));
    let (stub2, hosts2) = setup(move |seen| if seen.path == "/guide" { Reply::ok(&docs) } else { Reply::status(404) }).await;
    let main = run(&stub2, &hosts2, "x/main", "composables", None).await;
    assert_eq!(main.source_url, stub2.url("/guide"));
    assert!(s16::string(&main.text).contains("composable"));
}

#[tokio::test]
async fn github_guidance_then_the_deferred_known_page_then_the_miss_text() {
    let (known, guide) = (off_topic(), page("Patterns", "Use composables to share state between components. ", 30));
    let (stub, hosts) =
        setup(move |seen| if seen.path == "/raw/o/lib/HEAD/docs/patterns.md" { Reply::ok(&guide) } else { Reply::status(404) }).await;
    let got = run(&stub, &hosts, "x/github", "composables", Some("https://github.com/o/lib")).await;
    assert_eq!((got.source_type.as_str(), got.source_url.as_str()), ("github-readme", "https://github.com/o/lib"));
    let (stub2, hosts2) = setup(move |seen| if seen.path == PERF { Reply::ok(&known) } else { Reply::status(404) }).await;
    let last = run(&stub2, &hosts2, "x/last", "composables", None).await;
    assert_eq!(last.source_url, stub2.url(PERF), "no topic page anywhere: the curated page, rather than nothing");
    let (stub3, hosts3) = setup(|_| Reply::status(404)).await;
    let miss = run(&stub3, &hosts3, "x/miss", "composables", None).await;
    assert_eq!(
        s16::string(&miss.text),
        "Could not find specific best practices for \"x/miss\". Try gt_get_docs with topic=\"best practices patterns\"."
    );
    assert_eq!((miss.source_url.as_str(), miss.source_type.as_str(), miss.truncated), (stub3.url("/guide").as_str(), "direct", false));
}
