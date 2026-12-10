use super::*;

fn opt(name: &str, short: Option<char>, kind: Kind) -> Opt {
    Opt { name: name.into(), short, kind }
}

#[test]
fn matches_node_on_the_battery() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("../../tests/data/parse-args.json")).expect("data");
    let tool = vec![
        opt("json", None, Kind::Bool),
        opt("help", Some('h'), Kind::Bool),
        opt("library-id", None, Kind::Str),
        opt("topic", None, Kind::Str),
        opt("libraries", None, Kind::StrMulti),
        opt("force-refresh", None, Kind::Bool),
    ];
    let json_only = vec![opt("json", None, Kind::Bool)];
    let mut bad = Vec::new();
    for c in &cases {
        let args: Vec<String> = c["argv"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
        let cfg = match c["cfg"].as_str() {
            Some("tools") => Config { options: &json_only, allow_positionals: false, allow_negative: false },
            Some("call") => Config { options: &json_only, allow_positionals: true, allow_negative: false },
            _ => Config { options: &tool, allow_positionals: true, allow_negative: true },
        };
        let got = parse_args(&args, &cfg);
        let ok = match (&got, c["ok"].as_bool()) {
            (Ok(p), Some(true)) => Value::Object(p.values.clone()) == c["values"] && serde_json::json!(p.positionals) == c["positionals"],
            (Err(e), Some(false)) => c["error"].as_str() == Some(e.as_str()),
            _ => false,
        };
        if !ok {
            bad.push(format!(
                "{} {} want {} got {:?}",
                c["cfg"],
                c["argv"],
                if c["ok"] == true { c["values"].to_string() } else { c["error"].to_string() },
                got.map(|p| Value::Object(p.values).to_string())
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {} differ, e.g. {:#?}",
        bad.len(),
        cases.len(),
        &bad[..bad.len().min(std::env::var("SHOW").ok().and_then(|v| v.parse().ok()).unwrap_or(6))]
    );
}
