//! The cached docs, GitHub files, release notes and pages of `rust/fixtures/gt-cache`, read through gt-docs with no
//! network and compared with what the original returns for the same entries (`tools/gen-fixture-expected.mts`, data in
//! `tests/data/fixture-expected.json`). Cache hits are byte-identical: length and SHA-256 prefix of every body match.
//! The deep fetch cases try pages that were never cached too, so they run only offline:
//! `bwrap --dev-bind / / --unshare-net cargo test --test fixture_cache -- --ignored`.

use gt_docs::deep_fetch::deep_fetch_for_topic;
use gt_docs::deep_fetch_pages::{assemble_pages, fetch_first_successful, fetch_multiple_pages};
use gt_docs::doc_fetch::fetch_docs;
use gt_docs::doc_fetch_cache::source_type_name;
use gt_docs::github::{fetch_git_hub_content, fetch_git_hub_releases};
use gt_net::http::request::hash_content;
use serde_json::Value;
use std::path::Path;
use std::sync::OnceLock;

static EXPECTED: OnceLock<Value> = OnceLock::new();
static CACHE: OnceLock<tempfile::TempDir> = OnceLock::new();

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create dir");
    for entry in std::fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy");
        }
    }
}

/// The fixture is copied first: reading may remove entries the cache finds expired or corrupt.
fn expected() -> &'static Value {
    EXPECTED.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = CACHE.get_or_init(|| tempfile::tempdir().expect("temp dir"));
        copy_dir(&Path::new(gt_fixtures::DIR).join("gt-cache"), dir.path());
        gt_net::constants::set_disk_cache_dir_for_tests(dir.path().to_str().expect("utf-8 path"));
        let text = std::fs::read_to_string(root.join("tests/data/fixture-expected.json"))
            .expect("expected data");
        serde_json::from_str(&text).expect("expected json")
    })
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_else(|| panic!("{key} in {v}"))
}

fn optional<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v[key].as_str()
}

/// The length in UTF-16 units and the SHA-256 prefix the generator records.
fn same_body(label: &str, got: &str, want: &Value) {
    let units: usize = got.chars().map(char::len_utf16).sum();
    assert_eq!(
        units as u64,
        want["len"].as_u64().expect("len"),
        "{label}: length"
    );
    assert_eq!(hash_content(got), text(want, "hash"), "{label}: hash");
}

#[tokio::test]
async fn every_cached_docs_entry_reads_as_the_original_reads_it() {
    let docs = expected()["docs"].as_array().expect("docs");
    assert_eq!(docs.len(), 11);
    for want in docs {
        let label = format!("{} {:?}", text(want, "docsUrl"), want["topic"]);
        let got = fetch_docs(
            text(want, "docsUrl"),
            optional(want, "llmsTxtUrl"),
            optional(want, "llmsFullTxtUrl"),
            optional(want, "topic"),
        )
        .await
        .unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(got.url, text(want, "url"), "{label}");
        assert_eq!(
            source_type_name(got.source_type),
            text(want, "sourceType"),
            "{label}"
        );
        same_body(&label, &got.content, &want["content"]);
        assert_eq!(
            got.content_hash.as_deref(),
            optional(want, "contentHash"),
            "{label}"
        );
        assert!(
            got.fetched_at
                .as_deref()
                .is_some_and(|t| t.len() == 24 && t.ends_with('Z')),
            "{label}: stamped"
        );
    }
}

#[tokio::test]
async fn the_cached_github_files_and_release_notes_read_as_the_original_reads_them() {
    for want in expected()["github"].as_array().expect("github") {
        let got = fetch_git_hub_content(text(want, "url"), text(want, "path"), true)
            .await
            .expect("cached file");
        let result = &want["result"];
        assert_eq!(
            (got.url.as_str(), source_type_name(got.source_type)),
            (text(result, "url"), text(result, "sourceType"))
        );
        same_body(text(want, "url"), &got.content, &result["content"]);
        assert_eq!(
            got.content_hash.is_some(),
            result["hasHash"].as_bool().expect("hasHash")
        );
    }
    for want in expected()["releases"].as_array().expect("releases") {
        let got = fetch_git_hub_releases(text(want, "url")).await;
        assert_eq!(
            got.as_deref(),
            optional(want, "text"),
            "{}",
            text(want, "url")
        );
    }
}

#[tokio::test]
async fn cached_pages_come_back_whole_in_input_order_and_assemble_as_before() {
    let pages = &expected()["pages"];
    let urls: Vec<String> = pages["urls"]
        .as_array()
        .expect("urls")
        .iter()
        .map(|u| u.as_str().expect("url").to_string())
        .collect();
    assert_eq!(urls.len(), 23);
    for (name, count) in [("all", urls.len()), ("firstFive", 5)] {
        let got = fetch_multiple_pages(&urls, count as f64).await;
        let want = pages[name].as_array().expect(name);
        assert_eq!(got.len(), want.len(), "{name}");
        for (page, want) in got.iter().zip(want) {
            assert_eq!(page.url, text(want, "url"), "{name}");
            same_body(&page.url, &page.content, &want["content"]);
        }
    }
    let four = fetch_multiple_pages(&urls[..4], 4.0).await;
    same_body("assembled", &assemble_pages(&four), &pages["assembled"]);
}

#[tokio::test]
async fn a_single_cached_page_is_a_deep_fetch_result_unless_it_is_shorter_than_the_minimum() {
    for want in expected()["first"].as_array().expect("first") {
        let url = text(want, "url").to_string();
        let got = fetch_first_successful(std::slice::from_ref(&url), 300)
            .await
            .expect("cached page");
        assert_eq!(
            (got.url.as_str(), source_type_name(got.source_type)),
            (url.as_str(), "deep-fetch")
        );
        same_body(&url, &got.content, &want["result"]["content"]);
        assert_eq!(
            fetch_first_successful(&[url], 10_000_000).await.is_none(),
            want["tooShort"].as_bool().expect("tooShort")
        );
    }
}

#[tokio::test]
#[ignore = "tries pages that were never cached: run offline, see the file header"]
async fn deep_fetch_over_the_cache_ends_where_the_original_ends() {
    for want in expected()["deep"].as_array().expect("deep") {
        let (docs_url, topic) = (text(want, "docsUrl"), text(want, "topic"));
        let initial = fetch_docs(docs_url, optional(want, "llmsTxtUrl"), None, None)
            .await
            .expect("cached docs");
        let got = deep_fetch_for_topic(&initial, topic, docs_url, None, None, false)
            .await
            .expect("a result");
        let result = &want["result"];
        let label = format!("{docs_url} {topic}");
        assert_eq!(
            (got.url.as_str(), source_type_name(got.source_type)),
            (text(result, "url"), text(result, "sourceType")),
            "{label}"
        );
        same_body(&label, &got.content, &result["content"]);
        assert_eq!(
            got.content_hash.is_some(),
            result["hasHash"].as_bool().expect("hasHash"),
            "{label}"
        );
    }
}
