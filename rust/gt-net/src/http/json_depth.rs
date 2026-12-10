//! The nesting cap of `res.json()`: the returned Value clones and drops recursively, so a deep
//! document would overflow the worker's stack.

const MAX_JSON_DEPTH: usize = 1000;

/// Whether brackets outside strings nest more than MAX_JSON_DEPTH levels; checked before parsing, so a
/// hostile document costs one pass instead of a deep tree.
pub(super) fn too_deep(text: &str) -> bool {
    let (mut depth, mut in_str, mut esc) = (0usize, false, false);
    for &b in text.as_bytes() {
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'[' | b'{' => {
                depth += 1;
                if depth > MAX_JSON_DEPTH {
                    return true;
                }
            }
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_counts_brackets_outside_strings() {
        let at = |n: usize| format!("{}1{}", "[".repeat(n), "]".repeat(n));
        assert!(!too_deep(&at(MAX_JSON_DEPTH)));
        assert!(too_deep(&at(MAX_JSON_DEPTH + 1)));
        let in_string = format!(r#"{{"a":"{}\"{}"}}"#, "[".repeat(5000), "{".repeat(5000));
        assert!(!too_deep(&in_string));
        let flat = "[1],".repeat(5000);
        assert!(!too_deep(&format!("[{}0]", flat)));
    }
}
