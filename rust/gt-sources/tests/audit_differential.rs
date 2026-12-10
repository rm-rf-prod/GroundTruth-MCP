//! The 107 audit patterns against the original's answers: tests/fixtures/audit-corpus.json holds the
//! files (authored hit and near-miss blocks in four variants, and the repository's own sources),
//! audit-expected.json what the original's AUDIT_PATTERNS returned for every line, written by
//! tools/gen-audit-fixtures.mjs. Every pattern must agree on every line.

mod common;

use common::{expected_hits, parse, ported_hits};
use gt_sources::audit::audit_patterns;

const CORPUS: &str = include_str!("fixtures/audit-corpus.json");
const EXPECTED: &str = include_str!("fixtures/audit-expected.json");

#[test]
fn every_pattern_agrees_with_the_original_on_every_line() {
    let (corpus, expected) = (parse(CORPUS), parse(EXPECTED));
    let files = corpus["files"].as_array().expect("corpus: files");
    let expected = expected.as_array().expect("expected: a list");
    assert_eq!(files.len(), expected.len());
    assert!(
        files.len() > 1400,
        "the corpus shrank: {} files",
        files.len()
    );
    let (mut lines_seen, mut hits_seen, mut disagreements) = (0, 0, Vec::new());
    let mut fired = vec![0usize; audit_patterns().len()];
    for (n, (file, want)) in files.iter().zip(expected).enumerate() {
        let (path, content) = (
            file["path"].as_str(),
            file["content"].as_str().expect("corpus: content"),
        );
        let got = ported_hits(path, content);
        let want = expected_hits(want, got.len());
        for (i, (g, w)) in got.iter().zip(&want).enumerate() {
            lines_seen += 1;
            hits_seen += w.len();
            w.iter().for_each(|&k| fired[k] += 1);
            if g != w {
                let at = content.split('\n').nth(i).unwrap_or_default();
                disagreements.push(format!(
                    "file {n} {path:?} line {i}: original {w:?}, port {g:?}: {at:.200}"
                ));
            }
        }
    }
    let shown = &disagreements[..disagreements.len().min(20)];
    assert!(
        disagreements.is_empty(),
        "{} disagreements, first {}:\n{}",
        disagreements.len(),
        shown.len(),
        shown.join("\n")
    );
    assert!(lines_seen > 50_000, "the corpus shrank: {lines_seen} lines");
    assert!(hits_seen > 4_000, "the corpus shrank: {hits_seen} hits");
    let silent: Vec<usize> = (0..fired.len()).filter(|&k| fired[k] == 0).collect();
    assert!(
        silent.is_empty(),
        "patterns the corpus never hits: {silent:?}"
    );
}
