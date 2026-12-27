//! The calendar used to word an already known time.

use chat_words::{Filling, Language, Month, Sentence, Weekday, digits, text, times};
use chrono::{
    DateTime, FixedOffset, Local, MappedLocalTime, NaiveDate, NaiveDateTime, Offset, TimeZone, Utc,
};
use chrono::{Datelike as _, Timelike as _};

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
pub fn clock(ms: i64, zone: Zone, language: Language) -> String {
    zone.at(ms)
        .map_or_else(String::new, |at| text(&time(&at, false, language)))
}

/// A local time of day including seconds, for a message-by-message log.
pub fn clock_seconds(ms: i64, zone: Zone, language: Language) -> String {
    zone.at(ms)
        .map_or_else(String::new, |at| text(&time(&at, true, language)))
}

pub(crate) fn time(at: &DateTime<Zone>, seconds: bool, language: Language) -> Sentence {
    let hour = digits(format_args!("{:02}", at.hour()));
    let minute = digits(format_args!("{:02}", at.minute()));
    if seconds {
        times::clock_second(
            language,
            hour,
            minute,
            digits(format_args!("{:02}", at.second())),
        )
    } else {
        times::clock_minute(language, hour, minute)
    }
}

/// A day, such as "24 Oct", in the computer's time zone.
pub fn day(ms: i64, zone: Zone, language: Language) -> String {
    day_of(ms, zone).map_or_else(String::new, |day| text(&date(day, None, language)))
}

pub(crate) fn date(day: NaiveDate, year: Option<Filling>, language: Language) -> Sentence {
    let month = match day.month() {
        1 => Month::Jan,
        2 => Month::Feb,
        3 => Month::Mar,
        4 => Month::Apr,
        5 => Month::May,
        6 => Month::Jun,
        7 => Month::Jul,
        8 => Month::Aug,
        9 => Month::Sep,
        10 => Month::Oct,
        11 => Month::Nov,
        _ => Month::Dec,
    };
    let number = u64::from(day.day());
    if let Some(year) = year {
        times::date_with_year(language, number, month, year)
    } else {
        times::date(language, number, month)
    }
}

pub(crate) fn weekday(day: NaiveDate, language: Language) -> Sentence {
    use chrono::Weekday as Day;
    let weekday = match day.weekday() {
        Day::Mon => Weekday::Mon,
        Day::Tue => Weekday::Tue,
        Day::Wed => Weekday::Wed,
        Day::Thu => Weekday::Thu,
        Day::Fri => Weekday::Fri,
        Day::Sat => Weekday::Sat,
        Day::Sun => Weekday::Sun,
    };
    times::weekday_name(language, weekday)
}

/// The calendar day `ms` falls on, for telling days apart.
pub fn day_of(ms: i64, zone: Zone) -> Option<chrono::NaiveDate> {
    zone.at(ms).map(|t| t.date_naive())
}

/// When a message was written, as the line beside it says it: the time of
/// day alone for one written today ("17:26"), and the day before it for an
/// older one ("12 Nov 17:26"), with the year when that isn't this year. In
/// the computer's time zone; `now` tells today from other days.
pub fn written_at(ms: i64, now: i64, zone: Zone, language: Language) -> String {
    dated(ms, now, zone, false, language)
}

/// From when something can be done, in the form of [`written_at`]: the moment
/// `ms`, rounded up to a whole minute, because in the minute it falls in it can
/// still be too early.
pub fn from_minute(ms: i64, now: i64, zone: Zone, language: Language) -> String {
    written_at(ms.saturating_add(59_999), now, zone, language)
}

/// [`written_at`] with the seconds, for a message-by-message log:
/// "17:26:05" today, "12 Nov 17:26:05" on another day.
pub fn written_at_seconds(ms: i64, now: i64, zone: Zone, language: Language) -> String {
    dated(ms, now, zone, true, language)
}

fn dated(ms: i64, now: i64, zone: Zone, seconds: bool, language: Language) -> String {
    let (Some(then), Some(now)) = (zone.at(ms), zone.at(now)) else {
        return String::new();
    };
    let clock = time(&then, seconds, language);
    if then.date_naive() == now.date_naive() {
        return text(&clock);
    }
    let year = (then.year() != now.year()).then(|| digits(then.format("%Y")));
    let other_day = date(then.date_naive(), year, language);
    text(&times::dated_clock(
        language,
        Filling::words(clock),
        Filling::words(other_day),
    ))
}

#[cfg(test)]
#[path = "../tests/unit/clock/written_at_tests.rs"]
mod written_at_tests;
