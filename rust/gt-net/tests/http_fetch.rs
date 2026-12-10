//! `fetch_with_timeout` against local stubs: headers and content decoding.

use flate2::Compression;
use flate2::write::{DeflateEncoder, GzEncoder, ZlibEncoder};
use gt_net::constants::SERVER_VERSION;
use gt_net::http::request::{HTML_ACCEPT, MARKDOWN_ACCEPT, fetch_with_timeout};
use gt_net::stub::{Reply, Stub};
use std::io::Write;

const TEXT: &str = "The quick brown fox jumps over the lazy dog, twice over.";
const BROTLI_HEX: &str = "1ba900f8c56d6c5df7161b412084a342c100e189eb4c83d6237501";

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut e = GzEncoder::new(Vec::new(), Compression::default());
    e.write_all(data).expect("gzip");
    e.finish().expect("gzip finish")
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

fn encoded(coding: &str, body: Vec<u8>) -> Reply {
    Reply {
        status: 200,
        body,
        ..Reply::default()
    }
    .header("Content-Encoding", coding)
}

#[tokio::test]
async fn sends_the_documented_headers() {
    let stub = Stub::start(|_| Reply::ok(TEXT)).await;
    let mut res = fetch_with_timeout(&stub.url("/a"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!((res.status, res.ok()), (200, true));
    assert_eq!(res.text().await.expect("text"), TEXT);
    let mut res = fetch_with_timeout(
        &stub.url("/b"),
        5000.0,
        &[("Accept", MARKDOWN_ACCEPT), ("X-Extra", "1")],
    )
    .await
    .expect("fetch");
    res.discard();
    let seen = stub.seen();
    let first = &seen[0];
    assert_eq!(
        first.header("user-agent"),
        Some(format!("GroundTruth/{SERVER_VERSION} (docs-fetcher; +https://github.com/rm-rf-prod/GroundTruth-MCP)").as_str())
    );
    assert_eq!(first.header("accept"), Some(HTML_ACCEPT));
    assert_eq!(first.header("accept-language"), Some("en-US,en;q=0.9"));
    assert_eq!(first.header("accept-encoding"), Some("gzip, deflate"));
    assert_eq!(seen[1].header("accept"), Some(MARKDOWN_ACCEPT));
    assert_eq!(seen[1].header("x-extra"), Some("1"));
}

#[tokio::test]
async fn decodes_every_content_encoding() {
    let zstd = zstd::stream::encode_all(TEXT.as_bytes(), 3).expect("zstd");
    let mut zlib = ZlibEncoder::new(Vec::new(), Compression::default());
    zlib.write_all(TEXT.as_bytes()).expect("zlib");
    let zlib = zlib.finish().expect("zlib finish");
    let mut raw = DeflateEncoder::new(Vec::new(), Compression::default());
    raw.write_all(TEXT.as_bytes()).expect("raw");
    let raw = raw.finish().expect("raw finish");
    let stacked = gzip(&zstd);
    let stub = Stub::start(move |seen| match seen.path.as_str() {
        "/gzip" => encoded("gzip", gzip(TEXT.as_bytes())),
        "/zlib" => encoded("deflate", zlib.clone()),
        "/raw" => encoded("deflate", raw.clone()),
        "/br" => encoded("br", hex(BROTLI_HEX)),
        "/zstd" => encoded("zstd", zstd.clone()),
        "/stacked" => encoded("zstd, gzip", stacked.clone()),
        _ => encoded("compress", TEXT.as_bytes().to_vec()),
    })
    .await;
    for path in ["/gzip", "/zlib", "/raw", "/zstd", "/stacked", "/unknown"] {
        let mut res = fetch_with_timeout(&stub.url(path), 5000.0, &[])
            .await
            .expect("fetch");
        assert_eq!(res.text().await.expect(path), TEXT, "{path}");
    }
    let mut res = fetch_with_timeout(&stub.url("/br"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(
        res.text().await.expect("br"),
        "brotli body text ".repeat(10)
    );
}

#[tokio::test]
async fn a_corrupt_body_is_terminated() {
    let stub = Stub::start(|_| encoded("gzip", b"not gzip at all, not even close".to_vec())).await;
    let mut res = fetch_with_timeout(&stub.url("/"), 5000.0, &[])
        .await
        .expect("fetch");
    let err = res.text().await.expect_err("corrupt");
    assert_eq!((err.name(), err.message()), ("TypeError", "terminated"));
}
