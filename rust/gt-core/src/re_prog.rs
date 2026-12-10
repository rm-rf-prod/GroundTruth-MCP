//! Program of the linear matcher: the parsed pattern as instructions a backtracking machine runs.

use super::re_first::{First, first_set, lead_sets, required_units, starts_at_line};
use super::re_parse::{Node, parse};
use super::re_scan::{Scan, plan};
use super::re_set::Set;

pub enum Op {
    Atom(Set),
    /// Try the first target, then the second.
    Split(usize, usize),
    Jmp(usize),
    Save(usize),
    Bol,
    Eol,
    Word(bool),
    Ahead(bool, Box<Prog>),
    Behind(bool, Vec<Set>),
    Back(usize),
    /// Capture groups first..=last start unset: a new loop iteration.
    Reset(usize, usize),
    Match,
}

pub struct Prog {
    pub ops: Vec<Op>,
    pub groups: usize,
    pub multiline: bool,
    pub ci: bool,
    pub first: Option<First>,
    /// The sets of the first units every match consumes: a start position is tried only when they all hold.
    pub prefix: Vec<Set>,
    /// No split, jump, loop reset or backreference: one pass decides an attempt, no backtracking.
    pub straight: bool,
    /// Where an attempt is worth making.
    pub scan: Scan,
    /// Lists of units a match has one of each: a text missing one has no match.
    pub must: Vec<Vec<u16>>,
    /// Groups some backreference reads: their text is part of a state.
    pub back_groups: Vec<usize>,
}

/// Counted repeats unroll, so the work is ops x text: keep the program small.
const MAX_OPS: usize = 2_000;

pub struct C {
    pub ops: Vec<Op>,
    multiline: bool,
}

impl C {
    pub fn emit(&mut self, op: Op) -> Result<usize, String> {
        if self.ops.len() >= MAX_OPS {
            return Err("program too large".into());
        }
        self.ops.push(op);
        Ok(self.ops.len() - 1)
    }

    pub fn node(&mut self, n: &Node) -> Result<(), String> {
        match n {
            Node::Atom(s) => drop(self.emit(Op::Atom(s.clone()))?),
            Node::Cat(v) => v.iter().try_for_each(|x| self.node(x))?,
            Node::Alt(v) => {
                let mut jumps = Vec::new();
                for (i, alt) in v.iter().enumerate() {
                    if i + 1 < v.len() {
                        let split = self.emit(Op::Split(0, 0))?;
                        self.node(alt)?;
                        jumps.push(self.emit(Op::Jmp(0))?);
                        self.ops[split] = Op::Split(split + 1, self.ops.len());
                    } else {
                        self.node(alt)?;
                    }
                }
                let end = self.ops.len();
                for j in jumps {
                    self.ops[j] = Op::Jmp(end);
                }
            }
            Node::Group(inner, k) => {
                self.emit(Op::Save(2 * k))?;
                self.node(inner)?;
                self.emit(Op::Save(2 * k + 1))?;
            }
            Node::Repeat {
                node,
                min,
                max,
                greedy,
            } => self.repeat(node, *min, *max, *greedy)?,
            Node::Bol => drop(self.emit(Op::Bol)?),
            Node::Eol => drop(self.emit(Op::Eol)?),
            Node::Word(w) => drop(self.emit(Op::Word(*w))?),
            Node::Back(k) => drop(self.emit(Op::Back(*k))?),
            Node::Look {
                ahead: true,
                neg,
                node,
            } => {
                let sub = Prog::from_node(node, 0, self.multiline, false)?;
                self.emit(Op::Ahead(*neg, Box::new(sub)))?;
            }
            Node::Look {
                ahead: false,
                neg,
                node,
            } => {
                let items = match &**node {
                    Node::Atom(s) => vec![s.clone()],
                    Node::Cat(v) => v
                        .iter()
                        .map(|x| match x {
                            Node::Atom(s) => Ok(s.clone()),
                            _ => Err("lookbehind".to_string()),
                        })
                        .collect::<Result<_, _>>()?,
                    _ => return Err("lookbehind".into()),
                };
                self.emit(Op::Behind(*neg, items))?;
            }
        }
        Ok(())
    }
}

impl Prog {
    fn from_node(n: &Node, groups: usize, multiline: bool, ci: bool) -> Result<Prog, String> {
        let mut c = C {
            ops: Vec::new(),
            multiline,
        };
        c.node(n)?;
        c.emit(Op::Match)?;
        let mut back_groups: Vec<usize> = c
            .ops
            .iter()
            .filter_map(|o| if let Op::Back(g) = o { Some(*g) } else { None })
            .collect();
        back_groups.sort_unstable();
        back_groups.dedup();
        let first = first_set(&c.ops);
        let straight = c
            .ops
            .iter()
            .all(|o| !matches!(o, Op::Split(..) | Op::Jmp(_) | Op::Reset(..) | Op::Back(_)));
        let anchored = starts_at_line(&c.ops);
        let prefix = lead_sets(&c.ops);
        let scan = plan(anchored, multiline, &first, &prefix);
        let must = required_units(&c.ops);
        Ok(Prog {
            ops: c.ops,
            groups,
            multiline,
            ci,
            first,
            prefix,
            straight,
            scan,
            must,
            back_groups,
        })
    }

    /// Compile a pattern; Err when it is outside what the linear matcher runs.
    pub fn compile(source: &str, flags: &str) -> Result<Prog, String> {
        let p = parse(source, flags)?;
        Prog::from_node(&p.node, p.groups, p.multiline, flags.contains('i'))
    }
}
