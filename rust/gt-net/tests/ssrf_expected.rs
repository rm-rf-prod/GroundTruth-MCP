//! isIP and isBlockedIP against the values the original computed for every corpus address.

use gt_net::ssrf::*;
use gt_net::ssrf_policy::*;
use std::net::IpAddr;
use std::str::FromStr;

#[derive(serde::Deserialize)]
struct Row {
    address: String,
    ip: u8,
    blocked: bool,
}

fn rows() -> Vec<Row> {
    serde_json::from_str(include_str!("data/ssrf-expected.json")).expect("expected data parses")
}

#[test]
fn is_ip_and_is_blocked_ip_equal_the_original_on_every_corpus_address() {
    let rows = rows();
    assert!(rows.len() > 200);
    for row in rows {
        assert_eq!(is_ip(&row.address), row.ip, "isIP {:?}", row.address);
        assert_eq!(
            is_blocked_ip(&row.address),
            row.blocked,
            "isBlockedIP {:?}",
            row.address
        );
    }
}

#[test]
fn the_policy_blocks_everything_the_original_does_for_ip_text() {
    for row in rows().iter().filter(|r| r.ip != 0 && r.blocked) {
        assert!(is_blocked_policy_str(&row.address), "{:?}", row.address);
    }
}

#[test]
fn the_policy_adds_the_non_global_ranges() {
    for extra in [
        "192.0.2.1",
        "198.51.100.7",
        "203.0.113.9",
        "192.88.99.1",
        "fec0::1",
        "2001::1",
        "2001:db8::1",
        "100::1",
        "64:ff9b:1::1",
        "::8.8.8.8",
        "::ffff:8.8.8.8",
        "2002:c000:201::",
        "64:ff9b::c000:201",
        "fe80::1%eth0",
        "2001:db8::1%eth0",
    ] {
        assert!(is_blocked_policy_str(extra), "{extra}");
    }
    for public in [
        "1.1.1.1",
        "8.8.8.8",
        "2606:4700:4700::1111",
        "2a00:1450:4001:81b::200e",
        "2002:808:808::",
        "64:ff9b::808:808",
    ] {
        assert!(!is_blocked_policy_str(public), "{public}");
    }
}

#[test]
fn nat64_and_6to4_follow_their_embedded_ipv4() {
    let blocked = |s: &str| is_blocked_policy(IpAddr::from_str(s).unwrap());
    assert!(blocked("64:ff9b::7f00:1"));
    assert!(blocked("2002:7f00:1::"));
    assert!(blocked("2002:a00:1::1"));
}

#[test]
fn non_ip_text_is_blocked() {
    for text in ["", "example.com", "1.2.3", "01.2.3.4", "::g"] {
        assert!(is_blocked_ip(text), "{text}");
        assert!(is_blocked_policy_str(text), "{text}");
    }
}
