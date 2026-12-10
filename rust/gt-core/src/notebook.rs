//! notebook.ts: code-cell sources of a Python Jupyter notebook.

use crate::json_masked::{self, Masked};
use crate::s16::{self, U, u};
use serde_json::Value;

/// NOTEBOOK_MAX_BYTES: the size above which a notebook file is not read.
pub const NOTEBOOK_MAX_BYTES: u64 = 5_000_000;

fn text_of(m: &Masked, v: Option<&Value>) -> U {
    match v {
        Some(Value::String(s)) => m.units(s),
        Some(Value::Array(parts)) if parts.iter().all(Value::is_string) => parts
            .iter()
            .filter_map(Value::as_str)
            .flat_map(|s| m.units(s))
            .collect(),
        _ => U::new(),
    }
}

/// Borrows the values: a clone would recurse as deep as the document.
fn kernel_language(metadata: Option<&Value>) -> Option<String> {
    let meta = metadata?.as_object()?;
    let pick = |section: &str, key: &str| {
        meta.get(section)
            .and_then(Value::as_object)
            .and_then(|o| o.get(key))
    };
    [
        pick("kernelspec", "language"),
        pick("language_info", "name"),
    ]
    .into_iter()
    .flatten()
    .find_map(|c| {
        c.as_str()
            .filter(|s| !s.is_empty())
            .map(|s| s16::string(&s16::lower(&u(s))))
    })
}

/// parseNotebook: the code cells' sources as UTF-16 (a lone surrogate stays), or None for null.
pub fn parse_notebook(raw: &str) -> Option<Vec<U>> {
    let masked = json_masked::parse(raw)?;
    let Value::Object(book) = &*masked.value else {
        return None;
    };
    if kernel_language(book.get("metadata")).is_some_and(|l| !l.starts_with("python")) {
        return None;
    }
    let cells: Vec<&Value> = match (book.get("cells"), book.get("worksheets")) {
        (Some(Value::Array(c)), _) => c.iter().collect(),
        (_, Some(Value::Array(sheets))) => sheets
            .iter()
            .filter_map(|s| s.get("cells").and_then(Value::as_array))
            .flatten()
            .collect(),
        _ => return None,
    };
    Some(
        cells
            .into_iter()
            .filter_map(Value::as_object)
            .filter(|c| c.get("cell_type").and_then(Value::as_str) == Some("code"))
            .map(|c| {
                let source = c
                    .get("source")
                    .filter(|v| !v.is_null())
                    .or_else(|| c.get("input"));
                text_of(&masked, source)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(r: Option<Vec<U>>) -> Option<Vec<String>> {
        r.map(|v| v.iter().map(|c| s16::string(c)).collect())
    }

    #[test]
    fn code_cells_of_python_notebooks_only() {
        let nb = r#"{"cells":[{"cell_type":"code","source":["a=1\n","b"]},{"cell_type":"markdown","source":"x"}]}"#;
        assert_eq!(strs(parse_notebook(nb)), Some(vec!["a=1\nb".to_owned()]));
        assert_eq!(
            parse_notebook(r#"{"metadata":{"kernelspec":{"language":"R"}},"cells":[]}"#),
            None
        );
        assert_eq!(parse_notebook("[]"), None);
    }

    #[test]
    fn js_json_edge_cases_parse() {
        let lone = r#"{"cells":[{"cell_type":"code","source":"x=\ud83d","n":1e999}]}"#;
        assert_eq!(parse_notebook(lone), Some(vec![vec![0x78, 0x3D, 0xD83D]]));
        let deep = format!(
            r#"{{"cells":[{{"cell_type":"code","source":"a","x":{}0{}}}]}}"#,
            "[".repeat(5000),
            "]".repeat(5000)
        );
        assert_eq!(strs(parse_notebook(&deep)), Some(vec!["a".to_owned()]));
    }

    #[test]
    fn a_deeply_nested_language_does_not_overflow_a_small_stack() {
        let doc = format!(
            r#"{{"metadata":{{"kernelspec":{{"language":{}0{}}}}},"cells":[]}}"#,
            "[".repeat(200_000),
            "]".repeat(200_000)
        );
        let run = std::thread::Builder::new()
            .stack_size(2 << 20)
            .spawn(move || parse_notebook(&doc))
            .unwrap();
        assert_eq!(run.join().unwrap(), Some(vec![]));
    }
}
