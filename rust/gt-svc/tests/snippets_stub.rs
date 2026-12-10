//! The snippet index against local stubs (sources, the README fallback, the link traversal) and the snippet store on a
//! temporary disk cache.

mod common;

use common::{count, setup};
use gt_net::disk_cache::DiskCache;
use gt_net::stub::Reply;
use gt_svc::snippet_store::{SnippetIndex, SnippetStore};
use gt_svc::snippets::build_index::{Args, build_index};
use serde_json::{Value, json};

/// Markdown with `n` fenced code blocks, each with its own heading and distinct code.
fn doc(tag: &str, n: usize) -> String {
    let mut text = format!("# {tag} guide\n\nThis page documents the {tag} library and shows how its pieces fit together in practice.\n\n");
    for i in 0..n {
        text.push_str(&format!(
            "## {tag} usage {i}\n\nCall the {tag} helper number {i} like this:\n\n```ts\nimport {{ helper{i} }} from \"{tag}\";\nconst value{i} = helper{i}(\"{tag}-{i}\");\nconsole.log(value{i});\n```\n\n"
        ));
    }
    text
}

fn args<'a>(library: &'a str, docs_url: &'a str) -> Args<'a> {
    Args { library, version: None, docs_url, llms_txt_url: None, llms_full_txt_url: None, github_url: None, topic: "" }
}

#[tokio::test]
async fn the_docs_page_is_indexed_when_it_has_enough_code() {
    let (stub, hosts) = setup(|seen| if seen.path == "/docs" { Reply::ok(&doc("alpha", 4)) } else { Reply::status(404) }).await;
    let docs = stub.url("/docs");
    let index = build_index(&hosts, &args("alpha", &docs)).await.expect("no error").expect("an index");
    assert_eq!((index.library.as_str(), index.version, index.source_url.as_str()), ("alpha", None, docs.as_str()));
    assert_eq!(index.snippets.len(), 4);
    assert_eq!(index.snippets[0]["title"], "alpha usage 0");
    assert_eq!(index.snippets[0]["language"], "typescript");
    assert!(index.built_at.ends_with('Z') && index.built_at.len() == 24, "{}", index.built_at);
    assert!(stub.seen().iter().all(|s| s.path == "/docs" || s.path.contains("llms")), "enough snippets: no traversal: {:?}", stub.seen());
}

#[tokio::test]
async fn nothing_to_read_is_no_index() {
    let (stub, hosts) = setup(|_| Reply::status(404)).await;
    assert_eq!(build_index(&hosts, &args("beta", &stub.url("/missing"))).await, Ok(None));
}

#[tokio::test]
async fn a_tagged_readme_is_the_first_source_and_the_github_readme_the_fallback() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/raw/o/gamma/v2.0.0/README.md" => Reply::ok(&doc("gammatag", 3)),
        "/raw/o/gamma/HEAD/README.md" => Reply::ok(&doc("gammahead", 3)),
        "/docs" => {
            Reply::ok("# Landing page\n\nNothing but prose here, a landing page with no code blocks at all, long enough to be a page.")
        }
        _ => Reply::status(404),
    })
    .await;
    let docs = stub.url("/docs");
    let tagged = Args { version: Some("2.0.0"), github_url: Some("https://github.com/o/gamma"), ..args("gamma", &docs) };
    let index = build_index(&hosts, &tagged).await.expect("no error").expect("an index");
    assert_eq!(index.source_url, format!("{}/o/gamma/v2.0.0/README.md", hosts.docs.github_raw));
    assert_eq!((index.version.as_deref(), index.snippets.len()), (Some("2.0.0"), 3));
    assert_eq!(count(&stub, "/docs"), 0);
    let fallback = Args { github_url: Some("https://github.com/o/gamma"), ..args("gamma", &docs) };
    let index = build_index(&hosts, &fallback).await.expect("no error").expect("an index");
    assert_eq!(index.source_url, format!("{}/o/gamma/HEAD/README.md", hosts.docs.github_raw), "a code-free landing page falls back");
    assert_eq!(index.snippets.len(), 3);
}

