//! Number formatting and the honest word for a before and after pair (performance.mjs verdict).

use crate::intl::{format_en_us, to_fixed};
use crate::jsv::{R, V, get, is_str, method, n, nullish, round, to_n, to_s, truthy};
use serde_json::{Value, json};

const TIME_UNITS: [&str; 7] = ["ns", "us", "\u{b5}s", "ms", "s", "sec", "min"];

pub fn fmt(v: &V) -> String {
    let x = to_n(v);
    format_en_us(
        x,
        if x < 10.0 {
            2
        } else if x < 100.0 {
            1
        } else {
            0
        },
    )
}

pub fn with_unit(v: &V, unit: &V) -> String {
    if truthy(unit) {
        format!("{} {}", fmt(v), to_s(unit))
    } else {
        fmt(v)
    }
}

pub struct Verdict {
    pub factor: String,
    pub word: &'static str,
    pub improved: bool,
}

/// "6.8x faster", or the honest word when a metric got worse.
pub fn verdict(m: &V) -> R<Verdict> {
    let better = get(m, "better")?;
    let lower = nullish(&better) || is_str(&better, "lower");
    let (before, after) = (get(m, "before")?, get(m, "after")?);
    let ratio = if lower {
        to_n(&before) / to_n(&after)
    } else {
        to_n(&after) / to_n(&before)
    };
    let improved = ratio >= 1.0;
    let x = if improved { ratio } else { 1.0 / ratio };
    let factor = format!(
        "{}x",
        if x >= 10.0 {
            n(round(x))
        } else {
            to_fixed(x, 1)
        }
    );
    let unit = get(m, "unit")?;
    method(&unit, "m.unit", "toLowerCase")?;
    let timed = TIME_UNITS.contains(&to_s(&unit).to_lowercase().as_str());
    let word = match (lower, improved, timed) {
        (true, true, true) => "faster",
        (true, true, false) => "smaller",
        (true, false, true) => "slower",
        (true, false, false) => "larger",
        (false, true, _) => "higher",
        (false, false, _) => "lower",
    };
    Ok(Verdict {
        factor,
        word,
        improved,
    })
}

pub fn verdict_value(m: &V) -> R<Value> {
    let v = verdict(m)?;
    Ok(json!({ "factor": v.factor, "word": v.word, "improved": v.improved }))
}
