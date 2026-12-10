//! The parts of the best-practices service against a stub: target resolution, the URL race, the sitemap, docs-scoped
//! llms.txt, the GitHub guidance reads and the weak-evidence escalation. Offline: only 127.0.0.1 is asked.

mod common;

use common::{count, json, setup};
use gt_core::s16::{self, u};
use gt_net::stub::Reply;
use gt_svc::best_practices::discovery::{fetch_docs_llms_txt, fetch_from_github, sitemap_candidates};
use gt_svc::best_practices::escalate::{EscalationInput, EscalationResult, escalate_weak_evidence};
use gt_svc::best_practices::race::race_urls;
use gt_svc::best_practices::target::resolve_best_practices_target;
use serde_json::json;

fn host(seen: &gt_net::stub::Seen) -> String {
    seen.header("host").unwrap_or_default().to_string()
}

fn page(heading: &str, sentence: &str, times: usize) -> String {
    format!("# {heading}\n\n{}", sentence.repeat(times))
}

#[tokio::test]
async fn a_registry_id_resolves_without_a_lookup_and_a_dynamic_one_through_the_registries() {
    let (stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/npm/bpzorpone" => json(&json!({
            "name": "bpzorpone", "description": "A plain description of the package", "homepage": format!("http://{}/site", host(seen)),
            "repository": {"type": "git", "url": "git+https://github.com/o/bpzorpone.git"}, "versions": {"1.0.0": {}},
        })),
        _ => Reply::status(404),
    })
    .await;
    let registry = resolve_best_practices_target(&hosts, "tailwindlabs/tailwindcss").await.expect("no error").expect("a target");
    assert_eq!((registry.docs_url.as_str(), registry.resolved_id.as_str()), ("https://tailwindcss.com/docs", "tailwindlabs/tailwindcss"));
    assert!(registry.from_registry && registry.llms_txt_url.is_none());
    assert_eq!(count(&stub, "/"), 0, "a registry id asks nobody");
    let dynamic = resolve_best_practices_target(&hosts, "npm:bpzorpone").await.expect("no error").expect("a target");
    assert_eq!((dynamic.resolved_id.as_str(), dynamic.github_url.as_deref()), ("npm:bpzorpone", Some("https://github.com/o/bpzorpone")));
    assert!(!dynamic.from_registry && dynamic.best_practices_paths.is_none() && dynamic.url_patterns.is_none());
    assert_eq!(resolve_best_practices_target(&hosts, "npm:bpmissing").await, Ok(None));
}

#[tokio::test]
async fn the_race_merges_pages_as_on_topic_as_the_best_one_and_drops_filler() {
    let caching = page("Caching", "Caching data. Use cache tags to revalidate. ", 20);
    let data = page("Data", "The data cache keeps fetch results. Caching is per route. ", 12);
    let auth = page("Authentication", "Sign in users. Sessions and cookies. ", 30);
    let (stub, _) = setup(move |seen| match seen.path.as_str() {
        "/docs/caching" => Reply::ok(&caching),
        "/docs/data-cache" => Reply::ok(&data),
        "/docs/authentication" => Reply::ok(&auth),
        _ => Reply::status(404),
    })
    .await;
    let urls: Vec<String> =
        ["/docs/caching", "/docs/data-cache", "/docs/authentication", "/docs/missing"].iter().map(|p| stub.url(p)).collect();
    let hit = race_urls(&urls, "caching").await.expect("no error").expect("a hit");
    assert_eq!(hit.url, stub.url("/docs/caching"));
    assert_eq!(hit.extra_urls, [stub.url("/docs/data-cache")]);
    assert!(!hit.content.contains("Sign in users") && hit.content.starts_with(&format!("## Source: {}\n\n# Caching", hit.url)));
    assert!(hit.content.contains("\n\n---\n\n## Source: "));
    let untargeted = race_urls(&urls, "").await.expect("no error").expect("a hit");
    assert_eq!(untargeted.extra_urls.len(), 2, "with no topic the best three pages merge");
    let single = race_urls(&urls[2..], "caching").await.expect("no error").expect("a hit");
    assert_eq!((single.extra_urls.len(), single.content.starts_with("# Authentication")), (0, true), "one page comes back as it is");
    assert_eq!(race_urls(&urls[3..], "caching").await, Ok(None));
    assert_eq!(race_urls(&[], "caching").await, Ok(None));
}

#[tokio::test]
async fn an_unbalanced_fence_is_closed_per_source() {
    let open = format!("# Open\n\n```js\nconst a = 1;\n{}", "Filler line about fences. ".repeat(20));
    let other = page("Fences", "Fences are balanced here. ", 20);
    let (stub, _) = setup(move |seen| if seen.path == "/a" { Reply::ok(&open) } else { Reply::ok(&other) }).await;
    let hit = race_urls(&[stub.url("/a"), stub.url("/b")], "fences").await.expect("no error").expect("a hit");
    assert_eq!(hit.extra_urls.len(), 1);
    assert_eq!(hit.content.matches("```").count(), 2, "the open fence is closed, once: {}", hit.content);
}

#[tokio::test]
async fn the_sitemap_candidates_put_topic_pages_before_generic_ones() {
    let (stub, _) = setup(|seen| {
        if seen.path == "/sitemap.xml" {
            let loc = |p: &str| format!("<url><loc>http://{}{p}</loc></url>", host(seen));
            let urls = [
                "/docs/security",
                "/docs/about",
                "/docs/app/guides/caching",
                "/docs/testing",
                "/docs/caching-tips",
                "/docs/performance",
                "/docs/guide/x",
                "/docs/guide/y",
            ];
            return Reply::ok(&format!("<urlset>{}</urlset>", urls.iter().map(|p| loc(p)).collect::<String>()))
                .header("content-type", "application/xml");
        }
        Reply::status(404)
    })
    .await;
    let got = sitemap_candidates(&stub.url("/docs"), "caching").await.expect("no error");
    assert_eq!(got.len(), 5);
    assert_eq!(got[0], stub.url("/docs/app/guides/caching"));
    assert_eq!(got[1], stub.url("/docs/caching-tips"), "the topic slug alone keeps a page");
    assert!(!got.iter().any(|u| u.ends_with("/docs/about")));
    let (empty, _) = setup(|_| Reply::status(404)).await;
    assert_eq!(sitemap_candidates(&empty.url("/docs"), "caching").await, Ok(vec![]));
}

