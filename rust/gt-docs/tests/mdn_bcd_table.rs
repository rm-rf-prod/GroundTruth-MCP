//! `src/services/mdn-bcd.ts` against a local stub: the BCD support tables.

use gt_docs::mdn_bcd::render_bcd_table_at;
use gt_docs::testkit::{hosts, stub};
use gt_net::stub::{Reply, Stub};

fn json(body: &str) -> Reply {
    Reply::ok(body).header("content-type", "application/json")
}

/// A stub that serves one JSON body at `path` and 404 elsewhere.
async fn serving(path: &'static str, body: &'static str) -> Stub {
    stub(move |seen| {
        if seen.path == path {
            json(body)
        } else {
            Reply::status(404)
        }
    })
    .await
}

async fn table(s: &Stub, bcd_path: &str, environments: Option<&[String]>) -> Option<String> {
    render_bcd_table_at(&hosts(s), bcd_path, environments).await
}

const SUPPORT: &str = r#"{"api":{"fetch":{"__compat":{"support":{
  "chrome":{"version_added":"42"},
  "edge":{"version_added":true},
  "firefox":[{"version_added":"60","flags":[{"type":"preference","name":"x"}]},{"version_added":"39","partial_implementation":true}],
  "safari":{"version_added":false},
  "chrome_android":{"version_added":"42","prefix":"webkit"},
  "safari_ios":[{"version_added":"10","flags":[{"type":"preference","name":"y"}]}],
  "samsunginternet_android":5,
  "nodejs":{"version_added":"18","version_removed":"20"},
  "deno":{"version_added":null},
  "bun":{}},
 "status":{"experimental":true,"standard_track":false,"deprecated":false}}}}}"#;

#[tokio::test]
async fn the_table_lists_every_known_browser_in_a_fixed_order_with_the_status_flags() {
    let s = serving("/bcd/api.fetch.json", SUPPORT).await;
    let got = table(&s, "api.fetch", None).await.expect("table");
    assert_eq!(
        got,
        [
            "### Support: `api.fetch` \u{2014} experimental, non-standard",
            "",
            "| Environment | Version added |",
            "| --- | --- |",
            "| Chrome | 42 |",
            "| Edge | yes |",
            "| Firefox | 39 (partial) |",
            "| Safari | no |",
            "| Chrome Android | 42 (prefix webkit) |",
            "| Safari iOS | 10 (behind flag) |",
            "| Samsung Internet | unknown |",
            "| Node.js | 18 (removed 20) |",
            "| Deno | unknown |",
            "| Bun | unknown |",
        ]
        .join("\n")
    );
}

#[tokio::test]
async fn environments_narrow_the_rows_by_key_or_label_and_fall_back_to_all_when_nothing_matches() {
    let s = serving("/bcd/api.fetch.json", SUPPORT).await;
    let rows = |t: String| {
        t.lines()
            .skip(4)
            .map(|l| {
                l.split(" | ")
                    .next()
                    .unwrap_or_default()
                    .trim_start_matches("| ")
                    .to_string()
            })
            .collect::<Vec<_>>()
    };
    let pick = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    assert_eq!(
        rows(
            table(&s, "api.fetch", Some(&pick(&["Firefox"])))
                .await
                .expect("table")
        ),
        ["Firefox"]
    );
    assert_eq!(
        rows(
            table(&s, "api.fetch", Some(&pick(&["NODE", "deno"])))
                .await
                .expect("table")
        ),
        ["Node.js", "Deno"]
    );
    assert_eq!(
        rows(
            table(&s, "api.fetch", Some(&pick(&["android"])))
                .await
                .expect("table")
        ),
        ["Chrome Android", "Samsung Internet"]
    );
    assert_eq!(
        rows(
            table(&s, "api.fetch", Some(&pick(&["internet"])))
                .await
                .expect("table")
        ),
        ["Samsung Internet"]
    );
    assert_eq!(
        rows(
            table(&s, "api.fetch", Some(&pick(&["netscape"])))
                .await
                .expect("table")
        )
        .len(),
        10
    );
    assert_eq!(
        rows(table(&s, "api.fetch", Some(&[])).await.expect("table")).len(),
        10
    );
}

#[tokio::test]
async fn the_first_compat_node_depth_first_wins_and_integer_keys_come_before_names() {
    let body = r#"{"x":{"b":{"__compat":{"support":{"chrome":{"version_added":"1"}}}},"1":{"__compat":{"support":{"chrome":{"version_added":"2"}}}}}}"#;
    let s = serving("/bcd/css.properties.gap.json", body).await;
    let got = table(&s, "css.properties.gap", None).await.expect("table");
    assert_eq!(got.lines().last(), Some("| Chrome | 2 |"));
    assert_eq!(
        got.lines().next(),
        Some("### Support: `css.properties.gap`")
    );
}

#[tokio::test]
async fn deprecated_and_standard_status_and_a_removed_version_render_as_written() {
    let body = r#"{"__compat":{"support":{"ie":{"version_added":"4"},"chrome":{"version_added":"1","version_removed":"30","partial_implementation":1,"prefix":"webkit"}},"status":{"deprecated":true,"experimental":false,"standard_track":true}}}"#;
    let s = serving("/bcd/api.old.json", body).await;
    let got = table(&s, "api.old", None).await.expect("table");
    assert_eq!(
        got.lines().next(),
        Some("### Support: `api.old` \u{2014} DEPRECATED")
    );
    assert_eq!(
        got.lines().last(),
        Some("| Chrome | 1 (removed 30) (partial) (prefix webkit) |")
    );
}
