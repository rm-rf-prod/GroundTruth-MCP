//! Error wording of the V8 JSON parser: positions, context and the expected-token messages.

use super::{CONTEXT, P, R, Tok};

impl P<'_> {
    pub(super) fn location(&self) -> (usize, usize) {
        let (mut line, mut start, mut k) = (1, 0, 0);
        while k < self.i {
            let c = self.s[k];
            if c == 0x0d && self.at(k + 1) == Some(0x0a) {
                k += 1;
            }
            if c == 0x0d || c == 0x0a || (k > 0 && self.s[k] == 0x0a && c != 0x0a) {
                line += 1;
                start = k + 1;
            }
            k += 1;
        }
        (line, self.i - start + 1)
    }

    pub(super) fn with_pos(&self, what: &str) -> String {
        let (line, col) = self.location();
        format!("{what} in JSON at position {} (line {line} column {col})", self.i)
    }

    pub(super) fn special(&self) -> bool {
        let text = String::from_utf16_lossy(self.s);
        matches!(text.as_str(), "NaN" | "Infinity" | "undefined" | "[object Object]")
    }

    pub(super) fn unexpected(&self) -> String {
        match self.tok() {
            Tok::Eos => "Unexpected end of JSON input".into(),
            Tok::Number => self.with_pos("Unexpected number"),
            Tok::Str => self.with_pos("Unexpected string"),
            Tok::Other if self.special() => {
                format!("\"{}\" is not valid JSON", String::from_utf16_lossy(self.s))
            }
            Tok::Other => {
                let ch = String::from_utf16_lossy(&self.s[self.i..self.i + 1]);
                let (n, pos) = (self.s.len(), self.i);
                let cut = |a: usize, b: usize| String::from_utf16_lossy(&self.s[a..b]);
                if n < CONTEXT * 2 + 1 {
                    format!("Unexpected token '{ch}', \"{}\" is not valid JSON", cut(0, n))
                } else if pos < CONTEXT {
                    format!("Unexpected token '{ch}', \"{}\"... is not valid JSON", cut(0, pos + CONTEXT))
                } else if pos < n - CONTEXT {
                    format!("Unexpected token '{ch}', ...\"{}\"... is not valid JSON", cut(pos - CONTEXT, pos + CONTEXT))
                } else {
                    format!("Unexpected token '{ch}', ...\"{}\" is not valid JSON", cut(pos - CONTEXT, n))
                }
            }
        }
    }

    pub(super) fn fail<T>(&self, what: &str) -> R<T> {
        Err(self.with_pos(what))
    }

    pub(super) fn expect(&mut self, c: u16, what: &str) -> R<()> {
        self.ws();
        if self.at(self.i) == Some(c) {
            self.i += 1;
            return Ok(());
        }
        self.fail(what)
    }
}
