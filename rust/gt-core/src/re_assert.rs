//! The assertion and backreference steps shared by the backtracking machine and the straight-line pass.

use super::re_prog::Op;
use super::re_run::{Caps, Run};
use super::re_set::{boundary, line_end, up};

impl Run<'_> {
    pub(super) fn back_equal(&self, caps: &Caps, g: usize, pos: usize) -> Option<usize> {
        let (Some(a), Some(b)) = (caps[2 * g], caps[2 * g + 1]) else {
            return Some(pos);
        };
        let len = b - a;
        let cand = self.t.get(pos..pos + len)?;
        let same = |x: u16, y: u16| x == y || (self.prog.ci && up(x) == up(y));
        self.t[a..b]
            .iter()
            .zip(cand)
            .all(|(x, y)| same(*x, *y))
            .then_some(pos + len)
    }

    pub(super) fn assert_ok(&mut self, op: &Op, pos: usize) -> bool {
        let t = self.t;
        match op {
            Op::Bol => pos == 0 || (self.prog.multiline && line_end(t[pos - 1])),
            Op::Eol => pos == t.len() || (self.prog.multiline && line_end(t[pos])),
            Op::Word(want) => boundary(t, pos) == *want,
            Op::Ahead(neg, sub) => {
                let mut run = Run::new(sub, t);
                let hit = run.attempt(pos).is_some();
                // guard only: lookaround bodies are bounded (re_prog), so a sub-run cannot reach the cap
                self.capped |= run.capped;
                hit != *neg
            }
            Op::Behind(neg, sets) => {
                let ok = pos >= sets.len()
                    && sets
                        .iter()
                        .zip(&t[pos - sets.len()..pos])
                        .all(|(s, c)| s.matches(*c));
                ok != *neg
            }
            _ => true,
        }
    }
}
