//! The JSON manifests: package.json, composer.json, deno.json and the Gemfile.

use super::text::{before, cap_truthy, last_segment, lines, starts};
use gt_core::json_masked::{Masked, parse};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use serde_json::Value;
use std::sync::LazyLock;

static LINE_COMMENT: LazyLock<Rx> = LazyLock::new(|| fixed(r"//[^\n]*", ""));
static GEM: LazyLock<Rx> = LazyLock::new(|| fixed(r#"^gem\s+['"]([^'"]+)['"]"#, ""));

/// A JS array index key: "0", or digits without a leading zero below 2^32 - 1.
fn is_index(k: &str) -> bool {
    let digits = !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit());
    digits && (k == "0" || !k.starts_with('0')) && k.parse::<u32>().is_ok_and(|n| n < u32::MAX)
}

/// Object.keys(v ?? {}): index-like keys first, ascending, then insertion order.
fn keys_of(m: &Masked, v: Option<&Value>) -> Vec<U> {
    match v {
        Some(Value::Object(o)) => {
            let mut idx: Vec<&String> = o.keys().filter(|k| is_index(k)).collect();
            idx.sort_by_key(|k| k.parse::<u32>().unwrap_or(0));
            let rest = o.keys().filter(|k| !is_index(k));
            idx.into_iter().chain(rest).map(|k| m.units(k)).collect()
        }
        Some(Value::Array(a)) => (0..a.len()).map(|i| u(&i.to_string())).collect(),
        Some(Value::String(s)) => (0..m.units(s).len()).map(|i| u(&i.to_string())).collect(),
        _ => vec![],
    }
}

/// JSON.parse(content) when it is an object; anything else reads no property.
fn parse_object(content: &str) -> Option<Masked> {
    parse(content).filter(|m| m.value.is_object())
}

fn field<'a>(m: &'a Masked, key: &str) -> Option<&'a Value> {
    m.value.get(key)
}

pub fn package_json(content: &str) -> Vec<U> {
    let Some(m) = parse_object(content) else {
        return vec![];
    };
    [
        keys_of(&m, field(&m, "dependencies")),
        keys_of(&m, field(&m, "devDependencies")),
    ]
    .concat()
}

pub fn composer_json(content: &str) -> Vec<U> {
    let Some(m) = parse_object(content) else {
        return vec![];
    };
    [
        keys_of(&m, field(&m, "require")),
        keys_of(&m, field(&m, "require-dev")),
    ]
    .concat()
    .into_iter()
    .filter(|p| *p != u("php") && !starts(p, "php-") && !starts(p, "ext-"))
    .map(|p| last_segment(&p))
    .collect()
}

pub fn deno_json(content: &str) -> Vec<U> {
    let stripped = s16::string(&LINE_COMMENT.replace_all_lit(&u(content), &[]));
    let Some(m) = parse_object(&stripped) else {
        return vec![];
    };
    keys_of(&m, field(&m, "imports"))
        .into_iter()
        .map(|k| {
            let name = if starts(&k, "npm:") { &k[4..] } else { &k[..] };
            before(name, |c| c == 64).to_vec()
        })
        .filter(|k| !k.is_empty())
        .collect()
}

pub fn gemfile(content: &[u16]) -> Vec<U> {
    lines(content)
        .into_iter()
        .filter_map(|l| cap_truthy(&GEM, s16::trim(l)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: Vec<U>) -> Vec<String> {
        v.iter().map(|x| s16::string(x)).collect()
    }

    #[test]
    fn keys_follow_js_object_order() {
        let got = package_json(
            r#"{"dependencies":{"b":1,"2":1,"a":1,"1":1,"b":2},"devDependencies":"ab"}"#,
        );
        assert_eq!(s(got), ["1", "2", "b", "a", "0", "1"]);
        assert!(package_json("null").is_empty() && package_json("{").is_empty());
    }

    #[test]
    fn composer_and_deno_names() {
        let c = r#"{"require":{"php":"8","ext-x":1,"a/b/c":1,"php-x":1},"require-dev":{"d/e":1}}"#;
        assert_eq!(s(composer_json(c)), ["c", "e"]);
        let d = "{\n// c\n\"imports\":{\"npm:chalk@5\":\"x\",\"@std/p\":\"y\",\"npm:\":\"z\"}}";
        assert_eq!(s(deno_json(d)), ["chalk"]);
    }

    #[test]
    fn lone_surrogate_key_is_kept() {
        assert_eq!(
            package_json(r#"{"dependencies":{"a\ud83d":1}}"#),
            vec![vec![0x61, 0xD83D]]
        );
    }

    #[test]
    fn gemfile_lines() {
        assert_eq!(
            s(gemfile(&u("gem 'a'\n  gem \"b\", '1'\ngem 'c\ngemx 'e'\n"))),
            ["a", "b"]
        );
    }
}
