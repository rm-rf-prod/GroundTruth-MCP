//! Inputs and timing guard of the hardening tests, shared with the tests of the unit crates.

use crate::s16::u;
use std::time::Instant;

pub fn limit_ms() -> u128 {
    if cfg!(debug_assertions) { 10_000 } else { 500 }
}

/// `head` x k, the innermost element, `tail` x k: peeling the inner element rebuilds one more.
pub fn nested(head: &str, inner: &str, tail: &str) -> Vec<u16> {
    let k = 512_000 / (head.len() + tail.len());
    u(&format!("{}{inner}{}", head.repeat(k), tail.repeat(k)))
}

pub fn shapes() -> Vec<(&'static str, Vec<u16>)> {
    vec![
        (
            "script",
            nested("<scr", "<script></script>", "ipt></script>"),
        ),
        ("style", nested("<sty", "<style></style>", "le></style>")),
        ("head", nested("<hea", "<head></head>", "d></head>")),
        (
            "noscript",
            nested("<nos", "<noscript></noscript>", "cript></noscript>"),
        ),
        (
            "cf script",
            [
                u("cf_email "),
                nested(
                    "<scr",
                    "<script src=/cdn-cgi/scripts/a></script>",
                    "ipt src=/cdn-cgi/scripts/a></script>",
                ),
            ]
            .concat(),
        ),
    ]
}

pub fn timed<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let out = f();
    assert!(
        start.elapsed().as_millis() < limit_ms(),
        "{name}: {:?}",
        start.elapsed()
    );
    out
}
