//! What the endpoint is given: method, headers and the body as the HTTP layer read it (capped at 4 MiB).

use serde_json::Value;

use super::headers::Headers;

pub const MAX_BODY: usize = 4 * 1024 * 1024;

pub enum ReqBody {
    Bytes(Vec<u8>),
    TooLarge,
}

pub struct McpRequest {
    pub method: String,
    pub headers: Headers,
    pub body: ReqBody,
}

impl McpRequest {
    pub fn is_post(&self) -> bool {
        self.method.eq_ignore_ascii_case("POST")
    }
}

/// The body text as the SDK decodes it: lossy UTF-8, a leading byte order mark dropped.
pub fn body_text(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    text.strip_prefix('\u{feff}').unwrap_or(&text).to_string()
}

pub fn too_large_message() -> String {
    format!("Payload Too Large: Request body must not exceed {MAX_BODY} bytes")
}

/// `echoableRequestId`: the id of a single request body whose id is a string or a number, else null.
pub fn echoable_id(body: Option<&Value>) -> Value {
    let Some(Value::Object(o)) = body else {
        return Value::Null;
    };
    match (o.get("method"), o.get("id")) {
        (Some(Value::String(_)), Some(id @ (Value::String(_) | Value::Number(_)))) => id.clone(),
        _ => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn echoable() {
        assert_eq!(echoable_id(Some(&json!({"method": "x", "id": 4}))), json!(4));
        assert_eq!(echoable_id(Some(&json!({"method": "x", "id": "a"}))), json!("a"));
        assert_eq!(echoable_id(Some(&json!({"method": 5, "id": 4}))), Value::Null);
        assert_eq!(echoable_id(Some(&json!({"method": "x", "id": null}))), Value::Null);
        assert_eq!(echoable_id(Some(&json!([{"method": "x", "id": 1}]))), Value::Null);
        assert_eq!(echoable_id(None), Value::Null);
    }

    #[test]
    fn text_drops_bom() {
        assert_eq!(body_text(b"\xef\xbb\xbf{}"), "{}");
        assert_eq!(body_text(b"{}"), "{}");
    }
}
