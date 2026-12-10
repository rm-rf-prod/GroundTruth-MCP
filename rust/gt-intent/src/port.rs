//! The Rust port of `src/services/intent/`: thin wrappers over `port/*.rs`. After changing a
//! signature, run `rust-anything refresh`.

#![forbid(unsafe_code)]

mod noise;
mod resolve;
mod routing;
#[cfg(test)]
mod tests;
mod tokens;
mod topic;

use gt_core::s16::{self, U, u};

fn text(t: &U) -> String {
    s16::string(t)
}

/// Port of `removeNoise` (`src/services/intent/detect.ts:9`).
pub fn remove_noise(query: String) -> Result<String, String> {
    Ok(text(&noise::remove_noise(&query)))
}

/// Port of `stripNoise` (`src/services/intent/detect.ts:17`).
pub fn strip_noise(query: String) -> Result<String, String> {
    Ok(text(&noise::strip_noise(&query)))
}

/// Port of `isProjectLevelInvocation` (`src/services/intent/detect.ts:22`).
pub fn is_project_level_invocation(query: String) -> Result<bool, String> {
    Ok(noise::is_project_level(&query))
}

/// Port of `extractMigrationVersions` (`src/services/intent/detect.ts:29`).
pub fn extract_migration_versions(text: String) -> Result<serde_json::Value, String> {
    Ok(topic::migration_versions(&text))
}

/// Port of `extractTopic` (`src/services/intent/detect.ts:38`).
pub fn extract_topic(text: String) -> Result<Option<String>, String> {
    Ok(topic::topic(&text).map(|t| s16::string(&t)))
}

/// Port of `residualTopic` (`src/services/intent/detect.ts:62`).
pub fn residual_topic(raw: String, phrases: Vec<String>) -> Result<Option<String>, String> {
    Ok(topic::residual(&raw, &phrases).map(|t| s16::string(&t)))
}

/// Port of `tokenize` (`src/services/intent/library-detect.ts:34`).
pub fn tokenize(text: String) -> Result<Vec<String>, String> {
    Ok(tokens::tokenize(&u(&text))
        .iter()
        .map(|t| s16::string(t))
        .collect())
}

/// Port of `resolveName` (`src/services/intent/library-detect.ts:68`).
pub fn resolve_name(name: String) -> Result<Option<serde_json::Value>, String> {
    Ok(resolve::resolve_name(&name).cloned())
}

/// Port of `renderRoutingTable` (`src/services/intent/routing-table.ts:6`).
pub fn render_routing_table() -> Result<String, String> {
    Ok(routing::render())
}
