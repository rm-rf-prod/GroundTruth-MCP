//! Reading the inputs of the module cases and writing their answers.

use gt_tools_audit::support::entry::Entry;
use gt_tools_docs::docs_resolve::DocsTarget;
use gt_tools_docs::support::evidence_render::EvidenceSource;
use gt_utils::evidence_gate::EvidenceCheck;
use serde_json::{Map, Value, json};

pub fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_owned()
}

pub fn opt<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v[key].as_str()
}

pub fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

pub fn check(v: &Value) -> EvidenceCheck {
    EvidenceCheck {
        ok: v["ok"].as_bool().unwrap_or_default(),
        match_ratio: v["matchRatio"].as_f64().unwrap_or_default(),
        occurrences: usize::try_from(v["occurrences"].as_u64().unwrap_or_default())
            .unwrap_or_default(),
        matched_tokens: strings(&v["matchedTokens"]),
        missing_tokens: strings(&v["missingTokens"]),
        topic_in_heading: v["topicInHeading"].as_bool().unwrap_or_default(),
        topic_in_code: v["topicInCode"].as_bool().unwrap_or_default(),
    }
}

pub fn sources(v: &Value) -> Vec<EvidenceSource> {
    let list = v.as_array().cloned().unwrap_or_default();
    list.iter()
        .map(|s| EvidenceSource {
            url: text(s, "url"),
            source_type: opt(s, "sourceType").map(str::to_owned),
            fetched_at: opt(s, "fetchedAt").map(str::to_owned),
        })
        .collect()
}

pub fn put(map: &mut Map<String, Value>, key: &str, value: Option<&str>) {
    if let Some(v) = value {
        map.insert(key.to_owned(), json!(v));
    }
}

pub fn brief(entry: Option<Entry>) -> Value {
    let Some(e) = entry else { return Value::Null };
    let mut m = Map::new();
    m.insert("id".to_owned(), json!(e.id()));
    m.insert("name".to_owned(), json!(e.name()));
    m.insert("docsUrl".to_owned(), json!(e.docs_url()));
    put(&mut m, "llmsTxtUrl", e.llms_txt_url());
    put(&mut m, "llmsFullTxtUrl", e.llms_full_txt_url());
    put(&mut m, "githubUrl", e.github_url());
    Value::Object(m)
}

pub fn target(t: &DocsTarget) -> Value {
    let mut m = Map::new();
    m.insert("docsUrl".to_owned(), json!(t.docs_url));
    put(&mut m, "llmsTxtUrl", t.llms_txt_url.as_deref());
    put(&mut m, "llmsFullTxtUrl", t.llms_full_txt_url.as_deref());
    put(&mut m, "githubUrl", t.github_url.as_deref());
    m.insert("displayName".to_owned(), json!(t.display_name));
    Value::Object(m)
}

pub fn from<T: serde::de::DeserializeOwned>(v: &Value) -> Result<T, String> {
    serde_json::from_value(v.clone()).map_err(|e| e.to_string())
}

pub fn answer(r: Result<Value, String>) -> Value {
    match r {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "error": e }),
    }
}
