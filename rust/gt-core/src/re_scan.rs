//! Where a search tries its attempts: the start positions a match can begin at, found with
//! scans the compiler can vectorize instead of one attempt per unit.

use super::re_first::First;
use super::re_prog::Prog;
use super::re_run::Run;
use super::re_set::Set;

/// Line terminators, as `^` and `$` see them under the m flag.
const TERMINATORS: [u16; 4] = [10, 13, 0x2028, 0x2029];

pub enum Scan {
    /// Every path meets `^` before consuming: only line starts (0 and after a terminator when multiline).
    Line(bool),
    /// The first unit is one of a few: found with a block scan, the other lead sets then checked.
    Units(Vec<u16>),
    /// The first two lead sets are ASCII only: both are tested for each position of a block.
    Pair([u64; 2], [u64; 2]),
    /// Lead sets tested one position at a time.
    Sets,
    /// The units a match can start with, tested one position at a time.
    First,
    /// Every position.
    All,
}

fn bit(b: &[u64; 2], c: u16) -> bool {
    (c < 128) & ((b[usize::from(c >> 6) & 1] >> (c & 63)) & 1 == 1)
}

fn next_of<const N: usize>(t: &[u16], from: usize, needles: [u16; N]) -> Option<usize> {
    let mut base = from;
    let (chunks, rest) = t[from..].as_chunks::<16>();
    for chunk in chunks {
        let mut mask = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            let mut hit = false;
            for n in needles {
                hit |= c == n;
            }
            mask |= u32::from(hit) << i;
        }
        if mask != 0 {
            return Some(base + mask.trailing_zeros() as usize);
        }
        base += 16;
    }
    rest.iter()
        .position(|c| needles.contains(c))
        .map(|i| base + i)
}

/// The first position at or after `from` holding `unit`.
pub fn next_one(t: &[u16], from: usize, unit: u16) -> Option<usize> {
    next_of(t, from, [unit])
}

fn next_unit(t: &[u16], from: usize, units: &[u16]) -> Option<usize> {
    match *units {
        [a] => next_of(t, from, [a]),
        [a, b] => next_of(t, from, [a, b]),
        [a, b, c] => next_of(t, from, [a, b, c]),
        [a, b, c, d] => next_of(t, from, [a, b, c, d]),
        _ => None,
    }
}

/// The first position at or after `from` where unit i is in `a` and unit i+1 in `b`.
fn next_pair(t: &[u16], from: usize, a: &[u64; 2], b: &[u64; 2]) -> Option<usize> {
    let n = t.len();
    let mut i = from;
    while i + 17 <= n {
        let w = &t[i..i + 17];
        let mut mask = 0u32;
        for j in 0..16 {
            mask |= u32::from(bit(a, w[j]) & bit(b, w[j + 1])) << j;
        }
        if mask != 0 {
            return Some(i + mask.trailing_zeros() as usize);
        }
        i += 16;
    }
    (i..n.saturating_sub(1)).find(|&j| bit(a, t[j]) & bit(b, t[j + 1]))
}

/// The scan for a program: its anchoring, first units and lead sets.
pub fn plan(anchored: bool, multiline: bool, first: &Option<First>, prefix: &[Set]) -> Scan {
    if anchored {
        return Scan::Line(multiline);
    }
    if let Some(f) = first
        && !f.wide
    {
        let units: Vec<u16> = (0..128u16)
            .filter(|c| f.ascii[usize::from(c >> 6)] >> (c & 63) & 1 == 1)
            .collect();
        if (1..=4).contains(&units.len()) {
            return Scan::Units(units);
        }
    }
    if prefix.len() >= 2 && !prefix[0].may_match_wide() && !prefix[1].may_match_wide() {
        return Scan::Pair(prefix[0].ascii_bits(), prefix[1].ascii_bits());
    }
    if !prefix.is_empty() {
        Scan::Sets
    } else if first.is_some() {
        Scan::First
    } else {
        Scan::All
    }
}

impl Prog {
    /// False when the text from `from` lacks a unit every match needs.
    pub fn possible(&self, t: &[u16], from: usize) -> bool {
        from <= t.len()
            && self
                .must
                .iter()
                .all(|units| next_unit(t, from, units).is_some())
    }
}

impl Run<'_> {
    fn lead_holds(&self, at: usize, from: usize) -> bool {
        let pre = &self.prog.prefix;
        at + pre.len() <= self.t.len()
            && pre[from..]
                .iter()
                .enumerate()
                .all(|(i, set)| set.matches(self.t[at + from + i]))
    }

    /// The first start position at or after `s` an attempt is worth making at.
    pub(super) fn candidate(&self, mut s: usize) -> Option<usize> {
        let (t, n) = (self.t, self.t.len());
        match &self.prog.scan {
            Scan::Line(multiline) => {
                if s == 0 {
                    return Some(0);
                }
                if !multiline {
                    return None;
                }
                next_of(t, s - 1, TERMINATORS).map(|p| p + 1)
            }
            Scan::Units(units) => loop {
                let p = next_unit(t, s, units)?;
                if self.prog.prefix.len() < 2 || self.lead_holds(p, 0) {
                    return Some(p);
                }
                s = p + 1;
            },
            Scan::Pair(a, b) => loop {
                let p = next_pair(t, s, a, b)?;
                if self.prog.prefix.len() < 3 || self.lead_holds(p, 2) {
                    return Some(p);
                }
                s = p + 1;
            },
            Scan::Sets => (s..n).find(|&p| self.lead_holds(p, 0)),
            Scan::First => {
                let f = self.prog.first.as_ref()?;
                (s..n).find(|&p| {
                    if t[p] < 128 {
                        f.ascii[usize::from(t[p] >> 6)] >> (t[p] & 63) & 1 == 1
                    } else {
                        f.wide
                    }
                })
            }
            Scan::All => Some(s),
        }
    }
}
