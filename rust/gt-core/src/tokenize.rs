//! `tokenize` (src/utils/tokenize.ts), verified earlier with fast-anything (784/784).
//! This is the canonical copy: snippets-rs keeps a private one until the lift.

const STOP3: [&str; 39] = [
    "all", "and", "are", "boy", "but", "can", "day", "did", "for", "get", "had", "has", "her",
    "him", "his", "how", "its", "let", "man", "may", "new", "not", "now", "old", "one", "our",
    "out", "put", "say", "see", "she", "the", "too", "two", "use", "was", "way", "who", "you",
];
const STOP4: [&str; 21] = [
    "also", "been", "each", "from", "have", "into", "just", "more", "some", "than", "that", "them",
    "then", "they", "this", "were", "what", "when", "will", "with", "your",
];
const STOP5: [&str; 13] = [
    "about", "after", "being", "could", "first", "other", "their", "there", "these", "those",
    "where", "which", "would",
];
const STOP6: [&str; 2] = ["before", "should"];

/// The stop words, found by length and then by binary search in the sorted list of that length.
pub fn is_stop(w: &str) -> bool {
    let list: &[&str] = match w.len() {
        3 => &STOP3,
        4 => &STOP4,
        5 => &STOP5,
        6 => &STOP6,
        _ => return false,
    };
    list.binary_search(&w).is_ok()
}

fn is_version(w: &[u8]) -> bool {
    let digits = match w.first() {
        Some(b'v') => &w[1..],
        _ => w,
    };
    !digits.is_empty() && digits.iter().all(u8::is_ascii_digit)
}

fn keep(w: &str) -> bool {
    let b = w.as_bytes();
    let long_enough =
        is_version(b) || b.len() > 2 || (b.len() == 2 && b.iter().any(u8::is_ascii_digit));
    long_enough && !is_stop(w)
}

/// A token under construction is kept (and passed on) when it passes the filter, then cleared.
fn flush(cur: &mut String, emit: &mut impl FnMut(&str)) {
    if !cur.is_empty() {
        if keep(cur) {
            emit(cur);
        }
        cur.clear();
    }
}

/// 0 separator, 1 lowercase letter or digit, 2 capital, 3 non-ASCII byte.
const CLASS: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = match i as u8 {
            b'a'..=b'z' | b'0'..=b'9' => 1,
            b'A'..=b'Z' => 2,
            128..=255 => 3,
            _ => 0,
        };
        i += 1;
    }
    t
};

/// Calls `emit` with every token of `text`, in order.
pub fn tokenize_with(text: &str, mut emit: impl FnMut(&str)) {
    let bytes = text.as_bytes();
    // A token still being built across a non-ASCII character that lowercases to ASCII (the Kelvin sign).
    let mut cur = String::new();
    let mut low = String::new();
    let mut i = 0;
    while i < bytes.len() {
        match CLASS[usize::from(bytes[i])] {
            0 => {
                if !cur.is_empty() {
                    flush(&mut cur, &mut emit);
                }
                i += 1;
            }
            3 => {
                let Some(ch) = text.get(i..).and_then(|rest| rest.chars().next()) else {
                    break;
                };
                for l in ch.to_lowercase() {
                    if l.is_ascii_lowercase() || l.is_ascii_digit() {
                        cur.push(l);
                    } else {
                        flush(&mut cur, &mut emit);
                    }
                }
                i += ch.len_utf8();
            }
            first => {
                let start = i;
                let mut upper = first == 2;
                i += 1;
                while let Some(&k) = bytes
                    .get(i)
                    .map(|b| &CLASS[usize::from(*b)])
                    .filter(|k| **k == 1 || **k == 2)
                {
                    upper |= k == 2;
                    i += 1;
                }
                let w = &text[start..i];
                if cur.is_empty() && bytes.get(i).is_none_or(|b| *b < 128) {
                    if upper {
                        low.clear();
                        low.push_str(w);
                        low.make_ascii_lowercase();
                        if keep(&low) {
                            emit(&low);
                        }
                    } else if keep(w) {
                        emit(w);
                    }
                } else {
                    cur.extend(w.bytes().map(|b| char::from(b.to_ascii_lowercase())));
                }
            }
        }
    }
    flush(&mut cur, &mut emit);
}

pub fn tokenize_str(text: &str) -> Vec<String> {
    let mut out = Vec::with_capacity(text.len() / 6);
    tokenize_with(text, |t| out.push(t.to_owned()));
    out
}

/// The tokens of a text in one buffer (one allocation, not one per token); token `i` is `text[ends[i - 1]..ends[i]]`.
#[derive(Default)]
pub struct TokenList {
    text: String,
    ends: Vec<usize>,
}

impl TokenList {
    pub fn len(&self) -> usize {
        self.ends.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &str> {
        let mut start = 0;
        self.ends.iter().map(move |&end| {
            let token = &self.text[start..end];
            start = end;
            token
        })
    }
}

pub fn tokenize_list(text: &str) -> TokenList {
    let mut list = TokenList {
        text: String::with_capacity(text.len() / 2),
        ends: Vec::with_capacity(text.len() / 6),
    };
    tokenize_with(text, |t| {
        list.text.push_str(t);
        list.ends.push(list.text.len());
    });
    list
}

#[cfg(test)]
#[path = "tokenize_tests.rs"]
mod tests;
