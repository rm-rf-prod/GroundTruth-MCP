//! The scanner under JSON.parse: whitespace, numbers, strings, literals and object keys, each with
//! the error V8 raises at the position it stops.

use crate::error::JsError;
use crate::json_msg::{At, at, unexpected};
use gt_core::js;
use serde_json::Value;

pub(crate) struct Scan<'a> {
    pub(crate) s: &'a [u16],
    pub(crate) i: usize,
}

impl Scan<'_> {
    pub(crate) fn peek(&mut self) -> Option<u16> {
        while matches!(self.s.get(self.i), Some(9 | 10 | 13 | 32)) {
            self.i += 1;
        }
        self.s.get(self.i).copied()
    }

    fn digits(&mut self) -> usize {
        let from = self.i;
        while self
            .s
            .get(self.i)
            .is_some_and(|c| (0x30..=0x39).contains(c))
        {
            self.i += 1;
        }
        self.i - from
    }

    pub(crate) fn number(&mut self) -> Result<Value, JsError> {
        let start = self.i;
        if self.s[self.i] == 0x2d {
            self.i += 1;
            if self
                .s
                .get(self.i)
                .is_none_or(|c| !(0x30..=0x39).contains(c))
            {
                return Err(at(self.s, At::NoNumberAfterMinus, self.i));
            }
        }
        if self.s[self.i] == 0x30 {
            self.i += 1;
            if self
                .s
                .get(self.i)
                .is_some_and(|c| (0x30..=0x39).contains(c))
            {
                return Err(at(self.s, At::UnexpectedNumber, self.i));
            }
        } else {
            self.digits();
        }
        if self.s.get(self.i) == Some(&0x2e) {
            self.i += 1;
            if self.digits() == 0 {
                return Err(at(self.s, At::UnterminatedFraction, self.i));
            }
        }
        if matches!(self.s.get(self.i), Some(0x65 | 0x45)) {
            self.i += 1;
            if matches!(self.s.get(self.i), Some(0x2b | 0x2d)) {
                self.i += 1;
            }
            if self.digits() == 0 {
                return Err(at(self.s, At::ExponentMissing, self.i));
            }
        }
        let text = String::from_utf16_lossy(&self.s[start..self.i]);
        Ok(js::number(text.parse::<f64>().unwrap_or(f64::NAN)))
    }

    fn hex4(&mut self) -> Result<u16, JsError> {
        let mut v = 0u16;
        for _ in 0..4 {
            let d = self
                .s
                .get(self.i)
                .and_then(|c| char::from_u32(u32::from(*c)))
                .and_then(|c| c.to_digit(16));
            let Some(d) = d else {
                return Err(at(self.s, At::BadUnicode, self.i));
            };
            v = v * 16 + u16::try_from(d).unwrap_or(0);
            self.i += 1;
        }
        Ok(v)
    }

    /// A string starting at the opening quote.
    pub(crate) fn string(&mut self) -> Result<String, JsError> {
        self.i += 1;
        let mut out: Vec<u16> = Vec::new();
        loop {
            let Some(&c) = self.s.get(self.i) else {
                return Err(at(self.s, At::UnterminatedString, self.i));
            };
            match c {
                0x22 => {
                    self.i += 1;
                    return Ok(String::from_utf16_lossy(&out));
                }
                0..=0x1f => return Err(at(self.s, At::BadControl, self.i)),
                0x5c => {
                    self.i += 1;
                    // V8: an escape that is cut off or not Latin-1 is an unexpected token, not a bad escape.
                    let Some(&e) = self.s.get(self.i).filter(|e| **e <= 0xff) else {
                        return Err(unexpected(self.s, self.i));
                    };
                    self.i += 1;
                    match e {
                        0x22 | 0x5c | 0x2f => out.push(e),
                        0x62 => out.push(8),
                        0x66 => out.push(12),
                        0x6e => out.push(10),
                        0x72 => out.push(13),
                        0x74 => out.push(9),
                        0x75 => out.push(self.hex4()?),
                        _ => return Err(at(self.s, At::BadEscape, self.i - 1)),
                    }
                }
                _ => {
                    out.push(c);
                    self.i += 1;
                }
            }
        }
    }

    pub(crate) fn literal(&mut self, word: &str, v: Value) -> Result<Value, JsError> {
        for b in word.bytes() {
            if self.s.get(self.i) != Some(&u16::from(b)) {
                return Err(unexpected(self.s, self.i));
            }
            self.i += 1;
        }
        Ok(v)
    }

    /// The pending key of an object after its `:`.
    pub(crate) fn key_colon(&mut self, kind: At) -> Result<String, JsError> {
        if self.peek() != Some(0x22) {
            return Err(at(self.s, kind, self.i));
        }
        let key = self.string()?;
        if self.peek() != Some(0x3a) {
            return Err(at(self.s, At::ExpectedColon, self.i));
        }
        self.i += 1;
        Ok(key)
    }
}
