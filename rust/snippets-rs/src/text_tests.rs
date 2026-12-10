use gt_snippets::port::text::*;
#[test]
fn js_trim_and_formatting() {
    assert_eq!(trim("\u{feff} a \u{a0}"), "a");
    assert_eq!(trim("\u{85}a"), "\u{85}a");
    assert_eq!(
        strip_formatting("<b><i>x</i></b> [**y**](http://z)  _w_"),
        "x y w"
    );
    assert_eq!(strip_formatting("<scr<script></script>ipt>"), "ipt>");
    assert!(FENCE.find(&units("  ```ts title=\"a\""), 0).is_some());
}

#[test]
fn fence_and_heading_stay_linear_on_long_lines() {
    let fence = format!("```{}x", " ".repeat(200_000));
    assert!(FENCE.find(&units(&fence), 0).is_some());
    let heading = format!("# a{}\u{1}", " ".repeat(200_000));
    assert!(HEADING.find(&units(&heading), 0).is_some());
    let link = format!("[{}", "a".repeat(200_000));
    assert_eq!(strip_formatting(&link).len(), 200_001);
}
