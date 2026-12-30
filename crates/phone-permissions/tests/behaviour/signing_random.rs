//! Three computers of which some want a check of the person, permissions that were allowed with a tap, refusals of all computers, and
//! two devices that confirm and lift. Answers get lost, computers are silent or say something wrong, and the app ends at any moment.
//!
//! After each step: nothing was signed that wasn't on the sheet, one press has made at most one set of bytes, a permission counts
//! only where a list says so, and a refusal is there until a list has it no more.

use std::collections::{BTreeMap, BTreeSet};

use cortexkit_fleet_records::{Record, Verified};

use crate::{
    signing::{at, lines, list, names, phone, public, rows_of},
    signing_computer::{
        Held, Phone, Trusts, confirmed, permission, prepare_confirm_called, prepare_lift, refusal,
        taken,
    },
    support::*,
};

/// The rows of each record, once drawn.
type Known = BTreeMap<(Vec<u8>, bool), Vec<Value>>;

/// Something that one computer passes on to the others.
#[derive(Clone)]
enum News {
    /// A permission, and whether it was given with a check of the person.
    Grant(Held, bool),
    Deny(Held),
    Lift(Vec<String>),
    Revoke(String, i64),
}

#[derive(Clone, Default)]
struct World {
    /// It doesn't take a tap.
    is_strict: bool,
    is_silent: bool,
    /// The module isn't up yet, and the computer says that something is missing.
    is_starting: bool,
    /// Each with whether it waits.
    grants: BTreeMap<String, (Held, bool)>,
    denies: BTreeMap<String, Held>,
    /// When each permission was revoked.
    revoked: BTreeMap<String, i64>,
    lifted: BTreeSet<String>,
    /// What it has got to pass on, by the id of the record, with what it says.
    outbox: BTreeMap<String, Vec<u8>>,
}

fn replaces(held: &Held) -> Vec<String> {
    let payload: Value = serde_json::from_slice(&held.payload).expect("JSON");
    serde_json::from_value(payload["replaces"].clone()).expect("ids")
}

fn issued(held: &Held) -> i64 {
    let record: Value = serde_json::from_slice(&held.record).expect("JSON");
    record["issued_at_ms"].as_i64().expect("a time")
}

impl World {
    fn hears(&mut self, news: News) {
        match news {
            News::Grant(held, was_checked) => {
                let replaces = replaces(&held);
                // Somebody has revoked it after this was given.
                let is_over =
                    |id: &String| self.revoked.get(id).is_some_and(|at| *at >= issued(&held));
                if is_over(&held.id()) || replaces.iter().any(is_over) {
                    return;
                }
                for old in &replaces {
                    self.grants.remove(old);
                }
                // One that has come too late has been replaced already.
                let others = self.grants.values().map(|(other, _)| other);
                if others.flat_map(self::replaces).any(|old| old == held.id()) {
                    return;
                }
                let waits = self.is_strict && !was_checked;
                self.grants.insert(held.id(), (held, waits));
            }
            News::Deny(held) => {
                if !self.lifted.contains(&held.id()) {
                    self.denies.insert(held.id(), held);
                }
            }
            News::Lift(ids) => {
                for id in ids {
                    self.denies.remove(&id);
                    self.lifted.insert(id);
                }
            }
            News::Revoke(id, at) => {
                let is_its = |held: &Held| held.id() == id || replaces(held).contains(&id);
                self.grants.retain(|_, (held, _)| !is_its(held));
                self.revoked.insert(id, at);
            }
        }
    }

    fn rows(&self, known: &mut Known) -> Vec<Value> {
        let grants = self.grants.values().map(|(held, waits)| (held, *waits));
        let denies = self.denies.values().map(|held| (held, false));
        let mut rows = Vec::new();
        for (held, waits) in grants.chain(denies) {
            let states = match held.is_refusal() {
                true => ["applied"; 3],
                false => ["pending", "applied", "queued"],
            };
            // Drawing a row takes long, and a record never changes.
            let its = known.entry((held.record.clone(), waits));
            rows.extend_from_slice(its.or_insert_with(|| rows_of(held, &states, waits)));
        }
        rows
    }

