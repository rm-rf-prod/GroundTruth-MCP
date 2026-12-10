//! Invocation noise: "use gt", "please" and friends (src/services/intent/detect.ts).

use gt_core::intent_tables::NOISE;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use std::sync::LazyLock;

static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));
static PROJECT: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"\b(?:project|here|this|my\s+code|repo|repository|codebase|app|deps?|dependencies|files?)\b",
        "",
    )
});

/// removeNoise: the query without invocation noise, casing kept.
pub fn remove_noise(query: &str) -> U {
    let mut s = s16::trim(&u(query)).to_vec();
    for re in NOISE.iter() {
        s = re.replace_all_lit(&s, &u(" "));
    }
    s16::trim(&SPACES.replace_all_lit(&s, &u(" "))).to_vec()
}

pub fn strip_noise(query: &str) -> U {
    s16::lower(&remove_noise(query))
}

pub fn is_project_level(query: &str) -> bool {
    let cleaned = strip_noise(query);
    cleaned.is_empty() || PROJECT.test(&cleaned)
}
