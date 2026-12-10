use super::*;
use crate::testkit::{self, capture};

fn run_in(dir: &tempfile::TempDir) -> (i32, String, String) {
    let env = testkit::env(dir.path(), None);
    capture(|io| crate::env::finish(io, |io| run(&env, io)))
}

const CONSTANTS: &str =
    "export const SERVER_VERSION = \"8.1.1\";\nexport const SERVER_VERSION = \"x\";\n";

#[test]
fn constants_and_server_json_follow_package_json() {
    let dir = testkit::tree(&[
        ("package.json", "{\"version\": \"9.0.0\"}"),
        ("src/constants.ts", CONSTANTS),
        (
            "server.json",
            "{\"version\":\"1\",\"packages\":[{\"version\":\"1\",\"name\":\"n\"},{}]}",
        ),
    ]);
    let (code, out, _) = run_in(&dir);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "update-version: SERVER_VERSION \u{2192} 9.0.0\nupdate-version: server.json \u{2192} 9.0.0\n"
    );
    assert_eq!(
        testkit::read(dir.path(), "src/constants.ts"),
        "export const SERVER_VERSION = \"9.0.0\";\nexport const SERVER_VERSION = \"9.0.0\";\n"
    );
    assert_eq!(
        testkit::read(dir.path(), "server.json"),
        "{\n  \"version\": \"9.0.0\",\n  \"packages\": [\n    {\n      \"version\": \"9.0.0\",\n      \"name\": \"n\"\n    },\n    {\n      \"version\": \"9.0.0\"\n    }\n  ]\n}\n"
    );
}

#[test]
fn an_unchanged_constants_file_fails() {
    let dir = testkit::tree(&[
        ("package.json", "{\"version\": \"8.1.1\"}"),
        (
            "src/constants.ts",
            "export const SERVER_VERSION = \"8.1.1\";\n",
        ),
    ]);
    let (code, out, err) = run_in(&dir);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(
        err,
        "update-version: WARNING \u{2014} SERVER_VERSION pattern not found in constants.ts\n"
    );
}

#[test]
fn a_bad_server_json_is_skipped() {
    for bad in [
        "{",
        "null",
        "5",
        "{\"packages\":5}",
        "{\"packages\":\"ab\"}",
        "{\"packages\":{}}",
        "{\"packages\":[null]}",
        "{\"packages\":[1]}",
    ] {
        let dir = testkit::tree(&[
            ("package.json", "{\"version\": \"9\"}"),
            ("src/constants.ts", CONSTANTS),
            ("server.json", bad),
        ]);
        let (code, out, _) = run_in(&dir);
        assert_eq!(code, 0, "{bad}");
        assert!(
            out.ends_with("update-version: server.json not found, skipping\n"),
            "{bad}: {out}"
        );
        assert_eq!(testkit::read(dir.path(), "server.json"), bad);
    }
    let none = testkit::tree(&[
        ("package.json", "{\"version\": \"9\"}"),
        ("src/constants.ts", CONSTANTS),
    ]);
    assert!(
        run_in(&none)
            .1
            .ends_with("server.json not found, skipping\n")
    );
}

#[test]
fn odd_server_json_shapes_that_node_accepts() {
    let dir = testkit::tree(&[
        ("package.json", "{\"version\": \"9\"}"),
        ("src/constants.ts", CONSTANTS),
        ("server.json", "{\"packages\":[[1],{\"a\":1}],\"x\":0}"),
    ]);
    assert_eq!(run_in(&dir).0, 0);
    assert_eq!(
        testkit::read(dir.path(), "server.json"),
        "{\n  \"packages\": [\n    [\n      1\n    ],\n    {\n      \"a\": 1,\n      \"version\": \"9\"\n    }\n  ],\n  \"x\": 0,\n  \"version\": \"9\"\n}\n"
    );
}

#[test]
fn a_missing_version_prints_undefined() {
    let dir = testkit::tree(&[
        ("package.json", "{}"),
        ("src/constants.ts", CONSTANTS),
        ("server.json", "{\"version\":\"1\"}"),
    ]);
    let (code, out, _) = run_in(&dir);
    assert_eq!(code, 0);
    assert!(out.starts_with("update-version: SERVER_VERSION \u{2192} undefined\n"));
    assert_eq!(testkit::read(dir.path(), "server.json"), "{}\n");
}

#[test]
fn unreadable_package_json_is_uncaught() {
    let dir = testkit::tree(&[]);
    let (code, _, err) = run_in(&dir);
    assert_eq!(code, 1);
    assert!(err.starts_with("Error: ENOENT"), "{err}");
}
