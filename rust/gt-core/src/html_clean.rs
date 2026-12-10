//! html/clean.ts: strip page chrome and isolate the main content region.

use super::html_links::replace_until_stable;
use super::html_noise::remove_noisy_by_attr;
use super::rx::{Rx, fixed};
use super::s16::U;
use std::sync::LazyLock;

static SCRIPT: LazyLock<Rx> = LazyLock::new(|| fixed(r"<script[\s\S]*?<\/script\b[^>]*>", "i"));
static STYLE: LazyLock<Rx> = LazyLock::new(|| fixed(r"<style[\s\S]*?<\/style\b[^>]*>", "i"));
static NOSCRIPT: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"<noscript[\s\S]*?<\/noscript\b[^>]*>", "i"));
static NOISY_TAGS: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    ["nav", "footer", "aside", "header"]
        .iter()
        .map(|t| fixed(&format!(r"<{t}[^>]*>[\s\S]*?<\/{t}>"), "i"))
        .collect()
});

/// stripNoisyElements.
pub fn strip_noisy_elements(html: &[u16]) -> Result<U, String> {
    let mut cleaned = replace_until_stable(html, &SCRIPT);
    cleaned = replace_until_stable(&cleaned, &STYLE);
    cleaned = replace_until_stable(&cleaned, &NOSCRIPT);
    for re in NOISY_TAGS.iter() {
        cleaned = re.replace_all_lit(&cleaned, &[]);
    }
    remove_noisy_by_attr(&cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::s16::{self, u};

    #[test]
    fn strips_noise_and_finds_main() {
        let html = u("<nav>x</nav><div class=\"sidebar\"><p>menu</p></div><main>keep</main>");
        assert_eq!(
            s16::string(&strip_noisy_elements(&html).unwrap_or_default()),
            "<main>keep</main>"
        );
    }
}
