//! The Rust port of `src/server/`: the help text. `handleCliFlags` stays in the original (bridge
//! --keep): it exits the process, so the binary runs it from gt-server and the app cases prove it.

#![forbid(unsafe_code)]

/// Port of `helpText` (`src/server/cli.ts:55`).
pub fn help_text() -> Result<String, String> {
    Ok(gt_meta::help_text())
}

#[cfg(test)]
mod tests {
    #[test]
    fn help_opens_with_the_name_and_version() {
        let text = super::help_text().unwrap_or_default();
        assert!(text.starts_with(&format!("GroundTruth v{}\n", gt_meta::SERVER_VERSION)));
        assert!(text.ends_with("runs as MCP server via stdio.\n"));
    }
}
