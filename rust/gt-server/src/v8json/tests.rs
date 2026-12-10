use serde_json::Value;

#[test]
fn matches_v8_on_the_battery() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("../../tests/data/v8-json.json")).expect("data");
    let mut bad = Vec::new();
    for c in &cases {
        let s = c["s"].as_str().unwrap_or_default();
        let got = super::check(s);
        let ok = match (&got, c["ok"].as_bool()) {
            (Ok(()), Some(true)) => true,
            (Err(e), Some(false)) => c["error"].as_str() == Some(e.as_str()),
            _ => false,
        };
        if !ok {
            bad.push(format!("{:?} want {} got {:?}", s.chars().take(50).collect::<String>(), c["error"], got));
        }
    }
    assert!(bad.is_empty(), "{} of {} differ, e.g. {:?}", bad.len(), cases.len(), &bad[..bad.len().min(6)]);
}