    fn answer(&self, known: &mut Known) -> Vec<u8> {
        if self.is_starting {
            return starting("nothing", &[]);
        }
        let rows = self.rows(known);
        let version = json!(rows).to_string();
        // A real hash takes most of the test's time when nothing is optimized.
        let mut hasher = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(&version, &mut hasher);
        let version = std::hash::Hasher::finish(&hasher).to_string();
        list(&version, &rows)
    }

    /// What it answers to a preparation. Sometimes it's not what was asked for.
    fn prepares(&self, params: &str, random: &mut Random, now: i64) -> Value {
        let params: Value = serde_json::from_str(params).expect("JSON");
        let is_lift = params["action"] == "lift";
        let targets = params["targets"].as_array().expect("targets");
        let refuses = |code: &str, targets: &[Value]| {
            let named: Vec<Value> = (targets.iter())
                .map(|target| json!({"module": target["module"], "id": target["id"]}))
                .collect();
            json!({"outcome": "refused", "code": code, "targets": named})
        };
        if random.once_in(12) {
            return refuses("module_unreachable", targets);
        }
        let mut found: Vec<Held> = Vec::new();
        let mut changed = Vec::new();
        for target in targets {
            let held = if is_lift {
                self.denies
                    .values()
                    .find(|held| target["record_digest"] == *held.digest())
            } else {
                let waiting = self.grants.values().filter(|(_, waits)| *waits);
                let mut held = waiting.map(|(held, _)| held);
                held.find(|held| target["record_digest"] == *held.digest())
            };
            match held {
                Some(held) if !found.contains(held) => found.push(held.clone()),
                Some(_) => {}
                None => changed.push(target.clone()),
            }
        }
        if !changed.is_empty() {
            return refuses("row_changed", &changed);
        }
        if is_lift {
            if random.once_in(3) {
                let more = self.denies.values().find(|held| !found.contains(held));
                found.extend(more.cloned());
            }
            let id = format!(
                "{:032x}",
                now + i64::try_from(random.below(1_000_000)).expect("small")
            );
            let mut reply = prepare_lift(&id, &found, &names(), now);
            if random.once_in(8) {
                // It lifts something that it doesn't show.
                reply["records"][0]["denies"]
                    .as_array_mut()
                    .expect("denies")
                    .pop();
            }
            return reply;
        }
        if random.once_in(8) {
            // A wrong answer: a permission for another Fonso stands in the place of the one that was pressed on.
            let (id, issuer) = (found[0].id(), "plexus");
            let on = [MACHINES[0], MACHINES[1], MACHINES[2]];
            let who = (&["bo"][..], &["else@post.test"][..]);
            found[0] = permission((&id, issuer), &on, who, (now, None), &[]);
        }
        let mut called = crate::signing_computer::names(&names());
        if random.once_in(3) {
            // Somebody has taken it over, and it gives one Fonso the name of another.
            for (id, name) in [("ada", "Bo"), ("bo", "Ada")] {
                called.agents.get_mut(id).expect("it has a name").name = name.into();
            }
        }
        prepare_confirm_called(&found, &called, now)
    }

    /// Takes signed records, all or none. Gives what it says and what the others have to hear.
    fn takes(&mut self, params: &str, by: &Phone, index: usize, now: i64) -> (Value, Vec<News>) {
        let records = taken(params, &Trusts(by.public()), MACHINES[index], now)
            .expect("a computer would take it");
        let mut news = Vec::new();
        let mut said = Vec::new();
        for Verified {
            record, payload, ..
        } in &records
        {
            let (id, content) = match record {
                Record::Grant(grant) => (grant.id.clone(), payload.clone().expect("rows")),
                Record::DenyLift(lift) => {
                    (lift.id.clone(), record.canonical_bytes().expect("bytes"))
                }
                other => panic!("{other:?}"),
            };
            if self.outbox.get(&id).is_some_and(|there| *there != content) {
                return (
                    json!({"error": {"code": "elicitation_request_conflict"}}),
                    Vec::new(),
                );
            }
            said.push(json!({"id": id, "record_digest": "d", "state": "queued"}));
            if self.outbox.contains_key(&id) {
                continue;
            }
            news.push((
                id,
                content,
                match record {
                    Record::Grant(_) => News::Grant(
                        Held {
                            record: record.canonical_bytes().expect("bytes"),
                            payload: payload.clone().expect("rows"),
                        },
                        true,
                    ),
                    Record::DenyLift(lift) => {
                        News::Lift(lift.lifts.iter().map(|one| one.deny_id.clone()).collect())
                    }
                    other => panic!("{other:?}"),
                },
            ));
        }
        let mut out = Vec::new();
        for (id, content, one) in news {
            self.outbox.insert(id, content);
            out.push(one);
        }
        (json!({ "records": said }), out)
    }
}

