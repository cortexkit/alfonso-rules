//! Time zones whose clocks go forward and back, without the list of the real ones.

use chrono::{FixedOffset, MappedLocalTime, NaiveDate, NaiveDateTime, Offset, TimeZone};

pub const HOUR: i64 = 3_600_000;
pub const DAY: i64 = 24 * HOUR;

/// One hour more than `standard` between two moments.
#[derive(Clone, Copy, Debug)]
pub struct Clocks {
    pub standard: i32,
    pub forward: i64,
    pub back: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct ItsOffset(Clocks, FixedOffset);

impl Offset for ItsOffset {
    fn fix(&self) -> FixedOffset {
        self.1
    }
}

impl std::fmt::Display for ItsOffset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.1.fmt(f)
    }
}

impl Clocks {
    fn offset(&self, at: i64) -> ItsOffset {
        let is_summer = (self.forward..self.back).contains(&at);
        let hours = self.standard + i32::from(is_summer);
        ItsOffset(*self, FixedOffset::east_opt(hours * 3_600).unwrap())
    }
}

impl TimeZone for Clocks {
    type Offset = ItsOffset;

    fn from_offset(offset: &ItsOffset) -> Self {
        offset.0
    }

    fn offset_from_local_date(&self, local: &NaiveDate) -> MappedLocalTime<ItsOffset> {
        self.offset_from_local_datetime(&local.and_hms_opt(0, 0, 0).unwrap())
    }

    fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> MappedLocalTime<ItsOffset> {
        let local = local.and_utc().timestamp_millis();
        // The summer's hour is the first of two equal ones.
        let mut fitting = [self.standard + 1, self.standard]
            .into_iter()
            .map(|hours| (hours, self.offset(local - i64::from(hours) * HOUR)))
            .filter(|(hours, offset)| offset.1.local_minus_utc() == hours * 3_600)
            .map(|(_, offset)| offset);
        match (fitting.next(), fitting.next()) {
            (None, _) => MappedLocalTime::None,
            (Some(one), None) => MappedLocalTime::Single(one),
            (Some(one), Some(other)) => MappedLocalTime::Ambiguous(one, other),
        }
    }

    fn offset_from_utc_date(&self, utc: &NaiveDate) -> ItsOffset {
        self.offset_from_utc_datetime(&utc.and_hms_opt(0, 0, 0).unwrap())
    }

    fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> ItsOffset {
        self.offset(utc.and_utc().timestamp_millis())
    }
}

/// A moment by the clock of Greenwich.
pub fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
    let at = date.and_hms_opt(hour, minute, 0).unwrap();
    at.and_utc().timestamp_millis()
}

/// The clocks change in the night, but not at midnight, as in Berlin.
pub fn at_two() -> Clocks {
    Clocks {
        standard: 1,
        forward: utc(2026, 3, 29, 1, 0),
        back: utc(2026, 10, 25, 1, 0),
    }
}

/// The clocks go from midnight to one, so that the 24th of April has no midnight, and at the end of the 29th of October back to 23:00.
/// It's like that in Cairo.
pub fn at_midnight() -> Clocks {
    Clocks {
        standard: 2,
        forward: utc(2026, 4, 23, 22, 0),
        back: utc(2026, 10, 29, 21, 0),
    }
}

/// The clocks go back from one to midnight, so that the first of November has two midnights. It's like that in Havana.
pub fn two_midnights() -> Clocks {
    Clocks {
        standard: -5,
        forward: utc(2026, 3, 8, 5, 0),
        back: utc(2026, 11, 1, 5, 0),
    }
}

/// Far away from Greenwich, without a summer time.
pub fn far_east() -> Clocks {
    Clocks {
        standard: 13,
        forward: 0,
        back: 0,
    }
}

pub fn all() -> [Clocks; 4] {
    [at_two(), at_midnight(), two_midnights(), far_east()]
}
