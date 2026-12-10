//! The `version` of a package.json text. build.rs includes this file, so it imports nothing from the crate.

/// The top-level `version` of a package.json: a non-empty `x.y.z` core with an optional pre-release or build suffix.
pub fn version_of(package_json: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(package_json)
        .map_err(|e| format!("package.json is not valid JSON: {e}"))?;
    let version = value["version"]
        .as_str()
        .ok_or("package.json has no string \"version\" field")?;
    let core = version.split(['-', '+']).next().unwrap_or_default();
    let numeric = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if core.split('.').count() != 3 || !core.split('.').all(numeric) {
        return Err(format!("package.json version {version:?} is not x.y.z"));
    }
    Ok(version.to_string())
}

#[cfg(test)]
mod tests {
    use super::version_of;

    #[test]
    fn reads_the_top_level_version() {
        let text = r#"{"name": "x", "dependencies": {"version": "1.0.0"}, "version": "9.0.0"}"#;
        assert_eq!(version_of(text).as_deref(), Ok("9.0.0"));
        assert_eq!(
            version_of(r#"{"version": "10.2.3-beta.1"}"#).as_deref(),
            Ok("10.2.3-beta.1")
        );
    }

    #[test]
    fn refuses_a_missing_or_malformed_version() {
        for bad in [
            "{",
            "{}",
            r#"{"version": 9}"#,
            r#"{"version": ""}"#,
            r#"{"version": "9"}"#,
            r#"{"version": "9.0"}"#,
            r#"{"version": "a.b.c"}"#,
            r#"{"version": "1.2.3.4"}"#,
        ] {
            assert!(version_of(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn server_version_equals_package_json() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../package.json");
        let text = std::fs::read_to_string(path).expect("package.json is next to the rust folder");
        assert_eq!(version_of(&text).as_deref(), Ok(crate::SERVER_VERSION));
    }
}
