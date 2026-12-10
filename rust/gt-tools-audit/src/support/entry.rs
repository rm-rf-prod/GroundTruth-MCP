//! The registry entry fields the tools read (LibraryEntry in src/types.ts), borrowed from the registry's JSON.

use serde_json::Value;

#[derive(Clone, Copy)]
pub struct Entry {
    raw: &'static Value,
}

impl Entry {
    pub fn new(raw: &'static Value) -> Self {
        Entry { raw }
    }

    fn field(&self, key: &str) -> Option<&'static str> {
        self.raw[key].as_str()
    }

    pub fn id(&self) -> &'static str {
        self.field("id").unwrap_or_default()
    }

    pub fn name(&self) -> &'static str {
        self.field("name").unwrap_or_default()
    }

    pub fn docs_url(&self) -> &'static str {
        self.field("docsUrl").unwrap_or_default()
    }

    pub fn llms_txt_url(&self) -> Option<&'static str> {
        self.field("llmsTxtUrl")
    }

    pub fn llms_full_txt_url(&self) -> Option<&'static str> {
        self.field("llmsFullTxtUrl")
    }

    /// `entry.githubUrl` when it is truthy.
    pub fn github_url(&self) -> Option<&'static str> {
        self.field("githubUrl").filter(|u| !u.is_empty())
    }

    pub fn description(&self) -> &'static str {
        self.field("description").unwrap_or_default()
    }

    pub fn npm_package(&self) -> Option<&'static str> {
        self.field("npmPackage")
    }

    pub fn pypi_package(&self) -> Option<&'static str> {
        self.field("pypiPackage")
    }

    /// `entry.urlPatterns`.
    pub fn url_patterns(&self) -> Option<Vec<String>> {
        let list = self.raw["urlPatterns"].as_array()?;
        Some(
            list.iter()
                .filter_map(|p| p.as_str().map(str::to_owned))
                .collect(),
        )
    }
}
