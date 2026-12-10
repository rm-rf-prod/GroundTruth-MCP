//! The units a match can start with, so the search skips text that cannot begin one.

use super::re_prog::Op;
use super::re_set::Set;

/// The units a match can start with, when the pattern cannot match the empty string.
pub struct First {
    pub ascii: [u64; 2],
    pub wide: bool,
}

pub fn first_set(ops: &[Op]) -> Option<First> {
    let mut first = First {
        ascii: [0; 2],
        wide: false,
    };
    let (mut todo, mut seen) = (vec![0usize], vec![false; ops.len()]);
    while let Some(pc) = todo.pop() {
        if std::mem::replace(&mut seen[pc], true) {
            continue;
        }
        match &ops[pc] {
            Op::Atom(s) => {
                let bits = s.ascii_bits();
                first.ascii = [first.ascii[0] | bits[0], first.ascii[1] | bits[1]];
                first.wide |= s.may_match_wide();
            }
            Op::Split(a, b) => todo.extend([*a, *b]),
            Op::Jmp(a) => todo.push(*a),
            Op::Match | Op::Back(_) => return None,
            _ => todo.push(pc + 1),
        }
    }
    Some(first)
}

/// Whether every path through the program meets `^` before it consumes a unit.
pub fn starts_at_line(ops: &[Op]) -> bool {
    let (mut todo, mut seen) = (vec![0usize], vec![false; ops.len()]);
    while let Some(pc) = todo.pop() {
        if std::mem::replace(&mut seen[pc], true) {
            continue;
        }
        match &ops[pc] {
            Op::Bol => {}
            Op::Atom(_) | Op::Back(_) | Op::Match => return false,
            Op::Split(a, b) => todo.extend([*a, *b]),
            Op::Jmp(a) => todo.push(*a),
            _ => todo.push(pc + 1),
        }
    }
    true
}

/// The sets of the first units every match consumes, in order (up to four): the program is a straight
/// run of atoms and zero-width steps until its first branch.
pub fn lead_sets(ops: &[Op]) -> Vec<Set> {
    let mut sets = Vec::new();
    for op in ops {
        match op {
            Op::Atom(s) => {
                sets.push(s.clone());
                if sets.len() == 4 {
                    break;
                }
            }
            Op::Save(_) | Op::Bol | Op::Eol | Op::Word(_) | Op::Ahead(..) | Op::Behind(..) => {}
            _ => break,
        }
    }
    sets
}

fn reaches_match(ops: &[Op], blocked: &[usize]) -> bool {
    let (mut todo, mut seen) = (vec![0usize], vec![false; ops.len()]);
    while let Some(pc) = todo.pop() {
        if blocked.contains(&pc) || std::mem::replace(&mut seen[pc], true) {
            continue;
        }
        match &ops[pc] {
            Op::Match => return true,
            Op::Split(a, b) => todo.extend([*a, *b]),
            Op::Jmp(a) => todo.push(*a),
            _ => todo.push(pc + 1),
        }
    }
    false
}

/// Units every match must contain, as lists of which one of them: an atom with few units that every path
/// meets, or a pair of such atoms that together cut every path. A text without them has no match.
pub fn required_units(ops: &[Op]) -> Vec<Vec<u16>> {
    if ops.len() > 400 {
        return vec![];
    }
    let cands: Vec<(usize, Vec<u16>)> = ops
        .iter()
        .enumerate()
        .filter_map(|(pc, op)| match op {
            Op::Atom(s) => s.small_units(4).map(|u| (pc, u)),
            _ => None,
        })
        .take(24)
        .collect();
    let mut out: Vec<Vec<u16>> = Vec::new();
    for (pc, units) in &cands {
        if !out.contains(units) && !reaches_match(ops, &[*pc]) {
            out.push(units.clone());
        }
    }
    if out.is_empty() {
        'pairs: for (i, (a, ua)) in cands.iter().enumerate() {
            for (b, ub) in &cands[i + 1..] {
                let mut both = ua.clone();
                both.extend(ub.iter().filter(|x| !ua.contains(x)));
                if both.len() <= 4 && !reaches_match(ops, &[*a, *b]) {
                    out.push(both);
                    break 'pairs;
                }
            }
        }
    }
    out.truncate(3);
    out
}
