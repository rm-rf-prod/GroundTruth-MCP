//! Migration versions and topic phrases (src/services/intent/detect.ts).

use super::noise::remove_noise;
use super::tokens::tokenize;
use gt_core::intent_tables::{ECOSYSTEM_WORDS, FUNCTION_WORDS};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use serde_json::{Map, Value};
use std::sync::LazyLock;

const MAX_TOPIC: usize = 200;

static FROM_TO: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"\bfrom\s+(?:v?)(\d+(?:\.\d+)*)\s+to\s+(?:v?)(\d+(?:\.\d+)*)",
        "i",
    )
});
static ARROW: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\bv?(\d+(?:\.\d+)*)\s*(?:→|->|to)\s*v?(\d+(?:\.\d+)*)", ""));
static TOPICS: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    [
        (r"\babout\s+([\w./@:()#+-]+(?:\s+[\w./@:()#+-]+){0,4})", "i"),
        (r"\bregarding\s+([\w./@-]+(?:\s+[\w./@-]+){0,4})", "i"),
        (r#"['"]([^'"]{3,60})['"]"#, ""),
        (r"\b(?:for|on|re:?)\s+([\w\s./@:()#+-]{3,60})", "i"),
    ]
    .iter()
    .map(|(s, f)| fixed(s, f))
    .collect()
});
static TAIL: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+\S*$", ""));

fn pair(rx: &Rx, t: &[u16]) -> Option<Value> {
    let m = rx.find(t, 0)?;
    let (from, to) = (m.get(t, 1)?, m.get(t, 2)?);
    let mut o = Map::new();
    o.insert("from".into(), s16::out(from));
    o.insert("to".into(), s16::out(to));
    Some(Value::Object(o))
}

/// extractMigrationVersions: { from?, to? }.
pub fn migration_versions(text: &str) -> Value {
    let t = u(text);
    pair(&FROM_TO, &t)
        .or_else(|| pair(&ARROW, &t))
        .unwrap_or_else(|| Value::Object(Map::new()))
}

/// extractTopic: the phrase after "about", "regarding", a quoted string or "for/on".
pub fn topic(text: &str) -> Option<U> {
    let t = u(text);
    for re in TOPICS.iter() {
        let Some(m) = re.find(&t, 0) else { continue };
        let Some(c) = m.get(&t, 1).filter(|c| !c.is_empty()) else {
            continue;
        };
        let c = s16::trim(c);
        if c.len() >= 2 {
            return Some(c.to_vec());
        }
    }
    None
}

fn lower_string(t: &[u16]) -> String {
    s16::string(&s16::lower(t))
}

/// residualTopic: what is left of the query once the library words and filler are removed.
pub fn residual(raw: &str, phrases: &[String]) -> Option<U> {
    let tokens = tokenize(&remove_noise(raw));
    let lower: Vec<U> = tokens.iter().map(|t| s16::lower(t)).collect();
    let mut drop: Vec<bool> = lower
        .iter()
        .map(|t| {
            let w = s16::string(t);
            FUNCTION_WORDS.contains(&w) || ECOSYSTEM_WORDS.contains(&w)
        })
        .collect();
    for phrase in phrases {
        let words = tokenize(&u(&lower_string(&u(phrase))));
        for i in 0..lower.len() {
            if words.is_empty() || i + words.len() > lower.len() {
                break;
            }
            if words.iter().enumerate().all(|(j, w)| lower[i + j] == *w) {
                drop[i..i + words.len()].fill(true);
            }
        }
    }
    let kept: Vec<&[u16]> = tokens
        .iter()
        .zip(&drop)
        .filter(|(_, d)| !**d)
        .map(|(t, _)| t.as_slice())
        .collect();
    let rest = s16::join(&kept, " ");
    let capped = if rest.len() > MAX_TOPIC {
        TAIL.replace_first(&rest[..MAX_TOPIC + 1], |_| vec![])
    } else {
        rest
    };
    (capped.len() >= 2).then_some(capped)
}
