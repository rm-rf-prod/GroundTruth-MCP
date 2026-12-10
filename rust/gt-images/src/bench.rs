//! The --bench file: validated so a typo fails loudly instead of drawing a wrong chart (data.mjs loadBench).

use crate::fsscan::io_text;
use crate::jsv::{self, Kind, R, V, get, is_undef, kind, nullish};
use gt_core::{json_js, s16};
use std::path::Path;

fn field(m: &V, key: &str) -> R<V> {
    if nullish(m) {
        Ok(jsv::undef())
    } else {
        get(m, key)
    }
}

/// Reads and checks a bench file; the metrics come back as parsed.
pub fn load_bench(file: &str) -> R<V> {
    let fail = |what: &str| Err::<V, String>(format!("--bench {file}: {what}"));
    let path = Path::new(file);
    let raw = match std::fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) => return fail(&format!("cannot read JSON ({})", io_text(&e, "open", path))),
    };
    let Some(json) = json_js::parse(&raw) else {
        return fail("cannot read JSON (invalid JSON)");
    };
    let metrics = field(&json, "metrics")?;
    let Kind::Arr(items) = kind(&metrics) else {
        return fail("\"metrics\" must be a non-empty array");
    };
    if items.is_empty() {
        return fail("\"metrics\" must be a non-empty array");
    }
    if items.len() > 8 {
        return fail(&format!(
            "at most 8 metrics fit the 1600x900 layout, got {}",
            items.len()
        ));
    }
    for (i, m) in items.iter().enumerate() {
        let label = field(m, "label")?;
        let named =
            matches!(kind(&label), Kind::Str(s) if !s16::string(s16::trim(&s16::u(&s))).is_empty());
        let here = |what: &str| fail(&format!("metrics[{i}].{what}"));
        if !named {
            return here("label must be a non-empty string");
        }
        for k in ["before", "after"] {
            let v = get(m, k)?;
            if !matches!(kind(&v), Kind::Num(n) if n.is_finite() && n > 0.0) {
                return here(&format!("{k} must be a positive number"));
            }
        }
        if !matches!(kind(&get(m, "unit")?), Kind::Str(_)) {
            return here("unit must be a string");
        }
        let better = get(m, "better")?;
        if !is_undef(&better) && !jsv::is_str(&better, "lower") && !jsv::is_str(&better, "higher") {
            return here("better must be \"lower\" or \"higher\"");
        }
    }
    Ok(metrics)
}
