//! Whole-string operations built on the matcher: split, replace and replace-until-stable.

use super::rx::{M, Rx};

/// Rounds of a replace-until-stable loop before its text is cut down instead. Nested tags such
/// as `<scr<scr<script></script>ipt>...` peel one level per round, so an input made for it
/// would otherwise keep a round (and a copy of the text) running as long as it is deep.
pub const MAX_ROUNDS: usize = 8;

/// `step` repeated until the text stops changing, at most MAX_ROUNDS times. Text that is still
/// changing after that has every '<' removed, so what comes back holds no tag.
pub fn stable_rounds(t: &[u16], step: impl Fn(&[u16]) -> Vec<u16>) -> Vec<u16> {
    let mut out = t.to_vec();
    for _ in 0..MAX_ROUNDS {
        let next = step(&out);
        if next == out {
            return out;
        }
        out = next;
    }
    if step(&out) != out {
        out.retain(|c| *c != 60);
    }
    out
}

impl Rx {
    /// Repeat replace_all with a literal until the text stops changing (see stable_rounds).
    pub fn until_stable(&self, t: &[u16], with: &[u16]) -> Vec<u16> {
        stable_rounds(t, |s| self.replace_all_lit(s, with))
    }

    /// replace_all_t whose callback may throw.
    pub fn try_replace_all(
        &self,
        t: &[u16],
        mut f: impl FnMut(&M, &[u16]) -> Result<Vec<u16>, String>,
    ) -> Result<Vec<u16>, String> {
        let mut out = Vec::with_capacity(t.len());
        let mut last = 0;
        for m in self.all(t) {
            out.extend_from_slice(&t[last..m.start()]);
            out.extend(f(&m, t)?);
            last = m.end();
        }
        out.extend_from_slice(&t[last..]);
        Ok(out)
    }

    /// t.replace(/re/, fn) for a non-global regex.
    pub fn replace_first(&self, t: &[u16], f: impl FnOnce(&M) -> Vec<u16>) -> Vec<u16> {
        match self.find(t, 0) {
            None => t.to_vec(),
            Some(m) => {
                let mut out = t[..m.start()].to_vec();
                out.extend(f(&m));
                out.extend_from_slice(&t[m.end()..]);
                out
            }
        }
    }

    /// t.split(/re/) for a regex without capture groups (the spec's algorithm).
    pub fn split<'a>(&self, t: &'a [u16]) -> Vec<&'a [u16]> {
        if t.is_empty() {
            return if self.test(t) { vec![] } else { vec![t] };
        }
        let (mut p, mut q) = (0, 0);
        let mut out = Vec::new();
        while q < t.len() {
            let Some(m) = self.find(t, q) else { break };
            if m.start() >= t.len() {
                break;
            }
            if m.end() == p {
                q = m.start().max(q) + 1;
                continue;
            }
            out.push(&t[p..m.start()]);
            p = m.end();
            q = p;
        }
        out.push(&t[p..]);
        out
    }
}
