//! Groups, lookarounds and quantifiers of the pattern parser.

use super::re_parse::{Node, P, R};

impl P {
    pub fn group(&mut self) -> R<Node> {
        let look = if self.eat('?') {
            let c = self.peek().ok_or("group")?;
            self.i += 1;
            match c {
                ':' => None,
                '=' => Some((true, false)),
                '!' => Some((true, true)),
                '<' => {
                    let k = self.peek().ok_or("group")?;
                    self.i += 1;
                    match k {
                        '=' => Some((false, false)),
                        '!' => Some((false, true)),
                        _ => return Err("named group".into()),
                    }
                }
                _ => return Err("group".into()),
            }
        } else {
            self.groups += 1;
            let index = self.groups;
            let inner = self.alt()?;
            if !self.eat(')') {
                return Err("unclosed".into());
            }
            return Ok(Node::Group(Box::new(inner), index));
        };
        let inner = self.alt()?;
        if !self.eat(')') {
            return Err("unclosed".into());
        }
        Ok(match look {
            None => inner,
            Some((ahead, neg)) => Node::Look {
                ahead,
                neg,
                node: Box::new(inner),
            },
        })
    }

    pub fn quantify(&mut self, atom: Node, repeatable: bool) -> R<Node> {
        let (min, max) = match self.peek() {
            Some('*') => {
                self.i += 1;
                (0, None)
            }
            Some('+') => {
                self.i += 1;
                (1, None)
            }
            Some('?') => {
                self.i += 1;
                (0, Some(1))
            }
            Some('{') => match self.braces()? {
                Some(r) => r,
                None => return Ok(atom),
            },
            _ => return Ok(atom),
        };
        if !repeatable {
            return Err("quantified assertion".into());
        }
        let greedy = !self.eat('?');
        Ok(Node::Repeat {
            node: Box::new(atom),
            min,
            max,
            greedy,
        })
    }
}
