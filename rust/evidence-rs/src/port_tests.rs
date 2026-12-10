use super::*;
use serde_json::{Value, json};

fn miss(v: Value) -> String {
    build_honest_miss(v).unwrap().as_str().unwrap().to_owned()
}

#[test]
fn normalize_lowercases_and_keeps_punctuation() {
    let n = |s: &str| normalize_for_matching(s.into()).unwrap();
    assert_eq!(
        n("Row-Level   Security (RLS)!"),
        "row-level   security (rls)!"
    );
    assert_eq!(n(""), "");
    assert_eq!(n("use_server: \"app/api\""), "use_server: \"app/api\"");
}

#[test]
fn normalize_keeps_non_ascii_and_whitespace() {
    let n = |s: &str| normalize_for_matching(s.into()).unwrap();
    let once = n("\u{dc}n\u{ef}c\u{f6}d\u{e9}  T\u{eb}xt\n\tTabs");
    assert_eq!(once, "\u{fc}n\u{ef}c\u{f6}d\u{e9}  t\u{eb}xt\n\ttabs");
    assert_eq!(n(&once), once);
    assert_eq!(n("ABC"), n("abc"));
}

#[test]
fn token_hits_count_whole_matches() {
    let c = |h: &str, t: &str| count_token_hits(h.into(), t.into()).unwrap();
    assert_eq!(c("the cat sat on the mat with the hat", "the"), 3.0);
    assert_eq!(c("aaaa", "aa"), 1.0);
    assert_eq!(c("nothing here", "zebra"), 0.0);
}

#[test]
fn token_hits_are_case_sensitive_and_empty_token_counts_nothing() {
    let c = |h: &str, t: &str| count_token_hits(h.into(), t.into()).unwrap();
    assert_eq!(c("Policy policy POLICY", "policy"), 1.0);
    assert_eq!(c("abc", ""), 0.0);
    assert_eq!(c("", "abc"), 0.0);
}

#[test]
fn strip_url_noise_drops_links_but_keeps_bare_hosts() {
    let s = |t: &str| strip_url_noise(t.into()).unwrap();
    assert_eq!(
        s("see https://example.com/docs/row-level-security for rls"),
        "see   for rls"
    );
    assert_eq!(
        s("[link](https://a.b/c?x=1) and www.test.org/page text"),
        "[link] and www.test.org/page text"
    );
    assert_eq!(s("no urls here"), "no urls here");
    assert_eq!(s(""), "");
}

#[test]
fn outline_keeps_levels_one_to_four() {
    let text = "# A\n## B\n### C\n#### D\n##### E\n###### F\n# G\n## H\n### I\n";
    let got = extract_heading_outline(text.into(), Some(8.0)).unwrap();
    assert_eq!(got, ["A", "B", "C", "D", "G", "H", "I"]);
    assert_eq!(got.len(), 7);
    assert_eq!(extract_heading_outline(text.into(), None).unwrap(), got);
}

#[test]
fn outline_needs_a_space_and_trims() {
    let got = extract_heading_outline("text\n#NoSpace\n#  Spaced  \n".into(), None).unwrap();
    assert_eq!(got, ["Spaced"]);
    assert!(
        extract_heading_outline("plain text only".into(), None)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn outline_honors_max() {
    let got = extract_heading_outline("# A\n# B\n# C".into(), Some(1.0)).unwrap();
    assert_eq!(got, ["A"]);
    assert_eq!(
        extract_heading_outline("# A\n# B\n# C".into(), Some(2.0)).unwrap(),
        ["A", "B"]
    );
    assert!(
        extract_heading_outline("# A".into(), Some(0.0))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn honest_miss_lists_sources_outline_and_default_steps() {
    let out = miss(
        json!({"subject": "Lib", "topic": "auth", "tried": ["https://x/a"], "outline": ["Intro", "Setup"]}),
    );
    assert!(out.starts_with("# Lib \u{2014} no topic-specific evidence found\n\n"));
    assert!(out.contains("does not cover \"auth\" with verifiable depth."));
    assert!(out.contains("**Sources checked:**\n- https://x/a\n\n"));
    assert!(out.contains("**What the fetched documentation DOES cover:**\n- Intro\n- Setup\n\n"));
    assert!(out.ends_with("- Try gt_snippets for code-level examples"));
}

#[test]
fn honest_miss_uses_given_next_steps() {
    let out = miss(
        json!({"subject": "Lib", "topic": "auth", "tried": [], "nextSteps": ["Try X", "Try Y"]}),
    );
    assert!(out.ends_with("**Sources checked:**\n\n**What to try next:**\n- Try X\n- Try Y"));
    assert!(!out.contains("DOES cover"));
    assert!(!out.contains("gt_search"));
}

#[test]
fn honest_miss_without_topic_prints_undefined() {
    let out = miss(json!({"subject": "Lib", "tried": ["u1", "u2"]}));
    assert!(out.contains("does not cover \"undefined\" with verifiable depth."));
    assert!(out.contains("- u1\n- u2\n"));
    assert!(out.contains("combining the library name and \"undefined\""));
}

#[test]
fn honest_miss_raises_through_the_export() {
    assert_eq!(
        build_honest_miss(Value::Null).unwrap_err(),
        "TypeError: Cannot destructure property 'subject' of 'opts' as it is null."
    );
    assert!(build_honest_miss(json!({})).is_err());
}
