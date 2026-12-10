//! scripts/update-version.mjs.

use crate::harness::Pair;

const CONSTANTS: &str =
    "export const SERVER_VERSION = \"1.0.0\";\nconst b = SERVER_VERSION = \"0.1\";\n";

fn go(pkg: &str, constants: &str, server: Option<&str>) -> String {
    let mut files = vec![("package.json", pkg), ("src/constants.ts", constants)];
    if let Some(s) = server {
        files.push(("server.json", s));
    }
    let pair = Pair::new(&files);
    let (a, _) = pair.run("update-version", &[], &[]);
    a.stdout
}

#[test]
fn constants_and_server_json_follow_the_package_version() {
    let server = "{\"name\":\"x\",\"version\":\"0.0.1\",\"packages\":[{\"version\":\"0.0.1\",\"n\":1},{}],\"z\":[1,{\"a\":2}],\"1\":1}";
    let out = go("{\"version\": \"2.5.0\"}", CONSTANTS, Some(server));
    assert_eq!(
        out,
        "update-version: SERVER_VERSION \u{2192} 2.5.0\nupdate-version: server.json \u{2192} 2.5.0\n"
    );
}

#[test]
fn server_json_trouble_is_swallowed() {
    let pkg = "{\"version\": \"3.0.0\"}";
    for server in [
        None,
        Some("{"),
        Some(""),
        Some("null"),
        Some("[]"),
        Some("5"),
        Some("\"s\""),
        Some("{\"packages\": 5}"),
        Some("{\"packages\": [null]}"),
        Some("{\"packages\": [5]}"),
        Some("{\"packages\": \"ab\"}"),
        Some("{\"packages\": [[]]}"),
        Some("{\"packages\": null}"),
        Some("{\"packages\": false}"),
        Some("-0"),
        Some("1e400"),
        Some("-1e400"),
        Some("{\"packages\": [-0]}"),
        Some("{\"packages\": [1e400, {}]}"),
        Some("{\"packages\": -0}"),
        Some("{\"packages\": 1e400}"),
        Some(
            "{\"version\": 1e21, \"big\": 1e400, \"s\": -0, \"f\": 1.50, \"n\": [-1e400, 1E2, 0.1e1]}",
        ),
    ] {
        go(pkg, CONSTANTS, server);
    }
}

#[test]
fn the_version_text_is_used_as_a_replacement() {
    for v in ["1.0.0$&x", "$$", "a$1b", "$'", "1.0.0-rc.1+b"] {
        go(
            &format!("{{\"version\": \"{v}\"}}"),
            CONSTANTS,
            Some("{\"packages\":[]}"),
        );
    }
    for v in [
        "1.5",
        "1e21",
        "1e400",
        "-0",
        "-1e400",
        "100000000000000000000",
        "0.000001",
        "1e-7",
        "123456789012345678901234567890",
        "true",
        "false",
    ] {
        go(&format!("{{\"version\": {v}}}"), CONSTANTS, Some("{}"));
    }
    go("{}", CONSTANTS, Some("{}"));
    go("{\"version\": 5}", CONSTANTS, Some("{}"));
    go("{\"version\": null}", CONSTANTS, None);
    go("{\"version\": {\"a\": 1}}", CONSTANTS, None);
    go("{\"version\": [1,2]}", CONSTANTS, None);
}

#[test]
fn a_constants_file_without_the_pattern_fails() {
    for constants in [
        "",
        "export const SERVER_VERSION = 1;\n",
        "SERVER_VERSION = \"\"\n",
    ] {
        Pair::once(
            &[
                ("package.json", "{\"version\": \"1.0.0\"}"),
                ("src/constants.ts", constants),
            ],
            "update-version",
            &[],
            &[],
        );
    }
    Pair::once(
        &[("package.json", "{\"version\": \"1.0.0\"}")],
        "update-version",
        &[],
        &[],
    );
    Pair::once(
        &[("src/constants.ts", CONSTANTS)],
        "update-version",
        &[],
        &[],
    );
    Pair::once(
        &[("package.json", "x"), ("src/constants.ts", CONSTANTS)],
        "update-version",
        &[],
        &[],
    );
}

#[test]
fn a_package_json_that_is_a_special_number_has_no_version() {
    for pkg in ["-0", "1e400", "-1e400", "{\"$num\": \"-0\"}"] {
        go(pkg, CONSTANTS, Some("{}"));
    }
}