#[tokio::test]
async fn a_link_index_is_followed_to_its_child_pages() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/docs" => {
            let base = format!("http://{}", seen.header("host").unwrap_or_default());
            let links: String = ["install", "routing", "testing"]
                .iter()
                .map(|p| format!("- [Getting started with {p} example usage]({base}/docs/{p})\n"))
                .collect();
            Reply::ok(&format!(
                "# Delta docs\n\nThe delta documentation is an index of pages about getting started and example usage.\n\n{links}"
            ))
        }
        "/docs/llms.txt" | "/docs/llms-full.txt" => Reply::status(404),
        p if p.starts_with("/docs/") => Reply::ok(&doc(&format!("delta{}", &p[6..]), 2)),
        _ => Reply::status(404),
    })
    .await;
    let docs = stub.url("/docs");
    let index = build_index(&hosts, &args("delta", &docs)).await.expect("no error").expect("an index");
    assert!(index.snippets.len() >= 4, "child pages were indexed: {}", index.snippets.len());
    let ids: std::collections::HashSet<&str> = index.snippets.iter().filter_map(|s| s["id"].as_str()).collect();
    assert_eq!(ids.len(), index.snippets.len(), "no snippet twice");
    assert!(["install", "routing", "testing"].iter().filter(|p| count(&stub, &format!("/docs/{p}")) == 1).count() >= 2);
}

fn index(library: &str, version: Option<&str>) -> SnippetIndex {
    let snippet = |n: u32, title: &str| json!({"id": format!("id{n}"), "library": library, "title": title, "description": "", "code": format!("code {n}"), "language": "typescript", "source": "https://e.dev", "score": 0});
    SnippetIndex {
        library: library.into(),
        version: version.map(str::to_string),
        source_url: "https://e.dev/docs".into(),
        snippets: vec![snippet(1, "Routing middleware"), snippet(2, "Database pool"), snippet(3, "Testing helpers")],
        built_at: "2026-12-09T10:00:00.000Z".into(),
    }
}

#[tokio::test]
async fn the_store_saves_loads_and_ranks() {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = SnippetStore::new(DiskCache::new(dir.path()));
    assert!(!store.has("epsilon", None).await);
    assert_eq!(store.load("epsilon", None).await, None);
    assert_eq!(store.query("epsilon", None, "routing", None, 10.0).await, Ok(None));
    store.save(&index("epsilon", None)).await.expect("saved");
    store.save(&index("epsilon", Some("2.0.0"))).await.expect("saved");
    assert!(store.has("epsilon", None).await && store.has("epsilon", Some("2.0.0")).await && !store.has("epsilon", Some("3")).await);
    assert_eq!(store.load("epsilon", None).await, Some(index("epsilon", None)));
    assert_eq!(store.load("epsilon", Some("2.0.0")).await.map(|i| i.version), Some(Some("2.0.0".to_string())));
    let answer = store.query("epsilon", None, "routing middleware", None, 10.0).await.expect("no error").expect("an index");
    assert_eq!(answer.snippets.first().map(|s| s["title"].clone()), Some(Value::from("Routing middleware")));
    assert_eq!((answer.source_url.as_str(), answer.built_at.as_str()), ("https://e.dev/docs", "2026-12-09T10:00:00.000Z"));
}

#[tokio::test]
async fn a_cache_file_of_another_shape_is_a_miss() {
    let dir = tempfile::tempdir().expect("temp dir");
    let disk = DiskCache::new(dir.path());
    let store = SnippetStore::new(disk.clone());
    for (n, text) in ["not json", "null", "[]", r#"{"library":"x"}"#, r#"{"library":"x","sourceUrl":"u","builtAt":"b","snippets":{}}"#, ""]
        .iter()
        .enumerate()
    {
        disk.set(&format!("snippets:shape{n}:latest"), (*text).to_string(), 60_000.0).await;
        assert_eq!(store.load(&format!("shape{n}"), None).await, None, "{text}");
    }
    let ok = r#"{"library":"x","version":null,"sourceUrl":"u","snippets":[],"builtAt":"b"}"#;
    disk.set("snippets:shapeok:latest", ok.to_string(), 60_000.0).await;
    assert_eq!(store.load("shapeok", None).await.map(|i| i.library), Some("x".to_string()));
}
