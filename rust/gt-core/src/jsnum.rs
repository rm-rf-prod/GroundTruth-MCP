//! JS Number(string) and a few Number helpers.

use super::s16;

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn decimal_ok(s: &str) -> bool {
    let (mant, exp) = match s.find(['e', 'E']) {
        Some(i) => (&s[..i], Some(&s[i + 1..])),
        None => (s, None),
    };
    if let Some(e) = exp
        && !digits(e.strip_prefix(['+', '-']).unwrap_or(e))
    {
        return false;
    }
    let (int, frac) = match mant.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (mant, None),
    };
    let int_ok = int.is_empty() || digits(int);
    let frac_ok = frac.is_none_or(|f| f.is_empty() || digits(f));
    int_ok && frac_ok && (!int.is_empty() || frac.is_some_and(|f| !f.is_empty()))
}

/// The exact value of digits in a power-of-two radix, rounded once to nearest-even like V8:
/// the first 64 significant bits, a sticky bit for the rest, then the scale.
fn radix_value(digits: &str, radix: u32) -> f64 {
    let (mut m, mut taken, mut dropped, mut sticky) = (0u64, 0u32, 0i32, false);
    for c in digits.chars() {
        let d = u64::from(c.to_digit(radix).unwrap_or(0));
        for i in (0..radix.trailing_zeros()).rev() {
            let bit = (d >> i) & 1;
            if taken == 0 && bit == 0 {
                continue;
            }
            if taken < 64 {
                m = m << 1 | bit;
                taken += 1;
            } else {
                dropped += 1;
                sticky |= bit == 1;
            }
        }
    }
    (m | u64::from(sticky)) as f64 * 2f64.powi(dropped)
}

/// Number(s) for a string, NaN when it is not a numeric literal.
pub fn to_number(s: &str) -> f64 {
    let units: Vec<u16> = s.encode_utf16().collect();
    let t = s16::string(s16::trim(&units));
    if t.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0b", 2),
        ("0B", 2),
        ("0o", 8),
        ("0O", 8),
    ] {
        if let Some(rest) = t.strip_prefix(prefix) {
            return if rest.is_empty() || !rest.chars().all(|c| c.is_digit(radix)) {
                f64::NAN
            } else {
                radix_value(rest, radix)
            };
        }
    }
    let (neg, body) = match t.as_bytes()[0] {
        b'-' => (true, &t[1..]),
        b'+' => (false, &t[1..]),
        _ => (false, t.as_str()),
    };
    let v = if body == "Infinity" {
        f64::INFINITY
    } else if decimal_ok(body) {
        body.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        return f64::NAN;
    };
    if neg { -v } else { v }
}

#[cfg(test)]
mod tests {
    use super::to_number;

    #[test]
    fn matches_number() {
        assert_eq!(to_number(" 12 "), 12.0);
        assert_eq!(to_number(""), 0.0);
        assert!(to_number("1_0").is_nan());
        assert!(to_number("inf").is_nan());
        assert_eq!(to_number("0x1f"), 31.0);
        assert_eq!(to_number(".5"), 0.5);
        assert!(to_number(".").is_nan());
        assert_eq!(to_number("-Infinity"), f64::NEG_INFINITY);
    }

    #[test]
    fn radix_literals_round_once_like_v8() {
        assert_eq!(to_number("0x20000000000001"), 9007199254740992.0);
        assert_eq!(to_number("0x20000000000003"), 9007199254740996.0);
        assert_eq!(to_number("0x1fffffffffffff"), 9007199254740991.0);
        let above_tie = format!("0x20000000000001{}1", "0".repeat(20));
        assert_eq!(to_number(&above_tie), 9007199254740994.0 * 2f64.powi(84));
        assert_eq!(to_number(&format!("0b1{}", "0".repeat(70))), 2f64.powi(70));
        assert_eq!(to_number("0o777777777777777777"), 2f64.powi(54));
        assert_eq!(to_number(&format!("0x{}", "f".repeat(300))), f64::INFINITY);
        assert_eq!(to_number("0x0"), 0.0);
    }
}
