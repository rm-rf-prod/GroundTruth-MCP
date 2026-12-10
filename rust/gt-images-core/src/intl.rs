//! Intl.NumberFormat("en-US", { maximumFractionDigits }) and Number.prototype.toFixed(1): the two
//! ICU and rounding details that decide bytes in the performance chart.

use gt_core::js;

/// Shortest round-trip digits of a positive finite number, as (digits, point): 0.DIGITS * 10^point.
fn shortest(x: f64) -> (String, i32) {
    let s = format!("{x:e}");
    let (mantissa, exp) = s.split_once('e').unwrap_or((s.as_str(), "0")); // INFALLIBLE: {:e} always prints an exponent
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    (digits, exp.parse::<i32>().unwrap_or(0) + 1)
}

fn split_point(digits: &str, point: i32) -> (String, String) {
    let n = digits.len() as i32;
    if point <= 0 {
        (
            "0".into(),
            "0".repeat(point.unsigned_abs() as usize) + digits,
        )
    } else if point >= n {
        (
            format!("{digits}{}", "0".repeat((point - n) as usize)),
            String::new(),
        )
    } else {
        (
            digits[..point as usize].into(),
            digits[point as usize..].into(),
        )
    }
}

/// Rounds the decimal digits to d fraction digits, halves up (ICU's halfExpand on the shortest digits).
fn round_half_up(int: &str, frac: &str, d: usize) -> (String, String) {
    if frac.len() <= d {
        return (int.into(), frac.into());
    }
    let up = frac.as_bytes().get(d).is_some_and(|b| *b >= b'5');
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(d)).collect();
    if up {
        let mut i = digits.len();
        while i > 0 && digits[i - 1] == b'9' {
            digits[i - 1] = b'0';
            i -= 1;
        }
        if i > 0 {
            digits[i - 1] += 1;
        } else {
            digits.insert(0, b'1');
        }
    }
    let cut = digits.len() - d;
    let text = String::from_utf8_lossy(&digits).into_owned();
    (text[..cut].into(), text[cut..].into())
}

fn group(int: &str) -> String {
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// format(x) with at most max_frac fraction digits, grouping on.
pub fn format_en_us(x: f64, max_frac: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    if x.is_infinite() {
        return format!("{sign}\u{221e}");
    }
    let (digits, point) = shortest(x.abs());
    let (int, frac) = split_point(&digits, point);
    let (int, frac) = round_half_up(&int, &frac, max_frac);
    let frac = frac.trim_end_matches('0');
    let dot = if frac.is_empty() {
        String::new()
    } else {
        format!(".{frac}")
    };
    format!("{sign}{}{dot}", group(&int))
}

/// x.toFixed(1): exact decimal value, and a tie takes the larger neighbor.
pub fn to_fixed1(x: f64) -> String {
    if !x.is_finite() || x.abs() >= 1e21 {
        return js::number_to_string(x);
    }
    if x == 0.0 {
        return "0.0".into();
    }
    if x < 0.0 {
        return format!("-{}", to_fixed1(-x));
    }
    let q = x * 4.0;
    if q.fract() == 0.0 && q % 2.0 == 1.0 {
        let n = (x * 10.0 + 0.5) as u64; // x is below 2^51 here, so n fits
        return format!("{}.{}", n / 10, n % 10);
    }
    format!("{x:.1}")
}
