//! Bounded time of the linear matcher on the texts that make a backtracking engine blow up.

use gt_core::rx::Rx;
use std::time::Instant;

fn timed(name: &str, f: impl FnOnce()) {
    let start = Instant::now();
    f();
    let ms = start.elapsed().as_millis();
    let limit = if cfg!(debug_assertions) { 4000 } else { 200 };
    assert!(ms < limit, "{name}: {ms} ms");
}

fn attack(unit: &str) -> Vec<u16> {
    unit.repeat(128 * 1024 / unit.len() + 1)
        .encode_utf16()
        .take(128 * 1024)
        .collect()
}

#[test]
fn hostile_text_of_128_kb_is_fast() {
    for unit in [
        "![a](https://",
        "<!--",
        "<script ",
        "</script ",
        "<style ",
        "<head ",
        "new instruction ",
        "<tr ",
        "<td ",
        "<a href=\"",
        "<a data-cfemail=\"ab\" ",
        "<div ",
        "<p ",
        "<pre><code>",
        "<h1>",
        "<b>",
        "<body>",
        "<nav>",
        "<div class=\"content\" ",
        "<span class=line ",
        "[a](",
        "<",
        "[Skip to content](",
        "x ] / [ ",
        "We use cookies ",
        "<a ",
        "(https://",
        "\n```a\n",
        "[email",
        "&#x",
        "<!DOCTYPE ",
        "<html ",
        "<meta ",
        "[a](b)\n",
        "Home > ",
    ] {
        let t = attack(unit);
        timed(&format!("sanitize {unit:?}"), || {
            drop(super::sanitize::sanitize_content(&t))
        });
        timed(&format!("redact {unit:?}"), || {
            drop(super::inject::redact(&t))
        });
        timed(&format!("html {unit:?}"), || {
            drop(super::html_page::convert_html_to_markdown(&t))
        });
        timed(&format!("cloudflare {unit:?}"), || {
            drop(gt_core::entities::decode_cloudflare_emails(&t));
            drop(gt_core::entities::strip_cloudflare_email_markdown(&t));
        });
    }
}

#[test]
fn lockfile_patterns_are_fast_on_hostile_text() {
    let yarn = "react@^1 \"\n".repeat(20_000);
    let re = Rx::try_new(
        "(?:^|[\"',])\\s*react@[^\"]*\"?[\\s\\S]*?\\n\\s+version\\s+\"([^\"]+)\"",
        "m",
    )
    .unwrap();
    let t: Vec<u16> = yarn.encode_utf16().collect();
    timed("yarn.lock", || assert!(re.find(&t, 0).is_none()));
}

#[test]
fn a_large_ordinary_page_is_fast() {
    let page = "# Title\n\nSome text with a [link](https://example.com/a) and `code`.\n\n```ts\nconst a = 1;\n```\n\n- item one\n- item two\n\n".repeat(4000);
    let t: Vec<u16> = page.encode_utf16().take(500_000).collect();
    let html: Vec<u16> = format!(
        "<html><body><main>{}</main></body></html>",
        "<h2>Head</h2><p>Words <a href=\"/x\">link</a> <code>c</code></p>".repeat(6000)
    )
    .encode_utf16()
    .collect();
    let limit = if cfg!(debug_assertions) {
        20_000
    } else {
        2_000
    };
    for (name, f) in [
        (
            "sanitize",
            Box::new(|| drop(super::sanitize::sanitize_content(&t))) as Box<dyn Fn()>,
        ),
        (
            "html",
            Box::new(|| drop(super::html_page::convert_html_to_markdown(&html))),
        ),
    ] {
        let start = Instant::now();
        f();
        assert!(
            start.elapsed().as_millis() < limit,
            "{name}: {} ms",
            start.elapsed().as_millis()
        );
    }
}
