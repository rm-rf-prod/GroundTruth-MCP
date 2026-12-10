//! The recursive descent over values: strings, numbers, literals, objects and arrays.

use super::{P, R, is_digit};

impl P<'_> {
    pub(super) fn string(&mut self) -> R<()> {
        self.i += 1;
        loop {
            match self.at(self.i) {
                None => return self.fail("Unterminated string"),
                Some(0x22) => {
                    self.i += 1;
                    return Ok(());
                }
                Some(0x5c) => {
                    self.i += 1;
                    match self.at(self.i) {
                        None => return Err("Unexpected end of JSON input".into()),
                        Some(0x22 | 0x5c | 0x2f | 0x62 | 0x66 | 0x6e | 0x72 | 0x74) => self.i += 1,
                        Some(0x75) => {
                            for _ in 0..4 {
                                self.i += 1;
                                if !self.at(self.i).is_some_and(|c| char::from_u32(u32::from(c)).is_some_and(|c| c.is_ascii_hexdigit())) {
                                    return self.fail("Bad Unicode escape");
                                }
                            }
                            self.i += 1;
                        }
                        _ => return self.fail("Bad escaped character"),
                    }
                }
                Some(c) if c < 0x20 => return self.fail("Bad control character in string literal"),
                Some(_) => self.i += 1,
            }
        }
    }

    pub(super) fn digits(&mut self) {
        while self.at(self.i).is_some_and(is_digit) {
            self.i += 1;
        }
    }

    pub(super) fn number(&mut self) -> R<()> {
        if self.at(self.i) == Some(0x2d) {
            self.i += 1;
        }
        if self.at(self.i) == Some(0x30) {
            self.i += 1;
            if self.at(self.i).is_some_and(is_digit) {
                return Err(self.with_pos("Unexpected number"));
            }
        } else if self.at(self.i).is_some_and(is_digit) {
            self.digits();
        } else {
            return self.fail("No number after minus sign");
        }
        if self.at(self.i) == Some(0x2e) {
            self.i += 1;
            if !self.at(self.i).is_some_and(is_digit) {
                return self.fail("Unterminated fractional number");
            }
            self.digits();
        }
        if matches!(self.at(self.i), Some(0x65 | 0x45)) {
            self.i += 1;
            if matches!(self.at(self.i), Some(0x2b | 0x2d)) {
                self.i += 1;
            }
            if !self.at(self.i).is_some_and(is_digit) {
                return self.fail("Exponent part is missing a number");
            }
            self.digits();
        }
        Ok(())
    }

    pub(super) fn literal(&mut self, word: &str) -> R<()> {
        for b in word.bytes() {
            if self.at(self.i) != Some(u16::from(b)) {
                return Err(self.unexpected());
            }
            self.i += 1;
        }
        Ok(())
    }

    pub(super) fn value(&mut self, depth: usize) -> R<()> {
        self.ws();
        match self.at(self.i) {
            Some(0x22) => self.string(),
            Some(c) if is_digit(c) || c == 0x2d => self.number(),
            Some(0x74) => self.literal("true"),
            Some(0x66) => self.literal("false"),
            Some(0x6e) => self.literal("null"),
            Some(0x7b) => self.object(depth),
            Some(0x5b) => self.array(depth),
            _ => Err(self.unexpected()),
        }
    }

    pub(super) fn object(&mut self, depth: usize) -> R<()> {
        self.i += 1;
        self.ws();
        if self.at(self.i) == Some(0x7d) {
            self.i += 1;
            return Ok(());
        }
        let mut what = "Expected property name or '}'";
        loop {
            self.ws();
            if self.at(self.i) != Some(0x22) {
                return self.fail(what);
            }
            self.string()?;
            self.expect(0x3a, "Expected ':' after property name")?;
            self.value(depth + 1)?;
            self.ws();
            match self.at(self.i) {
                Some(0x2c) => {
                    self.i += 1;
                    what = "Expected double-quoted property name";
                }
                Some(0x7d) => {
                    self.i += 1;
                    return Ok(());
                }
                _ => return self.fail("Expected ',' or '}' after property value"),
            }
        }
    }

    pub(super) fn array(&mut self, depth: usize) -> R<()> {
        self.i += 1;
        self.ws();
        if self.at(self.i) == Some(0x5d) {
            self.i += 1;
            return Ok(());
        }
        loop {
            self.value(depth + 1)?;
            self.ws();
            match self.at(self.i) {
                Some(0x2c) => self.i += 1,
                Some(0x5d) => {
                    self.i += 1;
                    return Ok(());
                }
                _ => return self.fail("Expected ',' or ']' after array element"),
            }
        }
    }
}
