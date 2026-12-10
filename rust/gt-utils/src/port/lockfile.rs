//! lockfile.ts: the installed version of a package, read from the project's lockfiles.

use gt_core::jsval::truthy;
use gt_core::rx::{Rx, escape};
use gt_core::s16::{self, u};
use serde_json::{Value, json};

/// path.join(dir, file): segments normalized, "." kept for an empty result.
fn join(dir: &str, file: &str) -> String {
    let joined = if dir.is_empty() {
        file.to_owned()
    } else {
        format!("{dir}/{file}")
    };
    let absolute = joined.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in joined.split('/') {
        match seg {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if absolute => {}
            s => parts.push(s),
        }
    }
    let body = parts.join("/");
    match (absolute, body.is_empty()) {
        (true, _) => format!("/{body}"),
        (false, true) => ".".to_owned(),
        (false, false) => body,
    }
}

/// Larger lockfiles count as absent: the project is untrusted, and a lockfile that is a symlink to
/// /dev/zero or a FIFO must neither exhaust memory nor block (checked on the open handle).
const MAX_LOCKFILE_BYTES: u64 = 128 * 1024 * 1024;

fn read(dir: &str, file: &str) -> Option<String> {
    use std::io::Read;
    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NONBLOCK);
    }
    let f = opts.open(join(dir, file)).ok()?;
    if !f.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    f.take(MAX_LOCKFILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= MAX_LOCKFILE_BYTES).then(|| String::from_utf8_lossy(&bytes).into_owned())
}

/// raw.match(new RegExp(source, "m"))?.[1], when non-empty.
fn capture(raw: &str, source: &str) -> Option<String> {
    let text = u(raw);
    let m = Rx::try_new(source, "m").ok()?.find(&text, 0)?;
    let group = m.get(&text, 1).filter(|g| !g.is_empty())?;
    Some(s16::string(group))
}

fn package_lock(raw: &str, name: &str) -> Option<Value> {
    let lock = gt_core::json_js::parse(raw)?;
    if lock.is_null() {
        return None;
    }
    let entry = |section: &str, key: &str| {
        lock.get(section)
            .and_then(|s| s.get(key))
            .and_then(|e| e.get("version"))
            .filter(|v| !v.is_null())
    };
    let found = entry("packages", &format!("node_modules/{name}"))
        .or_else(|| entry("dependencies", name))?;
    truthy(Some(found)).then(|| found.clone())
}

/// detectVersionFromLockfile.
pub fn detect_version(project: &str, name: &str) -> Value {
    if let Some(v) = read(project, "package-lock.json").and_then(|raw| package_lock(&raw, name)) {
        return v;
    }
    let escaped = s16::string(&escape(&u(name)));
    let lookups: [(&str, String); 6] = [
        (
            "pnpm-lock.yaml",
            format!("(?:^|[\"',])\\s*/?{escaped}[@/]([\\d.]+)"),
        ),
        (
            "yarn.lock",
            format!("(?:^|[\"',])\\s*{escaped}@[^\"]*\"?[\\s\\S]*?\\n\\s+version\\s+\"([^\"]+)\""),
        ),
        (
            "Cargo.lock",
            format!("\\[\\[package\\]\\]\\nname = \"{escaped}\"\\nversion = \"([^\"]+)\""),
        ),
        (
            "poetry.lock",
            format!("\\[\\[package\\]\\]\\nname = \"{escaped}\"\\nversion = \"([^\"]+)\""),
        ),
        (
            "uv.lock",
            format!("\\[\\[package\\]\\]\\nname = \"{escaped}\"\\nversion = \"([^\"]+)\""),
        ),
        ("go.sum", format!("^{escaped}\\s+v([\\d.a-zA-Z-]+)")),
    ];
    for (file, pattern) in &lookups {
        if let Some(v) = read(project, file).and_then(|raw| capture(&raw, pattern)) {
            return json!(v);
        }
    }
    Value::Null
}

/// detectAllVersions: a Map of the names that resolved, in first-seen order.
pub fn detect_all(project: &str, names: &[String]) -> Value {
    let mut pairs: Vec<(String, Value)> = Vec::new();
    for name in names {
        let v = detect_version(project, name);
        if !truthy(Some(&v)) {
            continue;
        }
        match pairs.iter_mut().find(|(k, _)| k == name) {
            Some(slot) => slot.1 = v,
            None => pairs.push((name.clone(), v)),
        }
    }
    json!({ "$map": pairs.into_iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_and_reads_lockfiles() {
        assert_eq!(join("", "a.json"), "a.json");
        assert_eq!(join("/x/../y/", "a.json"), "/y/a.json");
        assert_eq!(join("../z", "a"), "../z/a");
        let dir = std::env::temp_dir().join("utils-rs-lock-test");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(
            dir.join("Cargo.lock"),
            "[[package]]\nname = \"serde\"\nversion = \"1.2.3\"\n",
        );
        let d = dir.to_string_lossy().into_owned();
        assert_eq!(detect_version(&d, "serde"), json!("1.2.3"));
        assert_eq!(detect_version(&d, "nope"), Value::Null);
        let lock = r#"{"packages":{"node_modules/a":{"version":"\ud83d1.0.0"},"node_modules/b":{"version":1e999}}}"#;
        std::fs::write(dir.join("package-lock.json"), lock).unwrap();
        assert_eq!(detect_version(&d, "a"), json!("\u{fffd}1.0.0"));
        assert_eq!(detect_version(&d, "b"), json!({"$num": "Infinity"}));
    }
}
