//! Escapes, character classes and braces of the pattern parser.

use super::re_parse::{Node, P, R, class_item};
use super::re_set::{Item, Set};

impl P {
    pub fn hex(&mut self, n: usize) -> R<u16> {
        let digits: String = self
            .s
            .get(self.i..self.i + n)
            .ok_or("hex")?
            .iter()
            .collect();
        self.i += n;
        u16::from_str_radix(&digits, 16).map_err(|_| "hex".to_string())
    }

    /// An escape that stands for one code unit; None when it is a class or assertion.
    pub fn escaped_unit(&mut self, c: char) -> R<u16> {
        Ok(match c {
            'n' => 10,
            'r' => 13,
            't' => 9,
            'f' => 12,
            'v' => 11,
            '0' if self.peek().is_some_and(|d| d.is_ascii_digit()) => {
                return Err("legacy octal".into());
            }
            '0' => 0,
            '1'..='9' => return Err("legacy octal".into()),
            'x' => self.hex(2)?,
            'u' if self.peek() != Some('{') => self.hex(4)?,
            'u' | 'c' | 'k' | 'p' | 'P' => return Err("escape".into()),
            c => u16::try_from(u32::from(c)).map_err(|_| "wide".to_string())?,
        })
    }

    pub fn escape(&mut self) -> R<(Node, bool)> {
        let c = self.peek().ok_or("escape")?;
        self.i += 1;
        if let Some(item) = class_item(c) {
            return Ok((Node::Atom(Set::new(false, vec![item], false)), true));
        }
        Ok(match c {
            'b' => (Node::Word(true), false),
            'B' => (Node::Word(false), false),
            '1'..='9' => {
                if self.peek().is_some_and(|d| d.is_ascii_digit()) {
                    return Err("multi-digit escape".into());
                }
                let n = c as usize - '0' as usize;
                if n > self.total {
                    return Err("backreference".into());
                }
                (Node::Back(n), true)
            }
            c => (
                Node::Atom(Set::literal(self.escaped_unit(c)?, self.ci)),
                true,
            ),
        })
    }

    pub fn class(&mut self) -> R<Node> {
        let neg = self.eat('^');
        let mut items = Vec::new();
        loop {
            let c = self.peek().ok_or("unclosed class")?;
            self.i += 1;
            if c == ']' {
                break;
            }
            let lo = self.class_atom(c, &mut items)?;
            let Some(lo) = lo else { continue };
            if self.peek() == Some('-') && self.s.get(self.i + 1).is_some_and(|n| *n != ']') {
                self.i += 1;
                let c2 = self.peek().ok_or("range")?;
                self.i += 1;
                let mut tmp = Vec::new();
                let Some(hi) = self.class_atom(c2, &mut tmp)? else {
                    return Err("range".into());
                };
                if hi < lo {
                    return Err("range order".into());
                }
                items.push(Item::Range(lo, hi));
            } else {
                items.push(Item::Range(lo, lo));
            }
        }
        if self.ci
            && items
                .iter()
                .any(|i| matches!(i, Item::Range(_, hi) if *hi >= 128))
        {
            return Err("case-insensitive non-ASCII class".into());
        }
        Ok(Node::Atom(Set::new(neg, items, self.ci)))
    }

    /// One class member: a unit (returned) or a class escape (pushed to items).
    pub fn class_atom(&mut self, c: char, items: &mut Vec<Item>) -> R<Option<u16>> {
        if c != '\\' {
            return Ok(Some(u16::try_from(u32::from(c)).map_err(|_| "wide")?));
        }
        let e = self.peek().ok_or("escape")?;
        self.i += 1;
        if let Some(item) = class_item(e) {
            items.push(item);
            return Ok(None);
        }
        Ok(Some(if e == 'b' { 8 } else { self.escaped_unit(e)? }))
    }

    /// A quantifier `{n}`, `{n,}` or `{n,m}` at the cursor (consumed); None when the brace is
    /// literal text. A count that overflows or runs backwards is an Err, as in V8.
    pub fn braces(&mut self) -> R<Option<(u32, Option<u32>)>> {
        let rest: String = self.s[self.i + 1..].iter().collect();
        let Some(close) = rest.find('}') else {
            return Ok(None);
        };
        let body = &rest[..close];
        let (lo, hi) = match body.split_once(',') {
            None => (body, Some(body)),
            Some((a, "")) => (a, None),
            Some((a, b)) => (a, Some(b)),
        };
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(lo) || hi.is_some_and(|h| !digits(h)) {
            return Ok(None);
        }
        let count = |s: &str| s.parse::<u32>().map_err(|_| "count".to_string());
        let min = count(lo)?;
        let max = hi.map(count).transpose()?;
        if max.is_some_and(|m| m < min) {
            return Err("numbers out of order".into());
        }
        self.i += 2 + body.chars().count();
        Ok(Some((min, max)))
    }
}
