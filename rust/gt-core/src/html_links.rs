//! html/links.ts and html/table.ts: tag stripping, href safety and table conversion.

use super::entities::decode_html_entities;
use super::rx::{Rx, fixed};
use super::s16::{self, U, u};
use std::sync::LazyLock;

static TAG: LazyLock<Rx> = LazyLock::new(|| fixed(r"<[^>]+>", ""));
static CONTROL: LazyLock<Rx> = LazyLock::new(|| fixed(r"[\x00-\x1F\x7F]", ""));
static ROW: LazyLock<Rx> = LazyLock::new(|| fixed(r"<tr[^>]*>([\s\S]*?)<\/tr>", "i"));
static CELL: LazyLock<Rx> = LazyLock::new(|| fixed(r"<t[hd][^>]*>([\s\S]*?)<\/t[hd]>", "i"));
static BREAKS: LazyLock<Rx> = LazyLock::new(|| fixed(r"<br\s*\/?>|<\/p>|<\/div>", "i"));
static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));
static CELL_SPECIAL: LazyLock<Rx> = LazyLock::new(|| fixed(r"[\\|]", ""));

/// replaceUntilStable with the pattern replaced by nothing.
pub fn replace_until_stable(text: &[u16], re: &Rx) -> U {
    re.until_stable(text, &[])
}

/// stripTags.
pub fn strip_tags(html: &[u16]) -> U {
    replace_until_stable(html, &TAG)
}

/// normalizeHref.
pub fn normalize_href(raw: &[u16]) -> Result<U, String> {
    let decoded = decode_html_entities(raw)?;
    Ok(s16::trim(&CONTROL.replace_all_lit(&decoded, &[])).to_vec())
}

/// isSafeHref.
pub fn is_safe_href(n: &[u16]) -> bool {
    if n.is_empty() {
        return false;
    }
    if matches!(n[0], 47 | 63 | 35) {
        return true;
    }
    let Some(colon) = n.iter().position(|c| *c == 58) else {
        return true;
    };
    if n.iter()
        .position(|c| *c == 47)
        .is_some_and(|slash| slash < colon)
    {
        return true;
    }
    let scheme = s16::string(&s16::lower(&n[..colon]));
    matches!(scheme.as_str(), "http" | "https" | "mailto" | "tel")
}

/// Columns and cells a table keeps (BREAKS.md): a row of thousands of cells padded to every
/// other row is gigabytes of text.
const MAX_COLS: usize = 64;
const MAX_CELLS: usize = 20_000;

/// convertTable.
pub fn convert_table(table: &[u16]) -> U {
    let mut rows: Vec<Vec<U>> = Vec::new();
    let mut total = 0;
    for row in ROW.all(table) {
        let body = row.get(table, 1).unwrap_or(&[]);
        let room = MAX_CELLS - total;
        let cells: Vec<U> = CELL
            .all(body)
            .iter()
            .take(MAX_COLS.min(room))
            .map(|c| {
                let inner = c.get(body, 1).unwrap_or(&[]);
                let text = strip_tags(&BREAKS.replace_all_lit(inner, &u(" ")));
                let flat = SPACES.replace_all_lit(&text, &u(" "));
                CELL_SPECIAL.replace_all_t(s16::trim(&flat), |m, t| {
                    [&[92u16][..], &t[m.start()..m.end()]].concat()
                })
            })
            .collect();
        if !cells.is_empty() {
            total += cells.len();
            rows.push(cells);
        }
        if total >= MAX_CELLS {
            break;
        }
    }
    if rows.is_empty() {
        return vec![];
    }
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut lines: Vec<U> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let padded: Vec<&[u16]> = (0..cols)
            .map(|j| row.get(j).map_or(&[][..], Vec::as_slice))
            .collect();
        lines.push([u("| ").as_slice(), &s16::join(&padded, " | "), &u(" |")].concat());
        if i == 0 {
            let dashes: Vec<U> = (0..cols).map(|_| u("---")).collect();
            let parts: Vec<&[u16]> = dashes.iter().map(Vec::as_slice).collect();
            lines.push([u("| ").as_slice(), &s16::join(&parts, " | "), &u(" |")].concat());
        }
    }
    let parts: Vec<&[u16]> = lines.iter().map(Vec::as_slice).collect();
    [u("\n").as_slice(), &s16::join(&parts, "\n"), &u("\n")].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_hrefs_and_tables() {
        assert_eq!(s16::string(&strip_tags(&u("<scr<b>ipt>x"))), "ipt>x");
        assert!(
            is_safe_href(&u("/a"))
                && is_safe_href(&u("a/b:c"))
                && !is_safe_href(&u("javascript:x"))
        );
        let t = convert_table(&u("<tr><th>a|b</th><th>c</th></tr><tr><td>1</td></tr>"));
        assert_eq!(
            s16::string(&t),
            "\n| a\\|b | c |\n| --- | --- |\n| 1 |  |\n"
        );
    }
}
