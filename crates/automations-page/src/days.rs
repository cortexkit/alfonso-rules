//! On which day a moment falls for the person, and when that changes.

use chrono::{Datelike as _, NaiveDate, NaiveTime, TimeZone};
use sentences::Millis;

/// A bit after the beginning of the year 1 and a bit before the end of the year 9999, so that no time zone leads out of these years.
const WRITABLE: std::ops::RangeInclusive<Millis> = -62_135_400_000_000..=253_402_100_000_000;

/// More than any time zone is away from the clock of Greenwich.
const TWO_DAYS: Millis = 2 * 24 * 60 * 60 * 1_000;

/// Whether a calendar can show this moment.
pub(crate) fn is_writable(at: Millis) -> bool {
    WRITABLE.contains(&at)
}

/// When something comes, seen from now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct When {
    /// The moment.
    pub at: Millis,
    /// Its day in the person's time zone.
    pub day: Day,
}

/// Which day it is. It says how the moment is written: see [`words::next`](crate::words::next) and
/// [`words::moment`](crate::words::moment).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Day {
    /// A day before today: it's late. It stands with those of today, and its date says how late it is.
    Earlier,
    /// Today, also when the time is over.
    Today,
    /// The day after today.
    Tomorrow,
    /// A later day of this year.
    Later,
    /// A day of a later year, so its date is written with the year.
    OtherYear,
}

/// A moment in local time. `None` never comes for a writable one.
fn local<Zone: TimeZone>(at: Millis, zone: &Zone) -> Option<chrono::NaiveDateTime> {
    let at = at.clamp(*WRITABLE.start(), *WRITABLE.end());
    let at = zone.timestamp_millis_opt(at).earliest()?;
    Some(at.naive_local())
}

/// The day of a moment, as the person counts days.
pub(crate) fn date_of<Zone: TimeZone>(at: Millis, zone: &Zone) -> NaiveDate {
    local(at, zone).map(|at| at.date()).unwrap_or_default()
}

/// The time of day of a moment.
pub(crate) fn time_of<Zone: TimeZone>(at: Millis, zone: &Zone) -> NaiveTime {
    local(at, zone).map(|at| at.time()).unwrap_or_default()
}

/// Now, and where the person is.
pub(crate) struct Calendar<'a, Zone> {
    pub(crate) now: Millis,
    today: NaiveDate,
    zone: &'a Zone,
}

impl<'a, Zone: TimeZone> Calendar<'a, Zone> {
    pub(crate) fn new(now: Millis, zone: &'a Zone) -> Self {
        Self {
            now,
            today: date_of(now, zone),
            zone,
        }
    }

    pub(crate) fn when(&self, at: Millis) -> When {
        let date = date_of(at, self.zone);
        let day = if date < self.today {
            Day::Earlier
        } else if date == self.today {
            Day::Today
        } else if self.today.succ_opt() == Some(date) {
            Day::Tomorrow
        } else if date.year() == self.today.year() {
            Day::Later
        } else {
            Day::OtherYear
        };
        When { at, day }
    }

    /// The first day on which [`Calendar::when`] says something else about this moment, apart from its being over.
    pub(crate) fn turns_on(&self, when: When) -> Option<NaiveDate> {
        let date = date_of(when.at, self.zone);
        match when.day {
            Day::Earlier => None,
            Day::Today => date.succ_opt(),
            Day::Tomorrow => Some(date),
            Day::Later => date.pred_opt(),
            // The year goes when it's this one, and the date when it's tomorrow.
            Day::OtherYear => date.pred_opt().min(NaiveDate::from_yo_opt(date.year(), 1)),
        }
    }

    /// The moment at which a later day begins. That isn't always midnight: where the clocks go forward at midnight, the day begins at
    /// one.
    pub(crate) fn begins(&self, date: NaiveDate) -> Option<Millis> {
        let midnight = date.and_time(NaiveTime::MIN);
        let is_right = |at: &Millis| *at > self.now && date_of(*at, self.zone) == date;
        let found = self.zone.from_local_datetime(&midnight);
        let found = [found.clone().earliest(), found.latest()];
        let at_midnight = (found.into_iter().flatten())
            .map(|at| at.timestamp_millis())
            .filter(is_right)
            .min();
        if at_midnight.is_some() {
            return at_midnight;
        }
        // There's no midnight on that day. Its first moment lies between one on an earlier day and one that isn't.
        let near = midnight.and_utc().timestamp_millis();
        let mut before = self.now.max(near - TWO_DAYS);
        let mut after = near + TWO_DAYS;
        if before >= after || date_of(before, self.zone) >= date {
            return None;
        }
        while after - before > 1 {
            let middle = before + (after - before) / 2;
            if date_of(middle, self.zone) < date {
                before = middle;
            } else {
                after = middle;
            }
        }
        Some(after)
    }

    /// When a page changes on which these moments are shown, if only the days count.
    pub(crate) fn next_turn(&self, whens: impl Iterator<Item = When>) -> Option<Millis> {
        let date = whens.filter_map(|when| self.turns_on(when)).min()?;
        self.begins(date)
    }
}
