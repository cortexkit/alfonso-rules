//! `changes_at` is the first moment at which the page differs, to the millisecond.

use automations_page::*;

use crate::{
    random::{self, Chance},
    zones::{self, Clocks, DAY, HOUR, utc},
};

fn reminder(key: &str, at: i64) -> Automation {
    Automation {
        kind: Some(Kind {
            id: "remind-at".into(),
            title: Some("Reminders".into()),
            line: Some("Tells you in time".into()),
        }),
        next_run_at: Some(at),
        runs_once: true,
        ..Automation::new(key, key, "studio", Stands::On)
    }
}

/// Both pages of a list at a moment, with the moments at which they change.
type Both = ((Page, Option<i64>), (Option<KindPage>, Option<i64>));

fn both(all: &Automations, now: i64, zone: &Clocks) -> Both {
    let Shown::Page(mut page) = all.page(&Asked::default(), now, zone) else {
        panic!("nothing was typed")
    };
    let mut kind = all.kind_page("remind-at", &Asked::default(), now, zone);
    let page_changes = page.changes_at.take();
    let kind_changes = kind.as_mut().and_then(|page| page.changes_at.take());
    ((page, page_changes), (kind, kind_changes))
}

/// Goes from one change to the next, and looks a millisecond before and after each of them and at moments between.
fn follow(
    all: &Automations,
    start: i64,
    zone: &Clocks,
    steps: usize,
    chance: &mut Chance,
) -> usize {
    let mut now = start;
    let mut changes = 0;
    for _ in 0..steps {
        let (page, kind) = both(all, now, zone);
        let ends = [page.1, kind.1];
        for at in ends.into_iter().flatten() {
            assert!(at > now);
        }
        // Until when to look if nothing ever changes.
        let far = now + 3_000 * DAY;
        for (is_page, end) in [(true, page.1), (false, kind.1)] {
            let last = end.map_or(far, |end| end - 1);
            let moments = [
                last,
                now + (last - now) / 2,
                now + chance.below(1 + (last - now) as usize) as i64,
            ];
            for at in moments {
                let (later_page, later_kind) = both(all, at, zone);
                if is_page {
                    assert_eq!(later_page, page, "{zone:?} from {now} to {at}");
                } else {
                    assert_eq!(later_kind, kind, "{zone:?} from {now} to {at}");
                }
            }
            if let Some(end) = end {
                let (later_page, later_kind) = both(all, end, zone);
                if is_page {
                    assert_ne!(later_page.0, page.0, "{zone:?} at {end}");
                } else {
                    assert_ne!(later_kind.0, kind.0, "{zone:?} at {end}");
                }
                changes += 1;
            }
        }
        let Some(next) = ends.into_iter().flatten().min() else {
            break;
        };
        now = next;
    }
    changes
}

#[test]
fn a_page_differs_at_the_moment_that_it_names_and_at_no_earlier_one() {
    let mut changes = 0;
    for seed in 0..600 {
        let mut chance = Chance::new(seed);
        let zone = chance.of(&zones::all());
        // Before a change of the clocks, and at the end of the year.
        let start = chance.of(&[
            zone.forward.max(0),
            zone.back.max(0),
            utc(2026, 12, 31, 12, 0),
        ]);
        let now = start - chance.below(80) as i64 * HOUR;
        let times = 1 + chance.below(6);
        let mut list: Vec<Automation> = (0..times)
            .map(|key| {
                let at = now + (chance.below(900) as i64 - 100) * HOUR / 4;
                reminder(&key.to_string(), at)
            })
            .collect();
        if chance.one_in(3) {
            list.push(reminder("in another year", now + 500 * DAY));
        }
        changes += follow(&Automations::new(list), now, &zone, 8, &mut chance);
    }
    assert!(changes > 2_000, "{changes}");
    // Everything else that a page can have, with times that no calendar has.
    for seed in 0..400 {
        let mut chance = Chance::new(seed);
        let zone = chance.of(&zones::all());
        let now = utc(2026, 10, 24, 20, 0);
        let list = random::automations(&mut chance, now);
        follow(&Automations::new(list), now, &zone, 4, &mut chance);
    }
}

fn changes_at(list: Vec<Automation>, now: i64, zone: &Clocks) -> (Option<i64>, Option<i64>) {
    let (page, kind) = both(&Automations::new(list), now, zone);
    (page.1, kind.1)
}

