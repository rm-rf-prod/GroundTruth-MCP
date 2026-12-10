//! `search_for_upgrade_guide` of `src/services/migration-sources.ts` against local stubs.

mod common;

use common::{count, setup, unique};
use gt_net::stub::Reply;
use gt_svc::migration_sources::{MigrationSection, search_for_upgrade_guide};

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

fn ddg_page(urls: &[String]) -> String {
    urls.iter()
        .map(|u| {
            format!("<a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg={}&rut=x\">t</a>", gt_docs::js_uri::encode_uri_component(u))
        })
        .collect()
}

#[tokio::test]
async fn the_search_takes_the_first_page_of_the_docs_host_that_talks_about_upgrades() {
    let good = guide("upgrade migration breaking changes guide", 800);
    let g = good.clone();
    let (stub, hosts) = setup_search(move |seen| match seen.path.as_str() {
        p if p.starts_with("/upgrade-good") => markdown(&g),
        p if p.starts_with("/upgrade-off") => {
            markdown(&"Tomatoes need sun and water. Beans climb poles. Carrots grow in loose soil. ".repeat(12))
        }
        p if p.starts_with("/upgrade-short") => markdown("# short\n\nupgrade migration breaking changes"),
        _ => Reply::status(404),
    })
    .await;
    let name = unique("Zorp");
    let docs = stub.url("/docs");
    let found = search_for_upgrade_guide(&hosts, &name, &docs, Some("v15"), Some("16")).await.expect("no error").expect("a guide");
    assert_eq!(found, MigrationSection { source: stub.url("/upgrade-good"), content: good });
    let query_path = stub.seen().into_iter().find(|s| s.path.starts_with("/ddg-html/")).expect("a search").path;
    let want =
        gt_docs::js_uri::encode_uri_component(&format!("{name} upgrade guide from 15 to 16 official docs documentation guide reference"));
    assert!(query_path.ends_with(&want), "{query_path} vs {want}");
    assert_eq!(count(&stub, "/upgrade-elsewhere"), 0, "another host that is not authoritative is never fetched");
}

/// A stub whose DuckDuckGo page lists the pages `handler` serves, one of them on another host.
async fn setup_search(pages: impl Fn(&gt_net::stub::Seen) -> Reply + Send + Sync + 'static) -> (gt_net::stub::Stub, gt_svc::hosts::Hosts) {
    let (stub, hosts) = setup(move |seen| {
        if seen.path.starts_with("/ddg-html/") {
            let host = seen.header("host").unwrap_or_default().to_owned();
            let own = |p: &str| format!("http://{host}{p}");
            let mut urls: Vec<String> =
                ["/upgrade-off", "/upgrade-short", "/upgrade-good", "/upgrade-gone"].iter().map(|p| own(p)).collect();
            urls.insert(0, "https://blog.random-example.net/upgrade-elsewhere".to_owned());
            Reply::ok(&ddg_page(&urls))
        } else {
            pages(seen)
        }
    })
    .await;
    (stub, hosts)
}

#[tokio::test]
async fn the_search_gives_nothing_without_a_usable_page() {
    let (stub, hosts) =
        setup_search(|seen| if seen.path.starts_with("/upgrade-short") { markdown(&"# short\n\n".repeat(20)) } else { Reply::status(404) })
            .await;
    let found = search_for_upgrade_guide(&hosts, &unique("Zorb"), &stub.url("/docs"), None, None).await.expect("no error");
    assert_eq!(found, None);
    let (quiet, hosts) = setup(|_| Reply::status(503)).await;
    let found = search_for_upgrade_guide(&hosts, &unique("Zorc"), &quiet.url("/docs"), Some("1"), None).await.expect("no error");
    assert_eq!(found, None);
}
