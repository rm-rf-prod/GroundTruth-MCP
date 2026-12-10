//! The original's MCP surface (tools, prompts, resources, server info), captured by tools/gen-golden.mjs and
//! embedded as data (ADR-011).

use std::sync::LazyLock;

use gt_net::constants::{SERVER_VERSION, default_token_limit, max_token_limit};
use serde_json::{Value, json};

/// Tools whose `tokens` default and maximum the original's schemas take from GT_TOKEN_LIMIT and GT_MAX_TOKEN_LIMIT.
const ENV_TOKEN_TOOLS: [&str; 6] = ["gt_get_docs", "gt_search", "gt_migration", "gt_best_practices", "gt_compat", "gt_changelog"];

static SURFACE: LazyLock<Value> = LazyLock::new(|| {
    // INFALLIBLE: data/surface.json is generated JSON, checked by tools/gen-golden.mjs --check.
    let mut surface = serde_json::from_str(include_str!("../data/surface.json")).expect("surface.json is valid");
    with_token_limits(&mut surface, default_token_limit(), max_token_limit());
    with_server_version(&mut surface, SERVER_VERSION);
    surface
});

/// The capture holds the version the original had then; the original reports the package.json version.
fn with_server_version(surface: &mut Value, version: &str) {
    surface["initialize"]["serverInfo"]["version"] = json!(version);
}

/// The capture holds the default settings; the original builds these bounds from the settings at startup.
fn with_token_limits(surface: &mut Value, default: f64, max: f64) {
    let Some(tools) = surface["tools/list"]["tools"].as_array_mut() else {
        return;
    };
    for tool in tools.iter_mut().filter(|t| ENV_TOKEN_TOOLS.contains(&t["name"].as_str().unwrap_or_default())) {
        let tokens = &mut tool["inputSchema"]["properties"]["tokens"];
        // Both settings are validated integers (int_env).
        tokens["default"] = json!(default as i64);
        tokens["maximum"] = json!(max as i64);
    }
}

pub fn surface() -> &'static Value {
    &SURFACE
}

/// The `tools` array of tools/list.
pub fn tools() -> &'static Vec<Value> {
    // INFALLIBLE: the captured surface always has these arrays.
    SURFACE["tools/list"]["tools"].as_array().expect("tools array")
}

pub fn prompts() -> &'static Vec<Value> {
    SURFACE["prompts/list"]["prompts"].as_array().expect("prompts array")
}

pub fn tool(name: &str) -> Option<&'static Value> {
    tools().iter().find(|t| t["name"] == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_info_carries_the_given_version() {
        let mut surface: Value = serde_json::from_str(include_str!("../data/surface.json")).unwrap();
        with_server_version(&mut surface, "9.8.7");
        assert_eq!(surface["initialize"]["serverInfo"]["version"], json!("9.8.7"));
        assert_eq!(surface["initialize"]["serverInfo"]["name"], json!("GroundTruth"));
        assert_eq!(super::surface()["initialize"]["serverInfo"]["version"], json!(SERVER_VERSION));
    }

    #[test]
    fn token_settings_reach_the_six_tools_only() {
        let mut surface: Value = serde_json::from_str(include_str!("../data/surface.json")).unwrap();
        with_token_limits(&mut surface, 2000.0, 9000.0);
        let mut patched = 0;
        for tool in surface["tools/list"]["tools"].as_array().unwrap() {
            let tokens = &tool["inputSchema"]["properties"]["tokens"];
            if ENV_TOKEN_TOOLS.contains(&tool["name"].as_str().unwrap()) {
                assert_eq!((&tokens["default"], &tokens["maximum"]), (&json!(2000), &json!(9000)), "{}", tool["name"]);
                patched += 1;
            } else if !tokens.is_null() {
                assert_ne!(tokens["maximum"], json!(9000), "{}", tool["name"]);
            }
        }
        assert_eq!(patched, 6);
    }
}
