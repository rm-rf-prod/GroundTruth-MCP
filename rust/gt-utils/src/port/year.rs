//! normalizeQueryYear: stale calendar years in a query become the current year.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{U, u};
use std::sync::LazyLock;

static STALE: LazyLock<Rx> = LazyLock::new(|| fixed(r"(?<![./\w])(20[12][0-9])(?![./\w])", ""));

/// The calendar year of an instant in a zone.
fn year_at(at: jiff::Timestamp, zone: jiff::tz::TimeZone) -> u32 {
    u32::try_from(at.to_zoned_datetime(zone).year()).unwrap_or(1970)
}

/// getFullYear(): the year of today in the host's local time zone.
pub fn current_year() -> u32 {
    year_at(jiff::Timestamp::now(), jiff::tz::TimeZone::system())
}

pub fn normalize_query_year(query: &[u16]) -> U {
    let now = current_year();
    STALE.replace_all_t(query, |m, t| {
        let matched = &t[m.start()..m.end()];
        let year: u32 = String::from_utf16_lossy(matched).parse().unwrap_or(0);
        if year < now {
            u(&now.to_string())
        } else {
            matched.to_vec()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_follows_the_zone_not_utc() {
        let at: jiff::Timestamp = "2026-12-31T23:30:00Z".parse().unwrap();
        let zone = |h| jiff::tz::TimeZone::fixed(jiff::tz::offset(h));
        assert_eq!(year_at(at, zone(0)), 2026);
        assert_eq!(year_at(at, zone(9)), 2027);
        assert_eq!(year_at(at, zone(-5)), 2026);
    }

    #[test]
    fn replaces_stale_standalone_years_only() {
        let now = current_year().to_string();
        assert_eq!(
            String::from_utf16_lossy(&normalize_query_year(&u("react 2021 ES2022 v18.2023 2099"))),
            format!("react {now} ES2022 v18.2023 2099")
        );
    }
}
