//! `fetch_direct` on docsify routes, `convert_direct` on plain text and `hedge`.

use gt_net::http::markdown::{DirectMd, convert_direct, fetch_direct, hedge};
use gt_net::http::try_fetch::FetchedText;
use gt_net::stub::{Reply, Stub};
use std::time::{Duration, Instant};

fn guide() -> String {
    "Docsify page source with enough words to pass the length gate. ".repeat(6)
}

#[tokio::test]
async fn a_docsify_route_reads_the_raw_markdown_source() {
    let stub = Stub::start_on("127.0.0.41", |seen| match seen.path.as_str() {
        "/guide/a.md" => Reply::ok(&guide()),
        "/guide/short.md" => {
            Reply::ok("# short but longer than fifty characters, still under two hundred")
        }
        "/guide/blocked.md" => Reply::ok(&"Just a moment... checking your browser. ".repeat(8)),
        _ => Reply::status(404),
    })
    .await;
    let route = |page: &str| format!("http://{}/#/guide/{page}", stub.addr);
    let md = guide();
    assert_eq!(
        fetch_direct(&route("a"), 0).await,
        Some(DirectMd { md, thin: false })
    );
    assert_eq!(
        stub.seen()[0].path,
        "/guide/a.md",
        "the fragment becomes a path, the page itself is never fetched"
    );
    for page in ["short", "blocked", "absent"] {
        assert_eq!(fetch_direct(&route(page), 0).await, None, "{page}");
    }
}

#[test]
fn plain_text_needs_more_than_100_units_and_clean_content() {
    let page = |text: &str| FetchedText {
        text: text.into(),
        content_type: "text/plain".into(),
    };
    assert_eq!(convert_direct(&page(&"a".repeat(100))), None);
    assert_eq!(convert_direct(&page(&"\u{1F600}".repeat(50))), None);
    let kept = convert_direct(&page(&"\u{1F600}".repeat(51)));
    assert_eq!(
        kept,
        Some(DirectMd {
            md: "\u{1F600}".repeat(51),
            thin: false
        })
    );
    assert_eq!(
        convert_direct(&page(&"Just a moment... checking your browser. ".repeat(4))),
        None
    );
}

#[tokio::test]
async fn hedge_is_true_only_when_direct_answers_in_time() {
    assert!(hedge(async { Some("md".to_string()) }, 1500).await);
    let started = Instant::now();
    assert!(!hedge(async { None::<String> }, 1500).await);
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "an empty answer does not wait out the timer"
    );
    let started = Instant::now();
    let slow = async {
        tokio::time::sleep(Duration::from_millis(600)).await;
        Some("late".to_string())
    };
    assert!(!hedge(slow, 60).await);
    assert!(started.elapsed() < Duration::from_millis(400));
}
