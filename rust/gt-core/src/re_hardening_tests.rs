//! Inputs from the second code review: each construct the linear matcher cannot run exactly
//! and in linear time must come out of Rx::try_new as regress (or an Err), and so match it.

use crate::re_astral::split_astral;
use crate::rx::Rx;

type Groups = Vec<Vec<Option<(usize, usize)>>>;

fn run(re: &Rx, text: &str) -> Groups {
    let t: Vec<u16> = text.encode_utf16().collect();
    re.all(&t).into_iter().map(|m| m.groups).collect()
}

/// (pattern, flags, must fall back to regress)
const CASES: &[(&str, &str, bool)] = &[
    (r"(?:(a)|b)+", "", false),
    (r"((a)|b)+", "", false),
    (r"(?:(a)|(b)|(c))+", "", false),
    (r"(?:(a)|b)*\1", "", true),
    (r"(?=(a))a", "", true),
    (r"(a)(?=\1)", "", true),
    (r"(?!(a))b", "", true),
    (r"a(?=.*b)", "", true),
    (r"a{0,3000}b", "", true),
    (r"(?:a{0,100}){0,100}b", "", true),
    (r"[à-ÿ]", "i", true),
    (r"[é]", "i", true),
    (r"[σ]", "i", true),
    (r"\01", "", true),
    (r"\10", "", true),
    (r"(a)\10", "", true),
    (r"[\1]", "", true),
    (r"a{+1}", "", false),
    (r"x{2}{3}", "", true),
    (r"{2}", "", true),
    (r"a{3,2}", "", true),
    (r"a{99999999999}", "", true),
    (r"(a+)\1b", "", true),
    (r"(a*)*b", "", true),
    (r"😀+x", "", false),
];

const TEXTS: &[&str] = &[
    "", "a", "b", "ab", "abc", "aab", "aa", "aaab", "x", "xx", "xxx", "xxxxxx", "À", "É", "Σ", "σ",
    "à", "ÿ", "\u{1}", "\u{8}", "a{+1}", "a{3,2}", "a{2}", "10", "a\u{8}", "😀", "😀x", "(", "?",
    ":", ")", "a😀", "x😀x",
];

#[test]
fn unsupported_constructs_fall_back_and_match_regress() {
    for (src, flags, falls_back) in CASES {
        let fast = Rx::try_new(src, flags);
        let split = split_astral(src, false).unwrap();
        let reference = Rx::try_regress(&split, flags, false);
        let (Ok(fast), Ok(reference)) = (&fast, &reference) else {
            assert_eq!(fast.is_ok(), reference.is_ok(), "{src} /{flags}");
            continue;
        };
        assert!(
            !falls_back || !fast.is_linear(),
            "{src} /{flags} still linear"
        );
        for text in TEXTS {
            assert_eq!(
                run(fast, text),
                run(reference, text),
                "{src} /{flags} on {text:?}"
            );
        }
    }
}

#[test]
fn captures_reset_in_each_loop_iteration() {
    let re = Rx::try_new(r"(?:(a)|b)+", "").unwrap();
    assert!(re.is_linear());
    let t: Vec<u16> = "ab".encode_utf16().collect();
    assert_eq!(re.find(&t, 0).unwrap().groups, vec![Some((0, 2)), None]);
}

#[test]
fn astral_char_in_a_class_is_its_two_units() {
    let re = Rx::try_new("[\u{1F600}x]", "").unwrap();
    for (text, hit) in [
        ("x", true),
        ("(", false),
        ("?", false),
        (":", false),
        (")", false),
    ] {
        let t: Vec<u16> = text.encode_utf16().collect();
        assert_eq!(re.test(&t), hit, "{text}");
    }
    assert!(re.test(&[0xD83D]) && re.test(&[0xDE00]));
    // V8 without u: a range from a to the high surrogate, then the low surrogate.
    let range = Rx::try_new("[a-\u{1F600}]", "").unwrap();
    assert!(range.test(&[u16::from(b'b')]) && range.test(&[0xDE00]) && !range.test(&[0xDE01]));
    assert!(Rx::try_new("[\u{1F600}-z]", "").is_err());
}

#[test]
fn quantifier_syntax_follows_v8() {
    let literal = Rx::try_new("a{+1}", "").unwrap();
    // `{+` is a loop over `{`, `1}` literal text: it matches "a{{1}", not "a".
    let t: Vec<u16> = "a{{1}".encode_utf16().collect();
    assert_eq!(
        literal.find(&t, 0).map(|m| (m.start(), m.end())),
        Some((0, 5))
    );
    assert!(!literal.test(&"a".encode_utf16().collect::<Vec<u16>>()));
    assert!(Rx::try_new("x{2}{3}", "").is_err());
    assert!(Rx::try_new("a{3,2}", "").is_err());
}
