//! Computers that say anything at all.

use std::cmp::Ordering;

use all_computers::{
    Below, Brief, Cell, CountsThere, FromHere, Line, Notes, Offer, Reach, Seen, Shows, Snapshot,
    Standing, Table, home_lags, line, offer, parts, table, updates, with_updates,
    words::{self, Says},
};
use sentences::{Language, Sentence, text};
use serde_json::{Value, json};

use crate::{
    computers::{body, report, with},
    notes::recorded_row,
};

/// The same numbers in every run, so that a failure comes back.
pub struct Dice(pub u64);

impl Dice {
    pub fn next(&mut self, below: usize) -> usize {
        // SplitMix64.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        usize::try_from((mixed ^ (mixed >> 31)) % u64::try_from(below).unwrap()).unwrap()
    }

    pub fn one<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.next(of.len())].clone()
    }

    /// Nearly always the first, so that whole pages come out well, too.
    fn mostly(&mut self, usual: Value, others: &[Value]) -> Value {
        if self.next(12) == 0 {
            self.one(others)
        } else {
            usual
        }
    }
}

const VERSIONS: [&str; 9] = [
    "1.0.0",
    "1.0.0-alpha.9",
    "1.0.0-alpha.12",
    "1.0.0-beta.1",
    "0.4.9",
    "0.4.302",
    "2.0.0",
    "1.0.0+7",
    "soon",
];

/// A cause that has words, about the part with this id.
fn no_room(id: &str) -> Value {
    json!({
        "code": "disk_full", "group": "disk", "module": "cortexkit-store", "values": {"module": {"id": id}},
    })
}

/// Causes of any part, for any part, and things that are none.
fn random_causes(dice: &mut Dice) -> Value {
    let mut causes = Vec::new();
    for _ in 0..dice.next(4) {
        let id = dice.one(&["a", "b", "c", "d", "e"]);
        let cause = with(no_room(id), json!({"new": dice.next(9)}));
        causes.push(dice.one(&[
            cause,
            json!({"code": "disk_full", "group": "disk"}),
            json!({"code": "disk_full", "group": "disk", "module": [id]}),
            json!(id),
        ]));
    }
    dice.mostly(
        json!(causes),
        &[json!(null), json!({"code": 1}), json!("x")],
    )
}

fn random_part(dice: &mut Dice) -> Value {
    let id = dice.one(&["a", "b", "c", "d", "e"]);
    let mut part = json!({
        "module_id": dice.mostly(json!(id), &[json!(null), json!(3), json!("")]),
        "name": dice.mostly(json!(format!("Part {id}")), &[json!(null), json!("\u{202e}"), json!("Other"), json!([])]),
        "version": dice.one(&VERSIONS),
        "state": dice.mostly(json!("running"), &["starting", "restarting", "draining", "stopped", "failed", "disabled", "unresponsive", "odd"].map(|s| json!(s))),
        "enabled": dice.mostly(json!(true), &[json!(false), json!(null), json!(1)]),
        "live": dice.mostly(json!(true), &[json!(false), json!(null)]),
        "health": dice.mostly(json!("ok"), &["degraded", "failing", "unresponsive", "unknown", "not_reported", "odd"].map(|s| json!(s))),
        "health_line": dice.mostly(json!("Fine.\u{202e}"), &[json!(null), json!(7)]),
        "causes": random_causes(dice),
        "comes_with": dice.mostly(json!(null), &[json!("a"), json!(["b", "core"]), json!({})]),
        "stopped": dice.mostly(json!(null), &[json!({"code": "updating"}), json!({"code": "odd"}), json!("x")]),
    });
    let members = part.as_object_mut().unwrap();
    for name in members.keys().cloned().collect::<Vec<_>>() {
        if dice.next(60) == 0 {
            members.remove(&name);
        }
    }
    part
}