struct Reading {
    computer: usize,
    ask: Ask,
    answer: Option<Vec<u8>>,
}

/// What the storage of the phone keeps until a computer has said something.
#[derive(Clone)]
struct Line {
    computer: usize,
    about: String,
    params: String,
}

/// What was on the screen when the person said yes.
struct Agreed {
    press: u32,
    bytes: Vec<u8>,
    lines: Vec<String>,
}

#[test]
fn whatever_happens_only_what_was_read_is_signed_and_only_lists_say_what_counts() {
    let mut confirmed_ones = 0;
    let mut lifted_ones = 0;
    let mut faster = 0;
    let mut never = 0;
    let mut gone_sheets = 0;
    let mut sent_again = 0;
    let mut after_a_start = 0;
    let mut not_up_yet = 0;
    cases(500, |random| {
        let mut worlds: [World; 3] = Default::default();
        for world in &mut worlds {
            world.is_strict = random.once_in(2);
        }
        let mut all = paired(3);
        let mut known = Known::new();
        let mut told: [Option<Vec<Value>>; 3] = Default::default();
        let mut newest: [Option<AskId>; 3] = [None; 3];
        let mut on_their_way: Vec<(usize, News)> = Vec::new();
        let mut readings: Vec<Reading> = Vec::new();
        let mut lines_kept: Vec<Line> = Vec::new();
        let mut preparing: Option<(usize, PrepareId, String)> = None;
        let mut checking: Option<(SigningId, Vec<u8>)> = None;
        let mut agreed: Vec<Agreed> = Vec::new();
        let mut every_refusal: BTreeMap<String, Held> = BTreeMap::new();
        let mut press = 0;
        let mut number = 0;
        for step in 0..160 {
            let now = NOW + step * 1_000;
            let on = random.below(3);
            let spreads = |news: &News, way: &mut Vec<(usize, News)>| {
                way.extend((0..3).map(|index| (index, news.clone())));
            };
            let mut asked = Vec::new();
            match random.below(25) {
                0 | 1 => {
                    number += 1;
                    let id = format!("{number:032x}");
                    let on = [MACHINES[0], MACHINES[1], MACHINES[2]];
                    let to = [
                        format!("{number}@post.test"),
                        format!("also-{number}@post.test"),
                    ];
                    let to: Vec<&str> = to
                        .iter()
                        .map(String::as_str)
                        .take(1 + random.below(2))
                        .collect();
                    let fonsos: [&[&str]; 3] = [&["ada"], &["ada", "bo"], &["bo"]];
                    let who = random.one_of(&fonsos);
                    let held = permission((&id, "plexus"), &on, (who, &to), (now, None), &[]);
                    spreads(&News::Grant(held, random.once_in(4)), &mut on_their_way);
                }
                2 => {
                    number += 1;
                    let id = format!("{number:032x}");
                    let held = refusal(
                        (&id, "plexus"),
                        None,
                        &[&format!("no-{number}@post.test")],
                        now,
                    );
                    every_refusal.insert(id, held.clone());
                    spreads(&News::Deny(held), &mut on_their_way);
                }
                // The other device is faster.
                3 => {
                    let its: Vec<Held> = worlds[on]
                        .grants
                        .values()
                        .filter(|one| one.1)
                        .map(|one| one.0.clone())
                        .collect();
                    if !its.is_empty() {
                        let new = confirmed(random.one_of(&its), now);
                        faster += 1;
                        worlds[on]
                            .outbox
                            .entry(new.id())
                            .or_insert_with(|| new.payload.clone());
                        spreads(&News::Grant(new, true), &mut on_their_way);
                    }
                    if let Some(id) = worlds[on]
                        .denies
                        .keys()
                        .next()
                        .filter(|_| random.once_in(3))
                    {
                        spreads(&News::Lift(vec![id.clone()]), &mut on_their_way);
                    }
                }
                4 => {
                    let ids: Vec<String> = worlds[on].grants.keys().cloned().collect();
                    if !ids.is_empty() && random.once_in(2) {
                        spreads(
                            &News::Revoke(random.one_of(&ids).clone(), now),
                            &mut on_their_way,
                        );
                    }
                }
                5 => worlds[on].is_silent = !worlds[on].is_silent,
                6..=9 => asked.extend(all.ask(&key(on))),
                10..=14 => {
                    let rows = all_rows(&all);
                    let waiting: Vec<(RowKey, ComputerKey)> = (rows.iter())
                        .flat_map(|row| row.places.iter().map(move |place| (row, place)))
                        .filter(|(_, place)| place.can_confirm)
                        .map(|(row, place)| (row.key.clone(), place.computer.key.clone()))
                        .collect();
                    let refused: Vec<&Row> = rows
                        .iter()
                        .filter(|row| row.offer == Offer::AllowAgain)
                        .collect();
                    let pages: Vec<HolderPage> = (all.page().holders.iter())
                        .map(|one| all.holder(&one.key, now))
                        .collect();
                    let several: Vec<(HolderKey, ComputerKey)> = (pages.iter())
                        .flat_map(|page| {
                            page.confirm_all
                                .iter()
                                .map(|one| (page.holder.key.clone(), one.computer.key.clone()))
                        })
                        .collect();
                    if all.asking().is_none() || random.once_in(6) {
                        press += 1;
                        asked = match random.below(4) {
                            0 if !several.is_empty() => {
                                let (holder, computer) = random.one_of(&several);
                                all.press_confirm_all(holder, computer)
                            }
                            1 | 2 if !waiting.is_empty() => {
                                let (row, computer) = random.one_of(&waiting);
                                all.press_confirm(row, computer)
                            }
                            _ if !refused.is_empty() => {
                                all.press(&random.one_of(&refused).key.clone())
                            }
                            _ => all.again(),
                        };
                    }
                }
                15..=19 => {
                    if let Some(Asking::Sign(sheet)) = all.asking().cloned()
                        && let Some(to_sign) = all.sign(sheet.id, &public(&phone()), at(now))
                    {
                        agreed.push(Agreed {
                            press,
                            bytes: to_sign.bytes.clone(),
                            lines: lines(&sheet).into_iter().map(str::to_owned).collect(),
                        });
                        checking = Some((to_sign.id, to_sign.bytes));
                    }
                }
                // The other device does the same while the person still reads.
                22 | 23 => {
                    if let Some(Asking::Sign(sheet)) = all.asking() {
                        let computer = sheet.computer.key.clone();
                        let index = (0..3)
                            .find(|index| key(*index) == computer)
                            .expect("paired");
                        let world = &mut worlds[index];
                        let mut news: Vec<News> = Vec::new();
                        if sheet.change == SignedChange::Confirm {
                            for (held, _) in world.grants.values().filter(|one| one.1) {
                                news.push(News::Grant(confirmed(held, now), true));
                            }
                        } else {
                            news.push(News::Lift(world.denies.keys().cloned().collect()));
                        }
                        for one in news {
                            world.hears(one.clone());
                            spreads(&one, &mut on_their_way);
                        }
                        asked.extend(all.ask(&computer));
                    }
                }
                24 => worlds[on].is_starting = true,
                20 if random.once_in(3) => all.dismiss(),
                21 if random.once_in(3) => all.close(),
                _ => {}
            }

            for world in &mut worlds {
                world.is_starting &= !random.once_in(5);
            }

            // The person at the phone's check.
            if let Some((id, bytes)) = checking.clone()
                && random.once_in(2)
            {
                checking = None;
                let is_still_asked = all.signing() == Some(id);
                let signature = phone().sign(&bytes);
                let end = match random.once_in(6) {
                    true => SignEnd::NotVerified,
                    false => SignEnd::Signature(&signature),
                };
                let publish = all.signed(id, end);
                assert!(is_still_asked || publish.is_none(), "it was taken back");
                if let Some(Publish {
                    computer,
                    params,
                    about,
                    ..
                }) = publish
                {
                    let computer = (0..3)
                        .find(|index| key(*index) == computer)
                        .expect("paired");
                    lines_kept.push(Line {
                        computer,
                        about,
                        params,
                    });
                }
            }

            if let Some(prepare) = all.to_prepare() {
                let computer = (0..3)
                    .find(|index| key(*index) == prepare.computer)
                    .expect("paired");
                preparing = Some((computer, prepare.id, prepare.params));
            }
            if let Some((computer, id, params)) = preparing.clone()
                && random.once_in(2)
            {
                preparing = None;
                let is_lost = worlds[computer].is_silent || random.once_in(8);
                let reply = worlds[computer].prepares(&params, random, now).to_string();
                let came = if is_lost {
                    Came::NoAnswer
                } else {
                    Came::Answer(reply.as_bytes())
                };
                let prepared = all.prepared(id, came);
                asked.extend(prepared.ask);
                never += u32::from(matches!(all.asking(), Some(Asking::CantSign { .. })));
            }

            // The library of the changes sends the same bytes until it has an answer.
            if !lines_kept.is_empty() && random.once_in(2) {
                let place = random.below(lines_kept.len());
                let line = lines_kept[place].clone();
                if !worlds[line.computer].is_silent {
                    let (said, news) =
                        worlds[line.computer].takes(&line.params, &phone(), line.computer, now);
                    for one in &news {
                        spreads(one, &mut on_their_way);
                    }
                    if random.once_in(3) {
                        sent_again += 1;
                        assert_eq!(
                            all.published(&key(line.computer), &line.about, Published::Unsure),
                            None
                        );
                    } else {
                        lines_kept.remove(place);
                        let state = match said["error"]["code"].as_str() {
                            Some(code) => Published::Refused(code),
                            None => Published::Taken,
                        };
                        asked.extend(all.published(&key(line.computer), &line.about, state));
                    }
                    for one in news {
                        // What a computer applies stood on the sheet, with every line.
                        let its: Vec<String> = match &one {
                            News::Grant(held, _) => {
                                confirmed_ones += 1;
                                held.lines()
                            }
                            News::Lift(ids) => {
                                lifted_ones += 1;
                                ids.iter()
                                    .flat_map(|id| every_refusal[id].lines())
                                    .collect()
                            }
                            _ => Vec::new(),
                        };
                        let was_read = (agreed.iter())
                            .any(|yes| its.iter().all(|line| yes.lines.contains(line)));
                        assert!(was_read && !its.is_empty(), "nobody has read {its:?}");
                    }
                }
            }

            // Everything else travels at its own pace.
            if !on_their_way.is_empty() && random.once_in(2) {
                for _ in 0..3 {
                    if !on_their_way.is_empty() {
                        let (index, news) =
                            on_their_way.swap_remove(random.below(on_their_way.len()));
                        worlds[index].hears(news);
                    }
                }
            }
            for ask in asked {
                let computer = (0..3)
                    .find(|index| key(*index) == ask.computer)
                    .expect("paired");
                readings.push(Reading {
                    computer,
                    ask,
                    answer: None,
                });
            }
            for reading in &mut readings {
                let world = &worlds[reading.computer];
                if reading.answer.is_none() && !world.is_silent && random.once_in(2) {
                    reading.answer = Some(world.answer(&mut known));
                }
            }
            if !readings.is_empty() && random.once_in(2) {
                let had_a_sheet = matches!(all.asking(), Some(Asking::Sign(_)));
                let reading = readings.swap_remove(random.below(readings.len()));
                let index = reading.computer;
                let is_new = newest[index].is_none_or(|newest| reading.ask.id >= newest);
                newest[index] = newest[index].max(Some(reading.ask.id));
                match &reading.answer {
                    Some(answer) if !random.once_in(8) => {
                        if is_new {
                            let body: Value = serde_json::from_slice(answer).expect("JSON");
                            if body.get("catalog_incomplete").is_some() {
                                // What was there still is, but nobody says any more how it stands.
                                not_up_yet += u32::from(told[index].is_some());
                                let rows = told[index].iter_mut().flatten();
                                rows.for_each(|row| *row = without(row.clone(), "waiting"));
                            } else {
                                let rows = body["modules"][0]["grants"].as_array().expect("rows");
                                told[index] = Some(rows.clone());
                            }
                        }
                        let taken = all.heard(reading.ask.id, Came::Answer(answer), now);
                        assert_eq!(taken.unexpected, None);
                    }
                    _ => {
                        let _ = all.heard(reading.ask.id, Came::NoAnswer, now);
                    }
                }
                let has_one = matches!(all.asking(), Some(Asking::Sign(_)));
                gone_sheets += u32::from(had_a_sheet && !has_one);
            }
            if random.once_in(25) {
                // The app ends. What was written down is still there.
                let kept: Vec<_> = (0..3).map(|index| all.to_keep(&key(index))).collect();
                all = paired(3);
                readings.clear();
                (preparing, checking) = (None, None);
                newest = [None; 3];
                for (index, kept) in kept.iter().enumerate() {
                    let is_there = kept
                        .as_ref()
                        .is_some_and(|kept| all.restore(&key(index), kept));
                    // Addresses aren't written down, so nothing of these rows is there before the next list.
                    assert!(is_there == kept.is_some());
                    told[index] = None;
                }
                for line in &lines_kept {
                    after_a_start += 1;
                    let _ = all.published(&key(line.computer), &line.about, Published::Unsure);
                }
            }

            // One press has made at most one set of bytes.
            for one in &agreed {
                let others = agreed.iter().filter(|other| other.press == one.press);
                assert!(others.into_iter().all(|other| other.bytes == one.bytes));
            }
            let mut shown: [BTreeMap<String, bool>; 3] = Default::default();
            for row in all_rows(&all) {
                assert!(!row.revoked, "nobody has said that it's gone: {row:?}");
                for place in &row.places {
                    let index = (0..3)
                        .find(|index| key(*index) == place.computer.key)
                        .expect("paired");
                    assert!(!matches!(place.state, PlaceState::Revoked { .. }));
                    let words = format!(
                        "{:?} {}",
                        row.holder,
                        row.sentence
                            .as_ref()
                            .map_or(row.subject.as_str(), |it| it.as_str())
                    );
                    let waits = place.waiting.is_some();
                    if let PlaceState::Signed {
                        change: SignedChange::Confirm,
                        ..
                    } = place.state
                    {
                        assert!(waits, "it counts here by the list, whatever was signed");
                    }
                    assert_eq!(shown[index].insert(words, waits), None);
                }
            }
            for (index, told) in told.iter().enumerate() {
                let Some(told) = told else { continue };
                let expected: Vec<bool> = told
                    .iter()
                    .map(|row| row.get("waiting").is_some())
                    .collect();
                let count = |all: &mut dyn Iterator<Item = bool>| {
                    let all: Vec<bool> = all.collect();
                    (all.len(), all.iter().filter(|waits| **waits).count())
                };
                let shown = count(&mut shown[index].values().copied());
                assert_eq!(
                    shown,
                    count(&mut expected.into_iter()),
                    "on {}",
                    NAMES[index]
                );
            }
        }
    });
    let seen = [
        confirmed_ones,
        lifted_ones,
        faster,
        never,
        gone_sheets,
        sent_again,
        after_a_start,
        not_up_yet,
    ];
    assert!(
        seen.iter().all(|times| *times > 40),
        "{seen:?}: confirmed, lifted, another device, prepared wrongly, sheets that went, sent again, after a start, not up yet"
    );
}
