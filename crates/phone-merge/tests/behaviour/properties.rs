//! What has to be true for any answers, tried with many random ones.
//!
//! The answers are drawn from a few values each, so that they often contradict each other. That is much worse than what
//! real computers say, and the rules have to hold all the same.

use phone_merge::{ComputerKey, Known, Location, Memory, Merged, merge};

use crate::changes::Row;
use crate::support::*;

const KEYS: [&str; 3] = ["one", "two", "three"];
const FONSOS: [&str; 3] = ["ada", "bo", "cy"];

fn some<T>(
    random: &mut Random,
    from: &[&str],
    mut make: impl FnMut(&mut Random, &str) -> T,
) -> Vec<T> {
    let mut chosen: Vec<&str> = from
        .iter()
        .copied()
        .filter(|_| !random.once_in(4))
        .collect();
    random.shuffle(&mut chosen);
    chosen.into_iter().map(|name| make(random, name)).collect()
}

fn any_place(random: &mut Random, fonso: &str) -> APlace {
    let epoch = random.below(4) as i64;
    let place = match random.below(10) {
        0..=2 => here(fonso, epoch),
        3 | 4 => on(fonso, epoch, KEYS[random.below(3)]),
        5 => elsewhere(fonso, epoch),
        6 => on_box(fonso, epoch, "box-far-away", "Workshop machine"),
        7 => unclaimed(fonso),
        8 => resting(fonso, epoch),
        _ if random.once_in(2) => archived(fonso, epoch),
        _ => other_word(fonso, epoch),
    };
    if random.once_in(3) {
        stale(place)
    } else {
        place
    }
}

fn any_run(random: &mut Random, fonso: &str) -> ARun {
    let pending_ask_count = [None, Some(0), Some(2)][random.below(3)];
    ARun {
        running: !random.once_in(3),
        pending_ask_count,
        ..running(fonso, "ses")
    }
}

fn any_question(random: &mut Random, id: &str) -> AQuestion {
    let revision = random.below(3) as i64;
    let asked_at = [None, Some(5), Some(9)][random.below(3)];
    // The same question is asked by the same Fonso on every computer.
    let fonso = FONSOS[id.len() % 3];
    AQuestion {
        revision,
        asked_at,
        stops: random.once_in(3),
        ..ask(id, fonso)
    }
}

/// Gives the computer a random new answer to one of its six parts.
fn answer(random: &mut Random, computer: AComputer, part: usize) -> AComputer {
    match part {
        0 => {
            let listed = some(random, &FONSOS, |_, fonso| fonso.to_owned());
            let listed: Vec<&str> = listed.iter().map(String::as_str).collect();
            computer.names(random.below(3) as i64, &listed)
        }
        1 => computer.runs(some(random, &FONSOS, any_run)),
        2 => computer.at(some(random, &FONSOS, any_place)),
        3 => computer.asks(some(random, &["q", "qq", "qqq", "qqqq"], any_question)),
        4 => computer.approvals(some(random, &["el_1", "el_2"], |random, id| {
            card(id, FONSOS[random.below(3)])
        })),
        _ => computer.rooms(some(random, &["r1", "r2"], |random, id| {
            room(
                id,
                random.below(4) as u64,
                [None, Some(5), Some(9)][random.below(3)],
            )
        })),
    }
}

const PARTS: usize = 6;

fn any_computers(random: &mut Random) -> Vec<AComputer> {
    let any = |key: &&str| {
        let mut computer = computer(key);
        for part in 0..PARTS {
            // The questions come after the places here, so some are read after a claim.
            if !random.once_in(8) {
                computer = answer(random, computer, part);
            }
        }
        computer.silent_since = random.once_in(3).then_some(7);
        computer.box_id = computer.box_id.filter(|_| !random.once_in(6));
        computer
    };
    KEYS.iter().map(any).collect()
}

/// A memory as it comes about: from the merge of other answers.
fn any_memory(random: &mut Random) -> Memory<Texts> {
    let earlier = Known {
        computers: any_computers(random),
    };
    Memory::from_saved(merge(&earlier, &Memory::default()).1.saved())
}

/// The computer that serves a room stays the same, so with the first of two lists it depends on who came first. That is
/// the rule and no accident. Everything else about the list has to be the same.
fn without_who_serves(mut list: Merged<Texts>) -> Merged<Texts> {
    list.rooms.sort_by(|a, b| a.room.cmp(&b.room));
    for row in &mut list.rooms {
        row.computer = ComputerKey::from("any");
        row.silent_since = None;
        row.head_seq = 0;
        row.last_activity = None;
    }
    list
}

#[test]
fn the_order_of_arrival_doesnt_matter() {
    cases("the_order_of_arrival_doesnt_matter", 400, |random| {
        let all = any_computers(random);
        let memory = any_memory(random);
        let at_once = merge(
            &Known {
                computers: all.clone(),
            },
            &memory,
        );
        for _ in 0..4 {
            let mut arrivals: Vec<(usize, usize)> = (0..all.len())
                .flat_map(|from| (0..PARTS).map(move |part| (from, part)))
                .collect();
            random.shuffle(&mut arrivals);
            let silent_and_named = all.iter().map(|computer| {
                let mut unread = AComputer::new(computer.key.clone());
                unread.box_id.clone_from(&computer.box_id);
                unread.silent_since = computer.silent_since;
                unread
            });
            let mut known = Known {
                computers: silent_and_named.collect(),
            };
            let mut result = merge(&known, &memory);
            for (from, part) in &arrivals {
                let (to, from) = (&mut known.computers[*from], &all[*from]);
                match part {
                    0 => to.directory.clone_from(&from.directory),
                    1 => to.running.clone_from(&from.running),
                    2 => to.places.clone_from(&from.places),
                    3 => to.questions.clone_from(&from.questions),
                    4 => to.approvals.clone_from(&from.approvals),
                    _ => to.rooms.clone_from(&from.rooms),
                }
                result = merge(&known, &result.1);
            }
            let (now, before) = (
                without_who_serves(result.0),
                without_who_serves(at_once.0.clone()),
            );
            assert_eq!(
                now, before,
                "arrivals as (computer, part): {arrivals:?}\nof {known:#?}\nwith {memory:?}"
            );
            assert_eq!(
                result.1.saved().holders,
                at_once.1.saved().holders,
                "{arrivals:?}\nof {known:#?}"
            );
            assert_eq!(
                result.1.saved().rests,
                at_once.1.saved().rests,
                "{arrivals:?}\nof {known:#?}"
            );
        }
    });
}

