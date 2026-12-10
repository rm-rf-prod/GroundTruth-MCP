//! `src/services/resolve/llms-probe.ts` against a local stub.

use gt_docs::llms_probe::probe_llms_txt;
use gt_docs::testkit::{eventually, stub};
use gt_net::cache::disk_doc_cache;
use gt_net::stub::Reply;
use gt_net::types::LlmsProbe;

fn text(body: &str) -> Reply {
    Reply::ok(body).header("content-type", "text/plain")
}

async fn stored(key: &str) -> Option<String> {
    for _ in 0..40 {
        if let Some(found) = disk_doc_cache().get(key).await {
            return Some(found);
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    None
}

#[tokio::test]
async fn both_files_at_the_docs_base_are_found_and_persisted_in_the_originals_key_order() {
    let s = stub(|seen| match seen.path.as_str() {
        "/docs/llms.txt" | "/docs/llms-full.txt" => text("# Docs"),
        _ => Reply::status(404),
    })
    .await;
    let got = probe_llms_txt(&s.url("/docs/?utm=1#readme")).await;
    let base = s.url("/docs");
    assert_eq!(
        got,
        LlmsProbe {
            llms_txt_url: Some(format!("{base}/llms.txt")),
            llms_full_txt_url: Some(format!("{base}/llms-full.txt"))
        }
    );
    let json = stored(&format!("llms-probe:{base}"))
        .await
        .expect("persisted");
    assert_eq!(
        json,
        format!(r#"{{"llmsFullTxtUrl":"{base}/llms-full.txt","llmsTxtUrl":"{base}/llms.txt"}}"#)
    );
}

#[tokio::test]
async fn the_site_wide_docs_folder_is_the_second_choice() {
    let s = stub(|seen| {
        if seen.path == "/docs/llms.txt" {
            text("# x")
        } else {
            Reply::status(404)
        }
    })
    .await;
    let got = probe_llms_txt(&s.url("/products/lib/")).await;
    assert_eq!(
        got,
        LlmsProbe {
            llms_txt_url: Some(s.url("/docs/llms.txt")),
            llms_full_txt_url: None
        }
    );
}

#[tokio::test]
async fn the_first_base_with_a_hit_wins() {
    let s = stub(|seen| match seen.path.as_str() {
        "/lib/llms.txt" | "/llms.txt" | "/llms-full.txt" => text("# x"),
        _ => Reply::status(404),
    })
    .await;
    let got = probe_llms_txt(&s.url("/lib")).await;
    assert_eq!(
        got,
        LlmsProbe {
            llms_txt_url: Some(s.url("/lib/llms.txt")),
            llms_full_txt_url: None
        }
    );
}

#[tokio::test]
async fn a_redirect_onto_an_html_page_is_not_an_llms_file_and_a_clean_miss_is_persisted() {
    let s = stub(|_| Reply::ok("<html></html>").header("content-type", "text/html; charset=utf-8"))
        .await;
    assert_eq!(probe_llms_txt(&s.url("/docs")).await, LlmsProbe::default());
    assert_eq!(
        stored(&format!("llms-probe:{}", s.url("/docs")))
            .await
            .as_deref(),
        Some("{}")
    );
}

#[tokio::test]
async fn an_unclear_answer_is_not_persisted_and_the_memory_entry_serves_the_next_call() {
    let s = stub(|_| Reply::status(503)).await;
    assert_eq!(probe_llms_txt(&s.url("/docs")).await, LlmsProbe::default());
    let calls = s.seen().len();
    assert_eq!(calls, 4, "docs base and origin, two files each");
    assert_eq!(probe_llms_txt(&s.url("/docs")).await, LlmsProbe::default());
    assert_eq!(s.seen().len(), calls);
    eventually(|| true).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(
        disk_doc_cache()
            .get(&format!("llms-probe:{}", s.url("/docs")))
            .await,
        None
    );
}

#[tokio::test]
async fn a_disk_entry_answers_without_a_request() {
    let s = stub(|_| Reply::status(404)).await;
    let key = format!("llms-probe:{}", s.url("/disk"));
    let url = s.url("/disk/llms.txt");
    disk_doc_cache()
        .set(&key, format!(r#"{{"llmsTxtUrl":"{url}"}}"#), 60_000.0)
        .await;
    assert_eq!(
        probe_llms_txt(&s.url("/disk/")).await,
        LlmsProbe {
            llms_txt_url: Some(url),
            llms_full_txt_url: None
        }
    );
    assert!(s.seen().is_empty());
}

#[tokio::test]
async fn a_repo_page_a_private_host_and_text_that_is_no_url_are_left_alone() {
    for homepage in [
        "https://github.com/o/r",
        "http://10.0.0.5/docs",
        "http://localhost/docs",
        "ftp://example.com/docs",
        "nope",
        "",
    ] {
        assert_eq!(
            probe_llms_txt(homepage).await,
            LlmsProbe::default(),
            "{homepage}"
        );
    }
}
