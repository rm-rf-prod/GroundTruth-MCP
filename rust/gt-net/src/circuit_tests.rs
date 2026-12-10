use crate::circuit_breaker::{Breakers, CircuitState, extract_domain};
use crate::kernel_data::{section, steps};
use serde_json::{Value, json};

#[test]
fn replays_the_original_step_by_step() {
    let data = section("circuit");
    let mut breakers = Breakers::new(
        data["threshold"].as_f64().unwrap_or(f64::NAN),
        data["resetMs"].as_f64().unwrap_or(f64::NAN),
    );
    let mut checked = 0;
    for (index, (step, expected)) in steps(data).enumerate() {
        let (domain, now) = (
            step["domain"].as_str().unwrap_or(""),
            step["now"].as_f64().unwrap_or(f64::NAN),
        );
        let got = match step["op"].as_str().unwrap_or("") {
            "open" => json!(breakers.is_open(domain, now)),
            "success" => {
                breakers.record_success(domain, now);
                Value::Null
            }
            "failure" => {
                breakers.record_failure(domain, now);
                Value::Null
            }
            "state" => json!(breakers.state(domain).name()),
            "reset" => {
                breakers.reset(domain);
                Value::Null
            }
            "resetAll" => {
                breakers.reset_all();
                Value::Null
            }
            "summary" => {
                let s = breakers.summary(now);
                json!({ "open": s.open, "halfOpen": s.half_open, "closed": s.closed })
            }
            other => panic!("unknown op {other}"),
        };
        assert_eq!(&got, expected, "step {index}: {step}");
        checked += 1;
    }
    assert!(checked > 2000);
}

#[test]
fn the_oldest_activity_is_evicted_past_500_entries() {
    let mut b = Breakers::new(1.0, 30_000.0);
    for i in 0..500 {
        b.record_failure(&format!("d{i}"), 100.0 + f64::from(i));
    }
    b.record_success("d0", 5_000.0);
    assert_eq!((b.summary(0.0).open, b.summary(0.0).closed), (499, 1));
    b.state("new");
    assert_eq!(
        (b.summary(0.0).open, b.summary(0.0).closed),
        (499 - 1, 2),
        "d1 had the oldest activity"
    );
    b.state("d1");
    assert_eq!(
        (b.summary(0.0).open, b.summary(0.0).closed),
        (498, 2),
        "an entry with no activity yet is the oldest: the new one went, d1 starts over closed"
    );
}

#[test]
fn a_half_open_probe_is_single_flight() {
    let mut b = Breakers::new(2.0, 1_000.0);
    b.record_failure("x", 10.0);
    b.record_failure("x", 20.0);
    assert!(b.is_open("x", 500.0));
    assert!(
        !b.is_open("x", 1_100.0),
        "the first caller after the window owns the probe"
    );
    assert!(b.is_open("x", 1_101.0), "the others fail fast");
    b.record_failure("x", 1_200.0);
    assert_eq!(b.state("x"), CircuitState::Open);
    assert!(b.is_open("x", 1_300.0));
    assert!(!b.is_open("x", 2_300.0));
    b.record_success("x", 2_400.0);
    assert_eq!(b.state("x"), CircuitState::Closed);
}

#[test]
fn domains_follow_the_whatwg_hostname() {
    assert_eq!(
        extract_domain("https://Docs.Example.com:8443/a?b#c"),
        "docs.example.com"
    );
    assert_eq!(extract_domain("http://[::1]:3000/x"), "[::1]");
    assert_eq!(extract_domain("https://user:pw@host.test/"), "host.test");
    assert_eq!(extract_domain("mailto:a@b.c"), "");
    assert_eq!(extract_domain("not a url"), "not a url");
    assert_eq!(extract_domain(""), "");
    assert_eq!(
        extract_domain("https://xn--bcher-kva.example/"),
        "xn--bcher-kva.example"
    );
    assert_eq!(
        extract_domain("https://Bücher.example/"),
        "xn--bcher-kva.example"
    );
}
