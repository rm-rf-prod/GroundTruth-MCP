//! The second security review's inputs: nested tags that peel one level per round, a table
//! with thousands of cells.

use crate::hardening_inputs::{shapes, timed};
use crate::s16::u;

#[test]
fn nested_tags_stop_after_a_few_rounds_and_leave_no_tag() {
    for (name, t) in shapes() {
        let cf = timed(&format!("cloudflare {name}"), || {
            crate::entities::decode_cloudflare_emails(&t)
        });
        assert!(
            name != "cf script" || !cf.contains(&60),
            "cloudflare kept a '<'"
        );
        if matches!(name, "script" | "style" | "noscript") {
            let out = timed(&format!("clean {name}"), || {
                crate::html_clean::strip_noisy_elements(&t).unwrap()
            });
            assert!(!out.contains(&60), "html_clean {name} kept a '<'");
        }
    }
}

#[test]
fn a_wide_table_is_capped() {
    let row = format!("<tr>{}</tr>", "<td>x</td>".repeat(3000));
    let rows = "<tr><td>y</td></tr>".repeat(3000);
    let out = timed("table", || {
        crate::html_links::convert_table(&u(&format!("{row}{rows}")))
    });
    assert!(out.len() < 2_000_000, "{} units", out.len());
    let header = crate::s16::string(&out);
    assert_eq!(header.lines().nth(1).unwrap().matches(" | ").count(), 63);
    let many = "<tr><td>y</td></tr>".repeat(30_000);
    let out = crate::s16::string(&crate::html_links::convert_table(&u(&many)));
    assert_eq!(out.lines().count(), 20_000 + 2);
}
