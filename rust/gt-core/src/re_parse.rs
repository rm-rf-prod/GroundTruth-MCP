//! Parser for the JS regular expression subset the linear matcher runs. Anything outside the
//! subset is an Err, and the pattern then runs on regress instead.

use super::re_check::check;
use super::re_set::{Item, Set};

#[derive(Debug)]
pub enum Node {
    Atom(Set),
    Cat(Vec<Node>),
    Alt(Vec<Node>),
    Group(Box<Node>, usize),
    Repeat {
        node: Box<Node>,
        min: u32,
        max: Option<u32>,
        greedy: bool,
    },
    Bol,
    Eol,
    Word(bool),
    Look {
        ahead: bool,
        neg: bool,
        node: Box<Node>,
    },
    Back(usize),
}

pub struct Parsed {
    pub node: Node,
    pub groups: usize,
    pub multiline: bool,
}

pub struct P {
    pub s: Vec<char>,
    pub i: usize,
    pub groups: usize,
    pub total: usize,
    pub ci: bool,
}

pub type R<T> = Result<T, String>;

fn count_groups(s: &[char]) -> usize {
    let (mut n, mut i, mut class) = (0, 0, false);
    while i < s.len() {
        match s[i] {
            '\\' => i += 1,
            '[' => class = true,
            ']' => class = false,
            '(' if !class && s.get(i + 1) != Some(&'?') => n += 1,
            _ => {}
        }
        i += 1;
    }
    n
}

pub fn parse(source: &str, flags: &str) -> R<Parsed> {
    if flags.chars().any(|c| !matches!(c, 'i' | 'm')) {
        return Err("flags".into());
    }
    let s: Vec<char> = source.chars().collect();
    let mut p = P {
        total: count_groups(&s),
        s,
        i: 0,
        groups: 0,
        ci: flags.contains('i'),
    };
    let node = p.alt()?;
    if p.i != p.s.len() {
        return Err("unbalanced".into());
    }
    check(&node)?;
    Ok(Parsed {
        node,
        groups: p.groups,
        multiline: flags.contains('m'),
    })
}

pub fn class_item(c: char) -> Option<Item> {
    Some(match c {
        'd' => Item::Digit(false),
        'D' => Item::Digit(true),
        'w' => Item::Word(false),
        'W' => Item::Word(true),
        's' => Item::Space(false),
        'S' => Item::Space(true),
        _ => return None,
    })
}

impl P {
    pub fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    pub fn eat(&mut self, c: char) -> bool {
        let ok = self.peek() == Some(c);
        self.i += usize::from(ok);
        ok
    }

    pub fn alt(&mut self) -> R<Node> {
        let mut alts = vec![self.cat()?];
        while self.eat('|') {
            alts.push(self.cat()?);
        }
        Ok(if alts.len() == 1 {
            alts.remove(0)
        } else {
            Node::Alt(alts)
        })
    }

    fn cat(&mut self) -> R<Node> {
        let mut items = Vec::new();
        while !matches!(self.peek(), None | Some('|' | ')')) {
            items.push(self.term()?);
        }
        Ok(Node::Cat(items))
    }

    fn term(&mut self) -> R<Node> {
        let c = self.peek().ok_or("end")?;
        self.i += 1;
        let (atom, repeatable) = match c {
            '^' => (Node::Bol, false),
            '$' => (Node::Eol, false),
            '.' => (
                Node::Atom(Set::new(
                    true,
                    vec![
                        Item::Range(10, 10),
                        Item::Range(13, 13),
                        Item::Range(0x2028, 0x2029),
                    ],
                    false,
                )),
                true,
            ),
            '(' => (self.group()?, true),
            '[' => (self.class()?, true),
            '*' | '+' | '?' => return Err("nothing to repeat".into()),
            '{' => {
                self.i -= 1;
                if self.braces()?.is_some() {
                    return Err("nothing to repeat".into());
                }
                self.i += 1;
                (Node::Atom(Set::literal(u16::from(b'{'), self.ci)), true)
            }
            '\\' => self.escape()?,
            c => (
                Node::Atom(Set::literal(
                    u16::try_from(u32::from(c)).map_err(|_| "wide")?,
                    self.ci,
                )),
                true,
            ),
        };
        self.quantify(atom, repeatable)
    }
}