/// The expected moments are written by hand here, so that a mistake in the calendar can't be on both sides.
#[test]
fn a_day_begins_when_the_clocks_of_the_person_say_so() {
    let two = |at: i64| vec![reminder("a", at), reminder("b", at + HOUR)];
    // Tomorrow's becomes today's at midnight in Berlin, an hour before that of Greenwich in winter and two in summer.
    let zone = zones::at_two();
    let winter = utc(2026, 1, 10, 23, 0);
    assert_eq!(
        changes_at(two(winter + 9 * HOUR), winter - HOUR, &zone),
        (Some(winter), Some(winter))
    );
    // The day on which the clocks go forward has 23 hours. The one after it begins at 22:00 in Greenwich.
    let (before, after) = (utc(2026, 3, 28, 23, 0), utc(2026, 3, 29, 22, 0));
    assert_eq!(after - before, 23 * HOUR);
    let on_monday = || two(after + 9 * HOUR);
    assert_eq!(
        changes_at(on_monday(), before - HOUR, &zone).1,
        Some(before)
    );
    assert_eq!(changes_at(on_monday(), before, &zone).1, Some(after));
    // The day on which they go back has 25.
    let (before, after) = (utc(2026, 10, 24, 22, 0), utc(2026, 10, 25, 23, 0));
    assert_eq!(after - before, 25 * HOUR);
    assert_eq!(changes_at(two(after + HOUR), before, &zone).1, Some(after));

    // No midnight: the day begins at one o'clock, which is the moment of the change.
    let zone = zones::at_midnight();
    assert_eq!(
        changes_at(two(zone.forward + 5 * HOUR), zone.forward - HOUR, &zone).1,
        Some(zone.forward)
    );
    // The clocks go from midnight back to 23:00, so the new day begins an hour later.
    let begins = zone.back + HOUR;
    assert_eq!(
        changes_at(two(begins + 5 * HOUR), zone.back - HOUR, &zone).1,
        Some(begins)
    );

    // Two midnights: the day begins at the first one, an hour before the clocks go back.
    let zone = zones::two_midnights();
    let begins = zone.back - HOUR;
    assert_eq!(
        changes_at(two(begins + 5 * HOUR), begins - HOUR, &zone).1,
        Some(begins)
    );
    // Then they stand under TODAY, and only the end of that day, which has 25 hours, changes them: they're late by a date.
    assert_eq!(
        changes_at(two(begins + 5 * HOUR), begins, &zone).1,
        Some(begins + 25 * HOUR)
    );
}

#[test]
fn a_late_one_says_its_time_on_the_same_day_and_its_date_afterwards() {
    let zone = zones::at_two();
    let due = utc(2026, 1, 10, 17, 0);
    let all = Automations::new(vec![
        reminder("late", due),
        reminder("next", due + 90 * HOUR),
    ]);
    let late = |now: i64| {
        let page = all
            .kind_page("remind-at", &Asked::default(), now, &zone)
            .unwrap();
        let Others::ByDay { today, .. } = page.others else {
            panic!("both run a single time")
        };
        let text = sentences::text(&words::moment(
            sentences::Language::English,
            today[0].when,
            &zone,
        ));
        (today[0].when.day, text)
    };
    assert_eq!(late(due + HOUR), (Day::Today, format!("<clock at {due}>")));
    assert_eq!(late(due + 24 * HOUR), (Day::Earlier, "10 Jan".to_owned()));
}

#[test]
fn a_time_that_has_passed_a_new_day_and_a_new_year_change_what_is_next() {
    let zone = zones::at_two();
    let now = utc(2026, 12, 29, 10, 0);
    let (today, soon) = (now + 2 * HOUR, utc(2027, 1, 4, 8, 0));
    let all = Automations::new(vec![reminder("a", today), reminder("b", soon)]);
    let mut at = now;
    let mut seen = Vec::new();
    loop {
        let ((page, changes_at), _) = both(&all, at, &zone);
        let RunRow::Kind { says, .. } = &page.running[0] else {
            panic!("two of a kind")
        };
        seen.push((
            at,
            match says {
                Some(KindSays::Next(when)) => Some((when.at, when.day)),
                _ => None,
            },
        ));
        let Some(next) = changes_at else { break };
        at = next;
    }
    assert_eq!(
        seen,
        [
            (now, Some((today, Day::Today))),
            (today, Some((soon, Day::OtherYear))),
            (utc(2026, 12, 31, 23, 0), Some((soon, Day::Later))),
            (utc(2027, 1, 2, 23, 0), Some((soon, Day::Tomorrow))),
            (utc(2027, 1, 3, 23, 0), Some((soon, Day::Today))),
            // Everything is over, so nothing is next.
            (soon, None),
        ]
    );
}

/// The moment itself can be anything that an app hands over.
#[test]
fn no_moment_is_too_far_away() {
    let far = [
        i64::MIN,
        i64::MIN + 1,
        -62_135_596_800_001,
        0,
        253_402_300_799_999,
        i64::MAX - 1,
        i64::MAX,
    ];
    for zone in zones::all() {
        for now in far {
            let list = far.map(|at| reminder(&at.to_string(), at));
            let all = Automations::new(list.to_vec());
            let _ = both(&all, now, &zone);
            for at in far {
                let list = vec![reminder("a", at), reminder("b", at)];
                let _ = both(&Automations::new(list), now, &zone);
                for day in [
                    Day::Earlier,
                    Day::Today,
                    Day::Tomorrow,
                    Day::Later,
                    Day::OtherYear,
                ] {
                    let language = sentences::Language::Turkish;
                    let _ = words::next(language, When { at, day }, &zone);
                    let _ = words::moment(language, When { at, day }, &zone);
                }
            }
        }
    }
}
