//! `src/services/sitemap.ts` against a local stub: which sitemap is read, what is kept, what is cached.

use gt_docs::sitemap::fetch_sitemap_urls;
use gt_docs::testkit::{eventually, stub};
use gt_net::cache::disk_doc_cache;
use gt_net::stub::Reply;

fn sitemap(urls: &[String]) -> String {
    let rows: String = urls
        .iter()
        .map(|u| format!("<url>\n  <loc>\n    {u}\n  </loc>\n</url>\n"))
        .collect();
    format!("<?xml version=\"1.0\"?><urlset>{rows}</urlset>")
}

#[tokio::test]
async fn only_docs_paths_are_kept_in_order_and_locs_are_trimmed() {
    let s = stub(|seen| {
        if seen.path == "/sitemap.xml" {
            Reply::ok(&sitemap(&[
                "https://a.dev/blog/post".to_string(),
                "https://a.dev/docs/intro".to_string(),
                "https://a.dev/GUIDE/start".to_string(),
                "https://a.dev/api/ref".to_string(),
                "https://a.dev/docsx/no".to_string(),
            ]))
        } else {
            Reply::status(404)
        }
    })
    .await;
    let got = fetch_sitemap_urls(&s.url("/")).await;
    assert_eq!(
        got,
        [
            "https://a.dev/docs/intro",
            "https://a.dev/GUIDE/start",
            "https://a.dev/api/ref"
        ]
    );
}

#[tokio::test]
async fn the_project_path_sitemap_wins_and_a_multi_product_one_is_scoped_to_it() {
    let s = stub(|seen| match seen.path.as_str() {
        "/query/sitemap.xml" => Reply::status(404),
        "/sitemap.xml" => Reply::ok(&sitemap(&[
            "https://t.dev/router/docs/a".to_string(),
            "https://t.dev/query/docs/b".to_string(),
            "https://t.dev/query/latest/docs/c".to_string(),
            "https://t.dev/queryx/docs/d".to_string(),
        ])),
        _ => Reply::status(404),
    })
    .await;
    assert_eq!(
        fetch_sitemap_urls(&s.url("/query/latest/docs")).await,
        [
            "https://t.dev/query/docs/b",
            "https://t.dev/query/latest/docs/c"
        ]
    );
    let paths: Vec<String> = s.seen().into_iter().map(|r| r.path).collect();
    assert_eq!(paths, ["/query/sitemap.xml", "/sitemap.xml"]);
}

#[tokio::test]
async fn a_sitemap_at_the_project_path_stops_the_search() {
    let s = stub(|seen| {
        if seen.path == "/proj/sitemap.xml" {
            Reply::ok(&sitemap(&["https://p.dev/proj/docs/x".to_string()]))
        } else {
            Reply::status(500)
        }
    })
    .await;
    assert_eq!(
        fetch_sitemap_urls(&s.url("/proj/docs/")).await,
        ["https://p.dev/proj/docs/x"]
    );
    assert_eq!(s.seen().len(), 1);
}

#[tokio::test]
async fn the_root_sitemap_is_tried_when_the_first_has_no_docs_page() {
    let s = stub(|seen| match seen.path.as_str() {
        "/lib/sitemap.xml" => Reply::ok(&sitemap(&["https://r.dev/blog/a".to_string()])),
        "/sitemap.xml" => Reply::ok(&sitemap(&["https://r.dev/lib/docs/b".to_string()])),
        _ => Reply::status(404),
    })
    .await;
    assert_eq!(
        fetch_sitemap_urls(&s.url("/lib")).await,
        ["https://r.dev/lib/docs/b"]
    );
}

#[tokio::test]
async fn at_most_two_thousand_urls_are_kept() {
    let all: Vec<String> = (0..2500)
        .map(|i| format!("https://big.dev/docs/p{i}"))
        .collect();
    let s = stub(move |seen| {
        if seen.path == "/sitemap.xml" {
            Reply::ok(&sitemap(&all))
        } else {
            Reply::status(404)
        }
    })
    .await;
    let got = fetch_sitemap_urls(&s.url("/")).await;
    assert_eq!(got.len(), 2000);
    assert_eq!(
        got.last().map(String::as_str),
        Some("https://big.dev/docs/p1999")
    );
}

#[tokio::test]
async fn the_answer_is_cached_and_so_is_an_empty_one() {
    let s = stub(|seen| {
        if seen.path == "/sitemap.xml" {
            Reply::ok(&sitemap(&["https://c.dev/docs/a".to_string()]))
        } else {
            Reply::status(404)
        }
    })
    .await;
    let first = fetch_sitemap_urls(&s.url("/")).await;
    let calls = s.seen().len();
    assert_eq!(fetch_sitemap_urls(&s.url("/")).await, first);
    assert_eq!(s.seen().len(), calls);

    let none = stub(|_| Reply::status(404)).await;
    assert!(fetch_sitemap_urls(&none.url("/")).await.is_empty());
    let calls = none.seen().len();
    assert!(fetch_sitemap_urls(&none.url("/")).await.is_empty());
    assert_eq!(
        none.seen().len(),
        calls,
        "an empty answer is kept for the hour"
    );
}

#[tokio::test]
async fn the_cache_entry_is_the_json_list_under_the_origin_and_segment_key() {
    let s = stub(|seen| {
        if seen.path == "/sitemap.xml" {
            Reply::ok(&sitemap(&["https://k.dev/docs/a".to_string()]))
        } else {
            Reply::status(404)
        }
    })
    .await;
    fetch_sitemap_urls(&s.url("/")).await;
    let key = format!("sitemap:http://{}:", s.addr);
    eventually(|| std::fs::read_dir(disk_doc_cache().dir()).is_ok_and(|d| d.count() > 0)).await;
    let mut stored = None;
    for _ in 0..40 {
        stored = disk_doc_cache().get(&key).await;
        if stored.is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!(stored.as_deref(), Some(r#"["https://k.dev/docs/a"]"#));
}

#[tokio::test]
async fn a_repo_page_a_bad_url_and_a_missing_sitemap_give_nothing() {
    assert!(
        fetch_sitemap_urls("https://github.com/o/r")
            .await
            .is_empty()
    );
    assert!(fetch_sitemap_urls("not a url").await.is_empty());
    assert!(fetch_sitemap_urls("").await.is_empty());
}
