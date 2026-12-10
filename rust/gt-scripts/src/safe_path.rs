//! scripts/apply-enrichment.mjs: fullyDecode and safeResolveInput, the guard on the path a user
//! hands the script. decodeURIComponent is repeated until it settles, then the path must be a
//! relative, plain-character path to a regular file inside the project root with one extension.

use crate::error::JsError;
use crate::jspath;
use std::path::PathBuf;

fn hex2(c: &[char], at: usize) -> Option<u8> {
    let (a, b) = (c.get(at + 1)?.to_digit(16)?, c.get(at + 2)?.to_digit(16)?);
    u8::try_from(a * 16 + b).ok()
}

/// decodeURIComponent threw a URIError (malformed escape).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UriError;

/// decodeURIComponent: Err where JS throws a URIError.
pub fn decode_uri_component(input: &str) -> Result<String, UriError> {
    let chars: Vec<char> = input.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < chars.len() {
        if chars[i] != '%' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let lead = hex2(&chars, i).ok_or(UriError)?;
        i += 3;
        if lead < 0x80 {
            out.push(char::from(lead));
            continue;
        }
        let n = lead.leading_ones() as usize;
        if !(2..=4).contains(&n) {
            return Err(UriError);
        }
        let mut bytes = vec![lead];
        for _ in 1..n {
            if chars.get(i) != Some(&'%') {
                return Err(UriError);
            }
            bytes.push(
                hex2(&chars, i)
                    .filter(|b| b & 0xc0 == 0x80)
                    .ok_or(UriError)?,
            );
            i += 3;
        }
        out.push_str(std::str::from_utf8(&bytes).map_err(|_| UriError)?);
    }
    Ok(out)
}

/// Up to ten decode rounds, stopping at a fixed point or at the first malformed escape.
pub fn fully_decode(input: &str) -> String {
    let mut result = input.to_owned();
    for _ in 0..10 {
        match decode_uri_component(&result) {
            Ok(d) if d == result => break,
            Ok(d) => result = d,
            Err(UriError) => break,
        }
    }
    result
}

/// realpathSync's failure text: the first path prefix that does not exist.
fn realpath_error(candidate: &str, e: &std::io::Error) -> JsError {
    let mut prefix = String::new();
    for part in candidate.split('/').filter(|p| !p.is_empty()) {
        prefix = format!("{prefix}/{part}");
        if let Err(inner) = std::fs::symlink_metadata(&prefix) {
            return JsError::fs(&inner, "lstat", &format!("'{prefix}'"));
        }
    }
    JsError::fs(e, "lstat", &format!("'{candidate}'"))
}

fn plain_chars(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | '-'))
}

/// safeResolveInput(rawPath, { allowedExt }) against the real path of the allowed root.
pub fn safe_resolve_input(
    allowed_root: &str,
    raw: &str,
    allowed_ext: &str,
) -> Result<PathBuf, JsError> {
    let fail = |m: &str| Err(JsError::error(m));
    if raw.is_empty() {
        return fail("Path must be a non-empty string");
    }
    let decoded = fully_decode(raw);
    let mut chars = decoded.chars();
    let drive = chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && chars.next() == Some(':');
    if decoded.contains('\0') {
        return fail("Path contains NUL byte");
    }
    if decoded.starts_with('/') {
        return fail("Absolute paths not allowed");
    }
    if drive {
        return fail("Drive letters not allowed");
    }
    if decoded.starts_with("\\\\") || decoded.starts_with("//") {
        return fail("UNC paths not allowed");
    }
    if !plain_chars(&decoded) {
        return fail("Path contains disallowed characters");
    }
    let candidate = jspath::resolve(allowed_root, &decoded);
    let real = std::fs::canonicalize(&candidate).map_err(|e| {
        JsError::error(format!(
            "Cannot resolve path: {}",
            realpath_error(&candidate, &e).message
        ))
    })?;
    let real_text = real.to_string_lossy().into_owned();
    if !real_text.starts_with(&format!("{allowed_root}/")) {
        return Err(JsError::error(format!(
            "Path escapes allowed root: {real_text}"
        )));
    }
    if jspath::extname(&real_text).to_lowercase() != allowed_ext {
        return Err(JsError::error(format!("Only {allowed_ext} files allowed")));
    }
    let meta =
        std::fs::metadata(&real).map_err(|e| JsError::fs(&e, "stat", &format!("'{real_text}'")))?;
    if !meta.is_file() {
        return fail("Path is not a regular file");
    }
    Ok(real)
}

#[cfg(test)]
#[path = "safe_path_tests.rs"]
mod tests;
