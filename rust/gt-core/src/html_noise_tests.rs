//! The pairing pass against the per-opener scan it replaced: same output on generated pages.

use super::*;
use crate::s16::u;

#[test]
fn a_very_long_tag_name_is_an_unclosed_opener() {
    let name = "a".repeat(100_000);
    let page = u(&format!("x<{name} class=\"nav\">y</{name}>z"));
    let got = remove_noisy_by_attr(&page).unwrap();
    assert!(s16::string(&got) == format!("xy</{name}>z"));
}

/// Remove whole class/id/role-marked noise elements, tracking nesting depth of the same tag.
fn reference_remove_noisy_by_attr(html: &[u16]) -> Result<U, String> {
    let (mut out, mut last, mut pos) = (U::new(), 0usize, 0usize);
    let mut unclosed: HashSet<U> = HashSet::new();
    let mut closers: HashMap<U, Rx> = HashMap::new();
    while let Some(m) = OPEN.find(html, pos) {
        pos = m.end();
        let whole = &html[m.start()..m.end()];
        let name = s16::lower(m.get(html, 1).unwrap_or(&[]));
        let name_str = s16::string(&name);
        if m.start() < last || CONTENT_TAGS.contains(&name_str.as_str()) || !is_noisy_tag(whole) {
            continue;
        }
        let mut end = m.end();
        if !VOID_TAGS.contains(&name_str.as_str())
            && !s16::ends_with(whole, "/>")
            && !unclosed.contains(&name)
        {
            if !closers.contains_key(&name) {
                closers.insert(
                    name.clone(),
                    Rx::try_new(&format!(r"<(\/?){name_str}\b[^>]*>"), "i")?,
                );
            }
            let Some(tag_re) = closers.get(&name) else {
                continue;
            };
            let (mut depth, mut from, mut closed) = (1i64, end, None);
            while let Some(t) = tag_re.find(html, from) {
                from = t.end();
                depth += if t.get(html, 1).is_some_and(|g| !g.is_empty()) {
                    -1
                } else {
                    1
                };
                if depth == 0 {
                    closed = Some(t.end());
                    break;
                }
            }
            match closed {
                Some(e) => end = e,
                None => {
                    unclosed.insert(name.clone());
                }
            }
        }
        if MAIN_ARTICLE.test(&html[m.end()..end]) {
            continue;
        }
        out.extend_from_slice(&html[last..m.start()]);
        last = end;
        pos = end;
    }
    out.extend_from_slice(&html[last..]);
    Ok(out)
}

const PIECES: &[&str] = &[
    "<div class=\"nav\">",
    "<div>",
    "</div>",
    "<main>",
    "</main>",
    "<article>",
    "</article>",
    "<span class=\"sidebar\"/>",
    "<nav>",
    "<img class=\"ad\">",
    "<br>",
    "text ",
    "<p>",
    "</p>",
    "<div <div class=\"nav\">",
    "<span <div class=nav>",
    "<DIV CLASS=\"Footer\">",
    "</DIV>",
    "<aside id=\"toc\">",
    "<p role=\"navigation\">",
    "<mainx>",
    "<div class=\"menu\" >",
    "<section class=\"cookie-banner\">",
    "</section>",
    "<a class=\"share\" href=x>",
    "</a>",
];

#[test]
fn pairing_pass_equals_the_per_opener_scan() {
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    for _ in 0..6000 {
        let page: String = (0..next(30)).map(|_| PIECES[next(PIECES.len())]).collect();
        let html = u(&page);
        assert_eq!(
            remove_noisy_by_attr(&html),
            reference_remove_noisy_by_attr(&html),
            "{page}"
        );
    }
}

#[test]
fn nested_noise_around_main_is_linear() {
    let n = 512_000 / 22;
    let page = format!(
        "{}<main>{}</main>{}",
        "<div class=\"nav\">".repeat(n),
        "x".repeat(300),
        "</div>".repeat(n)
    );
    let html = u(&page);
    let start = std::time::Instant::now();
    let out = remove_noisy_by_attr(&html).unwrap();
    assert_eq!(out, html);
    // Debug builds run about 20x slower; the 500 ms bar is for release.
    let limit = if cfg!(debug_assertions) { 10_000 } else { 500 };
    assert!(start.elapsed().as_millis() < limit, "{:?}", start.elapsed());
}
