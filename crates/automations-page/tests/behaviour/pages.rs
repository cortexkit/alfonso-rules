//! Every sentence and a whole page in every language, in files that a person can read.

use std::{fmt::Write as _, fs, path::Path};

use automations_page::*;
use chrono::TimeZone as _;
use sentences::{Language, Piece, Sentence, TimeForm, text};

use crate::zones::{self, Clocks, DAY, HOUR, utc};

/// The last day of a year at 09:41 in Berlin, so that some dates need their year.
fn now() -> i64 {
    utc(2026, 12, 31, 8, 41)
}

fn some(id: &str, title: &str, line: &str, count: usize) -> Vec<Automation> {
    (0..count)
        .map(|key| Automation {
            kind: Some(Kind {
                id: id.into(),
                title: Some(title.into()),
                line: Some(line.into()),
            }),
            ..Automation::new(
                format!("{id} {key}"),
                format!("{title} {key}"),
                "studio",
                Stands::On,
            )
        })
        .collect()
}

/// The automations of the approved picture, with the texts of recorded rows where the picture has none.
fn sample() -> Vec<Automation> {
    let mut reminders = some(
        "cortexkit--flow-remind-at",
        "Timed reminder",
        "Send a reminder at a chosen time.",
        71,
    );
    let names = [
        "Email the team",
        "Order filters",
        "Check the report",
        "Send the old reminder",
    ];
    let times = [
        now() + 8 * HOUR + 19 * 60_000,
        now() + DAY,
        now() + 4 * DAY,
        now() - 2 * DAY,
    ];
    for (key, its) in reminders.iter_mut().enumerate() {
        its.runs_once = true;
        its.next_run_at = times
            .get(key)
            .copied()
            .or(Some(now() + (5 + key as i64) * DAY));
        if let Some(name) = names.get(key) {
            its.name = (*name).into();
        }
    }
    let mut watches = some(
        "processor-watch",
        "Processor watch",
        "Wakes the owner when a program works too hard",
        24,
    );
    for its in &mut watches[..5] {
        its.last_run = Some(LastRun {
            at: now() - 3 * 60_000,
            failed: true,
        });
    }
    let mut stopped = some(
        "self-check",
        "Self-check",
        "Wakes the owner when a program reports a problem",
        3,
    );
    for its in &mut stopped {
        its.stands = Stands::Off(Need::StoppedByComputer);
    }
    let mut all = reminders;
    all.extend(watches);
    all.extend(stopped);
    all.extend(some(
        "board-reminders",
        "Board reminders",
        "Finds forgotten work on a Fonso’s board",
        38,
    ));
    all.push(Automation {
        last_run: Some(LastRun {
            at: now() - 7 * HOUR,
            failed: true,
        }),
        ..Automation::new("backup", "Nightly backup check", "studio", Stands::On)
    });
    all.push(Automation::new(
        "note",
        "Morning note",
        "studio",
        Stands::On,
    ));
    all.push(Automation::new(
        "changes",
        "Summarize project changes",
        "studio",
        Stands::Paused,
    ));
    all
}

fn draw(language: Language, zone: &Clocks) -> String {
    let all = Automations::new(sample());
    let mut out = String::new();
    let mut line = |sentence: &str| writeln!(out, "  {sentence}").unwrap();
    let name = |key: &Key| {
        let list = sample();
        let its = list.iter().find(|its| its.key == *key).unwrap();
        its.name.as_str().to_owned()
    };
    let Shown::Page(page) = all.page(&Asked::default(), now(), zone) else {
        panic!("nothing was typed")
    };
    line(&text(&words::needs_you(language)));
    for row in &page.needs {
        line(&match row {
            NeedRow::One { key, .. } => format!("- {}", name(key)),
            NeedRow::Several {
                title,
                need,
                count,
                of,
                ..
            } => {
                let says = text(&words::several(language, *need, *count, *of));
                format!("- {}: {says}", title.as_str())
            }
        });
    }
    line(&text(&words::running(language)));
    for row in &page.running {
        line(&match row {
            RunRow::One { key } => format!("- {}", name(key)),
            RunRow::Kind {
                title, says, count, ..
            } => {
                let says = match says {
                    Some(KindSays::Line(line)) => line.as_str().to_owned(),
                    Some(KindSays::Next(when)) => timed(words::next(language, *when, zone), zone),
                    None => String::new(),
                };
                format!("- {}: {says} · {count}", title.as_str())
            }
        });
    }
    line(&format!(
        "[{} · {}]",
        text(&words::paused_list(language)),
        page.paused
    ));
    line(&format!("[{}]", text(&words::removed_list(language))));
    line(&format!("[{}]", text(&words::can_set_up(language))));

    let kind = all
        .kind_page("cortexkit--flow-remind-at", &Asked::default(), now(), zone)
        .unwrap();
    let Others::ByDay {
        today,
        tomorrow,
        later,
    } = kind.others
    else {
        panic!("each reminder comes once")
    };
    line("");
    for (heading, rows) in [
        (words::today_heading(language), &today[..]),
        (words::tomorrow_heading(language), &tomorrow[..]),
        (words::later_heading(language), &later[..2]),
    ] {
        line(&text(&heading));
        for due in rows {
            line(&format!(
                "- {} · {}",
                name(&due.key),
                timed(words::moment(language, due.when, zone), zone)
            ));
        }
    }
    out
}

