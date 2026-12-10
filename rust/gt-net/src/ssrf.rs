//! `src/services/http/ssrf.ts`: which addresses a fetch must never reach. A literal port of the
//! string algorithm, over-blocking quirks included (`ssrf_policy` adds what it misses).

use crate::jsparse::parse_int;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

/// Node's `net.isIPv4`: four decimal octets, no leading zeros.
pub fn is_ipv4(s: &str) -> bool {
    Ipv4Addr::from_str(s).is_ok()
}

/// Node's `net.isIPv6`: an IPv6 address, optionally with a `%zone` of [0-9a-zA-Z-.:] characters.
pub fn is_ipv6(s: &str) -> bool {
    let (base, zone) = match s.split_once('%') {
        Some((base, zone)) => (base, Some(zone)),
        None => (s, None),
    };
    let zone_ok = zone.is_none_or(|z| {
        !z.is_empty()
            && z.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-.:".contains(c))
    });
    zone_ok && Ipv6Addr::from_str(base).is_ok()
}

/// Node's `net.isIP`: 4, 6 or 0.
pub fn is_ip(s: &str) -> u8 {
    if is_ipv4(s) {
        4
    } else if is_ipv6(s) {
        6
    } else {
        0
    }
}

fn blocked_v4(address: &str) -> bool {
    let octets: Vec<u32> = address.split('.').filter_map(|o| o.parse().ok()).collect();
    let [a, b, c, d] = octets[..] else {
        return true;
    };
    let int = (a << 24) | (b << 16) | (c << 8) | d;
    let net = |mask: u32, value: u32| int & mask == value;
    net(0xff00_0000, 0x7f00_0000)
        || net(0xff00_0000, 0)
        || net(0xff00_0000, 0x0a00_0000)
        || net(0xfff0_0000, 0xac10_0000)
        || net(0xffff_0000, 0xc0a8_0000)
        || net(0xffc0_0000, 0x6440_0000)
        || net(0xffff_0000, 0xa9fe_0000)
        || net(0xffff_ff00, 0xc000_0000)
        || net(0xfffe_0000, 0xc612_0000)
        || net(0xf000_0000, 0xe000_0000)
        || net(0xf000_0000, 0xf000_0000)
}

fn embedded_v4(hi: f64, lo: f64) -> String {
    let (hi, lo) = (hi as u32, lo as u32);
    format!(
        "{}.{}.{}.{}",
        (hi >> 8) & 0xff,
        hi & 0xff,
        (lo >> 8) & 0xff,
        lo & 0xff
    )
}

/// The eight hextets of an address, the way the original expands and reads them (`parseInt`
/// prefixes: `8.8.8.8` reads as 8). None when it does not come to eight valid groups.
fn hextets(lower: &str) -> Option<Vec<f64>> {
    let mut expanded = lower.to_string();
    if let Some((head, tail)) = lower.split_once("::") {
        let tail = tail.split("::").next().unwrap_or("");
        let groups = |s: &str| -> Vec<String> {
            if s.is_empty() {
                vec![]
            } else {
                s.split(':').map(String::from).collect()
            }
        };
        let (head, tail) = (groups(head), groups(tail));
        if let Some(missing) = 8usize.checked_sub(head.len() + tail.len()) {
            let zeros = vec!["0".to_string(); missing];
            expanded = [head, zeros, tail].concat().join(":");
        }
    }
    let groups: Vec<f64> = expanded
        .split(':')
        .map(|g| parse_int(if g.is_empty() { "0" } else { g }, 16))
        .collect();
    let valid = groups.len() == 8
        && groups
            .iter()
            .all(|g| g.fract() == 0.0 && (0.0..=65535.0).contains(g));
    valid.then_some(groups)
}

/// `isBlockedIP`.
pub fn is_blocked_ip(address: &str) -> bool {
    if is_ipv4(address) {
        return blocked_v4(address);
    }
    if !is_ipv6(address) {
        return true;
    }
    let lower = address.to_lowercase();
    if lower == "::1"
        || lower == "::"
        || ["fc", "fd", "fe8", "fe9", "fea", "feb", "ff", "::ffff:"]
            .iter()
            .any(|p| lower.starts_with(p))
    {
        return true;
    }
    let Some(g) = hextets(&lower) else {
        return false;
    };
    let zero = |range: std::ops::Range<usize>| g[range].iter().all(|x| *x == 0.0);
    if (zero(0..7) && g[7] == 1.0) || zero(0..8) {
        return true;
    }
    let v4_mapped = zero(0..5) && g[5] == 65535.0;
    let v4_compat = zero(0..6);
    let nat64 = g[0] == 100.0 && g[1] == 65435.0 && zero(2..6);
    if v4_mapped || v4_compat || nat64 {
        return is_blocked_ip(&embedded_v4(g[6], g[7]));
    }
    if g[0] == 8194.0 {
        return is_blocked_ip(&embedded_v4(g[1], g[2]));
    }
    let first = g[0] as u32;
    first & 0xfe00 == 0xfc00 || first & 0xffc0 == 0xfe80 || first & 0xff00 == 0xff00
}
