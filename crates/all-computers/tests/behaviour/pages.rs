//! Every page in every language, in files that a person can read.

use std::{fmt::Write as _, fs, path::Path};

use all_computers::{
    Because, Below, Brief, Causes, Cell, ComputerName, Line, Next, Offer, OnComputer, Opens, Phase,
    Progress, Reach, Refusal, RunLine, RunState, Seen, Shows, Stand, Standing, Stop, Tick,
    TroubledPart, Update, Which, Why, line, offer, parts, table, ticks, updates, with_updates,
    words::{self, Says},
};
use sentences::{Language, Sentence, text};
use serde_json::json;

use crate::{
    computers::{Three, computer, on, part, read, with},
    notes::{notes, recorded_row},
};

fn or_nothing(sentence: Option<Sentence>) -> String {
    sentence.map_or_else(|| "(nothing)".to_owned(), |sentence| text(&sentence))
}

/// A cell, with what an app draws beside it.
fn cell(l: Language, cell: &Cell) -> String {
    let mark = match (cell.attention, cell.standing) {
        (true, _) => "(!) ",
        (false, Standing::Behind) => "(older) ",
        _ => "",
    };
    format!("{mark}{}", or_nothing(words::cell(l, cell)))
}

fn the_table(out: &mut String, seen: &[Seen<'_>], l: Language) {
    let table = table(seen);
    for column in &table.columns {
        let version = column.version.as_deref().unwrap_or("(nothing)");
        let name = text(&words::computer(l, &column.id, &column.name));
        writeln!(
            out,
            "  {name}: {version} | {}",
            or_nothing(words::line(l, &column.line))
        )
        .unwrap();
    }
    for row in &table.rows {
        let cells: Vec<_> = row.cells.iter().map(|one| cell(l, one)).collect();
        writeln!(out, "    {}: {}", row.name, cells.join(" | ")).unwrap();
    }
}

fn the_phone(out: &mut String, seen: &[Seen<'_>], l: Language) {
    for seen in seen {
        let brief = line(seen).map(|brief| words::brief(l, &brief));
        writeln!(out, "  {}: {}", seen.name, or_nothing(brief)).unwrap();
    }
    for one in seen {
        let parts = parts(seen, one.id);
        let version = parts.version.as_deref().unwrap_or("(nothing)");
        let below = parts.below.map(|below| words::below(l, &below));
        writeln!(
            out,
            "  The parts of {}: CortexKit {version} | {}",
            one.name,
            or_nothing(below)
        )
        .unwrap();
        writeln!(out, "    {}", or_nothing(words::line(l, &parts.line))).unwrap();
        for row in &parts.rows {
            writeln!(
                out,
                "    {}: {}",
                row.name,
                or_nothing(words::part_version(l, row))
            )
            .unwrap();
            if let Some(on) = words::newest_on(l, row) {
                writeln!(out, "      {}", text(&on)).unwrap();
            }
            if row.cell.not_running {
                writeln!(out, "      {}", text(&words::not_running(l))).unwrap();
            }
            let says = words::says(l, &row.cell).filter(|_| row.cell.attention);
            match says {
                Some(Says::Ours(sentence)) => {
                    writeln!(out, "      {}", text(&sentence)).unwrap();
                }
                Some(Says::Served(served)) => {
                    writeln!(out, "      (the computer, in English) {}", served.text()).unwrap();
                }
                None => {}
            }
        }
    }
}

fn the_updates(out: &mut String, seen: &[Seen<'_>], l: Language) {
    let row = words::for_computers(l, &with_updates(seen));
    writeln!(out, "  The row: {}", or_nothing(row)).unwrap();
    for seen in seen {
        let offer = offer(seen);
        writeln!(
            out,
            "  {}: {}",
            seen.name,
            text(&words::offer(l, &offer, seen.id, seen.name))
        )
        .unwrap();
    }
    for update in updates(seen) {
        writeln!(
            out,
            "    {}: {}",
            update.name,
            text(&words::versions(l, &update))
        )
        .unwrap();
        writeln!(
            out,
            "      {}",
            or_nothing(words::others(l, &update.others))
        )
        .unwrap();
    }
}

/// The rows of the recorded report, each opened.
fn the_notes(out: &mut String, l: Language) {
    for id in ["core", "claustrum", "mcp-stdio-adapter", "plexus"] {
        let notes = notes(&recorded_row(id));
        writeln!(out, "  {id}").unwrap();
        for one in notes.versions() {
            let cut = if one.truncated { " (cut)" } else { "" };
            let at = one.published_at_ms.unwrap_or_default();
            writeln!(out, "    {}, published at {at}{cut}", one.version).unwrap();
            for line in one.text.text().lines() {
                writeln!(out, "{}", format!("      | {line}").trim_end()).unwrap();
            }
        }
        let elsewhere = notes.notes_in().map(|which| words::notes_in(l, which));
        for sentence in elsewhere.into_iter().chain(words::older_notes(l, &notes)) {
            writeln!(out, "    {}", text(&sentence)).unwrap();
        }
    }
}

fn each_sentence(out: &mut String, l: Language) {
    let mut say = |name: &str, sentence: Option<Sentence>| {
        writeln!(out, "  {name}: {}", or_nothing(sentence)).unwrap();
    };
    say("no name", Some(words::computer(l, "1", "")));
    let at = Some(1_798_737_600_000);
    for line in [
        Line::Healthy,
        Line::NeedAttention(1),
        Line::NeedAttention(2),
        Line::NeedAttention(1_234),
        Line::Unclear,
        Line::Unread,
        Line::Off { since_ms: at },
        Line::Off { since_ms: None },
        Line::TooOld,
        Line::Refused,
    ] {
        say(&format!("{line:?}"), words::line(l, &line));
    }
    let with = |parts: &[&str]| Shows::With(parts.iter().map(|&part| part.to_owned()).collect());
    for shows in [
        Shows::Version("1.0.0-alpha.12".into()),
        with(&["CortexKit"]),
        with(&["Message Bus", "Message Bus Server"]),
        Shows::Missing,
        Shows::Unknown,
        Shows::Nothing,
    ] {
        let name = format!("{shows:?}");
        let cell = Cell {
            shows,
            standing: Standing::Unknown,
            attention: false,
            not_running: false,
            says: None,
            causes: Causes::default(),
        };
        say(&name, words::cell(l, &cell));
    }
    for count in [1, 2, 21] {
        for brief in [Brief::NeedAttention(count), Brief::Updates(count)] {
            say(&format!("{brief:?}"), Some(words::brief(l, &brief)));
        }
        for (than, than_on) in [
            ("Studio", Some("Studio")),
            ("one without a name", Some("")),
            ("several", None),
        ] {
            let than_on = than_on.map(|name| ComputerName {
                id: "1".into(),
                name: name.into(),
            });
            let below = Below::Older { count, than_on };
            say(
                &format!("{count} older than on {than}"),
                Some(words::below(l, &below)),
            );
        }
        let off = Offer::Off {
            updates: Some(count),
        };
        say(
            &format!("{off:?}"),
            Some(words::offer(l, &off, "1", "Studio")),
        );
    }
    let run = |phase, percent| Offer::Running(Progress { phase, percent });
    for offer in [
        Offer::Off { updates: Some(0) },
        Offer::Off { updates: None },
        Offer::TooOld,
        Offer::Refused,
        Offer::SwitchedOff,
        Offer::DoesntCount,
        Offer::Not(Why::AsksThere),
        Offer::Not(Why::NoRoom),
        Offer::Not(Why::Unfinished),
        Offer::Not(Why::NotChecked),
        Offer::Not(Why::ClocksDiffer),
        Offer::Not(Why::StartThere),
        Offer::Not(Why::Other(None)),
        Offer::UpToDate,
        Offer::Unknown,
        run(Phase::Download, Some(62)),
        run(Phase::Download, None),
        run(Phase::Backup, None),
        run(Phase::Install, None),
        run(Phase::Restart, None),
        run(Phase::Check, None),
        run(Phase::Other, None),
    ] {
        say(
            &format!("{offer:?}"),
            Some(words::offer(l, &offer, "1", "Studio")),
        );
    }
    for offer in [Offer::SwitchedOff, Offer::DoesntCount] {
        say(
            &format!("{offer:?}, no name"),
            Some(words::offer(l, &offer, "1", "")),
        );
    }
    let others: Vec<_> = [
        ("Studio", "0.1.20"),
        ("", "0.1.19"),
        ("iMac · ab12", "0.1.18"),
    ]
    .iter()
    .map(|(name, version)| OnComputer {
        id: "1".into(),
        name: (*name).into(),
        version: (*version).into(),
    })
    .collect();
    say("one other", words::others(l, &others[..1]));
    say("one without a name", words::others(l, &others[1..2]));
    say("three others", words::others(l, &others));
    say("no others", words::others(l, &[]));
    let first = Update {
        which: Which::CortexKit,
        name: "CortexKit".into(),
        from: None,
        to: "0.25.80".into(),
        others: Vec::new(),
        notes_in: None,
    };
    say(
        "nobody knows the old version",
        Some(words::versions(l, &first)),
    );
}

fn named(name: &str) -> ComputerName {
    ComputerName {
        id: "1".into(),
        name: name.into(),
    }
}

/// The window in which several computers are updated, before the person confirms and after that.
fn the_window(out: &mut String, seen: &[Seen<'_>], l: Language) {
    let mut say = |sentence: Sentence| writeln!(out, "  {}", text(&sentence)).unwrap();
    use words::{Device, Heading};
    for heading in [
        Heading::Updates,
        Heading::YourComputers,
        Heading::WhatsNew,
        Heading::NeedsAttention,
        Heading::Older,
        Heading::OtherParts,
    ] {
        say(words::heading(l, heading));
    }
    let [birch, oak, willow, studio] = ["Birch", "Oak server", "Willow", "Studio"].map(named);
    let some = [birch.clone(), oak.clone(), willow, studio];
    for count in 1..=4 {
        say(words::for_computers(l, &some[..count]).unwrap());
    }
    say(words::for_computers(l, &[birch.clone(), named("")]).unwrap());
    say(words::on_computer(l, "1", "Oak server"));
    say(words::on_computer(l, "1", ""));
    say(words::update_all(l));
    say(words::update_all_title(l));
    for one in [&birch, &named("")] {
        let opens = Opens::One(one.clone());
        say(words::open(l, &opens));
        say(words::open_title(l, &opens));
        say(words::what_happens(l, std::slice::from_ref(one), None));
    }
    say(words::what_happens(l, &[], None));
    say(words::what_happens(l, &some[..2], None));
    say(words::what_happens(l, &some[..2], Some(&birch)));
    say(words::what_happens(l, &some[..2], Some(&named(""))));
    for tick in ticks(seen) {
        let mark = if tick.plan_digest.is_some() { "x" } else { " " };
        writeln!(
            out,
            "    [{mark}] {}: {}",
            tick.name,
            text(&words::tick(l, &tick))
        )
        .unwrap();
    }
    let new_to_it = Tick {
        id: "3".into(),
        name: "Willow".into(),
        plan_digest: Some("ab".repeat(32)),
        offer: Offer::Updates {
            count: 2,
            plan_digest: Some("ab".repeat(32)),
        },
        asks_first: true,
    };
    let note = words::asks_first(l, &new_to_it).unwrap();
    writeln!(out, "        below it: {}", text(&note)).unwrap();
    let mut say = |sentence: Sentence| writeln!(out, "  {}", text(&sentence)).unwrap();
    say(words::update_ticked(l, &some[..2]).unwrap());
    say(words::update_ticked(l, &[oak]).unwrap());
    say(words::update_ticked(l, &[named("")]).unwrap());
    say(words::updating(l));
    say(words::may_close(l, Device::Computer));
    say(words::may_close(l, Device::Phone));
    for computer in [named("Oak server"), named("")] {
        say(words::stop_after(l, &computer));
        for others in [1, 2] {
            say(words::stops_after(l, &computer, others));
        }
    }
    for computer in [named("Oak server"), named("")] {
        say(words::rests_on(l, &computer));
        for reason in ["removed_from_account", "a_word_of_a_later_version"] {
            let (why, next) = words::rests_because(l, &computer, reason);
            say(why);
            assert_eq!(next.is_some(), reason == "removed_from_account");
            next.into_iter().for_each(&mut say);
        }
    }
    let one = |name: &str| words::RestingHere::One {
        id: "agent_1".into(),
        name: name.into(),
    };
    for who in [one("Juniper"), one(""), words::RestingHere::Several(3)] {
        let card = words::rest_card(l, &who);
        for line in [card.title, card.text, card.add, card.let_work, card.only_if] {
            say(line);
        }
    }
    let (state, why) = words::rests_here(l);
    say(state);
    say(why);
    for name in ["Juniper", ""] {
        let (above, open) = words::rests_here_in_chat(l, "agent_1", name);
        say(above);
        say(open);
        say(words::waits_while_resting(l, "agent_1", name));
    }
}

fn trouble(parts: &[(&str, bool)]) -> RunState {
    let parts = parts.iter().map(|(name, not_running)| TroubledPart {
        id: (*name).into(),
        name: (*name).into(),
        not_running: *not_running,
    });
    RunState::Trouble {
        parts: parts.collect(),
    }
}

/// Every line of a run, every question and every refusal.
fn the_run(out: &mut String, l: Language) {
    let of = |id: &str, name: &str, state: &RunState| RunLine {
        id: id.into(),
        name: name.into(),
        state: state.clone(),
        refusal: None,
    };
    let since_ms = Some(1_798_737_600_000);
    let progress = Progress {
        phase: Phase::Download,
        percent: Some(62),
    };
    let away = RunState::Away { since_ms };
    let unknown = RunState::Away { since_ms: None };
    let one = trouble(&[("Model Runner", true)]);
    let two = trouble(&[("Model Runner", true), ("Automations", true)]);
    let mixed = trouble(&[("Model Runner", true), ("Automations", false)]);
    let ill = trouble(&[("Model Runner", false)]);
    let [unfinished, once_more] = [false, true].map(|once_more| RunState::NotFinished {
        once_more,
        says: None,
    });
    let states = [
        RunState::Waits(named("Oak server")),
        RunState::Waits(named("")),
        RunState::Starts,
        RunState::Working(progress),
        RunState::Restarting,
        away.clone(),
        unknown.clone(),
        RunState::Updated,
        one.clone(),
        two.clone(),
        mixed.clone(),
        ill.clone(),
        RunState::NothingChanged { says: None },
        unfinished.clone(),
        once_more,
        RunState::AllowThere,
        RunState::OffNow,
        RunState::Busy,
        RunState::DoesntStart,
        RunState::NotStarted,
    ];
    for state in &states {
        let line = of("1", "Oak server", state);
        writeln!(out, "  Oak server: {}", text(&words::run_line(l, &line))).unwrap();
    }
    let line = of("1", "", &away);
    writeln!(out, "  (no name): {}", text(&words::run_line(l, &line))).unwrap();
    for state in [away, one, two, mixed, ill, unfinished] {
        for (about, then) in [("Oak server", "Birch"), ("", "")] {
            let stand = Stand {
                lines: vec![
                    of("1", about, &state),
                    of("2", then, &RunState::Waits(named(about))),
                ],
                next: Next::AskToGoOn {
                    about: "1".into(),
                    then: "2".into(),
                },
                stop: Stop::No,
            };
            let button = ComputerName {
                id: "2".into(),
                name: then.into(),
            };
            writeln!(
                out,
                "  {} [{}]",
                or_nothing(words::go_on(l, &stand)),
                text(&words::update_one(l, &button))
            )
            .unwrap();
        }
    }
    let names = ["Birch", "Willow", "Studio", "Oak server"];
    for because in [Because::TooLate, Because::PlanChanged, Because::Other] {
        for count in [1, 2, 4] {
            let ids: Vec<String> = names[..count].iter().map(|&name| name.into()).collect();
            let stand = Stand {
                lines: ids
                    .iter()
                    .map(|id| of(id, id, &RunState::NotStarted))
                    .collect(),
                next: Next::AskAgain { ids, because },
                stop: Stop::No,
            };
            writeln!(out, "  {}", or_nothing(words::ask_again(l, &stand))).unwrap();
        }
    }
    for refusal in [
        Refusal::PlanChanged,
        Refusal::TooLate,
        Refusal::ClocksDiffer,
        Refusal::NotKept,
        Refusal::UpdateRunning,
        Refusal::DoesntCount,
        Refusal::AllowThere,
        Refusal::NotValid,
        Refusal::NothingToUpdate,
        Refusal::Not(Why::NoRoom),
    ] {
        for name in ["Oak server", ""] {
            let sentence = text(&words::refused(l, &refusal, "1", name));
            writeln!(out, "  {refusal:?}: {sentence}").unwrap();
        }
    }
}

fn pages(l: Language) -> String {
    let three = Three::read();
    let mut out = String::from("Three computers side by side\n");
    the_table(&mut out, &three.seen(), l);

    let well = read(&computer(&[part("a", "1.0.0")]));
    let unknown = read(&computer(&[with(
        part("a", "0.9.0"),
        json!({"health": "unknown"}),
    )]));
    let ill = read(&computer(&[
        with(
            part("a", "0.9.0"),
            json!({"state": "stopped", "health": "unknown", "health_line": "No health report"}),
        ),
        with(
            part("b", "1.0.0"),
            json!({"health": "degraded", "health_line": "Replies are slow right now."}),
        ),
        with(
            part("engram", "1.0.0"),
            json!({
                "name": "Backup and Restore", "health": "failing", "health_line": "The backup disk is full.",
                "causes": [{"code": "not_enough_disk_space", "group": "disk"}],
            }),
        ),
        with(
            part("broca", "1.0.0"),
            json!({
                "name": "Model Runner", "health": "failing", "health_line": "The disk is full.",
                "causes": [{
                    "code": "disk_full", "group": "disk", "module": "cortexkit-store",
                    "values": {"module": {"id": "broca"}},
                }],
            }),
        ),
    ]));
    let others = [
        on("Ash", &well),
        on("Beech", &unknown),
        on("Cedar", &ill),
        Seen {
            reach: Reach::TooOld,
            snapshot: None,
            ..on("Elm", &well)
        },
        Seen {
            reach: Reach::Refused,
            snapshot: None,
            ..on("Fir", &well)
        },
        Seen {
            reach: Reach::Off { since_ms: None },
            snapshot: None,
            ..on("Gum", &well)
        },
        Seen {
            snapshot: None,
            ..on("Hazel", &well)
        },
    ];
    out.push_str("\nSeven others\n");
    the_table(&mut out, &others, l);

    // On a phone the app runs on none of them.
    let phone = three.seen().map(|seen| Seen {
        here: false,
        ..seen
    });
    out.push_str("\nOn a phone\n");
    the_phone(&mut out, &phone, l);
    out.push_str("\nThe seven others on a phone\n");
    the_phone(&mut out, &others, l);

    out.push_str("\nUpdates on a computer\n");
    the_updates(&mut out, &three.seen(), l);
    out.push_str("\nUpdates on a phone\n");
    the_updates(&mut out, &phone, l);

    out.push_str("\nWhat's new in one part, opened\n");
    the_notes(&mut out, l);

    out.push_str("\nThe window that updates several computers\n");
    the_window(&mut out, &three.seen(), l);
    out.push_str("\nHow far they are\n");
    the_run(&mut out, l);

    out.push_str("\nEach sentence\n");
    each_sentence(&mut out, l);
    out
}

/// To write the files anew after a change: `WRITE_ALL_COMPUTERS_PAGES=1 cargo test -p all-computers pages`.
#[test]
fn every_page_reads_as_it_was_read_last() {
    for language in Language::ALL {
        let now = pages(language);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("WRITE_ALL_COMPUTERS_PAGES").is_some() {
            fs::write(&path, &now).unwrap();
        }
        assert!(
            fs::read_to_string(&path).is_ok_and(|kept| kept == now),
            "{language:?} reads differently now: write it anew and look at the difference"
        );
    }
}
