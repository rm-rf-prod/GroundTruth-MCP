//! The BCD support table of `src/services/mdn-bcd.ts` (`renderBcdTable`).

use super::fetch_json;
use crate::hosts::Hosts;
use crate::js_uri::encode_uri_component;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_net::logger::{LogEntry, log};
use serde_json::Value;
use std::sync::LazyLock;

mod support;

use support::{find_compat_node, format_support};

const BROWSER_LABELS: [(&str, &str); 11] = [
    ("chrome", "Chrome"),
    ("edge", "Edge"),
    ("firefox", "Firefox"),
    ("safari", "Safari"),
    ("chrome_android", "Chrome Android"),
    ("firefox_android", "Firefox Android"),
    ("safari_ios", "Safari iOS"),
    ("samsunginternet_android", "Samsung Internet"),
    ("nodejs", "Node.js"),
    ("deno", "Deno"),
    ("bun", "Bun"),
];

static BCD_PATH: LazyLock<Rx> = LazyLock::new(|| fixed(r"^[a-zA-Z0-9_.@-]+$", ""));

fn select_rows(environments: Option<&[String]>) -> Vec<(&'static str, &'static str)> {
    let Some(environments) = environments.filter(|e| !e.is_empty()) else {
        return BROWSER_LABELS.to_vec();
    };
    let wanted: Vec<String> = environments
        .iter()
        .map(|e| s16::string(&s16::lower(&u(e))))
        .collect();
    let filtered: Vec<_> = BROWSER_LABELS
        .iter()
        .filter(|(key, label)| {
            wanted
                .iter()
                .any(|w| key.contains(w.as_str()) || label.to_lowercase().contains(w.as_str()))
        })
        .copied()
        .collect();
    if filtered.is_empty() {
        BROWSER_LABELS.to_vec()
    } else {
        filtered
    }
}

/// `renderBcdTable` against the BCD API at `hosts.bcd`.
pub async fn render_bcd_table_at(
    hosts: &Hosts,
    bcd_path: &str,
    environments: Option<&[String]>,
) -> Option<String> {
    if !BCD_PATH.test(&u(bcd_path)) {
        return None;
    }
    match table(hosts, bcd_path, environments).await {
        Ok(rendered) => rendered,
        Err(error) => {
            log(LogEntry::debug("mdn-bcd.table_failed")
                .field("path", bcd_path)
                .field("error", error));
            None
        }
    }
}

async fn table(
    hosts: &Hosts,
    bcd_path: &str,
    environments: Option<&[String]>,
) -> Result<Option<String>, String> {
    let raw = fetch_json(&format!(
        "{}{}.json",
        hosts.bcd,
        encode_uri_component(bcd_path)
    ))
    .await?;
    let Some(compat) = find_compat_node(&raw) else {
        return Ok(None);
    };
    let Some(Value::Object(support)) = compat.get("support") else {
        return Ok(None);
    };
    let mut rows = Vec::new();
    for (key, label) in select_rows(environments) {
        if let Some(entry) = support.get(key) {
            rows.push(format!("| {label} | {} |", format_support(entry)?));
        }
    }
    if rows.is_empty() {
        return Ok(None);
    }
    let status = compat.get("status");
    let flag =
        |key: &str, wanted: bool| status.and_then(|s| s.get(key)) == Some(&Value::Bool(wanted));
    let mut flags = Vec::new();
    if flag("deprecated", true) {
        flags.push("DEPRECATED");
    }
    if flag("experimental", true) {
        flags.push("experimental");
    }
    if flag("standard_track", false) {
        flags.push("non-standard");
    }
    let suffix = if flags.is_empty() {
        String::new()
    } else {
        format!(" \u{2014} {}", flags.join(", "))
    };
    let mut lines = vec![format!("### Support: `{bcd_path}`{suffix}"), String::new()];
    lines.extend([
        "| Environment | Version added |".to_string(),
        "| --- | --- |".to_string(),
    ]);
    lines.extend(rows);
    Ok(Some(lines.join("\n")))
}
