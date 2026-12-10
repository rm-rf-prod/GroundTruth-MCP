//! The data surface's parse guards: a source the patterns no longer match fails instead of drawing zeros.

mod common;

use common::{temp, write_tree};
use gt_images::data_surface::{load_audit, load_surface};
use serde_json::{Map, Value};

const ROW: &str = "  {\n    category: \"security\",\n    severity: \"high\",\n  },\n";
const SCAN: &str = "const SOURCE_EXT = new Set([\".ts\", \".js\"]);\n";
const TYPES: &str = "interface LibraryMatch {\n  source: \"registry\" | \"npm\";\n}\n";

fn tree(files: &[(&str, &str)]) -> Map<String, Value> {
    files
        .iter()
        .map(|(k, v)| ((*k).to_owned(), Value::from(*v)))
        .collect()
}

fn audit_err(tag: &str, patterns: &str, scan: &str) -> String {
    let t = temp(tag);
    write_tree(
        &t,
        &tree(&[
            ("src/sources/audit-patterns.ts", patterns),
            ("src/tools/audit-scan.ts", scan),
        ]),
    );
    load_audit(&t).expect_err("load_audit should fail")
}

#[test]
fn audit_rules_must_parse_with_a_severity() {
    let none = audit_err("no-rows", "export const A = [];\n", SCAN);
    assert_eq!(none, "audit parse mismatch: 0 rules, 0 with a severity");
    let bad = ROW.replace("high", "urgent");
    let urgent = audit_err("bad-sev", &bad, SCAN);
    assert_eq!(urgent, "audit parse mismatch: 1 rules, 0 with a severity");
}

#[test]
fn audit_needs_the_source_extensions() {
    let missing = audit_err("no-ext", ROW, "export {};\n");
    assert_eq!(missing, "audit-scan.ts: SOURCE_EXT not found");
    let t = temp("ext-ok");
    write_tree(
        &t,
        &tree(&[
            ("src/sources/audit-patterns.ts", ROW),
            ("src/tools/audit-scan.ts", SCAN),
        ]),
    );
    let ok = load_audit(&t).expect("valid sources parse");
    assert_eq!(ok["total"], 1);
    assert_eq!(ok["extensions"], serde_json::json!([".ts", ".js"]));
}

#[test]
fn surface_needs_the_library_sources_and_topics() {
    let t = temp("no-match");
    write_tree(&t, &tree(&[("src/types.ts", "export {};\n")]));
    let err = load_surface(&t).expect_err("no LibraryMatch");
    assert_eq!(err, "types.ts: LibraryMatch.source not found");
    let t = temp("no-topics");
    write_tree(
        &t,
        &tree(&[
            ("src/types.ts", TYPES),
            (
                "src/sources/topic-urls.ts",
                "export const TOPIC_URL_MAP = [];\n",
            ),
        ]),
    );
    let err = load_surface(&t).expect_err("empty topic map");
    assert_eq!(err, "topic map: nothing found in source");
}
