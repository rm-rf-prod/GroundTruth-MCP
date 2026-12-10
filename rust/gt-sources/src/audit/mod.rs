//! src/sources/audit-patterns.ts: the 18-category rule set gt_audit runs over source files. The
//! fields of the 107 patterns come from data/audit_patterns.json (tools/gen-sources.mjs, --check);
//! each pattern's `test` closure is code, ported in cases_*.rs and tied to its row by title.

mod cases_a;
mod cases_b;
mod cases_c;
mod cases_d;
mod helpers;
mod re;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_shapes;
#[cfg(test)]
mod tests_speed;
mod util;

use crate::data::{list, text};
use std::sync::LazyLock;

pub use helpers::{SecurityNames, cmd_inject, dsin, dynamic_code, fs_user_input, security_names};

/// One call of a pattern test: `(line, fileContent, charOffset, lines, lineIndex, filePath)`.
/// Text is UTF-16 as JS holds it; `char_offset` is the line's offset in `content`.
pub struct Ctx<'a> {
    pub line: &'a [u16],
    pub content: &'a [u16],
    pub char_offset: usize,
    pub lines: &'a [&'a [u16]],
    pub line_index: usize,
    pub file_path: Option<&'a [u16]>,
}

impl Ctx<'_> {
    fn has(&self, needle: &str) -> bool {
        util::has(self.line, needle)
    }

    fn content_has(&self, needle: &str) -> bool {
        util::has(self.content, needle)
    }
}

/// A pattern's `test`: the original returns the line itself on a hit and null otherwise.
pub type TestFn = fn(&Ctx<'_>) -> bool;

/// Issue["severity"].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Critical => "critical",
            Severity::High => "high",
            Severity::Medium => "medium",
            Severity::Low => "low",
        }
    }
}

/// Issue: what gt_audit reports for a hit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub file: String,
    /// Line in the file, or within the notebook code cell when `cell` is set.
    pub line: usize,
    /// 1-based code-cell index; set only for .ipynb files.
    pub cell: Option<usize>,
    pub category: String,
    pub severity: Severity,
    pub title: String,
    pub detail: String,
    pub fix: String,
    pub docs_query: Option<String>,
}

/// AuditPattern.
pub struct AuditPattern {
    pub category: String,
    pub severity: Severity,
    pub title: String,
    pub detail: String,
    pub fix: String,
    pub docs_query: Option<String>,
    test: TestFn,
}

impl AuditPattern {
    /// Whether `test(...)` is not null: the original's result is the line itself.
    pub fn test(&self, ctx: &Ctx<'_>) -> bool {
        (self.test)(ctx)
    }

    /// The issue runPatterns builds for a hit at `line` of `file`.
    pub fn issue(&self, file: &str, line: usize, cell: Option<usize>) -> Issue {
        Issue {
            file: file.to_owned(),
            line,
            cell,
            category: self.category.clone(),
            severity: self.severity,
            title: self.title.clone(),
            detail: self.detail.clone(),
            fix: self.fix.clone(),
            docs_query: self.docs_query.clone(),
        }
    }
}

fn severity(name: &str) -> Severity {
    match name {
        "critical" => Severity::Critical,
        "high" => Severity::High,
        "medium" => Severity::Medium,
        "low" => Severity::Low,
        // INFALLIBLE: the table's severities are the four above; a test counts them.
        other => panic!("data/audit_patterns.json: unknown severity {other}"),
    }
}

static PATTERNS: LazyLock<Vec<AuditPattern>> = LazyLock::new(|| {
    let n = "audit_patterns";
    let rows = list(n, &helpers::DATA["patterns"]);
    let cases: Vec<&(&str, TestFn)> = [
        cases_a::CASES,
        cases_b::CASES,
        cases_c::CASES,
        cases_d::CASES,
    ]
    .into_iter()
    .flatten()
    .collect();
    // INFALLIBLE: a mismatch is a porting error that the tests catch; running on would pair a test with the wrong row.
    assert_eq!(
        rows.len(),
        cases.len(),
        "audit patterns: table rows and ported tests differ in number"
    );
    rows.iter()
        .zip(cases)
        .map(|(row, (title, test))| {
            let row_title = text(n, &row["title"]);
            assert_eq!(
                &row_title, title,
                "audit patterns: the ported test is not the table row's"
            );
            AuditPattern {
                category: text(n, &row["category"]),
                severity: severity(&text(n, &row["severity"])),
                title: row_title,
                detail: text(n, &row["detail"]),
                fix: text(n, &row["fix"]),
                docs_query: row["docsQuery"].as_str().map(str::to_owned),
                test: *test,
            }
        })
        .collect()
});

/// AUDIT_PATTERNS, in the original's order.
pub fn audit_patterns() -> &'static [AuditPattern] {
    &PATTERNS
}

/// Splits file content into lines as `content.split("\n")` does.
pub fn split_lines(content: &[u16]) -> Vec<&[u16]> {
    gt_core::s16::split_lit(content, "\n")
}

/// The UTF-16 offset of every line start, as runPatterns counts `charOffset += line.length + 1`.
pub fn line_offsets(lines: &[&[u16]]) -> Vec<usize> {
    let mut at = 0;
    lines
        .iter()
        .map(|l| {
            let start = at;
            at += l.len() + 1;
            start
        })
        .collect()
}
