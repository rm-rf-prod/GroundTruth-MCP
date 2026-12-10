//! Replays the recorded cases (`cases.jsonl`) through the port functions, so a change shows its mismatches without
//! a native build. The network functions need the hermetic environment of the recording.

use super::*;
use gt_core::js;
use serde_json::{Value, json};

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|((k, p), (l, q))| k == l && same(p, q))
        }
        _ => a == b,
    }
}

fn arg(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Null)
}

fn s(args: &[Value], i: usize) -> String {
    arg(args, i).as_str().unwrap_or_default().to_owned()
}

fn n(args: &[Value], i: usize) -> f64 {
    js::as_number(&arg(args, i)).unwrap_or(f64::NAN)
}

fn opt<T>(v: Option<T>) -> Result<Value, String>
where
    T: serde::Serialize,
{
    Ok(serde_json::to_value(v).unwrap_or(Value::Null))
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map_or_else(Vec::new, |l| {
        l.iter()
            .filter_map(|x| x.as_str().map(str::to_owned))
            .collect()
    })
}

async fn call(name: &str, a: &[Value], after: &mut Value) -> Result<Value, String> {
    let v = |i: usize| arg(a, i);
    match name {
        "fetchBestPractice" => fetch_best_practice(s(a, 0), n(a, 1))
            .await
            .map(Value::String),
        "issueLocation" => issue_location(v(0)).map(Value::String),
        "renderAuditReport" => render_audit_report(v(0)),
        "readProjectFiles" => read_project_files(s(a, 0), n(a, 1)).await.map(Value::Array),
        "runPatterns" => run_patterns(v(0), strings(&v(1))).map(Value::Array),
        "groupIssues" => group_issues(v(0)),
        "matchDepToRegistry" => match_dep_to_registry(s(a, 0)).and_then(opt),
        "fetchLibraryBatches" => {
            let mut results = v(4);
            let done = fetch_library_batches(v(0), v(1), s(a, 2), n(a, 3), &mut results).await;
            *after = results;
            done.map(|()| js::undefined())
        }
        "renderScanReport" => render_scan_report(v(0)),
        "renderBestPractices" => render_best_practices(v(0)),
        "fetchDocsContent" => {
            let entry = Some(v(1)).filter(|e| !e.is_null());
            let version = v(4).as_str().map(str::to_owned);
            fetch_docs_content(v(0), entry, s(a, 2), s(a, 3), version).await
        }
        "applyTopic" => {
            apply_topic(
                v(0),
                s(a, 1),
                s(a, 2),
                v(3).is_array().then(|| strings(&v(3))),
            )
            .await
        }
        "renderDocs" => render_docs(v(0)),
        "resolveLibraryFromId" => resolve_library_from_id(s(a, 0)).and_then(opt),
        "isValidPackageName" => is_valid_package_name(s(a, 0)).map(Value::Bool),
        "resolveDocsTarget" => {
            resolve_docs_target(s(a, 0), Some(v(1)).filter(|e| !e.is_null())).await
        }
        "docsFallbackResponse" => docs_fallback_response(v(0)).await,
        "renderCodeSearch" => render_code_search(v(0)),
        "formatResults" => format_results(v(0)).map(Value::String),
        "safeMatch" => safe_match(v(0)),
        "renderNoIndex" => render_no_index(s(a, 0)),
        "renderNoTopicMatch" => render_no_topic_match(v(0)),
        "renderSnippetResult" => render_snippet_result(v(0)),
        "resolveLibraryEntry" => resolve_library_entry(s(a, 0)),
        "resolveSnippetTarget" => resolve_snippet_target(s(a, 0)),
        other => Err(format!("unknown export {other}")),
    }
}

#[test]
fn recorded_cases_replay() {
    // The network functions replay against the frozen cache of the recording (hermetic recording).
    if std::env::var_os("GT_NO_WATERMARK").is_none() {
        eprintln!("skipped: needs the environment of the recording");
        return;
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/cases.jsonl");
    let text = std::fs::read_to_string(path).expect("cases.jsonl");
    let only = std::env::var("REPLAY_FN").ok();
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let (mut failed, mut total) = (std::collections::BTreeMap::<String, Vec<String>>::new(), 0);
    for line in text.lines() {
        let case: Value = serde_json::from_str(line).expect("case");
        let name = case["fn"].as_str().unwrap_or_default();
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        total += 1;
        let args = case["args"].as_array().cloned().unwrap_or_default();
        let mut after = Value::Null;
        let got = runtime.block_on(call(name, &args, &mut after));
        let expected: Result<&Value, String> = match case.get("error") {
            Some(e) => Err(format!(
                "{}: {}",
                case["error_type"].as_str().unwrap_or_default(),
                e.as_str().unwrap_or_default()
            )),
            None => Ok(&case["ok"]),
        };
        let mut good = match (&got, &expected) {
            (Ok(g), Ok(e)) => same(g, e),
            (Err(g), Err(e)) => g == e,
            _ => false,
        };
        if good && name == "fetchLibraryBatches" {
            let want = if case["args_after"].is_null() {
                arg(&args, 4)
            } else {
                case["args_after"][4].clone()
            };
            good = same(&after, &want);
        }
        if !good {
            let shown = json!({ "fn": name, "args": args, "got": format!("{got:?}"), "want": format!("{expected:?}") });
            failed
                .entry(name.to_owned())
                .or_default()
                .push(shown.to_string());
        }
    }
    for (name, list) in &failed {
        eprintln!("{name}: {} of the cases differ", list.len());
    }
    if let Ok(path) = std::env::var("REPLAY_OUT") {
        let all: Vec<&str> = failed.values().flatten().map(String::as_str).collect();
        std::fs::write(path, all.join("\n")).expect("write failures");
    }
    assert!(
        failed.is_empty(),
        "{} of {total} cases differ",
        failed.values().map(Vec::len).sum::<usize>()
    );
}
