//! The span of time a "day" is asked for.
//!
//! Pattern: Value object – 24 hours from a start instant. This crate does no time-zone arithmetic: a caller that
//! wants a LOCAL day takes the instant of local midnight from the zone object and gives it here.

use fs_types::{BasicValue, Date, Utc};

const DAY_MS: i64 = 86_400_000;

/// 24 hours starting at an instant (UTC).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SunWindow {
    start: Utc,
}

impl SunWindow {
    /// The 24 hours beginning at `start` (e.g. local midnight, as an instant).
    #[must_use]
    pub fn starting_at(start: Utc) -> Self {
        Self { start }
    }

    /// The UTC calendar day of `date`: from 00:00:00Z to the next 00:00:00Z.
    #[must_use]
    pub fn utc_day(date: &Date) -> Self {
        let days = Date::parse("1970-01-01").map_or(0, |epoch| epoch.days_until(date));
        Self::starting_at(Utc::from_millis(days.saturating_mul(DAY_MS)))
    }

    /// The first instant of the window (included).
    #[must_use]
    pub fn start(&self) -> Utc {
        self.start
    }

    /// The end of the window: exactly 24 hours later (not included).
    #[must_use]
    pub fn end(&self) -> Utc {
        Utc::from_millis(self.start.millis().saturating_add(DAY_MS))
    }
}
