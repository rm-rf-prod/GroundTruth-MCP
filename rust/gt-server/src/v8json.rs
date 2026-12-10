//! `JSON.parse` error messages as V8 words them (position, line and column in UTF-16 units). Only the
//! messages matter to callers: a document that parses is handed to serde_json by the caller.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tok {
    Eos,
    Number,
    Str,
    Other,
}

struct P<'a> {
    s: &'a [u16],
    i: usize,
}

type R<T> = Result<T, String>;

const CONTEXT: usize = 10;

fn is_ws(c: u16) -> bool {
    matches!(c, 0x20 | 0x09 | 0x0a | 0x0d)
}

fn is_digit(c: u16) -> bool {
    (0x30..=0x39).contains(&c)
}

impl P<'_> {
    fn at(&self, i: usize) -> Option<u16> {
        self.s.get(i).copied()
    }

    fn ws(&mut self) {
        while self.at(self.i).is_some_and(is_ws) {
            self.i += 1;
        }
    }

    fn tok(&self) -> Tok {
        match self.at(self.i) {
            None => Tok::Eos,
            Some(0x22) => Tok::Str,
            Some(c) if is_digit(c) || c == 0x2d => Tok::Number,
            Some(_) => Tok::Other,
        }
    }
}

mod errors;
#[cfg(test)]
mod tests;
mod values;

/// `Ok` when V8 would accept the text, otherwise its `SyntaxError` message.
pub fn check(text: &str) -> Result<(), String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut p = P { s: &units, i: 0 };
    p.value(0)?;
    p.ws();
    if p.i < units.len() {
        let (line, col) = p.location();
        return Err(format!("Unexpected non-whitespace character after JSON at position {} (line {line} column {col})", p.i));
    }
    Ok(())
}
