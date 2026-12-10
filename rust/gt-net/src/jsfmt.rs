//! `Number.prototype.toFixed`: the exact decimal value is rounded, a tie goes to the larger number
//! (Rust's own `{:.3}` rounds a tie to even).

/// `x.toFixed(digits)` for a finite `x` below 1e21 and `digits` up to 6. Anything else is formatted by
/// the nearest Rust spelling, which no caller in this crate reaches.
pub fn to_fixed(x: f64, digits: u32) -> String {
    if !x.is_finite() || x.abs() >= 1e21 || digits > 6 {
        return format!("{x:.prec$}", prec = digits as usize);
    }
    let negative = x < 0.0;
    let scaled = round_scaled(x.abs(), digits);
    let text = scaled.to_string();
    let width = digits as usize + 1;
    let padded = format!("{text:0>width$}");
    let (whole, frac) = padded.split_at(padded.len() - digits as usize);
    let body = if digits == 0 {
        whole.to_string()
    } else {
        format!("{whole}.{frac}")
    };
    if negative { format!("-{body}") } else { body }
}

/// `+x.toFixed(digits)`.
pub fn round_to(x: f64, digits: u32) -> f64 {
    to_fixed(x, digits).parse().unwrap_or(f64::NAN)
}

/// `round-half-up(x * 10^digits)` computed on the exact binary value of `x`.
fn round_scaled(x: f64, digits: u32) -> u128 {
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = u128::from(bits & ((1u64 << 52) - 1));
    let (mantissa, shift) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1u128 << 52), exponent - 1075)
    };
    let scaled = mantissa * 10u128.pow(digits);
    if shift >= 0 {
        return scaled << shift;
    }
    let back = shift.unsigned_abs();
    if back > 127 {
        return 0;
    }
    (scaled + (1u128 << (back - 1))) >> back
}

#[cfg(test)]
mod tests {
    use super::{round_to, to_fixed};

    #[test]
    fn ties_go_up_and_inexact_values_follow_their_real_value() {
        assert_eq!(to_fixed(0.0625, 3), "0.063");
        assert_eq!(to_fixed(0.03125, 3), "0.031");
        assert_eq!(to_fixed(0.1875, 3), "0.188");
        assert_eq!(to_fixed(0.5, 0), "1");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(1.45, 1), "1.4");
        assert_eq!(to_fixed(0.0, 3), "0.000");
        assert_eq!(to_fixed(1.0, 3), "1.000");
        assert_eq!(to_fixed(-0.0, 3), "0.000");
        assert_eq!(to_fixed(-0.0001, 3), "-0.000");
        assert_eq!(to_fixed(-1.5, 0), "-2");
        assert_eq!(to_fixed(123_456_789.987_654_33, 3), "123456789.988");
        assert_eq!(to_fixed(5e-324, 3), "0.000");
    }

    #[test]
    fn round_to_parses_back() {
        assert_eq!(round_to(2.0 / 3.0, 3), 0.667);
        assert_eq!(round_to(1.0, 3), 1.0);
        assert_eq!(round_to(0.0, 3), 0.0);
    }
}
