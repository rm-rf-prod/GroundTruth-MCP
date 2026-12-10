//! The issue list of one parse: paths and zod's wording of what went wrong.

use serde_json::Value;

pub(super) enum Seg {
    Key(String),
    Index(usize),
}

pub(super) struct Issues(pub(super) Vec<(Vec<Seg>, String)>);

impl Issues {
    pub(super) fn add(&mut self, path: &[Seg], message: String) {
        let segs = path
            .iter()
            .map(|s| match s {
                Seg::Key(k) => Seg::Key(k.clone()),
                Seg::Index(i) => Seg::Index(*i),
            })
            .collect();
        self.0.push((segs, message));
    }

    pub(super) fn join(&self) -> String {
        let one = |(path, message): &(Vec<Seg>, String)| {
            if path.is_empty() {
                return message.clone();
            }
            let dotted: Vec<String> = path
                .iter()
                .map(|s| match s {
                    Seg::Key(k) => k.clone(),
                    Seg::Index(i) => i.to_string(),
                })
                .collect();
            format!("{}: {message}", dotted.join("."))
        };
        self.0.iter().map(one).collect::<Vec<_>>().join(", ")
    }
}

/// zod's name for the kind of a value in "received ...".
pub fn received(v: Option<&Value>) -> &'static str {
    match v {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    }
}
