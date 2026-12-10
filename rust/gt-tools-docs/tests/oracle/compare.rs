//! The verdict on one case: both answers normalized, the plausibility of what was replaced, the first difference.

use crate::normalize::normalize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct Tally {
    pub total: usize,
    pub same: usize,
    pub failures: Vec<String>,
}

/// Compare two answers after normalizing both; the plausibility of what the got side replaced is part of the verdict.
pub fn verdict(name: &str, got: &str, want: &str, ordered: bool) -> Option<String> {
    let (got, problems) = normalize(got);
    let (want, _) = normalize(want);
    if let Some(p) = problems.first() {
        return Some(format!("{name}: {p}"));
    }
    let same = if ordered {
        got == want
    } else {
        serde_json::from_str::<Value>(&got).ok() == serde_json::from_str::<Value>(&want).ok()
    };
    (!same).then(|| format!("{name}: differs\n{}", first_difference(&got, &want)))
}

pub fn record(tally: &Mutex<BTreeMap<String, Tally>>, group: &str, verdict: Option<String>) {
    let mut all = tally.lock().expect("tally");
    let t = all.entry(group.to_owned()).or_default();
    t.total += 1;
    match verdict {
        None => t.same += 1,
        Some(v) => t.failures.push(v),
    }
}

/// Where the two answers part: the offset and a window of each around it.
fn first_difference(got: &str, want: &str) -> String {
    let at = got
        .chars()
        .zip(want.chars())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| got.chars().count().min(want.chars().count()));
    let window = |text: &str| -> String {
        text.chars()
            .skip(at.saturating_sub(150))
            .take(400)
            .collect()
    };
    format!(
        "at char {at} (got {} chars, want {})\n got: {}\nwant: {}",
        got.chars().count(),
        want.chars().count(),
        window(got),
        window(want)
    )
}
