use super::*;
use crate::stat_source::{JsStats, Stats};
use crate::testkit;
use gt_core::s16::string;
use serde_json::json;

fn stats() -> Stats {
    Stats {
        library_badge_size: 795,
        pattern_count: 107,
        category_count: 12,
        tool_count: 14,
        test_file_count: 267,
        test_count: json!(2060),
    }
}

#[test]
fn llms_claims_follow_the_stats() {
    let text = "Covers 700+ curated libraries and 12+ libraries.\n## Tools (13)\n107 code audit patterns across 9 categories\n1 tests across 2 files\nthe registry to 500 libraries\n";
    let got = string(&apply_llms_stats(&u(text), &stats()).expect("applies"));
    assert_eq!(
        got,
        "Covers 795+ curated libraries and 795+ libraries.\n## Tools (14)\n107 code audit patterns across 12 categories\n2060 tests across 267 files\nthe registry to 500 libraries\n"
    );
}

#[test]
fn dollar_signs_in_a_stat_expand_as_js_does() {
    let v = json!({"libraryBadgeSize": "$&", "toolCount": "$1", "patternCount": 1, "categoryCount": 2, "testCount": 3, "testFileCount": 4});
    let got = apply_llms_stats(&u("7+ libraries\n"), &JsStats(Some(&v))).expect("applies");
    assert_eq!(string(&got), "7+ libraries+ libraries\n");
}

#[test]
fn server_json_is_reserialized_and_checked() {
    let text =
        r#"{"name":"x","description":"700+ curated libraries, live","version":"1","packages":[]}"#;
    let got = apply_server_json_stats(&u(text), &stats()).expect("applies");
    assert_eq!(
        got,
        "{\n  \"name\": \"x\",\n  \"description\": \"795+ curated libraries, live\",\n  \"version\": \"1\",\n  \"packages\": []\n}\n"
    );
    let long = format!(r#"{{"description":"{}"}}"#, "x".repeat(101));
    let e = apply_server_json_stats(&u(&long), &stats()).expect_err("too long");
    assert_eq!(
        e.message,
        format!(
            "server.json description is 101 chars, max 100: {}",
            "x".repeat(101)
        )
    );
    assert_eq!(e.class, "Error");
}

#[test]
fn server_json_errors_read_like_v8() {
    let run = |t: &str, s: Option<&serde_json::Value>| {
        apply_server_json_stats(&u(t), &JsStats(s)).expect_err("fails")
    };
    let ok = json!({});
    assert_eq!(
        run("null", Some(&ok)).message,
        "Cannot read properties of null (reading 'description')"
    );
    assert_eq!(
        run("{}", Some(&ok)).message,
        "Cannot read properties of undefined (reading 'replace')"
    );
    assert_eq!(
        run("[]", Some(&ok)).message,
        "Cannot read properties of undefined (reading 'replace')"
    );
    assert_eq!(
        run(r#"{"description":null}"#, Some(&ok)).message,
        "Cannot read properties of null (reading 'replace')"
    );
    assert_eq!(
        run(r#"{"description":5}"#, Some(&ok)).message,
        "json.description.replace is not a function"
    );
    assert_eq!(
        run(r#"{"description":5}"#, None).message,
        "Cannot read properties of undefined (reading 'libraryBadgeSize')"
    );
    assert_eq!(
        run("{", Some(&ok)).message,
        "Expected property name or '}' in JSON at position 1 (line 1 column 2)"
    );
}

#[test]
fn package_json_only_touches_the_description_line() {
    let text = "{\n  \"name\": \"a\",\n  \"description\": \"MCP, 700+ libraries, more\",\n  \"x\": \"700+ libraries\"\n}\n";
    let got = string(&apply_package_json_stats(&u(text), &stats()).expect("applies"));
    assert_eq!(
        got,
        "{\n  \"name\": \"a\",\n  \"description\": \"MCP, 795+ libraries, more\",\n  \"x\": \"700+ libraries\"\n}\n"
    );
    // no description line: stats are never read, so a null stats is fine
    let none = apply_package_json_stats(&u("{}"), &JsStats(None)).expect("no read");
    assert_eq!(string(&none), "{}");
    let null = json!(null);
    let e = apply_package_json_stats(&u("{\n  \"description\": \"x\"\n}"), &JsStats(Some(&null)))
        .expect_err("reads stats");
    assert_eq!(
        e.message,
        "Cannot read properties of null (reading 'libraryBadgeSize')"
    );
}

#[test]
fn public_surfaces_are_rewritten_only_when_they_change() {
    let dir = testkit::tree(&[
        ("llms.txt", "## Tools (1)\n"),
        ("server.json", "{\"description\":\"1+ libraries\"}"),
        (
            "package.json",
            "{\n  \"description\": \"1+ libraries\"\n}\n",
        ),
    ]);
    update_public_surfaces(dir.path(), &stats()).expect("updates");
    assert_eq!(testkit::read(dir.path(), "llms.txt"), "## Tools (14)\n");
    assert_eq!(
        testkit::read(dir.path(), "server.json"),
        "{\n  \"description\": \"795+ libraries\"\n}\n"
    );
    assert_eq!(
        testkit::read(dir.path(), "package.json"),
        "{\n  \"description\": \"795+ libraries\"\n}\n"
    );
    let missing = testkit::tree(&[]);
    assert!(update_public_surfaces(missing.path(), &stats()).is_err());
}
