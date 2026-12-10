//! `Date.now()`: whole milliseconds since the Unix epoch, as the number JS code compares and adds.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Milliseconds since the Unix epoch.
pub fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64)
}

/// How long `setTimeout(fn, ms)` waits: a delay that is not between 1 and 2147483647 fires after
/// 1 ms, a fractional one is cut to whole milliseconds.
pub fn timer_duration(ms: f64) -> Duration {
    if (1.0..=2_147_483_647.0).contains(&ms) {
        Duration::from_millis(ms as u64)
    } else {
        Duration::from_millis(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn now_is_a_whole_number_after_2020() {
        let n = now_ms();
        assert_eq!(n.fract(), 0.0);
        assert!(n > 1_577_836_800_000.0);
    }

    #[test]
    fn timers_follow_node_limits() {
        assert_eq!(timer_duration(1500.7), Duration::from_millis(1500));
        assert_eq!(timer_duration(0.0), Duration::from_millis(1));
        assert_eq!(timer_duration(-5.0), Duration::from_millis(1));
        assert_eq!(timer_duration(f64::NAN), Duration::from_millis(1));
        assert_eq!(timer_duration(2_147_483_648.0), Duration::from_millis(1));
        assert_eq!(
            timer_duration(2_147_483_647.0),
            Duration::from_millis(2_147_483_647)
        );
    }
}
