use super::*;
use crate::rx::fixed;
use crate::s16::u;

fn sample(seed: u64) -> Vec<u16> {
    const POOL: [&str; 24] = [
        "[", "]", "(", ")", "`", "```", "http", "https", "://", "s", ":", "/", " ", "\n", "a", "B",
        "1", "\u{a0}", "h", "\u{2028}", "SURR", "x", "](", "[a](",
    ];
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut out = Vec::new();
    for _ in 0..(seed % 24) {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let piece = POOL[(x >> 33) as usize % POOL.len()];
        out.extend(if piece == "SURR" {
            vec![0xD83D]
        } else {
            u(piece)
        });
    }
    out
}

#[test]
fn the_scans_equal_the_matcher() {
    let humps = fixed(r"([a-z0-9])([A-Z])", "");
    let targets = fixed(r"\]\([^)]*\)", "");
    let links = fixed(r"\[[^\]]*\]\([^)]*\)", "");
    let urls = fixed(r"https?:\/\/\S+", "");
    let fences = fixed(r"```[\s\S]*?```", "");
    let mut changed = [0usize; 4];
    for seed in 0..20000 {
        let x = sample(seed);
        changed[0] += usize::from(strip_bare_urls(&x, &[]) != x);
        changed[1] += usize::from(strip_md_links(&x) != x);
        changed[2] += usize::from(strip_link_targets(&x) != x);
        changed[3] += usize::from(!fence_blocks(&x, usize::MAX).is_empty());
        let by_matcher = humps.replace_all_t(&x, |m, t| {
            [
                m.get(t, 1).unwrap_or(&[]),
                &[32],
                m.get(t, 2).unwrap_or(&[]),
            ]
            .concat()
        });
        assert_eq!(split_humps(&x), by_matcher, "humps {x:?}");
        assert_eq!(
            strip_link_targets(&x),
            targets.replace_all_lit(&x, &[93]),
            "targets {x:?}"
        );
        assert_eq!(
            strip_md_links(&x),
            links.replace_all_lit(&x, &[]),
            "links {x:?}"
        );
        assert_eq!(
            strip_bare_urls(&x, &[]),
            urls.replace_all_lit(&x, &[]),
            "urls {x:?}"
        );
        assert_eq!(
            strip_bare_urls(&x, &[32]),
            urls.replace_all_lit(&x, &[32]),
            "urls spaced {x:?}"
        );
        let blocks: Vec<(usize, usize)> = fences
            .all(&x)
            .iter()
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(fence_blocks(&x, usize::MAX), blocks, "fences {x:?}");
        assert_eq!(
            fence_blocks(&x, 2),
            blocks.iter().take(2).copied().collect::<Vec<_>>(),
            "two fences {x:?}"
        );
    }
    assert!(
        changed.iter().all(|&n| n > 300),
        "the samples must exercise every scan: {changed:?}"
    );
}
