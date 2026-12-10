//! scripts/update-version.mjs: sync SERVER_VERSION in src/constants.ts, and the version fields of
//! server.json, with the package.json version. Called by the `version` npm lifecycle hook.

use crate::env::{Env, Fail, Io, Res};
use crate::{fs_scan, jsjson, json_parse, jsrepl};
use gt_core::jsval;
use gt_core::s16::{self, u};
use serde_json::{Map, Value};

/// `obj.version = version`: an undefined version drops the key from the output.
fn set_version(obj: &mut Map<String, Value>, version: Option<&Value>) {
    match version {
        Some(v) => {
            obj.insert("version".into(), v.clone());
        }
        None => {
            obj.shift_remove("version");
        }
    }
}

/// The server.json block: any failure inside it, a TypeError included, means "skipping".
fn update_server_json(env: &Env, version: Option<&Value>) -> Option<()> {
    let text = fs_scan::read(&env.root, "server.json").ok()?;
    let mut json = json_parse::parse_str(&text).ok()?;
    if let Some(m) = jsjson::plain_object_mut(&mut json) {
        set_version(m, version);
        // `serverJson.packages || []`, then for-of: a truthy non-array is not iterable
        if m.get("packages").is_some_and(|p| jsval::truthy(Some(p))) {
            let Some(Value::Array(list)) = m.get_mut("packages") else {
                return None;
            };
            for pkg in list {
                let is_array = matches!(pkg, Value::Array(_));
                match jsjson::plain_object_mut(pkg) {
                    Some(p) => set_version(p, version),
                    None if is_array => {}
                    None => return None,
                }
            }
        }
    } else if !matches!(json, Value::Array(_)) {
        // assigning .version to a primitive throws in strict mode
        return None;
    }
    let out = jsjson::stringify(&json, Some(2)) + "\n";
    fs_scan::write(&env.root, "server.json", &out).ok()
}

pub fn run(env: &Env, io: &mut Io) -> Res<()> {
    let package = json_parse::parse_str(&fs_scan::read(&env.root, "package.json")?)?;
    if package.is_null() {
        return Err(Fail::Js(crate::stat_source::read_error("null", "version")));
    }
    let version = jsjson::plain_object(&package).and_then(|m| m.get("version"));
    let shown = s16::string(&jsval::template(version));
    let before = fs_scan::read(&env.root, "src/constants.ts")?;
    let repl = u(&format!("SERVER_VERSION = \"{shown}\""));
    let after = s16::string(&jsrepl::rep(
        &u(&before),
        r#"SERVER_VERSION = "[^"]+""#,
        "g",
        &repl,
    ));
    if after == before {
        io.error(
            "update-version: WARNING \u{2014} SERVER_VERSION pattern not found in constants.ts",
        );
        return Err(Fail::Exit(1));
    }
    fs_scan::write(&env.root, "src/constants.ts", &after)?;
    io.log(&format!("update-version: SERVER_VERSION \u{2192} {shown}"));
    if update_server_json(env, version).is_some() {
        io.log(&format!("update-version: server.json \u{2192} {shown}"));
    } else {
        io.log("update-version: server.json not found, skipping");
    }
    Ok(())
}

#[cfg(test)]
#[path = "update_version_tests.rs"]
mod tests;
