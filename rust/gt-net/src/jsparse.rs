//! `parseInt` and `Number.parseFloat`: both read the longest numeric prefix and give NaN when
//! there is none.

use gt_core::s16;

fn trimmed(raw: &str) -> String {
    s16::string(s16::trim_start(&s16::u(raw)))
}

/// `parseInt(raw, radix)` for radix 10 and 16.
pub fn parse_int(raw: &str, radix: u32) -> f64 {
    let s = trimmed(raw);
    let (negative, mut rest) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s.strip_prefix('+').unwrap_or(&s)),
    };
    if radix == 16 {
        rest = rest
            .strip_prefix("0x")
            .or_else(|| rest.strip_prefix("0X"))
            .unwrap_or(rest);
    }
    let digits: Vec<u32> = rest.chars().map_while(|c| c.to_digit(radix)).collect();
    if digits.is_empty() {
        return f64::NAN;
    }
    let value = if radix == 10 {
        // INFALLIBLE: ASCII digits only, so the f64 parse cannot fail.
        digits
            .iter()
            .map(|d| char::from_digit(*d, 10).unwrap_or('0'))
            .collect::<String>()
            .parse::<f64>()
            .unwrap_or(f64::NAN)
    } else {
        digits
            .iter()
            .fold(0.0, |acc, d| acc * f64::from(radix) + f64::from(*d))
    };
    if negative { -value } else { value }
}

fn count_digits(b: &[u8], from: usize) -> usize {
    b[from..].iter().take_while(|c| c.is_ascii_digit()).count()
}

/// `Number.parseFloat(raw)`.
pub fn parse_float(raw: &str) -> f64 {
    let s = trimmed(raw);
    let b = s.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'+' | b'-')));
    if s[i..].starts_with("Infinity") {
        return if b.first() == Some(&b'-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let int_digits = count_digits(b, i);
    i += int_digits;
    let mut frac_digits = 0;
    if b.get(i) == Some(&b'.') {
        frac_digits = count_digits(b, i + 1);
        i += 1 + frac_digits;
    }
    if int_digits + frac_digits == 0 {
        return f64::NAN;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(b.get(i + 1), Some(b'+' | b'-')));
        let exp_digits = count_digits(b, i + 1 + sign);
        if exp_digits > 0 {
            i += 1 + sign + exp_digits;
        }
    }
    s[..i].parse::<f64>().unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_int_reads_a_prefix() {
        assert_eq!(parse_int("12px", 10), 12.0);
        assert_eq!(parse_int("  -7", 10), -7.0);
        assert_eq!(parse_int("+5", 10), 5.0);
        assert!(parse_int("abc", 10).is_nan());
        assert!(parse_int("", 10).is_nan());
        assert!(parse_int("-", 10).is_nan());
        assert_eq!(parse_int("1e3", 10), 1.0);
        assert_eq!(parse_int("0x1f", 16), 31.0);
        assert_eq!(parse_int("ffff", 16), 65535.0);
        assert_eq!(parse_int("8.8.8.8", 16), 8.0);
        assert_eq!(parse_int("1%eth0", 16), 1.0);
        assert!(parse_int("g", 16).is_nan());
        assert!(parse_int("0x", 16).is_nan());
    }

    #[test]
    fn parse_float_reads_a_prefix() {
        assert_eq!(parse_float("0.5abc"), 0.5);
        assert_eq!(parse_float(".5"), 0.5);
        assert_eq!(parse_float("5."), 5.0);
        assert_eq!(parse_float("1e3x"), 1000.0);
        assert_eq!(parse_float("1e"), 1.0);
        assert_eq!(parse_float("-2.5e-1"), -0.25);
        assert_eq!(parse_float("Infinity"), f64::INFINITY);
        assert_eq!(parse_float("-Infinityx"), f64::NEG_INFINITY);
        assert!(parse_float(".").is_nan());
        assert!(parse_float("e5").is_nan());
        assert!(parse_float("").is_nan());
        assert_eq!(parse_float("0x10"), 0.0);
    }
}
