//! JSON-RPC lines the way the original's serializer writes them: a success is `{"result",jsonrpc,id}`, an error
//! `{jsonrpc,id,error}`, compact, one per line.

use gt_net::json_out::stringify;
use serde_json::{Map, Value, json};

pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;
pub const PARSE_ERROR: i64 = -32700;
pub const HEADER_MISMATCH: i64 = -32020;
pub const UNSUPPORTED_PROTOCOL_VERSION: i64 = -32022;

/// A JSON-RPC error: what the original's ProtocolError carries.
#[derive(Debug, Clone, PartialEq)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
    pub data: Option<Value>,
}

impl RpcError {
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        RpcError { code, message: message.into(), data: None }
    }
    pub fn with_data(mut self, data: Value) -> Self {
        self.data = Some(data);
        self
    }
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("code".into(), json!(self.code));
        m.insert("message".into(), Value::String(self.message.clone()));
        if let Some(d) = &self.data {
            m.insert("data".into(), d.clone());
        }
        Value::Object(m)
    }
}

pub fn success_line(id: &Value, result: Value) -> String {
    let mut m = Map::new();
    m.insert("result".into(), result);
    m.insert("jsonrpc".into(), json!("2.0"));
    m.insert("id".into(), id.clone());
    stringify(&Value::Object(m))
}

pub fn error_line(id: &Value, error: &RpcError) -> String {
    stringify(&json!({"jsonrpc": "2.0", "id": id, "error": error.to_value()}))
}

/// The error body the HTTP guards answer with (`id` is null there).
pub fn http_error_body(code: i64, message: &str) -> String {
    stringify(&json!({"jsonrpc": "2.0", "error": {"code": code, "message": message}, "id": null}))
}
