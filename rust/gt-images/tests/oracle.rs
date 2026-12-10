//! Intl.NumberFormat, toFixed and localeCompare: the three runtime details behind the drawn bytes.

mod common;

use common::json;
use gt_core::js;
use gt_images::collate::locale_compare;
use gt_images::intl::{format_en_us, to_fixed};
use std::cmp::Ordering;

#[test]
fn numbers_format_like_intl_and_to_fixed() {
    let oracle = json("oracle.json");
    let rows = oracle["numbers"].as_array().cloned().unwrap_or_default();
    assert!(rows.len() > 30);
    for row in &rows {
        let x = js::as_number(&row["x"]).unwrap_or(f64::NAN);
        for (digits, key) in [(1, "fixed1"), (2, "fixed2")] {
            assert_eq!(
                to_fixed(x, digits),
                row[key].as_str().unwrap_or_default(),
                "toFixed({digits}) of {x}"
            );
        }
        for (digits, want) in row["fmt"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            assert_eq!(
                format_en_us(x, digits),
                want.as_str().unwrap_or_default(),
                "{x} with {digits} fraction digits"
            );
        }
    }
}

#[test]
fn words_compare_like_locale_compare() {
    let oracle = json("oracle.json");
    let triples = oracle["collate"].as_array().cloned().unwrap_or_default();
    assert!(triples.len() > 1000);
    for t in &triples {
        let (a, b) = (
            t[0].as_str().unwrap_or_default(),
            t[1].as_str().unwrap_or_default(),
        );
        let want = match t[2].as_i64() {
            Some(n) if n < 0 => Ordering::Less,
            Some(0) => Ordering::Equal,
            _ => Ordering::Greater,
        };
        assert_eq!(locale_compare(a, b), want, "{a:?} against {b:?}");
    }
}
