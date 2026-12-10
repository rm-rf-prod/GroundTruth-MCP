//! `src/services/mdn-bcd.ts` against a local stub: tables that cannot be shown and what the log says about them.

use gt_docs::mdn_bcd::render_bcd_table_at;
use gt_docs::testkit::{hosts, stub};
use gt_net::logger_capture::captured;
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

fn logged_error(needle: &str, msg: &str) -> Vec<String> {
    captured(needle)
        .into_iter()
        .filter(|e| e.msg == msg)
        .filter_map(|e| {
            e.fields
                .iter()
                .find(|(k, _)| k == "error")
                .and_then(|(_, v)| v.as_str().map(str::to_string))
        })
        .collect()
}

#[tokio::test]
async fn nothing_to_show_is_none() {
    let cases: [(&str, &str); 4] = [
        ("api.none", r#"{"api":{"none":{}}}"#),
        ("api.nosupport", r#"{"__compat":{"support":[]}}"#),
        (
            "api.unknownbrowsers",
            r#"{"__compat":{"support":{"ie":{"version_added":"1"}}}}"#,
        ),
        ("api.null", "null"),
    ];
    for (path, body) in cases {
        let s = stub(move |_| json(body)).await;
        assert_eq!(table(&s, path, None).await, None, "{path}");
    }
}

#[tokio::test]
async fn a_path_outside_the_allowed_characters_never_reaches_the_network() {
    let s = stub(|_| json("{}")).await;
    for path in [
        "",
        "api/fetch",
        "api fetch",
        "api.fetch?x=1",
        "../api",
        "api.fetch\n",
        "ä",
    ] {
        assert_eq!(table(&s, path, None).await, None, "{path:?}");
    }
    assert!(s.seen().is_empty());
}

#[tokio::test]
async fn an_unreadable_support_entry_is_none_with_the_javascript_error_in_the_log() {
    let body = r#"{"__compat":{"support":{"firefox":[null]}}}"#;
    let s = serving("/bcd/api.broken.json", body).await;
    assert_eq!(table(&s, "api.broken", None).await, None);
    assert_eq!(
        logged_error("api.broken", "mdn-bcd.table_failed"),
        ["Cannot read properties of null (reading 'flags')"]
    );
    let gone = stub(|_| Reply::status(500)).await;
    assert_eq!(table(&gone, "api.gone", None).await, None);
    assert_eq!(
        logged_error("api.gone", "mdn-bcd.table_failed"),
        [format!("HTTP 500 for {}/bcd/api.gone.json", gone.url(""))]
    );
}
