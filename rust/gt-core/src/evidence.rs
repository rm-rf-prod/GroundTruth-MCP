//! evidence/match.ts helpers shared with the quality score.

use super::rx::escape;
use super::rx_cache::cached;
use super::s16::{self, U, u};
use super::scan16::{split_humps, strip_bare_urls, strip_link_targets};

const MAX_OCCURRENCES_PER_TOKEN: usize = 50;

/// normalizeForMatching.
pub fn normalize_for_matching(text: &[u16]) -> U {
    s16::lower(&split_humps(text))
}

/// countTokenHits: occurrences of a token at a word start, capped; the haystack is already normalized.
pub fn count_token_hits(haystack: &[u16], token: &[u16]) -> Result<usize, String> {
    if token.is_empty() {
        return Ok(0);
    }
    let src = [u("(?<![a-z0-9])").as_slice(), &escape(token)].concat();
    let re = cached(&s16::string(&src), "g")?;
    Ok(re.count_up_to(haystack, MAX_OCCURRENCES_PER_TOKEN))
}

/// stripUrlNoise.
pub fn strip_url_noise(content: &[u16]) -> U {
    strip_bare_urls(&strip_link_targets(content), &[32])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rx::fixed;

    #[test]
    fn token_hits_stop_at_the_cap() {
        let hay = u(&"a ".repeat(500_000));
        assert_eq!(count_token_hits(&hay, &u("a")), Ok(50));
        assert_eq!(count_token_hits(&u("x ab ab"), &u("ab")), Ok(2));
        assert_eq!(fixed("a", "").count_up_to(&u("aaaa"), 3), 3);
    }
}
