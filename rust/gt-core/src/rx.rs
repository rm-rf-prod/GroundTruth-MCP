//! JS RegExp semantics over UTF-16 text (ADR-009): regress on its UCS-2 matcher, so dot,
//! lengths and offsets count code units exactly as V8 does without the u flag.

use super::re_astral::split_astral;
use super::re_prog::Prog;
use super::re_run::{Caps, Run};
use regress::Regex;

/// One match: code-unit offsets of the whole match and of each capture group (0 is the match).
pub struct M {
    pub groups: Vec<Option<(usize, usize)>>,
}

impl M {
    pub fn start(&self) -> usize {
        self.groups[0].map_or(0, |g| g.0)
    }

    pub fn end(&self) -> usize {
        self.groups[0].map_or(0, |g| g.1)
    }

    /// Capture group i as units, None when it did not take part.
    pub fn get<'a>(&self, t: &'a [u16], i: usize) -> Option<&'a [u16]> {
        self.groups.get(i).copied().flatten().map(|(a, b)| &t[a..b])
    }
}

enum Engine {
    /// The linear matcher: bounded work whatever the text (re_run.rs).
    Linear(Prog),
    /// regress, for what the linear matcher does not run (the u flag, unusual syntax).
    Regress(Regex, bool),
}

pub struct Rx(Engine);

impl Rx {
    pub fn try_new(source: &str, flags: &str) -> Result<Rx, String> {
        let unicode = flags.contains('u');
        let source = &split_astral(source, unicode)?;
        let flags: String = flags.chars().filter(|c| *c != 'g' && *c != 'y').collect();
        if !unicode && let Ok(prog) = Prog::compile(source, &flags) {
            return Ok(Rx(Engine::Linear(prog)));
        }
        Rx::try_regress(source, &flags, unicode)
    }

    /// The same pattern on regress: the reference the linear matcher is tested against.
    pub fn try_regress(source: &str, flags: &str, unicode: bool) -> Result<Rx, String> {
        Regex::with_flags(source, flags)
            .map(|r| Rx(Engine::Regress(r, unicode)))
            .map_err(|e| format!("SyntaxError: Invalid regular expression: /{source}/: {e}"))
    }

    pub fn find(&self, t: &[u16], from: usize) -> Option<M> {
        match &self.0 {
            Engine::Linear(p) => {
                if !p.possible(t, from) {
                    return None;
                }
                Run::new(p, t).find(from).map(|c| caps_to_m(p.groups, &c))
            }
            Engine::Regress(r, true) => r.find_from_utf16(t, from).next().map(|m| to_m(&m)),
            Engine::Regress(r, false) => r.find_from_ucs2(t, from).next().map(|m| to_m(&m)),
        }
    }

    /// At most `limit` matches from an offset; the u flag reads surrogate pairs as one character.
    fn run(&self, t: &[u16], from: usize, limit: usize) -> Vec<M> {
        match &self.0 {
            Engine::Linear(p) => {
                if !p.possible(t, from) {
                    return Vec::new();
                }
                let (mut run, mut out, mut pos) = (Run::new(p, t), Vec::new(), from);
                while out.len() < limit
                    && let Some(c) = run.find(pos)
                {
                    let (start, end) = (c[0].unwrap_or(0), c[1].unwrap_or(0));
                    pos = if end == start { end + 1 } else { end };
                    out.push(caps_to_m(p.groups, &c));
                }
                out
            }
            Engine::Regress(r, true) => r
                .find_from_utf16(t, from)
                .take(limit)
                .map(|m| to_m(&m))
                .collect(),
            Engine::Regress(r, false) => r
                .find_from_ucs2(t, from)
                .take(limit)
                .map(|m| to_m(&m))
                .collect(),
        }
    }

    /// Whether the pattern runs on the linear matcher.
    #[cfg(test)]
    pub fn is_linear(&self) -> bool {
        matches!(self.0, Engine::Linear(_))
    }

    pub fn test(&self, t: &[u16]) -> bool {
        self.find(t, 0).is_some()
    }

    /// Every match, as a global exec loop sees them.
    pub fn all(&self, t: &[u16]) -> Vec<M> {
        self.run(t, 0, usize::MAX)
    }

    /// The number of matches, counting stops at `n` (while (count < n && re.exec(t))).
    pub fn count_up_to(&self, t: &[u16], n: usize) -> usize {
        self.run(t, 0, n).len()
    }

    /// t.replace(/re/g, fn).
    pub fn replace_all(&self, t: &[u16], mut f: impl FnMut(&M) -> Vec<u16>) -> Vec<u16> {
        self.replace_all_t(t, |m, _| f(m))
    }

    /// replace_all whose callback also sees the text being matched.
    pub fn replace_all_t(&self, t: &[u16], mut f: impl FnMut(&M, &[u16]) -> Vec<u16>) -> Vec<u16> {
        let mut out = Vec::with_capacity(t.len());
        let mut last = 0;
        for m in self.all(t) {
            out.extend_from_slice(&t[last..m.start()]);
            out.extend(f(&m, t));
            last = m.end();
        }
        out.extend_from_slice(&t[last..]);
        out
    }

    /// t.replace(/re/g, "literal"): the replacement has no dollar patterns.
    pub fn replace_all_lit(&self, t: &[u16], with: &[u16]) -> Vec<u16> {
        self.replace_all(t, |_| with.to_vec())
    }
}

fn caps_to_m(groups: usize, c: &Caps) -> M {
    let span = |g: usize| match (c[2 * g], c[2 * g + 1]) {
        (Some(a), Some(b)) => Some((a, b)),
        _ => None,
    };
    M {
        groups: (0..=groups).map(span).collect(),
    }
}

fn to_m(m: &regress::Match) -> M {
    let mut groups = vec![Some((m.start(), m.end()))];
    groups.extend(
        m.captures
            .iter()
            .map(|c| c.as_ref().map(|r| (r.start, r.end))),
    );
    M { groups }
}

/// A fixed pattern compiled once.
pub fn fixed(source: &str, flags: &str) -> Rx {
    // INFALLIBLE: every caller passes a constant pattern that the unit tests compile.
    Rx::try_new(source, flags).expect("fixed pattern compiles")
}

/// Backslash-escape the regex metacharacters, as the original's escape idiom does.
pub fn escape(t: &[u16]) -> Vec<u16> {
    let special: Vec<u16> = ".*+?^$"
        .encode_utf16()
        .chain("{}()|[]".encode_utf16())
        .chain([92])
        .collect();
    let mut out = Vec::with_capacity(t.len());
    for &c in t {
        if special.contains(&c) {
            out.push(92);
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
#[path = "rx_tests.rs"]
mod tests;
