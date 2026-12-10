//! The conversions between JS strings (UTF-16 units) and Rust ones, with a block-wise ASCII fast path.

use super::s16::U;

/// Length of the leading run of ASCII units.
fn ascii_run16(x: &[u16]) -> usize {
    let mut n = 0;
    for chunk in x.chunks(32) {
        if chunk.iter().fold(0u16, |a, &c| a | c) >= 128 {
            return n + chunk.iter().position(|&c| c >= 128).unwrap_or(0);
        }
        n += chunk.len();
    }
    n
}

/// Length of the leading run of ASCII bytes.
fn ascii_run8(b: &[u8]) -> usize {
    let mut n = 0;
    for chunk in b.chunks(32) {
        if chunk.iter().fold(0u8, |a, &c| a | c) >= 128 {
            return n + chunk.iter().position(|&c| c >= 128).unwrap_or(0);
        }
        n += chunk.len();
    }
    n
}

pub fn u(s: &str) -> U {
    let b = s.as_bytes();
    let mut out = U::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let run = ascii_run8(&b[i..]);
        out.extend(b[i..i + run].iter().map(|&c| u16::from(c)));
        i += run;
        let Some(ch) = s.get(i..).and_then(|rest| rest.chars().next()) else {
            break;
        };
        out.extend_from_slice(ch.encode_utf16(&mut [0; 2]));
        i += ch.len_utf8();
    }
    out
}

/// The string `x` spells; None when it holds a lone surrogate.
pub fn string_exact(x: &[u16]) -> Option<String> {
    let mut out: Vec<u8> = Vec::with_capacity(x.len());
    let mut i = 0;
    while i < x.len() {
        let run = ascii_run16(&x[i..]);
        out.extend(x[i..i + run].iter().map(|&c| c as u8));
        i += run;
        let start = i;
        while i < x.len() && x[i] >= 128 {
            i += 1;
        }
        for r in char::decode_utf16(x[start..i].iter().copied()) {
            out.extend_from_slice(r.ok()?.encode_utf8(&mut [0; 4]).as_bytes());
        }
    }
    String::from_utf8(out).ok()
}

/// Lossy: only for text known to be well-formed (a whole input string, a trimmed copy of it).
pub fn string(x: &[u16]) -> String {
    string_exact(x).unwrap_or_else(|| String::from_utf16_lossy(x))
}

/// toLowerCase: well-formed text goes through Unicode lowercasing (final sigma included),
/// a lone surrogate stays as it is.
pub fn lower(x: &[u16]) -> U {
    // Without a capital sigma (the one context-dependent mapping) each character lowercases alone.
    if !x.contains(&0x3A3) {
        let mut out = U::with_capacity(x.len());
        let mut i = 0;
        while i < x.len() {
            let run = ascii_run16(&x[i..]);
            out.extend(
                x[i..i + run]
                    .iter()
                    .map(|&c| if (65..=90).contains(&c) { c + 32 } else { c }),
            );
            i += run;
            let Some(&c) = x.get(i) else { break };
            let pair = (0xD800..0xDC00)
                .contains(&c)
                .then(|| {
                    x.get(i + 1)
                        .copied()
                        .filter(|d| (0xDC00..0xE000).contains(d))
                })
                .flatten();
            let ch = match pair {
                Some(d) => char::from_u32(
                    0x10000 + ((u32::from(c) - 0xD800) << 10) + (u32::from(d) - 0xDC00),
                ),
                None => char::from_u32(u32::from(c)),
            };
            match ch {
                Some(ch) => ch
                    .to_lowercase()
                    .for_each(|l| out.extend_from_slice(l.encode_utf16(&mut [0; 2]))),
                None => out.push(c),
            }
            i += 1 + usize::from(pair.is_some());
        }
        return out;
    }
    if let Ok(s) = String::from_utf16(x) {
        return s.to_lowercase().encode_utf16().collect();
    }
    let mut out = U::with_capacity(x.len());
    for r in char::decode_utf16(x.iter().copied()) {
        match r {
            Ok(c) => c
                .to_lowercase()
                .for_each(|l| out.extend_from_slice(l.encode_utf16(&mut [0; 2]))),
            Err(e) => out.push(e.unpaired_surrogate()),
        }
    }
    out
}
