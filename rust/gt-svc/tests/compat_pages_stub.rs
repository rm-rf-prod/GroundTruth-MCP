//! `src/services/compat-sources.ts` against local stubs: the gated page sections (rendered MDN, caniuse, the MDN search page).

mod common;

use common::{count, setup, unique};
use gt_net::stub::Reply;
use gt_svc::compat_sources::{fetch_caniuse_at, fetch_mdn_search_page, fetch_rendered_mdn};

fn markdown(body: &str) -> Reply {
    Reply::ok(body).header("content-type", "text/markdown")
}

/// A page of about eight paragraphs that name `feature`.
fn page(label: &str, feature: &str) -> String {
    let paragraphs: Vec<String> = (0..8)
        .map(|i| {
            format!(
                "Paragraph {i} of {label}: {feature} support is described in detail here, with the first version of each browser engine."
            )
        })
        .collect();
    format!("# {label}\n\n{}", paragraphs.join("\n\n"))
}

const OFF_TOPIC: &str = "# Gardening\n\nTomatoes need sun, water and patience before they ripen in late summer. Beans climb poles, peas like cool weather, and carrots grow best in loose soil that drains well after rain. Mulch keeps weeds down and the soil moist.";

#[tokio::test]
async fn the_rendered_page_is_tried_for_two_candidates_and_must_cover_the_feature() {
    let feature = unique("zorp widgets");
    let body = page("MDN", &feature);
    let (stub, _hosts) = setup(move |seen| match seen.path.as_str() {
        p if p.starts_with("/c1") => markdown(OFF_TOPIC),
        p if p.starts_with("/c2") => markdown(&body),
        _ => markdown(&body),
    })
    .await;
    let urls: Vec<String> = ["/c1", "/c2", "/c3"].iter().map(|p| stub.url(p)).collect();
    let found =
        fetch_rendered_mdn(&urls, &feature, &format!("{feature} browser support"), 4000.0).await.expect("no error").expect("a section");
    assert_eq!((found.url.as_str(), found.source_type.as_str()), (urls[1].as_str(), "mdn"));
    let text = gt_core::s16::string(&found.text);
    assert!(text.starts_with("## MDN Web Docs\n\n") && text.contains(&feature), "{text}");
    let only_third = vec![stub.url("/c1"), stub.url("/c1"), stub.url("/c3")];
    assert!(fetch_rendered_mdn(&only_third, &feature, &feature, 4000.0).await.expect("no error").is_none());
    assert_eq!(count(&stub, "/c3"), 0, "the third candidate is never asked");
}

#[tokio::test]
async fn short_or_missing_pages_give_no_section() {
    let feature = unique("short pages");
    let (stub, hosts) =
        setup(|seen| if seen.path.starts_with("/short") { markdown("# short\n\nshort pages") } else { Reply::status(404) }).await;
    let urls = vec![stub.url("/short"), stub.url("/gone")];
    assert!(fetch_rendered_mdn(&urls, &feature, &feature, 1000.0).await.expect("no error").is_none());
    assert!(fetch_mdn_search_page(&hosts, &feature, &feature, 1000.0).await.expect("no error").is_none());
}

#[tokio::test]
async fn caniuse_and_the_search_page_are_asked_by_feature_and_carry_their_headings() {
    let feature = unique("zorp grid");
    let body = page("Can I use", &feature);
    let (stub, hosts) = setup(move |seen| {
        if seen.path.starts_with("/?search=") || seen.path.starts_with("/en-US/search?q=") { markdown(&body) } else { Reply::status(404) }
    })
    .await;
    let base = format!("http://{}", stub.addr);
    let caniuse = fetch_caniuse_at(&base, &feature, 4000.0).await.expect("no error").expect("a section");
    let encoded = feature.replace(' ', "%20");
    assert_eq!(caniuse.url, format!("{base}/?search={encoded}"));
    assert_eq!(caniuse.source_type, "caniuse");
    assert!(gt_core::s16::string(&caniuse.text).starts_with("## Can I Use\n\n"));
    let search = fetch_mdn_search_page(&hosts, &feature, &format!("{feature} compat"), 4000.0).await.expect("no error").expect("a section");
    assert_eq!(search.url, format!("{}/en-US/search?q={encoded}+browser+compatibility", hosts.mdn));
    assert_eq!(search.source_type, "mdn-search");
    assert!(
        gt_core::s16::string(&search.text)
            .starts_with("## MDN search results (weak evidence \u{2014} follow the links for compat tables)\n\n")
    );
}

#[tokio::test]
async fn a_page_that_misses_the_feature_is_dropped() {
    let feature = unique("zorp cursors");
    let (stub, _hosts) = setup(|_| markdown(OFF_TOPIC)).await;
    let base = format!("http://{}", stub.addr);
    assert!(fetch_caniuse_at(&base, &feature, 4000.0).await.expect("no error").is_none());
}
