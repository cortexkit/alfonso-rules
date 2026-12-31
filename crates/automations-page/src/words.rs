//! The words of the page in the six languages of the apps.
//!
//! Each function gives a finished [`Sentence`]; the app draws its pieces. Why a single automation needs the person isn't here: the app
//! knows when it failed and what the computer said.

use chat_words::{Month, digits, times};
use chrono::{Datelike as _, NaiveDate, TimeZone, Timelike as _};
use sentences::{Filling, Language, Millis, Sentence};

use crate::{Day, Need, When, days};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use generated::page as w;

pub use w::{
    all_fine, can_set_up, last_runs, later_heading, needs_you, never_ran, nothing_yet, paused,
    paused_heading, paused_list, removed_list, running, runs_failed, runs_heading, today_heading,
    tomorrow_heading,
};

/// The line of [`NeedRow::Several`](crate::NeedRow::Several): “5 of 24 failed”, or “3 stopped” where there's no whole.
pub fn several(language: Language, need: Need, count: u64, of: Option<u64>) -> Sentence {
    let l = language;
    match (need, of) {
        (Need::Approval, None) => w::waits_for_approval(l, count),
        (Need::Approval, Some(whole)) => w::waits_for_approval_of(l, count, whole),
        (Need::UpdateApproval, None) => w::waits_for_update(l, count),
        (Need::UpdateApproval, Some(whole)) => w::waits_for_update_of(l, count, whole),
        (Need::Key, None) => w::waits_for_key(l, count),
        (Need::Key, Some(whole)) => w::waits_for_key_of(l, count, whole),
        (Need::SignIn, None) => w::waits_for_sign_in(l, count),
        (Need::SignIn, Some(whole)) => w::waits_for_sign_in_of(l, count, whole),
        (Need::RunFailed, None) => w::failed(l, count),
        (Need::RunFailed, Some(whole)) => w::failed_of(l, count, whole),
        (Need::Decision, None) => w::needs_decision(l, count),
        (Need::Decision, Some(whole)) => w::needs_decision_of(l, count, whole),
        (Need::StoppedByComputer, None) => w::stopped(l, count),
        (Need::StoppedByComputer, Some(whole)) => w::stopped_of(l, count, whole),
        (Need::StoppedByMove, None) => w::stopped_by_move(l, count),
        (Need::StoppedByMove, Some(whole)) => w::stopped_by_move_of(l, count, whole),
    }
}

/// The line of [`KindSays::Next`](crate::KindSays::Next): “Next: today at 18:00”, “Next: tomorrow at 18:00”, “Next: 4 Jan at 18:00”.
pub fn next<Zone: TimeZone>(language: Language, when: When, zone: &Zone) -> Sentence {
    let time = Filling::words(clock(language, when.at, zone));
    match when.day {
        Day::Today => w::next_today(language, time),
        Day::Tomorrow => w::next_tomorrow(language, time),
        Day::Earlier | Day::Later | Day::OtherYear => {
            w::next_date(language, Filling::words(date(language, when, zone)), time)
        }
    }
}

/// The right side of a row that runs a single time: “18:00” today and tomorrow, on another day the date, “4 Jan”, with the year if it's a
/// later one.
pub fn moment<Zone: TimeZone>(language: Language, when: When, zone: &Zone) -> Sentence {
    match when.day {
        Day::Today | Day::Tomorrow => clock(language, when.at, zone),
        Day::Earlier | Day::Later | Day::OtherYear => date(language, when, zone),
    }
}

fn clock<Zone: TimeZone>(language: Language, at: Millis, zone: &Zone) -> Sentence {
    let time = days::time_of(at, zone);
    let two = |number: u32| digits(format_args!("{number:02}"));
    times::clock_minute(language, two(time.hour()), two(time.minute()))
}

fn date<Zone: TimeZone>(language: Language, when: When, zone: &Zone) -> Sentence {
    let date = days::date_of(when.at, zone);
    let day = u64::from(date.day());
    if when.day == Day::OtherYear {
        times::date_with_year(language, day, month(date), digits(date.year()))
    } else {
        times::date(language, day, month(date))
    }
}

fn month(date: NaiveDate) -> Month {
    match date.month() {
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
    }
}