#[tokio::test]
async fn docs_scoped_llms_txt_is_taken_unless_it_is_a_link_index() {
    let guide = page("Composables guide", "A composable is a function that uses composables state. ", 15);
    let links: String = (0..60).map(|i| format!("- [Page {i}](https://lib.example/docs/page-{i}): a page\n")).collect();
    let (stub, _) = setup(move |seen| match seen.path.as_str() {
        "/lib/llms-full.txt" => Reply::ok(&guide),
        "/other/llms.txt" => Reply::ok(&format!("# Index\n\n{links}")),
        _ => Reply::status(404),
    })
    .await;
    let hit = fetch_docs_llms_txt(&stub.url("/lib"), None, None, "composables", 2000.0).await.expect("no error").expect("a hit");
    assert_eq!((hit.source_type.as_str(), hit.source_url), ("llms-full-txt", stub.url("/lib/llms-full.txt")));
    assert!(s16::string(&hit.text).contains("composable") && hit.extra_sources.is_empty());
    let skipped = fetch_docs_llms_txt(&stub.url("/lib"), None, Some(&stub.url("/lib/llms-full.txt")), "composables", 2000.0).await;
    assert_eq!(skipped, Ok(None), "the files the target already names are not asked again");
    assert_eq!(fetch_docs_llms_txt(&stub.url("/other"), None, None, "composables", 2000.0).await, Ok(None), "an index is a pointer");
    assert_eq!(fetch_docs_llms_txt("not a url", None, None, "x", 2000.0).await, Ok(None));
}

#[tokio::test]
async fn github_guidance_comes_from_the_examples_then_the_repo_files() {
    let patterns = page("Patterns", "Use composables to share state between components. ", 30);
    let contributing = page("Contributing", "Open a pull request and describe the composables you changed. ", 20);
    let (stub, hosts) = setup(move |seen| match seen.path.as_str() {
        "/raw/o/withexamples/HEAD/docs/best-practices.md" => Reply::ok(&patterns),
        "/raw/o/onlyfiles/HEAD/CONTRIBUTING.md" => Reply::ok(&contributing),
        _ => Reply::status(404),
    })
    .await;
    let first = fetch_from_github(&hosts, "https://github.com/o/withexamples", "composables", 2000.0, true)
        .await
        .expect("no error")
        .expect("a hit");
    assert_eq!((first.source_type.as_str(), first.source_url.as_str()), ("github-readme", "https://github.com/o/withexamples"));
    assert!(s16::string(&first.text).contains("## docs/best-practices.md (GitHub)") || s16::string(&first.text).contains("composables"));
    let second =
        fetch_from_github(&hosts, "https://github.com/o/onlyfiles", "composables", 2000.0, true).await.expect("no error").expect("a hit");
    assert_eq!(second.source_url, stub.url("/raw/o/onlyfiles/HEAD/CONTRIBUTING.md"));
    assert_eq!(fetch_from_github(&hosts, "https://github.com/o/nothing", "composables", 2000.0, true).await, Ok(None));
}

async fn escalate(docs: &str, patterns: &[String], text: Vec<u16>, topic: &str) -> EscalationResult {
    let input = EscalationInput {
        text,
        source_url: docs.to_owned(),
        truncated: false,
        source_type: "direct".into(),
        topic,
        docs_url: docs,
        tokens: 2000.0,
        url_patterns: Some(patterns),
    };
    escalate_weak_evidence(input).await.expect("no error")
}

#[tokio::test]
async fn weak_evidence_escalates_once_and_a_better_page_replaces_the_text() {
    let good = page("Composables", "A composable is a function that uses composables state. ", 15);
    let (stub, _) = setup(move |seen| if seen.path == "/guide/composables" { Reply::ok(&good) } else { Reply::status(404) }).await;
    let (docs, patterns) = (stub.url("/guide"), vec!["/guide/{slug}".to_owned()]);
    let weak = u("An unrelated page about rendering with enough words to be a page but never the asked subject.");
    let untargeted = escalate(&docs, &patterns, weak.clone(), "").await;
    assert!(!untargeted.escalated && untargeted.extra_source.is_none(), "no topic, nothing to verify");
    let covered = escalate(&docs, &patterns, u(&page("Composables", "Composables hold state. ", 40)), "composables").await;
    assert!(!covered.escalated && covered.evidence.ok, "enough evidence stays as it is");
    let deeper = escalate(&docs, &patterns, weak.clone(), "composables").await;
    assert!(deeper.escalated && deeper.evidence.ok, "{:?}", deeper.evidence);
    assert_eq!(deeper.source_url, stub.url("/guide/composables"));
    assert!(s16::string(&deeper.text).contains("composable"));
    assert_eq!(deeper.extra_source.map(|(url, _)| url), Some(stub.url("/guide/composables")));
    let nothing = escalate(&docs, &patterns, weak.clone(), "zzzunknownthing").await;
    assert!(nothing.escalated && nothing.extra_source.is_none());
    assert_eq!((nothing.source_url.as_str(), nothing.text), (docs.as_str(), weak), "a deep fetch that finds nothing keeps the answer");
}
