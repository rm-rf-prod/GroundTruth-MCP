use crate::support::evidence_render::{
    EvidenceSource, build_evidence_block, summarize, weak_evidence_note,
};
use gt_core::s16::string;
use gt_utils::evidence_gate::EvidenceCheck;

fn check(
    occurrences: usize,
    matched: &[&str],
    missing: &[&str],
    heading: bool,
    code: bool,
) -> EvidenceCheck {
    EvidenceCheck {
        ok: missing.is_empty(),
        match_ratio: 0.5,
        occurrences,
        matched_tokens: matched.iter().map(|s| (*s).to_owned()).collect(),
        missing_tokens: missing.iter().map(|s| (*s).to_owned()).collect(),
        topic_in_heading: heading,
        topic_in_code: code,
    }
}

fn source(url: &str, kind: Option<&str>, at: Option<&str>) -> EvidenceSource {
    EvidenceSource {
        url: url.to_owned(),
        source_type: kind.map(str::to_owned),
        fetched_at: at.map(str::to_owned),
    }
}

#[test]
fn weak_note_names_the_missing_terms_only_when_the_page_is_otherwise_covered() {
    let named = string(&weak_evidence_note(&check(
        3,
        &["a"],
        &["b", "c"],
        false,
        false,
    )));
    assert_eq!(
        named,
        "> Evidence: Weak \u{2014} not found in source: b, c. Verify against the source before relying on this."
    );
    let sparse = string(&weak_evidence_note(&check(1, &["a"], &["b"], false, false)));
    assert!(
        sparse.contains("topic terms appear only sparsely (1 occurrence)."),
        "{sparse}"
    );
    assert!(
        string(&weak_evidence_note(&check(2, &[], &[], false, false))).contains("(2 occurrences).")
    );
}

#[test]
fn block_lists_unique_sources_capped_at_eight() {
    let many: Vec<EvidenceSource> = (0..10)
        .map(|i| source(&format!("https://s{i}.example/"), None, None))
        .collect();
    let block = string(&build_evidence_block(&many, "", None, false));
    assert_eq!(block.matches("- Source: ").count(), 8);
    let twice = [
        source(
            "https://a.example/",
            Some("jina"),
            Some("2026-01-02T03:04:05.000Z"),
        ),
        source("https://a.example/", None, None),
        source("", None, None),
    ];
    let block = string(&build_evidence_block(&twice, "", None, false));
    assert_eq!(block.matches("- Source: ").count(), 1);
    assert!(
        block.contains("- Source: https://a.example/ (jina, fetched 2026-01-02)"),
        "{block}"
    );
    assert!(
        block.starts_with("\n---\n\n## Evidence\n- Fetched live 20"),
        "{block}"
    );
}

#[test]
fn block_reports_topic_coverage_and_escalation() {
    let c = check(1, &["a"], &["b", "c"], true, true);
    let block = string(&build_evidence_block(&[], "a b c", Some(&c), true));
    assert!(
        block.contains(
            "- Topic coverage: 1/3 terms, 1 occurrence, present in headings + code blocks"
        ),
        "{block}"
    );
    assert!(block.contains("- Terms not found in source: b, c"));
    assert!(block.ends_with(
        "- Retrieval: topic-targeted deep fetch (initial page lacked sufficient topic evidence)"
    ));
    let untargeted = string(&build_evidence_block(&[], "", Some(&c), false));
    assert!(!untargeted.contains("Topic coverage"));
}

#[test]
fn summary_verdict_follows_the_evidence() {
    let strong = EvidenceCheck {
        ok: true,
        ..check(4, &["a"], &[], false, false)
    };
    assert_eq!(summarize(&strong, "a", false)["verdict"], "strong");
    assert_eq!(summarize(&strong, "", false)["verdict"], "untargeted");
    assert_eq!(
        summarize(&check(1, &["a"], &["b"], false, false), "a b", true)["verdict"],
        "weak"
    );
    let miss = EvidenceCheck {
        match_ratio: 0.0,
        ..check(0, &[], &["a"], false, false)
    };
    assert_eq!(summarize(&miss, "a", false)["verdict"], "miss");
}
