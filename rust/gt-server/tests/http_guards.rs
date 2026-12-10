//! Host and Origin validation against what the SDK's validators return.

use gt_server::http::guards::{allowed_list, validate_host, validate_origin};
use serde_json::Value;

#[test]
fn matches_the_sdk_validators() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("data/http-guards.json")).expect("battery parses");
    assert_eq!(cases.len(), 225);
    let mut bad = Vec::new();
    for case in &cases {
        let extra: Vec<String> = case["extra"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
        let value = case["value"].as_str().unwrap_or_default();
        let allowed = allowed_list(&extra);
        let result = &case["result"];
        let got: Result<(), String> =
            if case["kind"] == "host" { validate_host(Some(value), &allowed).map(|_| ()) } else { validate_origin(Some(value), &allowed) };
        let want_ok = result["ok"] == true;
        let same = match &got {
            Ok(()) => want_ok,
            Err(message) => !want_ok && result["message"].as_str() == Some(message),
        };
        if !same {
            bad.push(format!("{case}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} differ, first: {:?}", bad.len(), cases.len(), bad.iter().take(3).collect::<Vec<_>>());
}
