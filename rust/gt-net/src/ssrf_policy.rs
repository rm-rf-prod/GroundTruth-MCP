//! The address policy the fetch layer enforces: the original's `isBlockedIP` plus the ranges it
//! lets through that are not global (documentation, 6to4 relay, site-local, Teredo, discard,
//! NAT64 local-use).

use crate::ssrf::{is_blocked_ip, is_ipv4, is_ipv6};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

fn extra_v4(ip: Ipv4Addr) -> bool {
    let n = u32::from(ip);
    [
        (0xc000_0200, 24),
        (0xc633_6400, 24),
        (0xcb00_7100, 24),
        (0xc058_6300, 24),
    ]
    .iter()
    .any(|(net, bits)| n >> (32 - bits) == net >> (32 - bits))
}

fn v6_policy(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    let embedded = |hi: u16, lo: u16| {
        is_blocked_policy(IpAddr::V4(Ipv4Addr::new(
            (hi >> 8) as u8,
            hi as u8,
            (lo >> 8) as u8,
            lo as u8,
        )))
    };
    // ::/96 (compat), ::ffff:0:0/96 (mapped) and ::ffff:0:0:0/96 (SIIT translated) carry an IPv4 address
    if s[..6].iter().all(|x| *x == 0)
        || (s[..5].iter().all(|x| *x == 0) && s[5] == 0xffff)
        || (s[..4].iter().all(|x| *x == 0) && s[4] == 0xffff && s[5] == 0)
    {
        return true;
    }
    if s[0] == 0x64 && s[1] == 0xff9b && s[2..6].iter().all(|x| *x == 0) {
        return embedded(s[6], s[7]);
    }
    if s[0] == 0x2002 {
        return embedded(s[1], s[2]);
    }
    s[0] & 0xfe00 == 0xfc00
        || s[0] & 0xffc0 == 0xfe80
        || s[0] & 0xffc0 == 0xfec0
        || s[0] & 0xff00 == 0xff00
        || (s[0] == 0x2001 && (s[1] == 0 || s[1] == 0x0db8))
        || (s[0] == 0x100 && s[1..4].iter().all(|x| *x == 0))
        || (s[0] == 0x64 && s[1] == 0xff9b && s[2] == 1)
}

/// Whether a fetch may not connect to `ip`.
pub fn is_blocked_policy(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_ip(&v4.to_string()) || extra_v4(v4),
        IpAddr::V6(v6) => is_blocked_ip(&v6.to_string()) || v6_policy(v6),
    }
}

/// The check the fetch layer applies: the policy, minus loopback when a test stub needs it.
pub(crate) fn is_blocked_for_fetch(ip: IpAddr) -> bool {
    is_blocked_policy(ip) && !(crate::testing::loopback_allowed() && ip.is_loopback())
}

/// The same for the text of an address: a zone id or anything that is not an IP literal is blocked.
pub fn is_blocked_policy_str(address: &str) -> bool {
    if is_blocked_ip(address) {
        return true;
    }
    if is_ipv4(address) || (is_ipv6(address) && !address.contains('%')) {
        return IpAddr::from_str(address).map_or(true, is_blocked_policy);
    }
    true
}
