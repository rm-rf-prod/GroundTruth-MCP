//! The Rust port of `src/utils/snippets/`. The code lives in `gt-snippets` (ADR-014) so that plain
//! crates and the app can link it without a second copy of these bindings.

#![forbid(unsafe_code)]

pub use gt_snippets::port::*;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DOC: &str = "# Setup\n\nInstall the package first. Then call it.\n\n```ts\nimport { a } from \"lib\";\na();\n```\n";

    #[test]
    fn extracts_ranks_and_renders() {
        assert_eq!(normalize_language(" TSX ".into()).unwrap(), "typescript");
        let got = extract_snippets(DOC.into(), "lib".into(), "u".into(), None).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0]["title"], "Setup");
        assert_eq!(got[0]["language"], "typescript");
        assert_eq!(
            got[0]["description"],
            "Install the package first. Then call it."
        );
        let ranked =
            rank_snippets(json!(got), "import setup".into(), Some("ts".into()), None).unwrap();
        assert!(ranked[0]["score"].as_f64().unwrap() > 0.0);
        assert!(
            render_snippets(json!(ranked))
                .unwrap()
                .starts_with("Found 1 snippet.\n\n### Setup")
        );
        assert_eq!(
            rank_snippets(json!(1), "x".into(), Some("a".into()), None).unwrap_err(),
            "TypeError: snippets.filter is not a function"
        );
        assert!(
            render_snippets(json!([]))
                .unwrap()
                .starts_with("No matching snippets")
        );
    }

    #[test]
    fn languages_normalize_and_snippets_render() {
        assert_eq!(normalize_language("PY".into()).unwrap(), "python");
        assert_eq!(normalize_language("shell".into()).unwrap(), "bash");
        assert_eq!(normalize_language("".into()).unwrap(), "text");
        let one = json!([{"title": "T", "language": "bash", "code": "npm i x", "description": "Install.", "sourceUrl": "https://s", "score": 1}]);
        let out = render_snippets(one).unwrap();
        assert_eq!(
            out,
            "Found 1 snippet.\n\n### T\nInstall.\nLanguage: `bash`\n\n```bash\nnpm i x\n```\nSource: undefined\n"
        );
        assert!(out.contains("Source: undefined"));
    }
}

#[cfg(test)]
#[path = "rank_tests.rs"]
mod rank_tests;

#[cfg(test)]
#[path = "text_tests.rs"]
mod text_tests;
