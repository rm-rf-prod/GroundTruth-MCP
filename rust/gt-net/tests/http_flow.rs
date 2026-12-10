//! `fetch_as_markdown` and the race against a stub site and a stub Jina; the disk cache lives in a temp dir.

use gt_net::cache::{disk_doc_cache, doc_cache};
use gt_net::circuit_breaker::reset_all_circuits;
use gt_net::constants::set_disk_cache_dir_for_tests;
use gt_net::disk_cache::DiskCache;
use gt_net::http::markdown::{
    convert_direct, direct_to_markdown, fetch_as_markdown, fetch_as_markdown_race,
};
use gt_net::http::try_fetch::FetchedText;
use gt_net::stub::{Reply, Stub};
use gt_net::testing::set_jina_base;
use std::sync::OnceLock;

static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();

fn lead() -> String {
    "<p>".to_string()
        + &"A lead paragraph of real text that is long enough to pass the length gate. ".repeat(4)
        + "</p>"
}

fn good_page() -> String {
    let para = "<p>".to_string()
        + &"A paragraph of real documentation text about the subject at hand. ".repeat(12)
        + "</p>";
    format!("<!DOCTYPE html><html><body><main><h1>Guide</h1>{para}</main></body></html>")
}

fn thin_page() -> String {
    format!(
        "<html><body><div class='content'>{}</div><aside>{}</aside></body></html>",
        lead(),
        "word ".repeat(3000)
    )
}

const SPA: &str =
    "<html><body><div id=\"root\"></div><script src=\"/app.js\"></script></body></html>";

fn jina_body() -> String {
    "Rendered content line. ".repeat(20)
}

fn site(path: &str) -> Reply {
    let name = path.trim_start_matches('/').trim_start_matches("race-");
    let page = if name.starts_with("good") {
        good_page()
    } else if name.starts_with("spa") {
        SPA.to_string()
    } else if name.starts_with("thin") {
        thin_page()
    } else {
        return Reply::status(404);
    };
    Reply::ok(&page).header("Content-Type", "text/html")
}

fn page(text: String) -> FetchedText {
    FetchedText {
        text,
        content_type: "text/html".into(),
    }
}

fn count(stub: &Stub, needle: &str) -> usize {
    stub.seen()
        .iter()
        .filter(|s| s.path.contains(needle))
        .count()
}

#[tokio::test]
async fn markdown_flows() {
    let dir = DIR.get_or_init(|| tempfile::tempdir().expect("temp dir"));
    assert!(set_disk_cache_dir_for_tests(
        dir.path().to_str().expect("utf-8 path")
    ));
    let site_stub = Stub::start_on("127.0.0.2", |seen| site(&seen.path)).await;
    let jina = Stub::start_on("127.0.0.9", |seen| {
        if seen.path.contains("nojina") || seen.path.contains("empty") {
            Reply::status(404)
        } else {
            Reply::ok(&jina_body())
        }
    })
    .await;
    set_jina_base(Some(&format!("http://{}", jina.addr)));
    let good_md = direct_to_markdown(&page(good_page())).expect("the good page converts");
    let thin_md = convert_direct(&page(thin_page()))
        .expect("the thin page converts")
        .md;

    // Direct hit: no Jina, cached for the next call, persisted to disk.
    let url = site_stub.url("/good");
    assert_eq!(
        fetch_as_markdown(&url).await.as_deref(),
        Some(good_md.as_str())
    );
    assert_eq!(
        fetch_as_markdown(&url).await.as_deref(),
        Some(good_md.as_str())
    );
    assert_eq!(count(&site_stub, "/good"), 1);
    assert_eq!(jina.seen().len(), 0);
    DiskCache::flush().await;
    assert!(doc_cache().has(&format!("md:{url}")));
    assert!(disk_doc_cache().has(&format!("md:{url}")).await);

    // A JS shell goes to Jina, with its headers.
    let spa = site_stub.url("/spa");
    assert_eq!(
        fetch_as_markdown(&spa).await.as_deref(),
        Some(jina_body().as_str())
    );
    let seen = jina.seen();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].path.ends_with("/spa") && seen[0].path.starts_with("/http://127.0.0.2:"));
    assert_eq!(seen[0].header("x-return-format"), Some("markdown"));
    assert_eq!(
        seen[0].header("x-wait-for-selector"),
        Some("main,article,.docs-content,[role=main]")
    );

    // A thin conversion yields to Jina, and answers when Jina has nothing.
    let thin = site_stub.url("/thin");
    assert_eq!(
        fetch_as_markdown(&thin).await.as_deref(),
        Some(jina_body().as_str())
    );
    reset_all_circuits();
    let thin_down = site_stub.url("/thin-nojina");
    assert_eq!(
        fetch_as_markdown(&thin_down).await.as_deref(),
        Some(thin_md.as_str())
    );
    reset_all_circuits();
    assert_eq!(fetch_as_markdown(&site_stub.url("/empty")).await, None);
    reset_all_circuits();

    // The race: direct wins without asking Jina; a shell or a thin page goes to Jina at once.
    let before = jina.seen().len();
    let race_good = site_stub.url("/race-good");
    assert_eq!(
        fetch_as_markdown_race(&race_good).await.as_deref(),
        Some(good_md.as_str())
    );
    assert_eq!(jina.seen().len(), before);
    let race_spa = site_stub.url("/race-spa");
    assert_eq!(
        fetch_as_markdown_race(&race_spa).await.as_deref(),
        Some(jina_body().as_str())
    );
    let race_thin = site_stub.url("/race-thin");
    assert_eq!(
        fetch_as_markdown_race(&race_thin).await.as_deref(),
        Some(jina_body().as_str())
    );
    reset_all_circuits();
    let race_down = site_stub.url("/race-thin-nojina");
    assert_eq!(
        fetch_as_markdown_race(&race_down).await.as_deref(),
        Some(thin_md.as_str())
    );
    reset_all_circuits();
    assert_eq!(
        fetch_as_markdown_race(&site_stub.url("/race-empty")).await,
        None
    );
    set_jina_base(None);
}
