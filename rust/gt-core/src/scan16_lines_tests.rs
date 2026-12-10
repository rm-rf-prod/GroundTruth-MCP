use super::*;
use crate::rx::fixed;
use crate::s16::u;

fn sample(seed: u64) -> Vec<u16> {
    const POOL: [&str; 30] = [
        "#",
        "##",
        "#####",
        " ",
        "\n",
        "\r",
        "\u{2028}",
        "a",
        "-",
        "*",
        "1",
        "12",
        ".",
        "[",
        "]",
        "(",
        ")",
        "http",
        "https",
        "://",
        "/",
        "\t",
        "```",
        "~~~",
        "\u{a0}",
        "](",
        "[a](https://x)",
        "[b](/y)",
        "- [c](",
        "[d](http://e",
    ];
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut out = Vec::new();
    for _ in 0..(seed % 20) {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        out.extend(u(POOL[(x >> 33) as usize % POOL.len()]));
    }
    out
}

#[test]
fn the_line_scans_equal_the_matcher() {
    let link = fixed(r"^\s*-?\s*\[.+\]\((?:https?:\/\/|\/)[^)]+\)", "");
    let fence = fixed(r"^\s*(?:```|~~~)", "");
    let fences = fixed(r"^[ \t]*(?:```|~~~)", "gm");
    let list = fixed(r"^[\s]*[-*]|\d+\.\s", "m");
    let heading = fixed(r"^#{1,4}\s+.+$", "m");
    let mut seen = [0usize; 5];
    for seed in 0..80000 {
        let x = sample(seed);
        let want = (
            link.test(&x),
            fence.test(&x),
            fences.all(&x).len(),
            list.all(&x).len(),
            heading.all(&x).len(),
        );
        seen[0] += usize::from(want.0);
        seen[1] += usize::from(want.1);
        seen[2] += want.2.min(1);
        seen[3] += want.3.min(1);
        seen[4] += want.4.min(1);
        assert_eq!(link_line(&x), want.0, "link line {x:?}");
        assert_eq!(is_fence_line(&x), want.1, "fence line {x:?}");
        assert_eq!(fence_lines(&x), want.2, "fence lines {x:?}");
        assert_eq!(count_list_items(&x), want.3, "list items {x:?}");
        assert_eq!(count_headings(&x), want.4, "headings {x:?}");
    }
    assert!(
        seen.iter().all(|&n| n > 300),
        "the samples must exercise every scan: {seen:?}"
    );
}

/// Inputs that make a rescan per candidate quadratic; the matcher itself stays linear on them.
#[test]
fn long_inputs_stay_linear() {
    let start = std::time::Instant::now();
    let link = fixed(r"^\s*-?\s*\[.+\]\((?:https?:\/\/|\/)[^)]+\)", "");
    let list = fixed(r"^[\s]*[-*]|\d+\.\s", "m");
    let open_links = u(&format!("[a{}", "](/".repeat(100_000)));
    assert!(!link_line(&open_links));
    assert!(!link.test(&open_links));
    let closed_late = u(&format!("[a{})", "](/x".repeat(100_000)));
    assert!(link_line(&closed_late) && link.test(&closed_late));
    let blank = u(&format!("{}a", "\n".repeat(100_000)));
    assert_eq!(count_list_items(&blank), 0);
    assert_eq!(list.all(&blank).len(), 0);
    let bullet = u(&format!("{}- a", "\n".repeat(100_000)));
    assert_eq!(count_list_items(&bullet), 1);
    assert_eq!(list.all(&bullet).len(), 1);
    let spaced = u(&format!("{}x", " \n".repeat(100_000)));
    assert_eq!(count_list_items(&spaced), list.all(&spaced).len());
    assert!(start.elapsed().as_secs() < 20, "a scan went quadratic");
}
