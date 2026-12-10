//! Replays every recorded call of the original through the port functions, without the napi layer.

use super::*;
use gt_images_core::jsv::undef;

fn call(name: &str, a: &[Value]) -> Option<Result<Value, String>> {
    let g = |i: usize| a.get(i).cloned().unwrap_or_else(undef);
    Some(match name {
        "architectureSvg" => architecture_svg(g(0)),
        "cliSvg" => cli_svg(),
        "coverageSvg" => coverage_svg(g(0)),
        "heroSvg" => hero_svg(g(0)),
        "verdict" => verdict(g(0)),
        "performanceSvg" => performance_svg(g(0)),
        "esc" => esc(g(0)),
        "text" => text(g(0), g(1), g(2), g(3)),
        "rect" => rect(g(0), g(1), g(2), g(3), g(4)),
        "line" => line(g(0), g(1), g(2), g(3), g(4), g(5), g(6)),
        "circle" => circle(g(0), g(1), g(2), g(3)),
        "hbar" => hbar(g(0), g(1), g(2), g(3), g(4), g(5)),
        "glowFilter" => glow_filter(g(0), g(1), g(2)),
        "svgDoc" => svg_doc(g(0)),
        "textWidth" => text_width(g(0), g(1), g(2)),
        "mark" => mark(g(0), g(1), g(2)),
        "panel" => panel(g(0), g(1), g(2), g(3), g(4)),
        "kpi" => kpi(g(0), g(1), g(2), g(3), g(4), g(5), g(6)),
        "header" => header(g(0)),
        "assertFits" => assert_fits(g(0), g(1), g(2), g(3)),
        "lockup" => lockup(g(0), g(1), g(2)),
        "footer" => footer(g(0)),
        "ecosystemPanel" => ecosystem_panel(g(0), g(1), g(2), g(3), g(4), g(5)),
        "auditPanel" => audit_panel(g(0), g(1), g(2), g(3), g(4), g(5)),
        "chips" => chips(g(0), g(1), g(2), g(3), g(4)),
        "surfacePanel" => surface_panel(g(0), g(1), g(2), g(3)),
        _ => return None,
    })
}

#[test]
fn every_recorded_case_replays_to_the_recorded_result() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/cases.jsonl"))
        .unwrap_or_default();
    let (mut seen, mut wrong) = (0, Vec::new());
    for line in raw.lines() {
        let case: Value = serde_json::from_str(line).unwrap_or_default();
        let name = case["fn"].as_str().unwrap_or_default();
        let args = case["args"].as_array().cloned().unwrap_or_default();
        let Some(got) = call(name, &args) else {
            wrong.push(format!("{name}: no port function"));
            continue;
        };
        seen += 1;
        let same = match (&got, case.get("ok")) {
            (Ok(v), Some(want)) => v == want,
            (Err(e), None) => {
                let (class, msg) = (
                    case["error_type"].as_str().unwrap_or_default(),
                    case["error"].as_str().unwrap_or_default(),
                );
                *e == if class == "Error" {
                    msg.to_owned()
                } else {
                    format!("{class}: {msg}")
                }
            }
            _ => false,
        };
        if !same {
            wrong.push(format!(
                "{name}({})",
                args.iter()
                    .map(Value::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
                    .chars()
                    .take(100)
                    .collect::<String>()
            ));
        }
    }
    assert!(seen > 2000, "only {seen} cases replayed");
    assert!(
        wrong.is_empty(),
        "{} cases differ, first: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(5)]
    );
}
