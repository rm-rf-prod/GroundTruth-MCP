//! `src/services/changelog-sources.ts` against local stubs: target resolution and the source order of the changelog.

mod common;

use common::{json, setup};
use gt_net::stub::Reply;
use gt_svc::changelog_sources::{Changelog, ChangelogResolved, ChangelogTarget, fetch_changelog, resolve_changelog_target};
use serde_json::json;

fn markdown(body: &str) -> Reply {
    Reply::ok(body).header("content-type", "text/markdown")
}

fn notes(label: &str) -> String {
    format!("# {label}\n\n{}", "- fixed a bug in the parser and added an option to the config file.\n".repeat(8))
}

#[tokio::test]
async fn registry_ids_and_aliases_resolve_without_the_network() {
    let (stub, hosts) = setup(|_| Reply::status(500)).await;
    let by_id = resolve_changelog_target(&hosts, "vercel/next.js").await.expect("no error");
    let ChangelogResolved::Target(target) = &by_id else { panic!("{by_id:?}") };
    assert_eq!(target.display_name, "Next.js");
    assert_eq!(target.github_url.as_deref(), Some("https://github.com/vercel/next.js"));
    assert!(target.docs_url.starts_with("https://nextjs.org"), "{}", target.docs_url);
    assert_eq!(resolve_changelog_target(&hosts, "next").await.expect("no error"), by_id);
    assert!(stub.seen().is_empty());
}

#[tokio::test]
async fn an_unknown_id_goes_to_dynamic_resolution_and_a_failure_is_a_message() {
    let (_stub, hosts) = setup(|seen| match seen.path.as_str() {
        "/npm/zorpchg" => json(&json!({
            "name": "zorpchg", "description": "A plain description of the package, padded out to pass the bar",
            "repository": {"type": "git", "url": "git+https://github.com/o/zorpchg.git"}, "versions": {"1.0.0": {}, "1.1.0": {}},
        })),
        _ => Reply::status(404),
    })
    .await;
    let found = resolve_changelog_target(&hosts, "npm:zorpchg").await.expect("no error");
    assert_eq!(
        found,
        ChangelogResolved::Target(ChangelogTarget {
            display_name: "zorpchg".to_owned(),
            github_url: Some("https://github.com/o/zorpchg".to_owned()),
            docs_url: "https://www.npmjs.com/package/zorpchg".to_owned(),
        })
    );
    let missing = resolve_changelog_target(&hosts, "zorpnothing").await.expect("no error");
    assert_eq!(missing, ChangelogResolved::Message("Could not resolve \"zorpnothing\". Try gt_resolve_library first.".to_owned()));
}

fn target(github: Option<&str>, docs: &str) -> ChangelogTarget {
    ChangelogTarget { display_name: "Zorp".to_owned(), github_url: github.map(str::to_owned), docs_url: docs.to_owned() }
}

#[tokio::test]
async fn releases_come_first_then_the_changelog_file_then_the_docs_page() {
    let (file, docs_page) = (notes("file"), notes("docs"));
    let list =
        json!([{"tag_name": "v1.2.3", "published_at": "2026-11-03T00:00:00Z", "body": "Breaking: the release removes the legacy option."}])
            .to_string();
    let (f, d, l) = (file.clone(), docs_page.clone(), list.clone());
    let (stub, hosts) = setup(move |seen| match seen.path.as_str() {
        "/api/repos/o/chg-a/releases?per_page=30" => Reply::ok(&l),
        "/raw/o/chg-a/HEAD/CHANGELOG.md" | "/raw/o/chg-b/HEAD/CHANGELOG.md" => markdown(&f),
        "/docs/changelog" => markdown(&d),
        _ => Reply::status(404),
    })
    .await;
    let docs = stub.url("/docs");
    let first = fetch_changelog(&hosts, &target(Some("https://github.com/o/chg-a"), &docs)).await;
    let expected = hosts.github.fetch_releases("https://github.com/o/chg-a").await.expect("notes");
    assert_eq!(first, Changelog { raw: Some(expected), source_url: "https://github.com/o/chg-a/releases".to_owned() });
    let second = fetch_changelog(&hosts, &target(Some("https://github.com/o/chg-b"), &docs)).await;
    assert_eq!(second, Changelog { raw: Some(file), source_url: stub.url("/raw/o/chg-b/HEAD/CHANGELOG.md") });
    let third = fetch_changelog(&hosts, &target(Some("https://github.com/o/chg-c"), &docs)).await;
    assert_eq!(third, Changelog { raw: Some(docs_page.clone()), source_url: stub.url("/docs/changelog") });
    let bare = fetch_changelog(&hosts, &target(None, &docs)).await;
    assert_eq!(bare, Changelog { raw: Some(docs_page), source_url: stub.url("/docs/changelog") });
    let empty_url = fetch_changelog(&hosts, &target(Some(""), &docs)).await;
    assert_eq!(empty_url.source_url, stub.url("/docs/changelog"), "an empty GitHub URL counts as none");
}

#[tokio::test]
async fn no_source_gives_no_text_and_the_docs_url() {
    let (stub, hosts) = setup(|_| Reply::status(404)).await;
    let docs = stub.url("/nothing");
    let found = fetch_changelog(&hosts, &target(Some("https://github.com/o/chg-d"), &docs)).await;
    assert_eq!(found, Changelog { raw: None, source_url: format!("{docs}/changelog") });
}
