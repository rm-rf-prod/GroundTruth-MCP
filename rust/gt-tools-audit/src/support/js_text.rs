//! JS string helpers the tools use: number-to-string of lockfile versions, `encodeURIComponent`, `parseInt`.

use serde_json::Value;

/// `String(value)` for a JSON value, as `${value}` prints it (number and undefined markers included).
pub fn to_js_string(value: &Value) -> String {
    String::from_utf16_lossy(&gt_core::jsval::template(Some(value)))
}

/// `encodeURIComponent`: everything but `A-Za-z0-9 - _ . ! ~ * ' ( )` as UTF-8 percent escapes.
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `parseInt(raw, 10)` as a number; NaN when there are no leading digits.
pub fn parse_int(raw: &str) -> f64 {
    let rest = raw
        .trim_start_matches(|c: char| gt_core::s16::is_ws(c as u32 as u16) && c.len_utf16() == 1);
    let (sign, digits) = match rest.strip_prefix('-') {
        Some(tail) => (-1.0, tail),
        None => (1.0, rest.strip_prefix('+').unwrap_or(rest)),
    };
    let end = digits.bytes().take_while(u8::is_ascii_digit).count();
    if end == 0 {
        return f64::NAN;
    }
    sign * digits[..end].parse::<f64>().unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn values_print_as_template_literals_do() {
        assert_eq!(to_js_string(&json!("1.2.3")), "1.2.3");
        assert_eq!(to_js_string(&json!(2)), "2");
        assert_eq!(to_js_string(&json!(1.5)), "1.5");
        assert_eq!(to_js_string(&json!([1, null, "a"])), "1,,a");
        assert_eq!(to_js_string(&json!({"a": 1})), "[object Object]");
    }

    #[test]
    fn uri_components_escape_like_encode_uri_component() {
        assert_eq!(
            encode_uri_component("a b&c/é~*'()!"),
            "a%20b%26c%2F%C3%A9~*'()!"
        );
    }

    #[test]
    fn parse_int_reads_leading_digits() {
        assert_eq!(parse_int("8"), 8.0);
        assert_eq!(parse_int("  12abc"), 12.0);
        assert_eq!(parse_int("-3"), -3.0);
        assert!(parse_int("x").is_nan() && parse_int("").is_nan());
    }
}