fn random_computer(dice: &mut Dice) -> Value {
    let count = dice.next(5);
    let list: Vec<_> = (0..count).map(|_| random_part(dice)).collect();
    let rows: Vec<_> = (0..dice.next(4))
        .map(|_| {
            let from = dice.one(&VERSIONS);
            let from = (dice.next(5) > 0).then_some(from);
            (
                dice.one(&["core", "alfonso-desktop", "a", "b", "z"]),
                from,
                dice.one(&VERSIONS),
            )
        })
        .collect();
    let cortexkit = json!({"version": dice.one(&VERSIONS)});
    json!({
        "schema": "ck.computer/v1",
        "cortexkit": dice.mostly(cortexkit, &[json!(null)]),
        "parts": dice.mostly(json!(list), &[json!(null), json!("x")]),
        "updates": dice.mostly(json!({"report": report(&rows), "apply": null}), &[
            json!(null), json!({"apply": {"state": "running", "progress": {"phase": "install"}}}),
        ]),
        "update_from_here": dice.mostly(json!({"possible": true}), &[
            json!(null), json!({"possible": false, "code": "no_room"}), json!({"possible": false}),
        ]),
    })
}

fn random_reach(dice: &mut Dice) -> Reach {
    let since_ms = (dice.next(2) == 0).then_some(1_798_737_600_000);
    let connected = Reach::Connected;
    dice.one(&[
        connected,
        connected,
        connected,
        Reach::Off { since_ms },
        Reach::TooOld,
        Reach::Refused,
    ])
}

/// The order of two versions, worked out by another way than the crate's: as lists of parts that sort by themselves.
fn order(one: &str, other: &str) -> Option<Ordering> {
    /// The three numbers, whether it's a finished version, and the parts behind the hyphen: numbers first, then words.
    type Key = (Vec<u64>, bool, Vec<(bool, u64, String)>);
    fn key(text: &str) -> Option<Key> {
        let text = text.split('+').next()?;
        let (core, early) = text.split_once('-').unwrap_or((text, ""));
        let core: Option<Vec<u64>> = core.split('.').map(|part| part.parse().ok()).collect();
        let early_parts = early
            .split('.')
            .filter(|part| !part.is_empty())
            .map(|part| {
                part.parse().map_or_else(
                    |_| (true, 0, part.to_owned()),
                    |n| (false, n, String::new()),
                )
            });
        Some((core?, early.is_empty(), early_parts.collect()))
    }
    Some(key(one)?.cmp(&key(other)?))
}

/// Whether the raw answer says of everything in it that it's well.
fn says_all_is_well(value: &Value) -> bool {
    let Some(list) = value["parts"].as_array() else {
        return false;
    };
    let mut ids: Vec<_> = list
        .iter()
        .map(|part| part["module_id"].as_str().unwrap_or(""))
        .collect();
    ids.sort_unstable();
    let is_clear =
        ids.iter().all(|id| !id.is_empty()) && ids.windows(2).all(|two| two[0] != two[1]);
    is_clear
        && list.iter().all(|part| {
            part["enabled"] == json!(false)
                || (part["enabled"] == json!(true)
                    && part["state"] == json!("running")
                    && (part["health"] == json!("not_reported")
                        || part["health"] == json!("ok") && part["live"] != json!(false)))
        })
}

fn versions(table: &Table, row: usize, is_connected: impl Fn(&str) -> bool) -> Vec<String> {
    let cells = table.rows[row].cells.iter().zip(&table.columns);
    cells
        .filter(|(_, column)| is_connected(&column.id))
        .filter_map(|(cell, _)| match &cell.shows {
            Shows::Version(version) => Some(version.clone()),
            _ => None,
        })
        .collect()
}

/// The part with this id in a raw answer, if there's exactly one.
fn only_part<'a>(raw: &'a Value, id: &str) -> Option<&'a Value> {
    let mut found = (raw["parts"].as_array()?.iter()).filter(|part| part["module_id"] == *id);
    found.next().filter(|_| found.next().is_none())
}

