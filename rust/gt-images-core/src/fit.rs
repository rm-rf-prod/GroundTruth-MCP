//! Measured-width checks (parts.mjs assertFits): layouts are sized from measured widths, never guessed.

use crate::jsv::{R, V, dflt, n, to_n, to_s};
use crate::metrics;
use serde_json::json;

/// Throws when a line would leave its box: layouts are sized from measured widths, never guessed.
pub fn assert_fits(s: &V, size: &V, max_w: &V, opts: &V) -> R<V> {
    let w = metrics::text_width(s, size, &dflt(opts, json!({})))?;
    if w > to_n(max_w) {
        return Err(too_wide(w, to_n(max_w), &to_s(s)));
    }
    Ok(s.clone())
}

fn too_wide(w: f64, max: f64, s: &str) -> String {
    let r = crate::jsv::round;
    format!("text too wide ({} > {}): {s}", n(r(w)), n(r(max)))
}

/// assert_fits for a string at a number size, as the layouts call it.
pub fn fits(s: &str, size: f64, max_w: f64, mono: bool) -> R<String> {
    let w = if mono {
        metrics::mono_width(s, size)
    } else {
        metrics::width(s, size, 400.0)
    };
    if w > max_w {
        return Err(too_wide(w, max_w, s));
    }
    Ok(s.to_owned())
}
