//! The ASCII bitmap of a set, computed from its items or, for case-folded classes, by asking the slow matcher.

use super::{Item, Set, is_space, is_word};

impl Set {
    pub(super) fn slow_ascii(&self) -> [u64; 2] {
        let mut bits = [0u64; 2];
        for c in 0..128u16 {
            if self.slow(c) {
                bits[usize::from(c >> 6)] |= 1 << (c & 63);
            }
        }
        bits
    }

    /// The ASCII bitmap from the items themselves; None for what only `slow` knows (case folding of classes).
    pub(super) fn fast_ascii(&self) -> Option<[u64; 2]> {
        let mut bits = [0u64; 2];
        let mut put = |c: u16| bits[usize::from(c >> 6)] |= 1 << (c & 63);
        for item in &self.items {
            match *item {
                Item::Lit(a) if !self.ci && a < 128 => put(a),
                Item::Lit(a) if self.ci && a < 128 => {
                    put(a);
                    if matches!(a, 65..=90 | 97..=122) {
                        put(a ^ 32);
                    }
                }
                Item::Lit(_) if !self.ci => {}
                Item::Range(a, b) if !self.ci => (a..=b.min(127)).for_each(&mut put),
                Item::Digit(n) if !self.ci => (0..128)
                    .filter(|c| (48..=57).contains(c) != n)
                    .for_each(&mut put),
                Item::Word(n) if !self.ci => {
                    (0..128).filter(|c| is_word(*c) != n).for_each(&mut put)
                }
                Item::Space(n) if !self.ci => {
                    (0..128).filter(|c| is_space(*c) != n).for_each(&mut put)
                }
                _ => return None,
            }
        }
        if self.neg {
            bits = [!bits[0], !bits[1]];
        }
        Some(bits)
    }
}
