//! The case-folding gap, pinned. tools/audit-fold.mjs rewrites every authored block with U+017F,
//! U+0131 and U+212A in place of s, i and k; V8 without the u flag matches none of them against ASCII
//! letters, and gt_core::rx folds them in /i regexes as regress does (BREAKS.md). The port may fire where
//! the original does not, only on a line that holds one of the three characters, only in a pattern with
//! an /i regex, and never the other way round.

mod common;

use common::{expected_hits, parse, ported_hits};
use gt_sources::audit::audit_patterns;

const CORPUS: &str = include_str!("fixtures/audit-fold-corpus.json");
const EXPECTED: &str = include_str!("fixtures/audit-fold-expected.json");
const FOLDING: [char; 3] = ['\u{17f}', '\u{131}', '\u{212a}'];

#[test]
fn only_the_documented_folding_differs() {
    let (corpus, expected) = (parse(CORPUS), parse(EXPECTED));
    let files = corpus["files"].as_array().expect("corpus: files");
    let expected = expected.as_array().expect("expected: a list");
    assert_eq!(files.len(), expected.len());
    let (mut extra, mut folding_patterns, mut problems) =
        (0, std::collections::BTreeSet::new(), Vec::new());
    for (n, (file, want)) in files.iter().zip(expected).enumerate() {
        let (path, content) = (
            file["path"].as_str(),
            file["content"].as_str().expect("corpus: content"),
        );
        let got = ported_hits(path, content);
        let want = expected_hits(want, got.len());
        for (i, (g, w)) in got.iter().zip(&want).enumerate() {
            if let Some(k) = w.iter().find(|k| !g.contains(k)) {
                problems.push(format!("file {n} line {i}: the port misses pattern {k}"));
            }
            let line = content.split('\n').nth(i).unwrap_or_default();
            for k in g.iter().filter(|k| !w.contains(k)) {
                extra += 1;
                folding_patterns.insert(*k);
                if !line.contains(FOLDING) {
                    problems.push(format!(
                        "file {n} line {i}: pattern {k} fires on a line without a folding character"
                    ));
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems[..problems.len().min(20)].join("\n")
    );
    let all = audit_patterns();
    let titles: Vec<&str> = folding_patterns
        .iter()
        .map(|k| all[*k].title.as_str())
        .collect();
    println!(
        "fold gap: {extra} extra hits in {} patterns: {titles:?}",
        titles.len()
    );
    assert_eq!(
        titles,
        [
            "CORS wildcard \u{2014} potential authentication bypass",
            "SQL built via template literal \u{2014} SQL injection risk",
            "NEXT_PUBLIC_ secret \u{2014} exposed in client bundle",
            "Svelte 4 event directive in Svelte 5 project",
        ]
    );
}
