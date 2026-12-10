//! JS string layout the CLI help relies on: first sentence, padded columns, line prefixes.

use gt_core::s16;

fn is_word(c: u16) -> bool {
    matches!(c, 0x30..=0x39 | 0x41..=0x5A | 0x5F | 0x61..=0x7A)
}

/// True when the units before `end` (which is a period) close one of the abbreviations that do not end a sentence.
fn closes_abbreviation(u: &[u16], end: usize) -> bool {
    ["e.g.", "i.e.", "etc.", "vs."].iter().any(|abbr| {
        let a = s16::u(abbr);
        end >= a.len() && u[end - a.len()..end] == a[..] && (end == a.len() || !is_word(u[end - a.len() - 1]))
    })
}

/// Split at the first whitespace that follows a period, except after "e.g.", "i.e.", "etc." and "vs.".
pub fn first_sentence(text: &str) -> String {
    let u = s16::u(text);
    let cut = (1..u.len()).find(|&i| s16::is_ws(u[i]) && u[i - 1] == u16::from(b'.') && !closes_abbreviation(&u, i)).unwrap_or(u.len());
    s16::string(s16::trim(&u[..cut]))
}

fn width(s: &str) -> usize {
    s.encode_utf16().count()
}

pub fn columns(rows: &[Vec<String>]) -> String {
    let cols = rows.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..cols).map(|i| rows.iter().map(|r| r.get(i).map_or(0, |c| width(c))).max().unwrap_or(0)).collect();
    let lines: Vec<String> = rows
        .iter()
        .map(|r| {
            let cells: Vec<String> =
                r.iter()
                    .enumerate()
                    .map(|(i, cell)| {
                        if i + 1 < r.len() { format!("{cell}{}", " ".repeat(widths[i].saturating_sub(width(cell)))) } else { cell.clone() }
                    })
                    .collect();
            s16::string(s16::trim_end(&s16::u(&cells.join("  "))))
        })
        .collect();
    lines.join("\n")
}

/// `replace(/^/gm, prefix)`: a prefix at the start and after every line terminator.
pub fn indent(text: &str, prefix: &str) -> String {
    let mut out = String::from(prefix);
    for c in text.chars() {
        out.push(c);
        if matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
            out.push_str(prefix);
        }
    }
    out
}

pub fn collapse_spaces(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut run = 0;
    for c in line.chars() {
        run = if c == ' ' { run + 1 } else { 0 };
        if c != ' ' || run == 1 {
            out.push(c);
        }
    }
    out
}
