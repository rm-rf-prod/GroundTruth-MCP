//! JS number text and parsing: Number(string), Number.prototype.toString, Math.round, whitespace.

/// JS WhiteSpace and LineTerminator: what trim and the regex class \s agree on.
pub fn is_ws(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{D}' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}')
}

/// s.split(/\s+/): the pieces between runs of whitespace, a leading or trailing run leaving an empty piece.
pub fn split_ws(s: &str) -> Vec<String> {
    let (mut pieces, mut cur, mut in_ws) = (Vec::new(), String::new(), false);
    for c in s.chars() {
        if !is_ws(c) {
            cur.push(c);
            in_ws = false;
        } else if !in_ws {
            pieces.push(std::mem::take(&mut cur));
            in_ws = true;
        }
    }
    pieces.push(cur);
    pieces
}

/// JS `Number.prototype.toString()`: `1e+21`, `5e-324`, `0` for `-0`, `NaN`, `Infinity`, and the
/// shortest digits that read back as the same number.
pub fn number_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x < 0.0 {
        return format!("-{}", number_to_string(-x));
    }
    if x.is_infinite() {
        return "Infinity".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.fract() == 0.0 && x.abs() < (1u64 << 53) as f64 {
        return (x as i64).to_string();
    }
    let json = serde_json::to_string(&x).unwrap_or_default();
    let (mantissa, exponent) = match json.find(['e', 'E']) {
        Some(i) => (&json[..i], json[i + 1..].parse::<i64>().unwrap_or(0)),
        None => (json.as_str(), 0),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = format!("{int}{frac}");
    let lead = all.len() - all.trim_start_matches('0').len();
    let digits = all[lead..].trim_end_matches('0');
    let k = digits.len() as i64;
    let n = int.len() as i64 - lead as i64 + exponent;
    let mut out = String::with_capacity(digits.len() + 8);
    if k <= n && n <= 21 {
        out.push_str(digits);
        out.extend(std::iter::repeat_n('0', (n - k) as usize));
    } else if 0 < n && n <= 21 {
        out.push_str(&digits[..n as usize]);
        out.push('.');
        out.push_str(&digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-n) as usize));
        out.push_str(digits);
    } else {
        let e = n - 1;
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push_str(if e < 0 { "e-" } else { "e+" });
        out.push_str(&e.abs().to_string());
    }
    out
}

/// JS `Math.round`: halves toward positive infinity, `-0` for negatives that round to zero.
pub fn math_round(x: f64) -> f64 {
    if !x.is_finite() || x == x.trunc() {
        return x;
    }
    let floor = x.floor();
    let r = if x - floor >= 0.5 { floor + 1.0 } else { floor };
    if r == 0.0 && x < 0.0 { -0.0 } else { r }
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn decimal_ok(s: &str) -> bool {
    let (mant, exp) = match s.find(['e', 'E']) {
        Some(i) => (&s[..i], Some(&s[i + 1..])),
        None => (s, None),
    };
    if exp.is_some_and(|e| !digits(e.strip_prefix(['+', '-']).unwrap_or(e))) {
        return false;
    }
    let (int, frac) = match mant.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (mant, None),
    };
    (int.is_empty() || digits(int))
        && frac.is_none_or(|f| f.is_empty() || digits(f))
        && (!int.is_empty() || frac.is_some_and(|f| !f.is_empty()))
}

/// The value of digits in a power-of-two radix, rounded once to nearest-even like V8: the first
/// 64 significant bits, a sticky bit for the rest, then the scale.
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
    let t = s.trim_matches(is_ws);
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
            let ok = !rest.is_empty() && rest.chars().all(|c| c.is_digit(radix));
            return if ok {
                radix_value(rest, radix)
            } else {
                f64::NAN
            };
        }
    }
    let (neg, body) = match t.as_bytes()[0] {
        b'-' => (true, &t[1..]),
        b'+' => (false, &t[1..]),
        _ => (false, t),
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
