//! `src/services/intent/types.ts`: what the intent router returns.

use gt_core::js::number;
use serde_json::{Map, Value};

/// `IntentMatch`: the tool to call, its arguments in the order the original builds them, why, and how sure.
#[derive(Debug, Clone, PartialEq)]
pub struct IntentMatch {
    pub tool: String,
    pub args: Map<String, Value>,
    pub reason: String,
    pub confidence: f64,
}

impl IntentMatch {
    pub fn new(tool: &str, args: Map<String, Value>, reason: String, confidence: f64) -> Self {
        IntentMatch { tool: tool.to_string(), args, reason, confidence }
    }

    /// The object JS holds: `{ tool, args, reason, confidence }`.
    pub fn to_value(&self) -> Value {
        let mut out = Map::new();
        out.insert("tool".into(), Value::String(self.tool.clone()));
        out.insert("args".into(), Value::Object(self.args.clone()));
        out.insert("reason".into(), Value::String(self.reason.clone()));
        out.insert("confidence".into(), number(self.confidence));
        Value::Object(out)
    }
}
