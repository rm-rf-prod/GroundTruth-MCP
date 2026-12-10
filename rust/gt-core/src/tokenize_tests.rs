use super::{is_stop, keep, tokenize_list, tokenize_str};

fn push_token(out: &mut Vec<String>, cur: &mut String) {
    if !cur.is_empty() {
        if keep(cur) {
            out.push(std::mem::take(cur));
        } else {
            cur.clear();
        }
    }
}

fn reference(text: &str) -> Vec<String> {
    let (mut out, mut cur) = (Vec::new(), String::new());
    for ch in text.chars() {
        for l in ch.to_lowercase() {
            if l.is_ascii_lowercase() || l.is_ascii_digit() {
                cur.push(l);
            } else {
                push_token(&mut out, &mut cur);
            }
        }
    }
    push_token(&mut out, &mut cur);
    out
}

#[test]
fn matches_the_char_by_char_reference() {
    let pool = [
        "a",
        "B",
        "z9",
        " ",
        ".",
        "\u{212A}",
        "\u{130}",
        "\u{e9}",
        "the",
        "V12",
        "\n",
        "x",
        "\u{1F600}",
        "_",
        "AbC",
    ];
    let mut x = 12345u64;
    for _ in 0..4000 {
        let mut s = String::new();
        for _ in 0..12 {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            s.push_str(pool[(x >> 33) as usize % pool.len()]);
        }
        assert_eq!(tokenize_str(&s), reference(&s), "{s:?}");
        let list = tokenize_list(&s);
        assert_eq!(
            list.iter().map(str::to_owned).collect::<Vec<_>>(),
            reference(&s),
            "list {s:?}"
        );
        assert_eq!(list.len(), reference(&s).len());
    }
    assert!(keep("ab1"));
}

#[test]
fn splits_lowercases_and_filters() {
    assert_eq!(
        tokenize_str("The Error map, v16 and 3.0 KV S3!"),
        ["error", "map", "v16", "3", "0", "s3"]
    );
}

fn reference_is_stop(w: &str) -> bool {
    matches!(
        w,
        "the"
            | "and"
            | "for"
            | "are"
            | "but"
            | "not"
            | "you"
            | "all"
            | "can"
            | "had"
            | "her"
            | "was"
            | "one"
            | "our"
            | "out"
            | "day"
            | "get"
            | "has"
            | "him"
            | "his"
            | "how"
            | "its"
            | "may"
            | "new"
            | "now"
            | "old"
            | "see"
            | "two"
            | "way"
            | "who"
            | "boy"
            | "did"
            | "let"
            | "man"
            | "put"
            | "say"
            | "she"
            | "too"
            | "use"
            | "from"
            | "that"
            | "this"
            | "they"
            | "will"
            | "with"
            | "have"
            | "more"
            | "when"
            | "what"
            | "your"
            | "just"
            | "also"
            | "into"
            | "some"
            | "than"
            | "then"
            | "them"
            | "were"
            | "been"
            | "each"
            | "which"
            | "their"
            | "there"
            | "would"
            | "about"
            | "these"
            | "other"
            | "after"
            | "first"
            | "could"
            | "where"
            | "being"
            | "those"
            | "before"
            | "should"
    )
}

#[test]
fn stop_words_match_the_original_table() {
    let vocab = &*crate::vocab::VOCAB;
    assert!(vocab.stop.iter().all(|w| is_stop(w)));
    assert_eq!(vocab.stop.len(), 75);
    let mut x = 99u64;
    for _ in 0..200_000 {
        let mut w = String::new();
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        for _ in 0..(2 + (x >> 60) % 6) {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            w.push(char::from(b'a' + ((x >> 33) % 26) as u8));
        }
        assert_eq!(is_stop(&w), reference_is_stop(&w), "{w}");
    }
    for w in &vocab.stop {
        assert!(reference_is_stop(w) && is_stop(w), "{w}");
    }
}
