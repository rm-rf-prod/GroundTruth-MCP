//! config.ts intEnv: an integer from the environment with parseInt's prefix semantics.

/// parseInt(raw, 10): leading whitespace skipped, an optional sign, the digit prefix; NaN
/// when there is none.
fn parse_int(raw: &str) -> f64 {
    let s =
        raw.trim_start_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    let (negative, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let end = digits.bytes().take_while(u8::is_ascii_digit).count();
    if end == 0 {
        return f64::NAN;
    }
    let n: f64 = digits[..end].parse().unwrap_or(f64::NAN);
    if negative { -n } else { n }
}

/// intEnv(name, fallback, min): the fallback when unset, an Error when invalid or below min.
pub fn int_env(name: &str, fallback: f64, min: f64) -> Result<f64, String> {
    let Some(raw) = std::env::var_os(name) else {
        return Ok(fallback);
    };
    let raw = raw.to_string_lossy();
    let parsed = parse_int(&raw);
    if !parsed.is_finite() || parsed < min {
        return Err(format!(
            "Error: Invalid {name}: \"{raw}\" -- must be an integer >= {min}"
        ));
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_int_takes_the_digit_prefix() {
        assert_eq!(parse_int("12abc"), 12.0);
        assert_eq!(parse_int("  5.9"), 5.0);
        assert_eq!(parse_int("-3"), -3.0);
        assert_eq!(parse_int("+7"), 7.0);
        assert!(parse_int("abc").is_nan() && parse_int("").is_nan() && parse_int("-").is_nan());
        assert!(parse_int(&"9".repeat(400)).is_infinite());
    }

    #[test]
    fn unset_is_the_fallback_and_invalid_is_an_error() {
        assert_eq!(int_env("GT_ENV_INT_TEST_UNSET", 8000.0, 0.0), Ok(8000.0));
        // The variable is only read, never set here: PATH always exists and is not an integer.
        assert_eq!(
            int_env("PATH", 1.0, 0.0).unwrap_err(),
            format!(
                "Error: Invalid PATH: \"{}\" -- must be an integer >= 0",
                std::env::var("PATH").unwrap()
            )
        );
    }
}
