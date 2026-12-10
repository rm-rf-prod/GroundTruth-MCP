//! The fixed hosts the fetchers talk to. The live values are the real ones; tests build their own that point
//! at a stub on 127.0.0.1.

use gt_net::constants::{GITHUB_API_URL, GITHUB_RAW_URL, NPM_REGISTRY_URL, PYPI_URL};

/// Base URLs without a trailing slash (the BCD one keeps its own).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hosts {
    pub github_raw: String,
    pub github_api: String,
    pub npm: String,
    pub pypi: String,
    pub devdocs: String,
    /// `BCD_API_BASE`, with its trailing slash.
    pub bcd: String,
}

impl Hosts {
    pub fn live() -> Hosts {
        Hosts {
            github_raw: GITHUB_RAW_URL.to_string(),
            github_api: GITHUB_API_URL.to_string(),
            npm: NPM_REGISTRY_URL.to_string(),
            pypi: PYPI_URL.to_string(),
            devdocs: "https://devdocs.io".to_string(),
            bcd: "https://bcd.developer.mozilla.org/bcd/api/v0/current/".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_live_hosts_are_the_ones_the_original_hard_codes() {
        let hosts = Hosts::live();
        assert_eq!(hosts.github_raw, "https://raw.githubusercontent.com");
        assert_eq!(hosts.github_api, "https://api.github.com");
        assert_eq!(hosts.npm, "https://registry.npmjs.org");
        assert_eq!(hosts.pypi, "https://pypi.org/pypi");
        assert!(hosts.bcd.ends_with("/current/"));
    }
}
