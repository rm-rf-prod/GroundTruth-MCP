//! The bytes of an answer that change from run to run, replaced by placeholders on both sides of the comparison (the
//! rule of tools/normalize.mjs): an ISO timestamp with milliseconds becomes {NOW}; the date after "Fetched live " and
//! "fetched " becomes {DATE}. The values replaced must be plausible for a call made now.

use std::time::{SystemTime, UNIX_EPOCH};

fn digits(b: &[u8], from: usize, n: usize) -> bool {
    b.len() >= from + n && b[from..from + n].iter().all(u8::is_ascii_digit)
}

fn is_date(b: &[u8], at: usize) -> bool {
    digits(b, at, 4)
        && b.get(at + 4) == Some(&b'-')
        && digits(b, at + 5, 2)
        && b.get(at + 7) == Some(&b'-')
        && digits(b, at + 8, 2)
}

fn is_stamp(b: &[u8], at: usize) -> bool {
    is_date(b, at)
        && b.get(at + 10) == Some(&b'T')
        && digits(b, at + 11, 2)
        && b.get(at + 13) == Some(&b':')
        && digits(b, at + 14, 2)
        && b.get(at + 16) == Some(&b':')
        && digits(b, at + 17, 2)
        && b.get(at + 19) == Some(&b'.')
        && digits(b, at + 20, 3)
        && b.get(at + 23) == Some(&b'Z')
}

/// Days since 1970-01-01 as (year, month, day).
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

fn day_text(days_back: i64) -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, m, d) = civil(i64::try_from(secs / 86_400).unwrap_or(0) - days_back);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The date after "Fetched live " or "fetched " at `i` (not the start of a timestamp): the prefix, whether it is the
/// live one, and where the date ends.
fn dated(text: &str, i: usize) -> Option<(&'static str, bool, usize)> {
    [("Fetched live ", true), ("fetched ", false)]
        .into_iter()
        .find_map(|(prefix, live)| {
            let at = i + prefix.len();
            (text[i..].starts_with(prefix)
                && is_date(text.as_bytes(), at)
                && !is_stamp(text.as_bytes(), at))
            .then_some((prefix, live, at))
        })
}

/// The text with the volatile bytes replaced and what is wrong with the values replaced (nothing when plausible):
/// a stamp or date in the future or before 2026, a "Fetched live" date other than today (or yesterday, for a call
/// made across midnight).
pub fn normalize(text: &str) -> (String, Vec<String>) {
    let b = text.as_bytes();
    let (today, yesterday, tomorrow) = (day_text(0), day_text(1), day_text(-1));
    let mut out = String::with_capacity(text.len());
    let mut problems = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if is_stamp(b, i) {
            let day = &text[i..i + 10];
            if day < "2026-01-01" || day > tomorrow.as_str() {
                problems.push(format!("implausible timestamp {}", &text[i..i + 24]));
            }
            out.push_str("{NOW}");
            i += 24;
        } else if let Some((prefix, live, at)) = dated(text, i) {
            let day = &text[at..at + 10];
            if (live && day != today && day != yesterday) || day > tomorrow.as_str() {
                problems.push(format!("implausible date after {prefix:?}: {day}"));
            }
            out.push_str(prefix);
            out.push_str("{DATE}");
            i = at + 10;
        } else {
            let step = text[i..].chars().next().map_or(1, char::len_utf8);
            out.push_str(&text[i..i + step]);
            i += step;
        }
    }
    (out, problems)
}
