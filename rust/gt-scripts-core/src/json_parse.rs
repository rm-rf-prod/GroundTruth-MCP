//! JSON.parse over UTF-16 text with V8's error messages. Numbers become f64 values, a duplicate
//! key keeps its first place, and a lone surrogate escape becomes U+FFFD (as gt-core's json_js).

use crate::error::JsError;
use crate::json_msg::{At, at, unexpected};
use crate::json_scan::Scan;
use serde_json::{Map, Value};

enum Frame {
    Arr(Vec<Value>),
    Obj(Map<String, Value>, String),
}

/// JSON.parse(text).
pub fn parse(text: &[u16]) -> Result<Value, JsError> {
    let mut p = Scan { s: text, i: 0 };
    let mut stack: Vec<Frame> = Vec::new();
    loop {
        let mut v = match p.peek() {
            Some(0x7b) => {
                p.i += 1;
                if p.peek() == Some(0x7d) {
                    p.i += 1;
                    Value::Object(Map::new())
                } else {
                    let key = p.key_colon(At::ExpectedPropNameOrRBrace)?;
                    stack.push(Frame::Obj(Map::new(), key));
                    continue;
                }
            }
            Some(0x5b) => {
                p.i += 1;
                if p.peek() == Some(0x5d) {
                    p.i += 1;
                    Value::Array(Vec::new())
                } else {
                    stack.push(Frame::Arr(Vec::new()));
                    continue;
                }
            }
            Some(0x22) => Value::String(p.string()?),
            Some(0x2d | 0x30..=0x39) => p.number()?,
            Some(0x74) => p.literal("true", Value::Bool(true))?,
            Some(0x66) => p.literal("false", Value::Bool(false))?,
            Some(0x6e) => p.literal("null", Value::Null)?,
            _ => return Err(unexpected(text, p.i)),
        };
        loop {
            match stack.pop() {
                None => {
                    if p.peek().is_some() {
                        return Err(at(text, At::NonWhitespaceAfter, p.i));
                    }
                    return Ok(v);
                }
                Some(Frame::Arr(mut a)) => {
                    a.push(v);
                    match p.peek() {
                        Some(0x2c) => {
                            p.i += 1;
                            stack.push(Frame::Arr(a));
                            break;
                        }
                        Some(0x5d) => {
                            p.i += 1;
                            v = Value::Array(a);
                        }
                        _ => return Err(at(text, At::ExpectedCommaOrRBrack, p.i)),
                    }
                }
                Some(Frame::Obj(mut m, key)) => {
                    m.insert(key, v);
                    match p.peek() {
                        Some(0x2c) => {
                            p.i += 1;
                            let key = p.key_colon(At::ExpectedDoubleQuotedName)?;
                            stack.push(Frame::Obj(m, key));
                            break;
                        }
                        Some(0x7d) => {
                            p.i += 1;
                            v = Value::Object(m);
                        }
                        _ => return Err(at(text, At::ExpectedCommaOrRBrace, p.i)),
                    }
                }
            }
        }
    }
}

/// JSON.parse of text given as a Rust string.
pub fn parse_str(text: &str) -> Result<Value, JsError> {
    parse(&text.encode_utf16().collect::<Vec<u16>>())
}
