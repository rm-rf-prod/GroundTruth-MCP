//! The table, and the original's audit-patterns.test.ts: advice stays current, hits and misses.

use super::*;
use gt_core::s16::{U, u};

pub(super) fn pattern(title: &str) -> &'static AuditPattern {
    audit_patterns()
        .iter()
        .find(|p| p.title == title)
        .unwrap_or_else(|| panic!("Pattern not found: {title}"))
}

/// `hits(title, line, content = line)` of the original: the test on line 0 of the content, path x.tsx.
pub(super) fn hits(title: &str, line: &str, content: Option<&str>) -> bool {
    let content_text = content.unwrap_or(line);
    let (line_u, content_u): (U, U) = (u(line), u(content_text));
    let lines_u: Vec<U> = content_text.split('\n').map(u).collect();
    let lines: Vec<&[u16]> = lines_u.iter().map(Vec::as_slice).collect();
    let path = u("x.tsx");
    let ctx = Ctx {
        line: &line_u,
        content: &content_u,
        char_offset: 0,
        lines: &lines,
        line_index: 0,
        file_path: Some(&path),
    };
    pattern(title).test(&ctx)
}

#[test]
fn the_table_has_107_patterns_in_18_categories() {
    let all = audit_patterns();
    assert_eq!(all.len(), 107);
    let mut cats: Vec<&str> = all.iter().map(|p| p.category.as_str()).collect();
    cats.sort_unstable();
    cats.dedup();
    assert_eq!(cats.len(), 18);
    assert_eq!(
        all[0].title,
        "Image missing width/height \u{2014} causes CLS"
    );
    assert_eq!(
        all[106].title,
        "Missing error boundary in navigation screen"
    );
    let count = |s: Severity| all.iter().filter(|p| p.severity == s).count();
    assert_eq!(
        [
            count(Severity::Critical),
            count(Severity::High),
            count(Severity::Medium),
            count(Severity::Low)
        ],
        [13, 38, 41, 15]
    );
    assert_eq!(all.iter().filter(|p| p.docs_query.is_some()).count(), 107);
}

#[test]
fn security_names_are_joined_as_the_original_joins_them() {
    let s = security_names();
    assert_eq!(s.dsi_h, ["dangerous", "ly", "SetInner", "HTML"].concat());
    assert_eq!(
        (s.dyn_exec.as_str(), s.dyn_exec_fn.as_str()),
        ("eval(", "eval")
    );
    assert_eq!((s.cmd_run.as_str(), s.cmd_fork.as_str()), ("exec", "spawn"));
}

#[test]
fn an_issue_carries_the_patterns_fields() {
    let p = pattern("100vh \u{2014} use 100dvh for mobile viewport");
    let issue = p.issue("src/a.css", 7, None);
    assert_eq!(
        (issue.file.as_str(), issue.line, issue.cell),
        ("src/a.css", 7, None)
    );
    assert_eq!(issue.severity.as_str(), "medium");
    assert_eq!(issue.docs_query, p.docs_query);
    assert_eq!(p.issue("n.ipynb", 3, Some(2)).cell, Some(2));
}

#[test]
fn lines_and_offsets_follow_split_and_run_patterns() {
    let content = u("ab\ncd\n\nef");
    let lines = split_lines(&content);
    assert_eq!(lines.len(), 4);
    assert_eq!(line_offsets(&lines), [0, 3, 6, 7]);
}

#[test]
fn middleware_advice_is_current() {
    let t = "middleware.ts is deprecated in Next.js 16 (renamed to proxy.ts)";
    let p = pattern(t);
    assert_eq!(p.severity, Severity::Medium);
    assert!(!p.detail.to_lowercase().contains("silent"));
    assert!(
        p.fix.contains("middleware-to-proxy")
            && p.fix.contains("edge runtime")
            && p.fix.contains("15 or earlier")
    );
    assert!(hits(
        t,
        "export function middleware(request: NextRequest) {",
        None
    ));
}

#[test]
fn angular_directives_and_inputs() {
    let t = "Legacy *ngIf / *ngFor structural directive";
    assert_eq!(pattern(t).severity, Severity::Medium);
    assert!(pattern(t).detail.contains("Angular 20") && pattern(t).fix.contains("@switch"));
    assert!(hits(t, "<p *ngSwitchCase=\"'a'\">A</p>", None));
    assert!(hits(t, "<p *ngSwitchDefault>none</p>", None));
    assert!(!hits(t, "<div [ngSwitch]=\"mode\">", None));
    let input = pattern("Mutable @Input() property");
    assert!(!input.fix.contains("@Input() readonly") && input.fix.contains("input<"));
}

#[test]
fn react_advice_is_current() {
    let p = audit_patterns()
        .iter()
        .find(|p| p.category == "react" && p.title.contains("forwardRef"));
    assert!(
        p.is_some_and(|p| !p.title.to_lowercase().contains("deprecated")
            && p.detail.contains("future release"))
    );
    for t in [
        "Missing loading='lazy' on image",
        "Missing fetchpriority on LCP image",
    ] {
        assert!(
            !pattern(t).fix.contains("priority={true}") && pattern(t).fix.contains("preload"),
            "{t}"
        );
    }
    assert!(
        !pattern("100vh \u{2014} use 100dvh for mobile viewport")
            .fix
            .contains("min(100vh, 100dvh)")
    );
    let hash = pattern("MD5 or SHA1 used for password hashing");
    assert!(!hash.fix.contains("passlib") && hash.fix.contains("pwdlib"));
    let touch = "Missing accessible prop on touchable element";
    assert!(!pattern(touch).fix.contains("Add accessible={true}"));
    assert!(!hits(
        touch,
        "<Pressable aria-label=\"Close\" onPress={close}>",
        None
    ));
    assert!(hits(touch, "<Pressable onPress={close}>", None));
    assert!(
        pattern("Route handler without try/catch")
            .detail
            .contains("Express 5")
    );
    assert!(
        pattern("Missing prefers-reduced-motion for animation")
            .docs_query
            .as_ref()
            .is_some_and(|q| q.contains("2.3.3"))
    );
}
