//! The Rust port of `src/utils/deps/`: thin wrappers over `port/*.rs`. After changing a
//! signature, run `rust-anything refresh`.

#![forbid(unsafe_code)]

mod detect;
mod json;
mod native;
mod notebook;
mod python;
mod text;

use gt_core::s16::{self, U, u};
use serde_json::Value;

fn strings(deps: Vec<U>) -> Vec<String> {
    deps.iter().map(|d| s16::string(d)).collect()
}

fn values(deps: Vec<U>) -> Value {
    Value::Array(deps.iter().map(|d| s16::out(d)).collect())
}

/// Port of `detectDependencies` (`src/utils/deps/manifest.ts:79`).
pub async fn detect_dependencies(project_path: String) -> Result<Vec<Value>, String> {
    tokio::task::spawn_blocking(move || detect::detect(&project_path))
        .await
        .map_err(|e| e.to_string())
}

/// Port of `parsePackageJson` (`src/utils/deps/parsers-js.ts:3`).
pub fn parse_package_json(content: String) -> Result<Value, String> {
    Ok(values(json::package_json(&content)))
}

/// Port of `parseComposerJson` (`src/utils/deps/parsers-js.ts:15`).
pub fn parse_composer_json(content: String) -> Result<Value, String> {
    Ok(values(json::composer_json(&content)))
}

/// Port of `parseDenoJson` (`src/utils/deps/parsers-js.ts:30`).
pub fn parse_deno_json(content: String) -> Result<Value, String> {
    Ok(values(json::deno_json(&content)))
}

/// Port of `parseGemfile` (`src/utils/deps/parsers-js.ts:41`).
pub fn parse_gemfile(content: String) -> Result<Vec<String>, String> {
    Ok(strings(json::gemfile(&u(&content))))
}

/// Port of `parseCargoToml` (`src/utils/deps/parsers-native.ts:3`).
pub fn parse_cargo_toml(content: String) -> Result<Vec<String>, String> {
    Ok(strings(native::cargo_toml(&u(&content))))
}

/// Port of `parseGoMod` (`src/utils/deps/parsers-native.ts:15`).
pub fn parse_go_mod(content: String) -> Result<Vec<String>, String> {
    Ok(strings(native::go_mod(&u(&content))))
}

/// Port of `parsePomXml` (`src/utils/deps/parsers-native.ts:36`).
pub fn parse_pom_xml(content: String) -> Result<Vec<String>, String> {
    Ok(strings(native::pom_xml(&u(&content))))
}

/// Port of `parseGradle` (`src/utils/deps/parsers-native.ts:46`).
pub fn parse_gradle(content: String) -> Result<Vec<String>, String> {
    Ok(strings(native::gradle(&u(&content))))
}

/// Port of `parsePubspec` (`src/utils/deps/parsers-native.ts:58`).
pub fn parse_pubspec(content: String) -> Result<Vec<String>, String> {
    Ok(strings(native::pubspec(&u(&content))))
}

/// Port of `parseNotebookDependencies` (`src/utils/deps/parsers-notebook.ts:46`).
pub fn parse_notebook_dependencies(cells: Vec<String>) -> Result<Vec<String>, String> {
    let cells: Vec<U> = cells.iter().map(|c| u(c)).collect();
    Ok(strings(notebook::dependencies(&cells)))
}

/// Port of `parseRequirementsTxt` (`src/utils/deps/parsers-python.ts:9`).
pub fn parse_requirements_txt(content: String) -> Result<Vec<String>, String> {
    Ok(strings(python::requirements_txt(&u(&content))))
}

/// Port of `parsePyproject` (`src/utils/deps/parsers-python.ts:38`).
pub fn parse_pyproject(content: String) -> Result<Vec<String>, String> {
    Ok(strings(python::pyproject(&u(&content))))
}
