//! `src/services/mdn-bcd.ts`: MDN machine-readable compatibility data. Every MDN doc page serves
//! `{url}/index.json` with the page summary, Baseline status and the BCD query paths of its compat tables; the
//! BCD API returns per-browser `version_added` as JSON.

mod table;

use crate::hosts::Hosts;
use crate::url_join::is_host_or_subdomain;
use gt_net::http::body::discard_body;
use gt_net::http::request::fetch_with_timeout;
use gt_net::logger::{LogEntry, log};
use serde::Serialize;
use serde_json::Value;
use url::Url;

pub use table::render_bcd_table_at;

const FETCH_TIMEOUT_MS: f64 = 10_000.0;

/// The Baseline status of a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Baseline {
    pub level: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high_date: Option<String>,
}

/// `MdnDocMeta`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MdnDocMeta {
    pub title: String,
    pub summary: String,
    pub browser_compat: Vec<String>,
    pub baseline: Option<Baseline>,
    pub mdn_url: String,
}

/// `docIndexJsonUrl`: the index.json of an MDN doc page, `None` for any other host.
pub fn doc_index_json_url(doc_url: &str) -> Option<String> {
    let parsed = Url::parse(doc_url).ok()?;
    if !is_host_or_subdomain(parsed.as_str(), "mozilla.org") {
        return None;
    }
    let path = parsed.path().trim_end_matches('/');
    let origin = parsed.origin().ascii_serialization();
    Some(if path.ends_with("/index.json") {
        format!("{origin}{path}")
    } else {
        format!("{origin}{path}/index.json")
    })
}

/// `fetchJson`: the parsed body of an ok response, else an error with the original's message.
pub(crate) async fn fetch_json(url: &str) -> Result<Value, String> {
    let mut res = fetch_with_timeout(url, FETCH_TIMEOUT_MS, &[("Accept", "application/json")])
        .await
        .map_err(|e| e.message().to_string())?;
    if res.ok() {
        return res.json().await.map_err(|e| e.message().to_string());
    }
    discard_body(&mut res);
    Err(format!("HTTP {} for {url}", res.status))
}

fn string_field(doc: &Value, key: &str) -> Option<String> {
    doc.get(key).and_then(Value::as_str).map(str::to_string)
}

fn baseline_of(raw: &Value) -> Option<Baseline> {
    if !raw.is_object() && !raw.is_array() {
        return None;
    }
    let level = match raw.get("baseline").and_then(Value::as_str) {
        Some("high") => "high",
        Some("low") => "low",
        _ => "limited",
    };
    Some(Baseline {
        level: level.to_string(),
        low_date: string_field(raw, "baseline_low_date"),
        high_date: string_field(raw, "baseline_high_date"),
    })
}

/// `fetchMdnDocMeta`: the title, summary, compat paths and Baseline of an MDN page.
pub async fn fetch_mdn_doc_meta(doc_url: &str) -> Option<MdnDocMeta> {
    let json_url = doc_index_json_url(doc_url)?;
    fetch_mdn_doc_meta_from(&json_url, doc_url).await
}

/// `fetchMdnDocMeta` from a known index.json URL.
pub async fn fetch_mdn_doc_meta_from(json_url: &str, doc_url: &str) -> Option<MdnDocMeta> {
    match doc_meta(json_url, doc_url).await {
        Ok(meta) => meta,
        Err(error) => {
            log(LogEntry::debug("mdn-bcd.doc_meta_failed")
                .field("url", json_url)
                .field("error", error));
            None
        }
    }
}

async fn doc_meta(json_url: &str, doc_url: &str) -> Result<Option<MdnDocMeta>, String> {
    let raw = fetch_json(json_url).await?;
    if raw.is_null() {
        return Err("Cannot read properties of null (reading 'doc')".to_string());
    }
    let doc = match raw.get("doc") {
        Some(doc @ (Value::Object(_) | Value::Array(_))) => doc,
        _ => return Ok(None),
    };
    let browser_compat = match doc.get("browserCompat") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    };
    Ok(Some(MdnDocMeta {
        title: string_field(doc, "pageTitle").unwrap_or_default(),
        summary: string_field(doc, "summary").unwrap_or_default(),
        browser_compat,
        baseline: doc.get("baseline").and_then(baseline_of),
        mdn_url: doc_url.to_string(),
    }))
}

/// `renderBcdTable`: the support table of one BCD path, `None` for an unknown or unreachable one.
pub async fn render_bcd_table(bcd_path: &str, environments: Option<&[String]>) -> Option<String> {
    render_bcd_table_at(&Hosts::live(), bcd_path, environments).await
}

/// `formatBaseline`.
pub fn format_baseline(baseline: Option<&Baseline>) -> String {
    let Some(baseline) = baseline else {
        return String::new();
    };
    let since = |date: &Option<String>| match date.as_deref() {
        Some(date) if !date.is_empty() => format!(" since {date}"),
        _ => String::new(),
    };
    match baseline.level.as_str() {
        "high" => format!(
            "Baseline: Widely available{} (supported across all major browsers).",
            since(&baseline.high_date)
        ),
        "low" => format!(
            "Baseline: Newly available{} (recently reached cross-browser support).",
            since(&baseline.low_date)
        ),
        _ => {
            "Baseline: Limited availability (not yet supported in all major browsers).".to_string()
        }
    }
}
