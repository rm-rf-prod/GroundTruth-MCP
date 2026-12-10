//! JSON.parse that keeps a lone surrogate escape: serde_json strings cannot hold one, so each
//! becomes a private-use character from a block the text does not use, and `units` maps it back.

use crate::json_js::{Parsed, fix_lone_surrogates, parse_fixed};

const PLANES: [u32; 2] = [0xF0000, 0x100000];
const BLOCK: u32 = 2048;

/// A parsed document plus the way back from its masked strings.
pub struct Masked {
    pub value: Parsed,
    base: Option<u32>,
}

impl Masked {
    /// The UTF-16 units of a string of the document, lone surrogates restored.
    pub fn units(&self, s: &str) -> Vec<u16> {
        let mut out = Vec::with_capacity(s.len());
        for c in s.chars() {
            match self.base.filter(|b| (*b..*b + BLOCK).contains(&(c as u32))) {
                // INFALLIBLE: the offset is below 2048, so it fits in u16.
                Some(b) => out.push(0xD800 + u16::try_from(c as u32 - b).unwrap_or(0)),
                None => out.extend_from_slice(c.encode_utf16(&mut [0; 2])),
            }
        }
        out
    }
}

/// The first 2048-character block of the private-use planes that `raw` does not touch.
fn free_block(raw: &str) -> Option<u32> {
    let mut used = 0u64;
    for c in raw.chars().map(u32::from).filter(|c| *c >= PLANES[0]) {
        let plane = usize::from(c >= PLANES[1]);
        used |= 1 << (plane * 32 + ((c - PLANES[plane]) / BLOCK).min(31) as usize);
    }
    (0..64)
        .find(|i| used & (1 << i) == 0)
        .map(|i| PLANES[i / 32] + (i as u32 % 32) * BLOCK)
}

/// JSON.parse(raw), or None where it throws.
pub fn parse(raw: &str) -> Option<Masked> {
    let base = free_block(raw);
    let mask = |code: u32| match base.and_then(|b| char::from_u32(b + code - 0xD800)) {
        Some(c) => c.to_string(),
        None => "\\uFFFD".to_owned(),
    };
    parse_fixed(&fix_lone_surrogates(raw, &mask)).map(|value| Masked { value, base })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lone_surrogates_survive_a_round_trip() {
        let m = parse(r#"{"a\ud83d":1,"b\ud83d\ude00":2,"c\\ud83d":3}"#).unwrap();
        let keys: Vec<Vec<u16>> = m
            .value
            .as_object()
            .unwrap()
            .keys()
            .map(|k| m.units(k))
            .collect();
        assert_eq!(keys[0], [0x61, 0xD83D]);
        assert_eq!(keys[1], "b\u{1f600}".encode_utf16().collect::<Vec<_>>());
        assert_eq!(keys[2], "c\\ud83d".encode_utf16().collect::<Vec<_>>());
    }

    #[test]
    fn a_text_that_uses_the_first_block_gets_another() {
        let m = parse("{\"\u{f0000}\\ud800\":1}").unwrap();
        let key = m.value.as_object().unwrap().keys().next().unwrap().clone();
        assert_eq!(m.units(&key), [0xDB80, 0xDC00, 0xD800]);
        assert!(parse("[1,").is_none());
    }
}
