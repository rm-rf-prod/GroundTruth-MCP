use super::*;
use crate::s16::u;

#[test]
fn a_search_past_the_backtrack_cap_finds_nothing() {
    let prog = Prog::compile(r"<script[\s\S]*?</script>", "i").unwrap();
    let text = u(&format!("<script{}</script>", "x".repeat(5000)));
    assert!(Run::new(&prog, &text).find(0).is_some());
    let mut small = Run::new(&prog, &text);
    small.cap = 1000;
    assert!(small.find(0).is_none());
    assert!(small.capped);
}

#[test]
fn start_anchored_straight_and_prefixed_searches_agree_with_regress_from_every_offset() {
    use crate::rx::Rx;
    let texts = [
        "ab\ncd\r\nef\u{2028}gh\n\n  ``` x\n~~~y",
        "aB1xY2 camelCase\nlineTwo\r# head\n## two",
        "",
        "\n",
        "caching Caching (cache) acaching",
    ];
    let pats = [
        ("^\\s*(?:```|~~~)", ""),
        ("^\\s*(?:```|~~~)", "m"),
        ("^#{1,4}\\s+.+$", "m"),
        ("^[\\s]*[-*]|\\d+\\.\\s", ""),
        ("^[\\s]*[-*]|\\d+\\.\\s", "m"),
        ("([a-z0-9])([A-Z])", ""),
        ("(?<![a-z0-9])caching", ""),
        ("^", "m"),
        ("$", "m"),
        ("\\bgh\\b", ""),
        ("(?:^|<)\\s*x", "m"),
        ("cd$", "m"),
    ];
    for (src, flags) in pats {
        let ours = Rx::try_new(src, flags).unwrap();
        let oracle = Rx::try_regress(src, flags, false).unwrap();
        for text in texts {
            let t: Vec<u16> = text.encode_utf16().collect();
            for from in 0..=t.len() {
                let spans = |m: Option<crate::rx::M>| m.map(|m| m.groups);
                assert_eq!(
                    spans(ours.find(&t, from)),
                    spans(oracle.find(&t, from)),
                    "{src} {flags} {text:?} from {from}"
                );
            }
        }
    }
}
