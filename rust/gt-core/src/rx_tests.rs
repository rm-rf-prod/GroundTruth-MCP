use super::*;

fn u(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn astral_literal_matches_its_two_units() {
    let t = u("a\u{1F600}b");
    assert!(
        Rx::try_new("\\uD83D(?:)\\uDE00", "")
            .map(|r| r.test(&t))
            .unwrap_or(false)
    );
}

#[test]
fn split_and_replace_follow_js() {
    let re = fixed(r"\n{2,}", "");
    assert_eq!(re.split(&u("a\n\nb\n\n\nc")).len(), 3);
    let all = fixed("a*", "");
    assert_eq!(all.all(&u("baac")).len(), 4);
    assert_eq!(
        fixed("x", "g").replace_all_lit(&u("axbx"), &u("-")),
        u("a-b-")
    );
    assert_eq!(escape(&u("a.b")), u(r"a\.b"));
}

#[path = "hardening_tests.rs"]
mod hardening_tests;
#[path = "re_hardening_tests.rs"]
mod re_hardening_tests;
