//! The original's "audit patterns stay linear on long lines": the 12 shapes that used to backtrack
//! badly, the !important rescan, and every pattern on adversarial repeated tokens.

use super::tests::{hits, pattern};
use super::*;
use gt_core::hardening_inputs::timed;
use gt_core::s16::{U, u};

#[test]
fn twelve_long_lines_stay_linear() {
    let run = &security_names().cmd_run;
    let cases: Vec<(&str, String)> = vec![
        (
            "SQL injection via f-string or % formatting",
            "f'.execute(".repeat(1_500),
        ),
        (
            "onClick on non-interactive element \u{2014} WCAG 2.1.1",
            format!("@ts-ignore{}", "<p ".repeat(30_000)),
        ),
        (
            "Render-blocking <script> without async or defer",
            "<script ".repeat(12_000),
        ),
        (
            "Icon-only button missing aria-label",
            "<button ".repeat(12_000),
        ),
        (
            "Inline style object on View or Text",
            "<View {".repeat(12_000),
        ),
        (
            "Image missing alt \u{2014} WCAG 1.1.1 failure",
            "Image ".repeat(15_000),
        ),
        (
            "subprocess with shell=True",
            "subprocess.run(/".repeat(6_000),
        ),
        (
            "requests with verify=False \u{2014} TLS validation disabled",
            "requests.get(/".repeat(6_000),
        ),
        ("Mutable default argument", "def f(".repeat(15_000)),
        (
            "Command injection \u{2014} shell exec with dynamic input",
            format!("{run}(").repeat(20_000),
        ),
        (
            "Path traversal \u{2014} file system access with user input",
            "readFile(".repeat(10_000),
        ),
        (
            "Route handler exposes error stack trace",
            ".json({".repeat(13_000),
        ),
    ];
    assert_eq!(cases.len(), 12);
    for (title, line) in cases {
        timed(title, || hits(title, &line, None));
    }
}

#[test]
fn important_overuse_does_not_rescan_the_file_for_every_line() {
    let lines_text: Vec<String> = (0..6000)
        .map(|i| format!(".u{i}{{margin:{i}px!important}}"))
        .collect();
    let content = u(&lines_text.join("\n"));
    let lines_u: Vec<U> = lines_text.iter().map(|l| u(l)).collect();
    let lines: Vec<&[u16]> = lines_u.iter().map(Vec::as_slice).collect();
    let p = pattern("!important overuse");
    let flagged = timed("!important", || {
        lines
            .iter()
            .filter(|l| {
                let ctx = Ctx {
                    line: l,
                    content: &content,
                    char_offset: 0,
                    lines: &lines,
                    line_index: 0,
                    file_path: None,
                };
                p.test(&ctx)
            })
            .count()
    });
    assert_eq!(flagged, 6000);
}

/// Every pattern on repeated tokens that make backtracking engines blow up; the content is the
/// line itself, so the "near the line" patterns scan the same text.
#[test]
fn every_pattern_is_linear_on_adversarial_lines() {
    let names = security_names();
    let tokens = [
        "<p ",
        "<button ",
        "<View {",
        "(((",
        "{{{",
        "\"\"\"",
        "$ {",
        "=\t",
        "a=b ",
        ".json({",
        "<img ",
        "def f(",
        "\u{60}${",
        "readFile(",
        "<Image ",
        "on:click=",
        "@Input()",
        "*ngIf=",
        "font-size: 1px; ",
    ];
    for token in tokens.iter().copied().chain([names.cmd_run.as_str()]) {
        let text = token.repeat(60_000 / token.len().max(1));
        let line = u(&text);
        let lines = [line.as_slice()];
        let path = u("x.tsx");
        let ctx = Ctx {
            line: &line,
            content: &line,
            char_offset: 0,
            lines: &lines,
            line_index: 0,
            file_path: Some(&path),
        };
        timed(&format!("token {token:?}"), || {
            for p in audit_patterns() {
                let _ = p.test(&ctx);
            }
        });
    }
}
