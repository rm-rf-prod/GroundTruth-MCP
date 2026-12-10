//! CallToolResult shapes of the tools.

use serde_json::{Value, json};

/// What the SDK answers when a handler throws: `createToolError(error.message)`.
pub fn error_result(message: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": message }], "isError": true })
}

/// The handler's answer, or the tool error its thrown error becomes.
pub fn finish(result: Result<Value, String>) -> Value {
    result.unwrap_or_else(|message| error_result(&message))
}
