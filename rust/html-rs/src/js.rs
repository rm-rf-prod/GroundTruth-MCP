//! JS values that JSON cannot express, and the JSON transport of the bindings.

#![forbid(unsafe_code)]

const MARKER_KEYS: [&str; 10] = [
    "$undefined",
    "$utf16",
    "$num",
    "$bigint",
    "$date",
    "$bytes",
    "$buffer",
    "$map",
    "$set",
    "$object",
];

fn is_marker_object(o: &serde_json::Map<String, serde_json::Value>) -> bool {
    o.len() == 1
        && o.keys()
            .next()
            .is_some_and(|k| MARKER_KEYS.contains(&k.as_str()))
}

fn parse_json_value(text: &str) -> Result<serde_json::Value, String> {
    let mut de = serde_json::Deserializer::from_str(text);
    de.disable_recursion_limit();
    let value = <serde_json::Value as serde::Deserialize>::deserialize(&mut de)
        .map_err(|e| format!("TypeError: {e}"))?;
    de.end().map_err(|e| format!("TypeError: {e}"))?;
    Ok(value)
}

fn unwrap_object_markers(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.into_iter().map(unwrap_object_markers).collect())
        }
        serde_json::Value::Object(mut o) => {
            if o.len() == 1
                && o.get("$object")
                    .and_then(serde_json::Value::as_object)
                    .is_some_and(is_marker_object)
                && let Some(serde_json::Value::Object(inner)) = o.remove("$object")
            {
                return serde_json::Value::Object(
                    inner
                        .into_iter()
                        .map(|(k, v)| (k, unwrap_object_markers(v)))
                        .collect(),
                );
            }
            serde_json::Value::Object(
                o.into_iter()
                    .map(|(k, v)| (k, unwrap_object_markers(v)))
                    .collect(),
            )
        }
        other => other,
    }
}

fn is_json_marker_key_token(key_token: &str) -> bool {
    if let Some(inner) = key_token
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        && !inner.contains('\\')
    {
        return MARKER_KEYS.contains(&inner);
    }
    serde_json::from_str::<String>(key_token)
        .ok()
        .is_some_and(|k| MARKER_KEYS.contains(&k.as_str()))
}

struct JsonMarkerEscaper<'a> {
    bytes: &'a [u8],
    pos: usize,
    /// Output offsets of the objects to wrap under `$object`, spliced in at the end.
    wraps: Vec<usize>,
}

impl<'a> JsonMarkerEscaper<'a> {
    fn skip_ws(&mut self) {
        while matches!(self.bytes.get(self.pos), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn scan_string(&mut self) -> &'a str {
        let start = self.pos;
        self.pos += 1;
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            if b == b'\\' {
                if self.pos < self.bytes.len() {
                    self.pos += 1;
                }
            } else if b == b'"' {
                break;
            }
        }
        std::str::from_utf8(&self.bytes[start..self.pos]).unwrap_or("")
    }

    fn write_escaped(&mut self, out: &mut String) {
        self.skip_ws();
        match self.bytes.get(self.pos) {
            Some(b'{') => self.write_object(out),
            Some(b'[') => self.write_array(out),
            Some(b'"') => out.push_str(self.scan_string()),
            Some(_) => {
                let start = self.pos;
                while let Some(&b) = self.bytes.get(self.pos) {
                    if matches!(b, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r') {
                        break;
                    }
                    self.pos += 1;
                }
                if let Ok(tok) = std::str::from_utf8(&self.bytes[start..self.pos]) {
                    out.push_str(tok);
                }
            }
            None => {}
        }
    }

    fn write_array(&mut self, out: &mut String) {
        self.pos += 1;
        out.push('[');
        let mut first = true;
        loop {
            self.skip_ws();
            if self.bytes.get(self.pos) == Some(&b']') {
                self.pos += 1;
                break;
            }
            if !first {
                out.push(',');
            }
            first = false;
            self.write_escaped(out);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                _ => break,
            }
        }
        out.push(']');
    }

    fn write_object(&mut self, out: &mut String) {
        self.pos += 1;
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            out.push_str("{}");
            return;
        }
        let obj_start = out.len();
        out.push('{');
        let mut entry_count = 0usize;
        let mut first_key: Option<&'a str> = None;
        loop {
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b'"') {
                break;
            }
            if entry_count > 0 {
                out.push(',');
            }
            let key = self.scan_string();
            if entry_count == 0 {
                first_key = Some(key);
            }
            entry_count += 1;
            out.push_str(key);
            out.push(':');
            self.skip_ws();
            if self.bytes.get(self.pos) == Some(&b':') {
                self.pos += 1;
            }
            self.write_escaped(out);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => break,
            }
        }
        out.push('}');
        if entry_count == 1 && first_key.is_some_and(is_json_marker_key_token) {
            self.wraps.push(obj_start);
            out.push('}');
        }
    }
}

fn escape_json_markers(text: &str) -> String {
    let mut escaper = JsonMarkerEscaper {
        bytes: text.as_bytes(),
        pos: 0,
        wraps: Vec::new(),
    };
    let mut out = String::with_capacity(text.len());
    escaper.write_escaped(&mut out);
    if escaper.wraps.is_empty() {
        return out;
    }
    escaper.wraps.sort_unstable();
    let prefix = "{\"$object\":";
    let mut wrapped = String::with_capacity(out.len() + escaper.wraps.len() * prefix.len());
    let mut done = 0;
    for at in escaper.wraps {
        wrapped.push_str(&out[done..at]);
        wrapped.push_str(prefix);
        done = at;
    }
    wrapped.push_str(&out[done..]);
    wrapped
}

/// Reads a structured argument sent by `index.cjs`.
pub fn from_json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, String> {
    if text == "{\"$undefined\":true}" {
        if let Ok(value) = serde_json::from_str::<T>(text) {
            return Ok(value);
        }
        return serde_json::from_str::<T>("null").map_err(|e| format!("TypeError: {e}"));
    }
    let mut de = serde_json::Deserializer::from_str(text);
    de.disable_recursion_limit();
    let value =
        <T as serde::Deserialize>::deserialize(&mut de).map_err(|e| format!("TypeError: {e}"))?;
    de.end().map_err(|e| format!("TypeError: {e}"))?;
    Ok(value)
}

/// Reads a typed structured argument sent by `index.cjs`, unwrapping `$object` marker escapes.
pub fn from_plain_json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, String> {
    if text == "{\"$undefined\":true}" {
        return serde_json::from_str::<T>("null").map_err(|e| format!("TypeError: {e}"));
    }
    if !text.contains("\"$object\"") {
        return from_json(text);
    }
    let value = unwrap_object_markers(parse_json_value(text)?);
    serde_json::from_value(value).map_err(|e| format!("TypeError: {e}"))
}

/// Writes a structured result for `index.cjs`.
pub fn to_json<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| e.to_string())
}

/// Writes a typed structured result for `index.cjs`, escaping marker-shaped objects under `$object`.
pub fn to_plain_json<T: serde::Serialize>(value: &T) -> Result<String, String> {
    let text = serde_json::to_string(value).map_err(|e| e.to_string())?;
    if !text.contains("\"$") && !text.contains("\\u0024") {
        return Ok(text);
    }
    Ok(escape_json_markers(&text))
}

pub use gt_core::js::{
    as_number, is_undefined, math_round, number, number_to_string, sort, string_units, undefined,
    utf16_string,
};
