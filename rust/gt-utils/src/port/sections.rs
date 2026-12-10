//! sections.ts: markdown sections for BM25 scoring.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_core::scan16_lines::is_fence_line;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub struct Section {
    pub heading: U,
    pub content: U,
    pub level: f64,
    pub score: f64,
}

static HEADING: LazyLock<Rx> = LazyLock::new(|| fixed(r"^(#{1,4})\s+(.+)", ""));
static PARAS: LazyLock<Rx> = LazyLock::new(|| fixed(r"\n{2,}", ""));
static MARKS: LazyLock<Rx> = LazyLock::new(|| fixed(r"[#*_`]", ""));

impl Section {
    fn new(heading: &[u16], content: &[u16], level: f64) -> Section {
        Section {
            heading: heading.to_vec(),
            content: content.to_vec(),
            level,
            score: 0.0,
        }
    }

    /// The section as the original's plain object.
    pub fn to_value(&self) -> Value {
        json!({
            "heading": s16::out(&self.heading),
            "content": s16::out(&self.content),
            "level": crate::js::number(self.level),
            "score": crate::js::number(self.score),
        })
    }
}

fn synthetic(content: &[u16]) -> Option<Vec<Section>> {
    let paragraphs = PARAS.split(content);
    if paragraphs.len() <= 3 {
        return None;
    }
    let mut out = Vec::new();
    let (mut chunk, mut len): (Vec<&[u16]>, usize) = (Vec::new(), 0);
    let flush = |chunk: &[&[u16]], out: &mut Vec<Section>| {
        let first = s16::head(chunk[0], 80);
        let cleaned = MARKS.replace_all_lit(first, &[]);
        let head = s16::trim(&cleaned);
        let heading = if head.is_empty() {
            u("(section)")
        } else {
            head.to_vec()
        };
        out.push(Section::new(&heading, &s16::join(chunk, "\n\n"), 2.0));
    };
    for para in paragraphs {
        chunk.push(para);
        len += para.len();
        if len > 800 || chunk.len() >= 4 {
            flush(&chunk, &mut out);
            chunk.clear();
            len = 0;
        }
    }
    if !chunk.is_empty() {
        flush(&chunk, &mut out);
    }
    (out.len() > 2).then_some(out)
}

pub fn parse_sections(content: &[u16]) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut in_fence = false;
    for line in s16::split_lit(content, "\n") {
        if is_fence_line(line) {
            in_fence = !in_fence;
        }
        // The pattern is anchored at the line start and opens with a hash.
        let heading = if in_fence || line.first() != Some(&35) {
            None
        } else {
            HEADING.find(line, 0)
        };
        let mut text = line.to_vec();
        text.push(10);
        if let Some(m) = heading {
            let level = m.get(line, 1).map_or(1, <[u16]>::len);
            sections.push(Section::new(
                m.get(line, 2).unwrap_or(&[]),
                &[],
                level as f64,
            ));
        } else if let Some(cur) = sections.last_mut() {
            cur.content.extend(text);
        } else {
            sections.push(Section::new(&u("(overview)"), &text, 0.0));
        }
    }
    if sections.len() <= 1
        && content.len() > 2000
        && let Some(s) = synthetic(content)
    {
        return s;
    }
    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_fences_and_preamble() {
        let s = parse_sections(&u("intro\n# A\nx\n~~~\n# not\n~~~\n## B\n"));
        let heads: Vec<String> = s.iter().map(|s| s16::string(&s.heading)).collect();
        assert_eq!(heads, ["(overview)", "A", "B"]);
        assert_eq!(s[1].content, u("x\n~~~\n# not\n~~~\n"));
    }
}
