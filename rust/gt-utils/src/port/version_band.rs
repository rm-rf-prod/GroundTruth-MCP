//! version-band.ts, release-filter.ts, version-check.ts (the pure parts): version bands.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use std::sync::LazyLock;

static MAJOR: LazyLock<Rx> = LazyLock::new(|| fixed(r"v?(\d{1,4})", "i"));
static HEAD_VER: LazyLock<Rx> = LazyLock::new(|| fixed(r"\bv?(\d{1,3})(?:\.\d+)*\b", "i"));
static DATES: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\d{4}-\d{2}-\d{2}|\d{1,2}[./]\d{1,2}[./]\d{4}", ""));
static FENCE: LazyLock<Rx> = LazyLock::new(|| fixed(r"^\s*(?:```|~~~)", ""));
static HEADING3: LazyLock<Rx> = LazyLock::new(|| fixed(r"^(#{1,3})\s+(.+)", ""));
static SECTION_SPLIT: LazyLock<Rx> = LazyLock::new(|| fixed(r"\n(?=###\s)", ""));

/// parseMajor: the first number of up to four digits, unless it looks like a year.
pub fn parse_major(version: Option<&str>) -> Option<f64> {
    let v = version.filter(|v| !v.is_empty())?;
    let t = u(v);
    let m = MAJOR.find(s16::trim(&t), 0)?;
    let digits = s16::string(m.get(s16::trim(&t), 1)?);
    let n: f64 = digits.parse().ok()?;
    (n < 1000.0).then_some(n)
}

fn heading_versions(heading: &[u16]) -> Vec<f64> {
    let text = DATES.replace_all_lit(heading, &u(" "));
    HEAD_VER
        .all(&text)
        .iter()
        .filter_map(|m| s16::string(m.get(&text, 1)?).parse::<f64>().ok())
        .filter(|n| *n < 1000.0)
        .collect()
}

struct Seg {
    versions: Vec<f64>,
    lines: Vec<U>,
}

/// sliceVersionBand.
pub fn slice_version_band(content: &str, from: Option<&str>, to: Option<&str>) -> String {
    let (from_major, to_major) = (parse_major(from), parse_major(to));
    if from_major.is_none() && to_major.is_none() {
        return content.to_owned();
    }
    let low = from_major.unwrap_or(f64::NEG_INFINITY);
    let high = to_major.unwrap_or(f64::INFINITY);
    let text = u(content);
    let mut segs: Vec<Seg> = Vec::new();
    let mut in_fence = false;
    for line in s16::split_lit(&text, "\n") {
        if FENCE.test(line) {
            in_fence = !in_fence;
        }
        let h = if in_fence {
            None
        } else {
            HEADING3.find(line, 0)
        };
        if let Some(h) = h {
            let heading = h.get(line, 2).unwrap_or(&[]);
            segs.push(Seg {
                versions: heading_versions(heading),
                lines: vec![line.to_vec()],
            });
        } else if let Some(cur) = segs.last_mut() {
            cur.lines.push(line.to_vec());
        } else {
            segs.push(Seg {
                versions: vec![],
                lines: vec![line.to_vec()],
            });
        }
    }
    let (mut last_include, mut any) = (false, false);
    let mut kept: Vec<U> = Vec::new();
    for seg in &segs {
        let include = if seg.versions.is_empty() {
            last_include
        } else {
            let inc = seg.versions.iter().any(|v| *v >= low && *v <= high);
            last_include = inc;
            any |= inc;
            inc
        };
        if include {
            let refs: Vec<&[u16]> = seg.lines.iter().map(Vec::as_slice).collect();
            kept.push(s16::join(&refs, "\n"));
        }
    }
    if !any {
        return content.to_owned();
    }
    let refs: Vec<&[u16]> = kept.iter().map(Vec::as_slice).collect();
    s16::string(s16::trim(&s16::join(&refs, "\n")))
}

/// filterReleasesByVersion.
pub fn filter_releases(raw: &str, from: Option<&str>, to: Option<&str>) -> String {
    let (from_major, to_major) = (parse_major(from), parse_major(to));
    if from_major.is_none() && to_major.is_none() {
        return raw.to_owned();
    }
    let low = from_major.unwrap_or(f64::NEG_INFINITY);
    let high = to_major.unwrap_or(f64::INFINITY);
    let text = u(raw);
    let mut parts = SECTION_SPLIT.split(&text);
    let header: &[u16] = if !parts.is_empty() && !s16::starts_with(parts[0], "###") {
        parts.remove(0)
    } else {
        &[]
    };
    let mut last_include = false;
    let mut kept: Vec<&[u16]> = Vec::new();
    for entry in parts {
        let first = s16::split_lit(entry, "\n")[0];
        if let Some(major) = parse_major(Some(&s16::string(first))) {
            last_include = major >= low && major <= high;
        }
        if last_include {
            kept.push(entry);
        }
    }
    if kept.is_empty() {
        return raw.to_owned();
    }
    let body = s16::join(&kept, "\n");
    if header.is_empty() {
        return s16::string(&body);
    }
    s16::string(&[s16::trim_end(header), &u("\n"), &body].concat())
}

/// isNewerVersion.
pub fn is_newer(latest: &str, current: &str) -> bool {
    fn parse(v: &str) -> [f64; 3] {
        let v = v.strip_prefix('v').unwrap_or(v);
        let core = v.split('-').next().unwrap_or("");
        let mut out = [0.0; 3];
        for (i, part) in core.split('.').take(3).enumerate() {
            out[i] = gt_core::jsnum::to_number(part);
        }
        out
    }
    let (l, c) = (parse(latest), parse(current));
    if !l[0].is_finite() || !c[0].is_finite() {
        return false;
    }
    for i in 0..3 {
        if l[i] != c[i] {
            return l[i] > c[i];
        }
    }
    false
}
