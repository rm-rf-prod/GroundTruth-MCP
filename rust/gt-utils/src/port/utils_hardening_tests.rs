//! The utils-rs part of the second security review's inputs: sanitize, markup density and
//! injection redaction on the shapes of gt-core's hardening tests.

use super::{html_page, inject, sanitize};
use gt_core::hardening_inputs::{shapes, timed};
use gt_core::s16::{string, u};

#[test]
fn nested_tags_stop_after_a_few_rounds_in_sanitize_and_density() {
    for (name, t) in shapes() {
        let clean = timed(&format!("sanitize {name}"), || {
            sanitize::sanitize_content(&t).unwrap()
        });
        assert!(
            name == "noscript" || !clean.contains(&60),
            "sanitize {name} kept a '<'"
        );
        if matches!(name, "script" | "style" | "noscript") {
            timed(&format!("density {name}"), || html_page::markup_density(&t));
            timed(&format!("visible {name}"), || {
                html_page::visible_text_length(&t)
            });
        }
    }
}

#[test]
fn shallow_nesting_still_peels_fully() {
    let t = u("a<scr<scr<script></script>ipt></script>ipt></script>b");
    assert_eq!(string(&sanitize::sanitize_content(&t).unwrap()), "ab");
}

#[test]
fn injection_spans_splice_in_one_pass() {
    for unit in ["DAN ", "<!---->x"] {
        let t = u(&unit.repeat(512_000 / unit.len()));
        let out = timed(unit, || inject::redact(&t));
        assert!(!out.is_empty(), "{unit}");
    }
}
