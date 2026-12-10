use super::*;

#[test]
fn matches_the_original_on_every_recorded_case() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("../../tests/data/validation.json")).expect("data");
    let mut bad = Vec::new();
    for c in &cases {
        let tool = crate::golden::tool(c["tool"].as_str().expect("tool")).expect("known tool");
        let raw: Value = serde_json::from_str(c["args"].as_str().expect("args")).expect("args json");
        let args = if raw.is_null() { Value::Object(Map::new()) } else { raw };
        let got = parse_args(&tool["inputSchema"], &args);
        let ok = match (&got, c["ok"].as_bool()) {
            (Ok(v), Some(true)) => gt_net::json_out::stringify(v) == gt_net::json_out::stringify(&c["value"]),
            (Err(e), Some(false)) => c["error"].as_str() == Some(e.as_str()),
            _ => false,
        };
        if !ok {
            bad.push(format!("{} {:.80} => {:?}", c["tool"], c["args"].as_str().unwrap_or(""), got));
        }
    }
    assert!(bad.is_empty(), "{} of {} differ, first: {:?}", bad.len(), cases.len(), &bad[..bad.len().min(3)]);
}
