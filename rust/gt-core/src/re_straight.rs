//! A program with no split, jump, reset or backreference: its attempt is one pass over the ops.

use super::re_prog::Op;
use super::re_run::{Caps, Run};

impl Run<'_> {
    pub(super) fn straight(&mut self, caps: &mut Caps, start: usize) -> bool {
        let prog = self.prog;
        let (mut pc, mut pos) = (0, start);
        loop {
            match &prog.ops[pc] {
                Op::Atom(s) => {
                    if !self.t.get(pos).is_some_and(|c| s.matches(*c)) {
                        return false;
                    }
                    pos += 1;
                }
                Op::Save(s) => caps[*s] = Some(pos),
                Op::Match => {
                    caps[1] = Some(pos);
                    return true;
                }
                op => {
                    if !self.assert_ok(op, pos) {
                        return false;
                    }
                }
            }
            pc += 1;
        }
    }
}
