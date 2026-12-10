//! Loops of the pattern program: counted repeats are unrolled, an unbounded one is a split.

use super::re_check::group_range;
use super::re_parse::Node;
use super::re_prog::{C, Op};

fn min_len(n: &Node) -> u32 {
    match n {
        Node::Atom(_) => 1,
        Node::Cat(v) => v.iter().map(min_len).sum(),
        Node::Alt(v) => v.iter().map(min_len).min().unwrap_or(0),
        Node::Group(n, _) => min_len(n),
        Node::Repeat { node, min, .. } => min.saturating_mul(min_len(node)),
        _ => 0,
    }
}

impl C {
    pub fn repeat(
        &mut self,
        body: &Node,
        min: u32,
        max: Option<u32>,
        greedy: bool,
    ) -> Result<(), String> {
        if min_len(body) == 0 {
            return Err("loop over an empty body".into());
        }
        let reset = group_range(body);
        let iteration = |c: &mut C| -> Result<(), String> {
            if let Some((lo, hi)) = reset {
                c.emit(Op::Reset(lo, hi))?;
            }
            c.node(body)
        };
        for _ in 0..min {
            iteration(self)?;
        }
        let order = |a: usize, b: usize| {
            if greedy {
                Op::Split(a, b)
            } else {
                Op::Split(b, a)
            }
        };
        match max {
            None => {
                let at = self.emit(Op::Split(0, 0))?;
                iteration(self)?;
                self.emit(Op::Jmp(at))?;
                self.ops[at] = order(at + 1, self.ops.len());
            }
            Some(max) => {
                let mut splits = Vec::new();
                for _ in min..max {
                    splits.push(self.emit(Op::Split(0, 0))?);
                    iteration(self)?;
                }
                let end = self.ops.len();
                for s in splits {
                    self.ops[s] = order(s + 1, end);
                }
            }
        }
        Ok(())
    }
}