/// The app has a sentence of its own exactly where one of the causes is about this part. Otherwise it's what the computer wrote.
fn check_says(cell: &Cell, raw: &Value) {
    let own = no_room(raw["module_id"].as_str().unwrap());
    let causes = raw["causes"].as_array();
    let has_own = causes.is_some_and(|causes| {
        let members = ["code", "module", "values"];
        let is_own = |cause: &Value| members.iter().all(|name| cause.get(name) == own.get(name));
        causes.iter().any(is_own)
    });
    match words::says(Language::French, cell) {
        Some(Says::Ours(sentence)) => {
            assert!(
                has_own && text(&sentence).contains("disque est plein"),
                "{raw}"
            );
        }
        Some(Says::Served(served)) => {
            assert!(!has_own && raw["health_line"].is_string(), "{raw}");
            assert_eq!(Some(&served), cell.says.as_ref());
        }
        None => assert!(!has_own && !raw["health_line"].is_string(), "{raw}"),
    }
}

fn check(seen: &[Seen<'_>], raw: &[Value]) {
    let of = |id: &str| seen.iter().position(|seen| seen.id == id).unwrap();
    let is_connected = |id: &str| seen[of(id)].reach == Reach::Connected;
    let table = table(seen);
    for (at, row) in table.rows.iter().enumerate() {
        assert!(!row.name.is_empty());
        assert_eq!(row.cells.len(), table.columns.len());
        let connected = versions(&table, at, is_connected);
        for (cell, column) in row.cells.iter().zip(&table.columns) {
            let is_behind = match &cell.shows {
                Shows::Version(own) => connected
                    .iter()
                    .any(|other| order(other, own) == Some(Ordering::Greater)),
                _ => false,
            };
            assert_eq!(cell.standing == Standing::Behind, is_behind, "{row:?}");
            if !is_connected(&column.id) {
                assert!(!cell.attention && cell.says.is_none());
                assert_eq!(words::says(Language::French, cell), None);
            } else if let Shows::Version(_) = &cell.shows
                && let Some(part) = only_part(&raw[of(&column.id)], row.which.id())
            {
                check_says(cell, part);
            }
        }
    }
    for (at, column) in table.columns.iter().enumerate() {
        let (this, raw) = (&seen[of(&column.id)], &raw[of(&column.id)]);
        let troubles = table
            .rows
            .iter()
            .filter(|row| row.cells[at].attention)
            .count();
        if column.line == Line::Healthy {
            assert!(is_connected(&column.id) && says_all_is_well(raw), "{raw}");
        } else if is_connected(&column.id) {
            assert!(!says_all_is_well(raw), "{raw}");
        }
        assert_eq!(matches!(column.line, Line::NeedAttention(_)), troubles > 0);

        // A phone says the same.
        let own = parts(seen, &column.id);
        assert_eq!((own.line, &own.version), (column.line, &column.version));
        let behind = own.rows.iter().filter(|row| row.newest.is_some()).count();
        match own.below {
            Some(Below::NeedAttention(count)) => assert_eq!(count as usize, troubles),
            Some(Below::Older { count, .. }) => assert_eq!((count as usize, troubles), (behind, 0)),
            None => assert_eq!((behind, troubles), (0, 0)),
        }
        assert_eq!(
            matches!(line(this), Some(Brief::NeedAttention(_))),
            troubles > 0
        );
        for row in &own.rows {
            let lag = home_lags(seen, &column.id, row.which.id());
            assert_eq!(
                lag.is_some(),
                row.newest.is_some() && is_connected(&column.id)
            );
        }
        if let Offer::Updates {
            plan_digest: Some(_),
            ..
        } = offer(this)
        {
            let may = this.updates_from_here == FromHere::Offered
                && this.counts_there == CountsThere::Yes
                && raw["update_from_here"]["possible"] == json!(true);
            assert!(this.here || may);
        }
    }
    let has_updates = |raw: &Value| {
        let rows = raw["updates"]["report"]["updates"].as_array();
        rows.is_some_and(|rows| !rows.is_empty())
    };
    let wanted = table.columns.iter().map(|column| &column.id).filter(|id| {
        let at = of(id);
        matches!(seen[at].reach, Reach::Connected | Reach::Off { .. }) && has_updates(&raw[at])
    });
    let named = with_updates(seen);
    assert!(named.iter().map(|computer| &computer.id).eq(wanted));
    for update in updates(seen) {
        let here = seen.iter().find(|seen| seen.here).map(|seen| seen.id);
        assert!(update.others.iter().all(|other| Some(&*other.id) != here));
        let from = update.from.unwrap_or_default();
        for other in &update.others {
            assert_ne!(order(&other.version, &from), Some(Ordering::Less));
        }
    }
    let language = Language::ALL[table.rows.len() % Language::ALL.len()];
    for sentence in everything(seen, language) {
        let text = text(&sentence);
        assert!(
            !text.is_empty() && !text.contains(['\n', '\u{202e}']),
            "{text:?}"
        );
    }
}

/// All sentences for these computers.
fn everything(seen: &[Seen<'_>], l: Language) -> Vec<Sentence> {
    let table = table(seen);
    let mut all: Vec<Sentence> = Vec::new();
    for column in &table.columns {
        all.push(words::computer(l, &column.id, &column.name));
        all.extend(words::line(l, &column.line));
        let own = parts(seen, &column.id);
        all.extend(own.below.map(|below| words::below(l, &below)));
        all.extend(
            own.rows
                .iter()
                .filter_map(|row| words::part_version(l, row)),
        );
    }
    let cells = table.rows.iter().flat_map(|row| &row.cells);
    for cell in cells {
        all.extend(words::cell(l, cell));
        if let Some(Says::Ours(sentence)) = words::says(l, cell) {
            all.push(sentence);
        }
    }
    for update in updates(seen) {
        all.push(words::versions(l, &update));
        all.extend(words::others(l, &update.others));
    }
    for seen in seen {
        all.extend(line(seen).map(|brief| words::brief(l, &brief)));
        all.push(words::offer(l, &offer(seen), seen.id, seen.name));
    }
    all
}

#[test]
fn whatever_the_computers_say_the_rules_hold() {
    let mut dice = Dice(20_270_101);
    let ids = ["0", "1", "2", "3"];
    let names = ["Birch", "Oak server", "", "Birch"];
    let (mut healthy, mut behind) = (0, 0);
    for _ in 0..4_000 {
        let raw: Vec<_> = (0..=dice.next(3))
            .map(|_| random_computer(&mut dice))
            .collect();
        let snapshots: Vec<_> = raw
            .iter()
            .map(|raw| Snapshot::read(raw.to_string().as_bytes()).unwrap())
            .collect();
        let here = dice.next(8);
        let seen: Vec<_> = snapshots
            .iter()
            .enumerate()
            .map(|(at, snapshot)| Seen {
                id: ids[at],
                name: names[at],
                here: at == here,
                main: dice.next(4) == 0,
                reach: random_reach(&mut dice),
                snapshot: Some(snapshot),
                updates_from_here: dice.one(&[
                    FromHere::Offered,
                    FromHere::Offered,
                    FromHere::SwitchedOff,
                    FromHere::TooOld,
                    FromHere::NotKnown,
                ]),
                counts_there: dice.one(&[
                    CountsThere::Yes,
                    CountsThere::Yes,
                    CountsThere::No,
                    CountsThere::NotKnown,
                ]),
                clock_ahead_ms: None,
                is_current: true,
            })
            .collect();
        check(&seen, &raw);
        let table = table(&seen);
        healthy += table
            .columns
            .iter()
            .filter(|one| one.line == Line::Healthy)
            .count();
        let cells = table.rows.iter().flat_map(|row| &row.cells);
        behind += cells
            .filter(|cell| cell.standing == Standing::Behind)
            .count();
    }
    // Otherwise the rules above would hold because nothing ever happened.
    assert!(healthy > 500 && behind > 500, "{healthy} {behind}");
}

#[test]
fn no_body_ends_the_app() {
    let mut dice = Dice(7);
    let whole = body("invented-birch.json");
    let other = Snapshot::read(&body("invented-willow.json")).unwrap();
    let mut read = 0;
    for _ in 0..3_000 {
        let mut body = whole.clone();
        for _ in 0..=dice.next(3) {
            let at = dice.next(body.len());
            body[at] = dice.one(b"{}[]\",:0 9ntx\\\xff");
        }
        let Ok(snapshot) = Snapshot::read(&body) else {
            continue;
        };
        read += 1;
        let seen = [
            crate::computers::on("birch", &snapshot),
            crate::computers::on("willow", &other),
        ];
        assert!(!everything(&seen, Language::German).is_empty());
    }
    assert!(read > 300, "{read}");
}

#[test]
fn no_notes_end_the_app() {
    let mut dice = Dice(11);
    let whole = recorded_row("core").to_string().into_bytes();
    let of_core = report(&[("core", Some("1.0.0"), "2.0.0")]);
    let snapshot = json!({"schema": "ck.computer/v1", "updates": {"report": of_core}});
    let snapshot = Snapshot::read(snapshot.to_string().as_bytes()).unwrap();
    let row = updates(&[crate::computers::on("birch", &snapshot)]).remove(0);
    let (mut belong, mut others, mut with_versions, mut left_out) = (0, 0, 0, 0);
    for _ in 0..10_000 {
        let mut body = whole.clone();
        for _ in 0..=dice.next(3) {
            let at = dice.next(body.len());
            body[at] = dice.one(b"{}[]\",:0 9ntx\\\xff");
        }
        let Ok(notes) = Notes::read(&body) else {
            continue;
        };
        let named = serde_json::from_slice::<Value>(&body).unwrap();
        if notes.belongs_to(&row) {
            belong += 1;
            assert_eq!(
                (&named["id"], &named["to"]),
                (&json!("core"), &json!("2.0.0"))
            );
        } else {
            others += 1;
        }
        // Something like "2.09.0" is no version, so nothing is newer than it.
        check_notes(&notes, named["to"].as_str().filter(|to| *to == "2.0.0"));
        with_versions += usize::from(!notes.versions().is_empty());
        left_out += notes.left_out();
    }
    assert!(belong > 500 && with_versions > 500 && left_out > 100);
    assert!(others > 100, "{others}");
}

#[test]
fn whatever_notes_say_they_stand_in_their_order() {
    let mut dice = Dice(2_027);
    let pieces = [
        "- a", "  ", "\n", "\n\n\n", "\t", "\r\n", "\u{202e}", "\u{200b}", "\u{2028}", "שלום",
        "\u{7}", "```", "\u{2068}", "é",
    ];
    let mut shown = 0;
    for _ in 0..4_000 {
        let entries: Vec<_> = (0..dice.next(70))
            .map(|_| {
                let text: String = (0..dice.next(9)).map(|_| dice.one(&pieces)).collect();
                let version = match dice.next(3) {
                    0 => dice.one(&VERSIONS).to_owned(),
                    _ => format!("1.{}.{}", dice.next(9), dice.next(9)),
                };
                json!({
                    "version": dice.mostly(json!(version), &[json!(null), json!(1)]),
                    "notes": dice.mostly(json!(text), &[json!(null), json!([text])]),
                    "truncated": dice.mostly(json!(null), &[json!(true), json!("x")]),
                })
            })
            .collect();
        let to = dice.one(&VERSIONS);
        let value = json!({"part": "a", "to": to, "changelog": {"entries": entries}});
        let notes = Notes::read(value.to_string().as_bytes()).unwrap();
        check_notes(&notes, Some(to));
        shown += notes.versions().len();
    }
    assert!(shown > 10_000, "{shown}");
}

/// Newest first, none twice, none that is newer than the update, and nothing hidden in a text.
fn check_notes(notes: &Notes, to: Option<&str>) {
    let all = notes.versions();
    assert!(all.len() <= 50);
    for two in all.windows(2) {
        assert_eq!(
            order(&two[0].version, &two[1].version),
            Some(Ordering::Greater)
        );
    }
    for one in all {
        let beside = to.and_then(|to| order(&one.version, to));
        assert_ne!(beside, Some(Ordering::Greater));
        let text = one.text.text();
        assert!(
            !text.trim().is_empty() && !text.contains("\n\n\n"),
            "{text:?}"
        );
        let is_fine = |ch: char| ch == '\n' || (!ch.is_control() && sentences::is_visible(ch));
        assert!(text.chars().all(is_fine), "{text:?}");
    }
}
