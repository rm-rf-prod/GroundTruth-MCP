//! The search loop over match attempts.

use super::re_run::{Caps, Run};

impl Run<'_> {
    /// The leftmost match starting at or after `from`.
    pub fn find(&mut self, from: usize) -> Option<Caps> {
        let mut s = from;
        while s <= self.t.len() && !self.capped {
            s = self.candidate(s)?;
            if let Some(c) = self.attempt(s) {
                return Some(c);
            }
            s += 1;
        }
        None
    }
}
