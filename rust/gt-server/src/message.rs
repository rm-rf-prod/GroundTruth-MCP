//! JSON-RPC message shapes the SDK's stdio reader accepts (a strict union) and how a line becomes one.

use serde_json::{Map, Value};

pub enum Msg {
    Request { id: Value, method: String, params: Option<Value> },
    Notification { method: String, params: Option<Value> },
    Response,
}

pub enum Parsed {
    /// Blank or not JSON: the reader skips it without a word.
    Skip,
    /// JSON that is no message: the reader reports it and goes on.
    Invalid,
    Msg(Msg),
}

fn only_keys(o: &Map<String, Value>, allowed: &[&str]) -> bool {
    o.keys().all(|k| allowed.contains(&k.as_str()))
}

fn id_ok(v: &Value) -> bool {
    match v {
        Value::String(_) => true,
        Value::Number(n) => n.as_f64().is_some_and(|f| f.is_finite() && f.fract() == 0.0),
        _ => false,
    }
}

fn error_ok(v: &Value) -> bool {
    let Value::Object(o) = v else { return false };
    only_keys(o, &["code", "message", "data"])
        && o.get("code").and_then(Value::as_f64).is_some_and(|f| f.fract() == 0.0)
        && o.get("message").is_some_and(Value::is_string)
}

/// Classify a decoded line the way `JSONRPCMessageSchema` does.
pub fn classify(v: Value) -> Parsed {
    let Value::Object(mut o) = v else {
        return Parsed::Invalid;
    };
    if o.get("jsonrpc") != Some(&Value::String("2.0".into())) {
        return Parsed::Invalid;
    }
    o.remove("jsonrpc");
    let params_ok = o.get("params").is_none_or(Value::is_object);
    let has_method = matches!(o.get("method"), Some(Value::String(_)));
    if o.contains_key("method") {
        if !has_method || !params_ok {
            return Parsed::Invalid;
        }
        let method = match o.remove("method") {
            Some(Value::String(s)) => s,
            _ => return Parsed::Invalid,
        };
        let params = o.remove("params");
        return match o.remove("id") {
            Some(id) if id_ok(&id) && o.is_empty() => Parsed::Msg(Msg::Request { id, method, params }),
            None if o.is_empty() => Parsed::Msg(Msg::Notification { method, params }),
            _ => Parsed::Invalid,
        };
    }
    let has_id = o.get("id").is_some_and(id_ok);
    let ok_result = o.get("result").is_some_and(Value::is_object) && only_keys(&o, &["id", "result"]);
    let ok_error = o.get("error").is_some_and(error_ok) && only_keys(&o, &["id", "error"]);
    if has_id && (ok_result || ok_error) { Parsed::Msg(Msg::Response) } else { Parsed::Invalid }
}

/// One line of the read buffer, without its newline and a trailing carriage return.
pub fn parse_line(line: &[u8]) -> Parsed {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let text = String::from_utf8_lossy(line);
    match serde_json::from_str::<Value>(&text) {
        Ok(v) => classify(v),
        Err(_) => Parsed::Skip,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(s: &str) -> &'static str {
        match parse_line(s.as_bytes()) {
            Parsed::Skip => "skip",
            Parsed::Invalid => "invalid",
            Parsed::Msg(Msg::Request { .. }) => "request",
            Parsed::Msg(Msg::Notification { .. }) => "notification",
            Parsed::Msg(Msg::Response) => "response",
        }
    }

    #[test]
    fn shapes() {
        assert_eq!(kind(r#"{"jsonrpc":"2.0","id":1e3,"method":"ping"}"#), "request");
        assert_eq!(kind(r#"{"jsonrpc":"2.0","id":1.5,"method":"ping"}"#), "invalid");
        assert_eq!(kind(r#"{"jsonrpc":"2.0","method":"x","params":null}"#), "invalid");
        assert_eq!(kind(r#"{"jsonrpc":"2.0","id":1,"method":"x","extra":1}"#), "invalid");
        assert_eq!(kind(r#"{"jsonrpc":"2.0","id":9,"result":{}}"#), "response");
        assert_eq!(kind("   "), "skip");
        assert_eq!(kind("{not json"), "skip");
        assert_eq!(kind("[]"), "invalid");
    }
}
