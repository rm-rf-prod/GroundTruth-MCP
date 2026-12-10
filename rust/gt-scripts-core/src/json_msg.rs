//! The SyntaxError texts V8 gives JSON.parse (Node 26): which message, which position, and the
//! line and column counted over \r and \n.

use crate::error::JsError;

/// A message V8 raises with a position.
#[derive(Clone, Copy)]
pub enum At {
    ExpectedPropNameOrRBrace,
    ExpectedCommaOrRBrack,
    ExpectedCommaOrRBrace,
    ExpectedColon,
    ExpectedDoubleQuotedName,
    ExponentMissing,
    UnterminatedFraction,
    NoNumberAfterMinus,
    BadControl,
    BadEscape,
    BadUnicode,
    NonWhitespaceAfter,
    UnexpectedNumber,
    UnexpectedString,
    UnterminatedString,
}

impl At {
    fn text(self) -> &'static str {
        match self {
            At::ExpectedPropNameOrRBrace => "Expected property name or '}'",
            At::ExpectedCommaOrRBrack => "Expected ',' or ']' after array element",
            At::ExpectedCommaOrRBrace => "Expected ',' or '}' after property value",
            At::ExpectedColon => "Expected ':' after property name",
            At::ExpectedDoubleQuotedName => "Expected double-quoted property name",
            At::ExponentMissing => "Exponent part is missing a number",
            At::UnterminatedFraction => "Unterminated fractional number",
            At::NoNumberAfterMinus => "No number after minus sign",
            At::BadControl => "Bad control character in string literal",
            At::BadEscape => "Bad escaped character",
            At::BadUnicode => "Bad Unicode escape",
            At::NonWhitespaceAfter => "Unexpected non-whitespace character after JSON",
            At::UnexpectedNumber => "Unexpected number",
            At::UnexpectedString => "Unexpected string",
            At::UnterminatedString => "Unterminated string",
        }
    }
}

/// Characters of context V8 shows on each side of an unexpected token.
const CONTEXT: usize = 10;

fn lossy(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

/// 1-based line and column of `pos`: \r\n counts as one break.
fn line_column(s: &[u16], pos: usize) -> (usize, usize) {
    let (mut line, mut last_break, mut i) = (1, 0, 0);
    while i < pos {
        if s[i] == 13 && i + 1 < pos && s[i + 1] == 10 {
            i += 1;
        }
        if s[i] == 10 || s[i] == 13 {
            line += 1;
            last_break = i + 1;
        }
        i += 1;
    }
    (line, 1 + i - last_break)
}

pub fn at(s: &[u16], kind: At, pos: usize) -> JsError {
    let (line, col) = line_column(s, pos);
    let place = if matches!(kind, At::NonWhitespaceAfter) {
        ""
    } else {
        " in JSON"
    };
    JsError::syntax_error(format!(
        "{}{place} at position {pos} (line {line} column {col})",
        kind.text()
    ))
}

/// The text for a token that cannot start or continue a value at `pos`.
pub fn unexpected(s: &[u16], pos: usize) -> JsError {
    if pos >= s.len() {
        return JsError::syntax_error("Unexpected end of JSON input");
    }
    // V8 names the token by the character at the error: a digit or minus is a number, a quote a string.
    match s[pos] {
        0x2d | 0x30..=0x39 => return at(s, At::UnexpectedNumber, pos),
        0x22 => return at(s, At::UnexpectedString, pos),
        _ => {}
    }
    let src = lossy(s);
    if ["[object Object]", "NaN", "Infinity", "undefined"].contains(&src.as_str()) {
        return JsError::syntax_error(format!("\"{src}\" is not valid JSON"));
    }
    let token = lossy(&s[pos..=pos]);
    let n = s.len();
    let (open, from, to, close) = if n < 2 * CONTEXT + 1 {
        ("", 0, n, "")
    } else if pos < CONTEXT {
        ("", 0, pos + CONTEXT, "...")
    } else if pos < n - CONTEXT {
        ("...", pos - CONTEXT, pos + CONTEXT, "...")
    } else {
        ("...", pos - CONTEXT, n, "")
    };
    JsError::syntax_error(format!(
        "Unexpected token '{token}', {open}\"{}\"{close} is not valid JSON",
        lossy(&s[from..to])
    ))
}
