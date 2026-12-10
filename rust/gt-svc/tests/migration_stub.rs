//! `src/services/migration-sources.ts` against local stubs: the version guide and conventional pages (the highest
//! priority page that answers wins, ADR-010), the GitHub files and releases, and the upgrade-guide search.

mod common;

use common::{count, setup};
use gt_net::stub::Reply;
use gt_sources::{migration_paths, migration_url_suffixes};
use gt_svc::migration_sources::{MigrationSection, fetch_conventional_upgrade_docs, fetch_git_hub_migration_docs, fetch_version_guide};
use gt_utils::port::filter_releases_by_version;
use serde_json::json;

fn markdown(body: &str) -> Reply {
    Reply::ok(body).header("content-type", "text/markdown")
}

/// A page of about `n` characters of upgrade prose.
fn guide(label: &str, n: usize) -> String {
    let mut text = format!("# {label}\n\n");
    let mut i = 0;
    while text.len() < n {
        text.push_str(&format!("Step {i} of {label}: upgrade the package, run the codemod and fix the breaking changes it reports.\n\n"));
        i += 1;
    }
    text
}

#[tokio::test]
async fn the_version_guide_with_the_highest_priority_wins_even_when_a_lower_one_answers_first() {
    let (high, low) = (guide("high priority", 600), guide("low priority", 600));
    let (h, l) = (high.clone(), low.clone());
    let (stub, _hosts) = setup(move |seen| match seen.path.as_str() {
        "/docs/app/guides/upgrading/version-17" => {
            let mut reply = markdown(&h);
            reply.delay_ms = 300;
            reply
        }
        "/docs/upgrading/version-17" | "/docs/migration/17" => markdown(&l),
        _ => Reply::status(404),
    })
    .await;
    let docs = stub.url("/docs/site#frag");
    let found = fetch_version_guide(&docs, "v17").await.expect("a guide");
    assert_eq!(found, MigrationSection { source: stub.url("/docs/app/guides/upgrading/version-17"), content: high });
}

#[tokio::test]
async fn a_lower_priority_guide_answers_when_the_better_ones_are_missing_or_too_short() {
    let low = guide("third", 500);
    let l = low.clone();
    let (stub, _hosts) = setup(move |seen| match seen.path.as_str() {
        "/docs/app/guides/upgrading/version-18" => markdown("# short\n\nnot more than 300 characters here"),
        "/docs/upgrading/version-18" => markdown(&l),
        _ => Reply::status(404),
    })
    .await;
    let found = fetch_version_guide(&stub.url("/anything"), "18").await.expect("a guide");
    assert_eq!((found.source.as_str(), found.content.as_str()), (stub.url("/docs/upgrading/version-18").as_str(), low.as_str()));
    assert_eq!(fetch_version_guide(&stub.url("/x"), "99").await, None);
    assert_eq!(fetch_version_guide("not a url", "18").await, None);
}

#[tokio::test]
async fn the_conventional_pages_are_ranked_by_the_suffix_table() {
    let (better, worse) = (guide("better", 700), guide("worse", 700));
    let suffixes = migration_url_suffixes();
    let (b, w) = (better.clone(), worse.clone());
    let (first, second) = (suffixes[1].clone(), suffixes[4].clone());
    let (stub, _hosts) = setup(move |seen| {
        if seen.path == first {
            let mut reply = markdown(&b);
            reply.delay_ms = 300;
            reply
        } else if seen.path == second {
            markdown(&w)
        } else {
            Reply::status(404)
        }
    })
    .await;
    let found = fetch_conventional_upgrade_docs(&stub.url("/docs")).await.expect("a page");
    assert_eq!(found, MigrationSection { source: stub.url(&suffixes[1]), content: better });
    let (empty, _hosts) = setup(|_| Reply::status(404)).await;
    assert_eq!(fetch_conventional_upgrade_docs(&empty.url("/docs")).await, None);
}

fn releases_json() -> String {
    let body = |v: &str| {
        format!("Breaking: the {v} release removes the legacy option and renames the config key, so read the notes before upgrading.")
    };
    json!([
        {"tag_name": "v4.1.0", "published_at": "2026-11-03T00:00:00Z", "body": body("4.1.0")},
        {"tag_name": "v3.9.1", "published_at": "2026-10-03T00:00:00Z", "body": body("3.9.1")},
        {"tag_name": "v2.0.0", "published_at": "2026-01-03T00:00:00Z", "body": body("2.0.0")},
    ])
    .to_string()
}

#[tokio::test]
async fn the_first_two_migration_files_and_the_filtered_releases_are_collected() {
    let paths = migration_paths();
    let (doc, other) = (guide("migrating", 400), guide("upgrading", 400));
    let releases = releases_json();
    let (d, o, r) = (doc.clone(), other.clone(), releases.clone());
    let (p0, p1, p3) =
        (format!("/raw/o/mig-a/HEAD/{}", paths[0]), format!("/raw/o/mig-a/HEAD/{}", paths[1]), format!("/raw/o/mig-a/HEAD/{}", paths[3]));
    let (stub, hosts) = setup(move |seen| match seen.path.as_str() {
        p if p == p0 => markdown(&d),
        p if p == p3 => markdown(&o),
        p if p == p1 => markdown("too short to count"),
        "/api/repos/o/mig-a/releases?per_page=30" => Reply::ok(&r),
        _ => Reply::status(404),
    })
    .await;
    let found = fetch_git_hub_migration_docs(&hosts, "https://github.com/o/mig-a", Some("3"), Some("4")).await.expect("no error");
    let notes = hosts.github.fetch_releases("https://github.com/o/mig-a").await.expect("notes");
    let filtered = filter_releases_by_version(notes.clone(), Some("3".to_owned()), Some("4".to_owned())).expect("filter");
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(found[0], MigrationSection { source: format!("GitHub: {}", paths[0]), content: doc });
    assert_eq!(found[1], MigrationSection { source: format!("GitHub: {}", paths[3]), content: other });
    assert_eq!(found[2], MigrationSection { source: "GitHub Releases".to_owned(), content: filtered });
    assert!(count(&stub, "/raw/o/mig-a/HEAD/") >= paths.len(), "every conventional file is asked");
}

#[tokio::test]
async fn without_versions_the_releases_are_kept_whole_and_short_notes_are_dropped() {
    let releases = releases_json();
    let r = releases.clone();
    let (_stub, hosts) = setup(move |seen| match seen.path.as_str() {
        "/api/repos/o/mig-b/releases?per_page=30" => Reply::ok(&r),
        "/api/repos/o/mig-c/releases?per_page=30" => Reply::ok(&json!([{"tag_name": "v1", "body": "x"}]).to_string()),
        _ => Reply::status(404),
    })
    .await;
    let found = fetch_git_hub_migration_docs(&hosts, "https://github.com/o/mig-b", None, None).await.expect("no error");
    let notes = hosts.github.fetch_releases("https://github.com/o/mig-b").await.expect("notes");
    assert_eq!(found, [MigrationSection { source: "GitHub Releases".to_owned(), content: notes }]);
    let empty = fetch_git_hub_migration_docs(&hosts, "https://github.com/o/mig-b", Some(""), Some("")).await.expect("no error");
    assert_eq!(empty, found, "empty version strings count as none");
    assert!(fetch_git_hub_migration_docs(&hosts, "https://github.com/o/mig-c", None, None).await.expect("no error").is_empty());
    assert!(fetch_git_hub_migration_docs(&hosts, "https://example.com/o/mig-d", None, None).await.expect("no error").is_empty());
}