/// The sentence as an app shows it that writes 24 hours.
fn timed(mut sentence: Sentence, zone: &Clocks) -> String {
    for piece in &mut sentence.pieces {
        if let Piece::Time { at, form } = piece {
            assert_eq!(*form, TimeForm::Clock);
            let at = zone.timestamp_millis_opt(*at).unwrap();
            *piece = Piece::Words(at.naive_local().format("%H:%M").to_string());
        }
    }
    text(&sentence)
}

fn sentences(language: Language, zone: &Clocks) -> String {
    let l = language;
    let mut out = String::new();
    let mut line = |mark: &str, all: &[Sentence]| {
        let all: Vec<_> = (all.iter()).map(|one| timed(one.clone(), zone)).collect();
        writeln!(out, "  {mark}: {}", all.join(" | ")).unwrap();
    };
    line(
        "headings",
        &[
            words::needs_you(l),
            words::running(l),
            words::paused_heading(l),
            words::today_heading(l),
            words::tomorrow_heading(l),
            words::later_heading(l),
            words::runs_heading(l),
        ],
    );
    line(
        "links",
        &[
            words::paused_list(l),
            words::removed_list(l),
            words::can_set_up(l),
        ],
    );
    line("beside a found one", &[words::paused(l)]);
    line("nothing", &[words::nothing_yet(l)]);
    for need in Need::ALL {
        line(
            &format!("{need:?}"),
            &[
                words::several(l, need, 1, None),
                words::several(l, need, 3, None),
                words::several(l, need, 1, Some(24)),
                words::several(l, need, 5, Some(24)),
            ],
        );
    }
    let next = |at: i64, day: Day| words::next(l, When { at, day }, zone);
    line(
        "next",
        &[
            next(now() + 8 * HOUR + 19 * 60_000, Day::Today),
            next(now() + DAY, Day::Tomorrow),
            next(utc(2026, 5, 1, 7, 5), Day::Later),
            next(utc(2027, 1, 4, 8, 0), Day::OtherYear),
        ],
    );
    line(
        "runs",
        &[
            words::last_runs(l, 1),
            words::last_runs(l, 20),
            words::all_fine(l),
        ],
    );
    line(
        "failed runs",
        &[words::runs_failed(l, 1), words::runs_failed(l, 3)],
    );
    line("no runs", &[words::never_ran(l)]);
    out
}

/// To write the files anew after a change: `WRITE_AUTOMATIONS_PAGES=1 cargo test -p automations-page --test behaviour pages`.
#[test]
fn every_page_reads_as_it_was_read_last() {
    let zone = zones::at_two();
    let mut other = Vec::new();
    for language in Language::ALL {
        let now = format!(
            "The page\n{}\nEvery sentence\n{}",
            draw(language, &zone),
            sentences(language, &zone)
        );
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("WRITE_AUTOMATIONS_PAGES").is_some() {
            fs::write(&path, &now).unwrap();
        }
        if !fs::read_to_string(&path).is_ok_and(|kept| kept == now) {
            other.push(language);
        }
    }
    assert!(
        other.is_empty(),
        "{other:?} read differently now: write them anew and look at the difference"
    );
}