/// [`Phone`] merges each time twice and compares, and checks that the changes lead from the last list to the new one.
#[test]
fn the_same_answer_twice_changes_nothing_and_the_changes_lead_to_the_new_list() {
    cases("the_same_answer_twice_changes_nothing", 300, |random| {
        let mut phone = Phone::with_memory(any_computers(random), any_memory(random));
        for _ in 0..12 {
            let key = phone.known.computers[random.below(phone.known.computers.len())]
                .key
                .to_string();
            match random.below(20) {
                0 if phone.known.computers.len() > 1 => phone.unpairs(&key),
                1 => phone.starts_again(),
                2 => phone.hears(&key, |computer| computer.silent(8)),
                _ => {
                    let part = random.below(PARTS);
                    phone.hears(&key, |mut computer| {
                        computer.silent_since = None;
                        answer(random, computer, part)
                    })
                }
            };
        }
    });
}

/// A merge never takes a word from a computer that doesn't have the Fonso, and never loses what waits.
#[test]
fn what_is_shown_belongs_together() {
    cases("what_is_shown_belongs_together", 400, |random| {
        let known = Known {
            computers: any_computers(random),
        };
        let (list, _) = merge(&known, &any_memory(random));
        let approvals: usize = known
            .computers
            .iter()
            .flat_map(|computer| &computer.approvals)
            .map(Vec::len)
            .sum();
        assert_eq!(list.approvals.len(), approvals);
        for row in &list.questions {
            let from = known
                .computers
                .iter()
                .find(|computer| computer.key == row.computer)
                .expect("it's paired");
            let copies = &from.questions.as_ref().expect("it was read").rows;
            assert!(
                copies
                    .iter()
                    .any(|copy| copy.id == row.question && copy.revision == row.revision)
            );
        }
        for row in &list.fonsos {
            if matches!(row.location, Location::Resting(_)) {
                assert!(row.epoch.is_none() && row.run.is_none() && row.silent_since.is_none());
            }
            let holder = known
                .computers
                .iter()
                .find(|computer| place_in(&list, row.fonso.as_str()) == computer.key.as_str());
            let run = holder.and_then(|holder| {
                holder
                    .running
                    .iter()
                    .flatten()
                    .find(|run| run.fonso == row.fonso)
            });
            if holder.is_some() {
                assert_eq!(row.run.as_ref(), run, "{known:#?}");
            }
            assert_eq!(
                row.silent_since,
                holder.and_then(|holder| holder.silent_since)
            );
            assert!(row.badge.stopping <= row.badge.waiting);
        }
    });
}

#[test]
fn after_the_rest_the_same_answers_give_the_same_locations() {
    cases(
        "after_the_rest_the_same_answers_give_the_same_locations",
        200,
        |random| {
            let all: Vec<_> = KEYS[..1 + random.below(KEYS.len())]
                .iter()
                .enumerate()
                .map(|(index, key)| {
                    let mut computer = computer(key).names(index as i64, &FONSOS);
                    for part in 1..PARTS {
                        computer = answer(random, computer, part);
                    }
                    let mut places = computer.places.take().unwrap();
                    places.retain(|place| place.fonso.as_str() != "ada");
                    // A fresh answer ends the rest. The real service says "unclaimed" at zero, not "held here".
                    let epoch = random.below(4) as i64;
                    let ada = if epoch == 0 {
                        unclaimed("ada")
                    } else {
                        here("ada", epoch)
                    };
                    computer.at(places.into_iter().chain([ada]))
                })
                .collect();
            let on_rest = random.below(all.len());
            let mut resting_computers = all.clone();
            let row = resting_computers[on_rest]
                .places
                .as_mut()
                .unwrap()
                .last_mut()
                .unwrap();
            *row = resting("ada", row.epoch);
            let mut phone = Phone::new(resting_computers);
            if random.once_in(2) {
                phone.starts_again();
            }
            let mut order: Vec<_> = (0..all.len()).collect();
            random.shuffle(&mut order);
            for index in order {
                phone.hears(all[index].key.as_str(), |_| all[index].clone());
            }
            assert_eq!(
                phone.fonso("ada").location,
                fonso_in(&merged(all), "ada").location
            );
        },
    );
}

#[test]
fn applying_the_changes_gives_the_new_list() {
    cases("applying_the_changes_gives_the_new_list", 500, |random| {
        let mut any = || {
            let mut keys: Vec<u32> = (0..12).filter(|_| !random.once_in(3)).collect();
            if random.once_in(2) {
                random.shuffle(&mut keys);
            }
            keys.into_iter()
                .map(|key| Row(key, random.below(2) as u32))
                .collect::<Vec<Row>>()
        };
        let (before, after) = (any(), any());
        assert!(check_changes(&before, &after) <= before.len() + after.len());
        check_changes(&before, &before);
    });
}
