//! Reading the inputs of the module cases and writing their answers.

use serde_json::{Value, json};

pub fn answer(r: Result<Value, String>) -> Value {
    match r {
        Ok(v) => v,
        Err(_) => json!({ "error": "throws" }),
    }
}
