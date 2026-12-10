//! String.prototype.replace with a replacement string: the `$` patterns of GetSubstitution,
//! for a regex or a plain string as the pattern.

use gt_core::rx::Rx;
use gt_core::s16::U;
use gt_core::utf16;

/// GetSubstitution (ES2023): `$$`, `$&`, `$\``, `$'`, `$n`, `$nn`; `$<` stays literal (no named groups).
pub fn substitute(
    matched: &[u16],
    text: &[u16],
    pos: usize,
    caps: &[Option<&[u16]>],
    repl: &[u16],
) -> U {
    let digit = |c: Option<&u16>| {
        c.filter(|c| (0x30..=0x39).contains(*c))
            .map(|c| usize::from(c - 0x30))
    };
    let mut out = U::with_capacity(repl.len());
    let mut i = 0;
    while i < repl.len() {
        let c = repl[i];
        let next = repl.get(i + 1).copied();
        if c != 0x24 || next.is_none() {
            out.push(c);
            i += 1;
            continue;
        }
        match next {
            Some(0x24) => out.push(0x24),
            Some(0x26) => out.extend_from_slice(matched),
            Some(0x60) => out.extend_from_slice(&text[..pos.min(text.len())]),
            Some(0x27) => out.extend_from_slice(&text[(pos + matched.len()).min(text.len())..]),
            Some(_) => match digit(repl.get(i + 1)) {
                Some(d1) => {
                    let two = digit(repl.get(i + 2)).map(|d2| d1 * 10 + d2);
                    let (index, digits) = match two {
                        Some(n) if n <= caps.len() => (n, 2),
                        _ => (d1, 1),
                    };
                    match index.checked_sub(1).and_then(|k| caps.get(k)) {
                        Some(cap) => out.extend_from_slice(cap.unwrap_or(&[])),
                        None => out.extend_from_slice(&repl[i..=i + digits]),
                    }
                    i += digits - 1;
                }
                None => {
                    out.push(0x24);
                    i += 1;
                    continue;
                }
            },
            None => {}
        }
        i += 2;
    }
    out
}

/// text.replace(re, repl) for a regex with (`global`) or without the g flag.
pub fn replace_rx(text: &[u16], re: &Rx, global: bool, repl: &[u16]) -> U {
    let found = if global {
        re.all(text)
    } else {
        re.find(text, 0).into_iter().collect()
    };
    let mut out = U::with_capacity(text.len());
    let mut last = 0;
    for m in &found {
        out.extend_from_slice(&text[last..m.start()]);
        let caps: Vec<Option<&[u16]>> = (1..m.groups.len()).map(|g| m.get(text, g)).collect();
        out.extend(substitute(
            &text[m.start()..m.end()],
            text,
            m.start(),
            &caps,
            repl,
        ));
        last = m.end();
    }
    out.extend_from_slice(&text[last..]);
    out
}

/// text.replace(pattern, repl) for a plain string pattern: the first occurrence only.
pub fn replace_str(text: &[u16], pattern: &[u16], repl: &[u16]) -> U {
    match utf16::index_of(text, pattern, 0) {
        None => text.to_vec(),
        Some(at) => {
            let mut out = text[..at].to_vec();
            out.extend(substitute(pattern, text, at, &[], repl));
            out.extend_from_slice(&text[at + pattern.len()..]);
            out
        }
    }
}

/// Replace with a replacement string given as `str`; the pattern is compiled from source and flags.
pub fn rep(text: &[u16], source: &str, flags: &str, repl: &[u16]) -> U {
    // INFALLIBLE: every caller passes a constant pattern that the unit tests compile.
    let re = Rx::try_new(source, flags).expect("fixed pattern compiles");
    replace_rx(text, &re, flags.contains('g'), repl)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::{string, u};

    fn r(text: &str, src: &str, flags: &str, repl: &str) -> String {
        string(&rep(&u(text), src, flags, &u(repl)))
    }

    #[test]
    fn dollar_patterns() {
        assert_eq!(r("abc", "b", "", "[$&]"), "a[b]c");
        assert_eq!(r("abc", "b", "", "[$`|$']"), "a[a|c]c");
        assert_eq!(r("abc", "b", "", "$$1"), "a$1c");
        assert_eq!(
            r("abc", "(b)", "", "<$1$2$01$10>"),
            "a<b$2b$10>c".replace("$10", "b0")
        );
        assert_eq!(r("abc", "(b)(x)?", "", "<$2|$00|$<n>>"), "a<|$00|$<n>>c");
        assert_eq!(r("aXbX", "X", "g", "$"), "a$b$");
        assert_eq!(r("x", "x", "", "a$"), "a$");
    }

    #[test]
    fn global_vs_first() {
        assert_eq!(r("1 2 3", "\\d", "g", "n"), "n n n");
        assert_eq!(r("1 2 3", "\\d", "", "n"), "n 2 3");
        assert_eq!(
            string(&replace_str(&u("a.b.a"), &u("a"), &u("$&$&"))),
            "aa.b.a"
        );
        assert_eq!(string(&replace_str(&u("abc"), &u("zz"), &u("q"))), "abc");
    }
}
