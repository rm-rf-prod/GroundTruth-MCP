//! The backtrack stack entries of the machine and the buffers its runs hand on to the next one.

use super::re_run::{Caps, Run};
use super::re_set::up;
use std::cell::Cell;
use std::collections::HashMap;

pub enum Bt {
    Alt(usize, usize),
    Cap(usize, Option<usize>),
    Fail(usize, usize),
}

/// Buffers a run gives back for the next one on this thread, so a short search allocates nothing.
#[derive(Default)]
pub struct Scratch {
    pub stack: Vec<Bt>,
    pub caps: Caps,
}

/// Larger buffers than this are freed, not kept.
const KEEP_ENTRIES: usize = 1 << 16;

thread_local! {
    static SCRATCH: Cell<Option<Scratch>> = const { Cell::new(None) };
}

pub fn take_scratch() -> Scratch {
    SCRATCH.with(Cell::take).unwrap_or_default()
}

pub fn give_scratch(mut s: Scratch) {
    if s.stack.capacity() <= KEEP_ENTRIES {
        s.stack.clear();
        SCRATCH.with(|cell| cell.set(Some(s)));
    }
}

impl Run<'_> {
    pub(super) fn key(&mut self, pc: usize, caps: &Caps) -> usize {
        if self.prog.back_groups.is_empty() {
            return pc;
        }
        let ci = self.prog.ci;
        let text: Vec<u16> = self
            .prog
            .back_groups
            .iter()
            .flat_map(|&g| match (caps[2 * g], caps[2 * g + 1]) {
                (Some(a), Some(b)) if a <= b => self.t[a..b]
                    .iter()
                    .map(|c| if ci { up(*c) } else { *c })
                    .collect(),
                _ => vec![0xFFFF],
            })
            .collect();
        let intern: &mut HashMap<Vec<u16>, usize> = self.intern.get_or_insert_with(HashMap::new);
        let next = intern.len();
        let id = *intern.entry(text).or_insert(next);
        id * self.prog.ops.len() + pc
    }
}
