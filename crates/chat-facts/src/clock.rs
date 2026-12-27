//! The calendar used to word an already known time.

use chrono::{
    DateTime, FixedOffset, Local, MappedLocalTime, NaiveDate, NaiveDateTime, Offset, TimeZone, Utc,
};

#[derive(Clone, Copy, Debug, Default)]
pub enum Zone {
    #[default]
    Local,
    Utc,
}

impl Zone {
    pub fn at(self, ms: i64) -> Option<DateTime<Self>> {
        self.timestamp_millis_opt(ms).single()
    }
}

/// Keep the zone as well as the offset: a calendar may cross a daylight-saving
/// change, so a date on another day must ask the zone for its own offset.
#[derive(Clone, Copy, Debug)]
pub struct ZoneOffset(Zone, FixedOffset);

impl Offset for ZoneOffset {
    fn fix(&self) -> FixedOffset {
        self.1
    }
}

impl std::fmt::Display for ZoneOffset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.1.fmt(f)
    }
}

impl TimeZone for Zone {
    type Offset = ZoneOffset;

    fn from_offset(offset: &Self::Offset) -> Self {
        offset.0
    }

    fn offset_from_local_date(&self, local: &NaiveDate) -> MappedLocalTime<Self::Offset> {
        match self {
            Self::Local => Local
                .offset_from_local_date(local)
                .map(|offset| ZoneOffset(*self, offset)),
            Self::Utc => Utc
                .offset_from_local_date(local)
                .map(|offset| ZoneOffset(*self, offset.fix())),
        }
    }

    fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> MappedLocalTime<Self::Offset> {
        match self {
            Self::Local => Local
                .offset_from_local_datetime(local)
                .map(|offset| ZoneOffset(*self, offset)),
            Self::Utc => Utc
                .offset_from_local_datetime(local)
                .map(|offset| ZoneOffset(*self, offset.fix())),
        }
    }

    fn offset_from_utc_date(&self, utc: &NaiveDate) -> Self::Offset {
        ZoneOffset(
            *self,
            match self {
                Self::Local => Local.offset_from_utc_date(utc),
                Self::Utc => Utc.offset_from_utc_date(utc).fix(),
            },
        )
    }

    fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> Self::Offset {
        ZoneOffset(
            *self,
            match self {
                Self::Local => Local.offset_from_utc_datetime(utc),
                Self::Utc => Utc.offset_from_utc_datetime(utc).fix(),
            },
        )
    }
}

/// A time of day, such as "14:05", in the computer's time zone.
pub fn clock(ms: i64, zone: Zone) -> String {
    clock_format(ms, "%H:%M", zone)
}

/// A local time of day including seconds, for a message-by-message log.
pub fn clock_seconds(ms: i64, zone: Zone) -> String {
    clock_format(ms, "%H:%M:%S", zone)
}

fn clock_format(ms: i64, format: &str, zone: Zone) -> String {
    zone.at(ms)
        .map(|t| t.format(format).to_string())
        .unwrap_or_default()
}

/// A day, such as "24 Oct", in the computer's time zone.
pub fn day(ms: i64, zone: Zone) -> String {
    clock_format(ms, "%-d %b", zone)
}

/// The calendar day `ms` falls on, for telling days apart.
pub fn day_of(ms: i64, zone: Zone) -> Option<chrono::NaiveDate> {
    zone.at(ms).map(|t| t.date_naive())
}

/// When a message was written, as the line beside it says it: the time of
/// day alone for one written today ("17:26"), and the day before it for an
/// older one ("12 Nov 17:26"), with the year when that isn't this year. In
/// the computer's time zone; `now` tells today from other days.
pub fn written_at(ms: i64, now: i64, zone: Zone) -> String {
    dated(ms, now, zone, "%H:%M")
}

/// From when something can be done, in the form of [`written_at`]: the moment
/// `ms`, rounded up to a whole minute, because in the minute it falls in it can
/// still be too early.
pub fn from_minute(ms: i64, now: i64, zone: Zone) -> String {
    written_at(ms.saturating_add(59_999), now, zone)
}

/// [`written_at`] with the seconds, for a message-by-message log:
/// "17:26:05" today, "12 Nov 17:26:05" on another day.
pub fn written_at_seconds(ms: i64, now: i64, zone: Zone) -> String {
    dated(ms, now, zone, "%H:%M:%S")
}

/// The rule of [`written_at`], with `time` the format of the time of day.
fn dated(ms: i64, now: i64, zone: Zone, time: &str) -> String {
    let (Some(then), Some(now)) = (zone.at(ms), zone.at(now)) else {
        return String::new();
    };
    use chrono::Datelike as _;
    let format = if then.date_naive() == now.date_naive() {
        time.to_owned()
    } else if then.year() == now.year() {
        format!("%-d %b {time}")
    } else {
        format!("%-d %b %Y {time}")
    };
    then.format(&format).to_string()
}

#[cfg(test)]
#[path = "../tests/unit/clock/written_at_tests.rs"]
mod written_at_tests;
