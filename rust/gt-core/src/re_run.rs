//! The backtracking machine. A state (instruction, position) whose whole subtree failed is
//! remembered, so no state is explored twice: the work is at most instructions x text length.

use super::re_memo::Memo;
use super::re_prog::{Op, Prog};
use super::re_state::{Bt, Scratch, give_scratch, take_scratch};
use std::collections::HashMap;

/// Most entries the backtrack stack may hold (24 bytes each; kept under the 2^22 Vec capacity step,
/// so at most about 100 MB is reserved). A search that reaches it stops (BREAKS.md): the original
/// has no such limit.
const MAX_BACKTRACK: usize = 3 << 20;

pub struct Run<'a> {
    pub(super) prog: &'a Prog,
    pub(super) t: &'a [u16],
    memo: Memo,
    pub(super) intern: Option<HashMap<Vec<u16>, usize>>,
    stack: Vec<Bt>,
    caps: Caps,
    pub(super) cap: usize,
    pub(super) capped: bool,
}

/// Capture slots of a match: group k spans slots 2k and 2k+1.
pub type Caps = Vec<Option<usize>>;

impl<'a> Run<'a> {
    pub fn new(prog: &'a Prog, t: &'a [u16]) -> Run<'a> {
        let scratch = take_scratch();
        Run {
            prog,
            t,
            memo: Memo::new(t.len(), prog.ops.len()),
            intern: None,
            stack: scratch.stack,
            caps: scratch.caps,
            cap: MAX_BACKTRACK,
            capped: false,
        }
    }

    /// One match attempt at `start`: the capture slots, or None.
    pub fn attempt(&mut self, start: usize) -> Option<Caps> {
        let mut caps = std::mem::take(&mut self.caps);
        caps.clear();
        caps.resize(2 * (self.prog.groups + 1), None);
        caps[0] = Some(start);
        let hit = if self.prog.straight {
            self.straight(&mut caps, start)
        } else {
            self.search(&mut caps, start)
        };
        if hit {
            return Some(caps);
        }
        self.caps = caps;
        None
    }

    fn search(&mut self, caps: &mut Caps, start: usize) -> bool {
        let prog = self.prog;
        let (mut pc, mut pos) = (0, start);
        self.stack.clear();
        loop {
            if self.capped || self.stack.len() > self.cap {
                self.capped = true;
                return false;
            }
            let ok = match &prog.ops[pc] {
                Op::Atom(s) => {
                    let hit = self.t.get(pos).is_some_and(|c| s.matches(*c));
                    pos += usize::from(hit);
                    pc += 1;
                    hit
                }
                Op::Split(a, b) => {
                    let k = self.key(pc, caps);
                    if self.memo.seen(k, pos) {
                        false
                    } else {
                        self.stack.push(Bt::Fail(k, pos));
                        self.stack.push(Bt::Alt(*b, pos));
                        pc = *a;
                        true
                    }
                }
                Op::Jmp(a) => {
                    pc = *a;
                    true
                }
                Op::Save(s) => {
                    self.stack.push(Bt::Cap(*s, caps[*s]));
                    caps[*s] = Some(pos);
                    pc += 1;
                    true
                }
                Op::Reset(lo, hi) => {
                    for (s, slot) in caps.iter_mut().enumerate().take(2 * hi + 2).skip(2 * lo) {
                        self.stack.push(Bt::Cap(s, slot.take()));
                    }
                    pc += 1;
                    true
                }
                Op::Back(g) => match self.back_equal(caps, *g, pos) {
                    Some(p) => {
                        pos = p;
                        pc += 1;
                        true
                    }
                    None => false,
                },
                Op::Match => {
                    caps[1] = Some(pos);
                    return true;
                }
                op => {
                    pc += 1;
                    self.assert_ok(op, pos)
                }
            };
            if ok {
                continue;
            }
            loop {
                match self.stack.pop() {
                    None => return false,
                    Some(Bt::Alt(p, q)) => {
                        (pc, pos) = (p, q);
                        break;
                    }
                    Some(Bt::Cap(s, old)) => caps[s] = old,
                    Some(Bt::Fail(k, p)) => self.memo.mark(k, p),
                }
            }
        }
    }
}

impl Drop for Run<'_> {
    fn drop(&mut self) {
        give_scratch(Scratch {
            stack: std::mem::take(&mut self.stack),
            caps: std::mem::take(&mut self.caps),
        });
    }
}

#[cfg(test)]
#[path = "re_run_tests.rs"]
mod tests;
