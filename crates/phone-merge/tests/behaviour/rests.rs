use phone_merge::{Location, Memory, SavedHolder, SavedMemory, SavedRest};

use crate::support::*;

const KEYS: [&str; 3] = ["first", "second", "third"];

fn orders(count: usize) -> impl Iterator<Item = Vec<usize>> {
    let orders: &[&[usize]] = match count {
        1 => &[&[0]],
        2 => &[&[0, 1], &[1, 0]],
        3 => &[
            &[0, 1, 2],
            &[0, 2, 1],
            &[1, 0, 2],
            &[1, 2, 0],
            &[2, 0, 1],
            &[2, 1, 0],
        ],
        _ => unreachable!("these cases use one to three paired computers"),
    };
    orders.iter().map(|order| order.to_vec())
}

fn named(key: &str) -> AComputer {
    computer(key).names(1, &["ada"])
}

fn rest_on(key: &str) -> Location {
    Location::Resting(key.into())
}

fn on_key(key: &str) -> Location {
    Location::On(key.into())
}

/// Checks both pairing and arrival permutations; the latter also exercises the memory between answers.
fn in_every_order(answers: &[APlace], expected: Location) {
    for paired in orders(answers.len()) {
        for arrivals in orders(answers.len()) {
            let mut phone = Phone::new(paired.iter().map(|&index| named(KEYS[index])));
            for index in &arrivals {
                phone.hears(KEYS[*index], |computer| {
                    computer.at([answers[*index].clone()])
                });
            }
            assert_eq!(
                phone.fonso("ada").location,
                expected,
                "paired {paired:?}, arrived {arrivals:?}"
            );
            if matches!(expected, Location::Resting(_)) {
                assert_eq!(phone.fonso("ada").epoch, None);
                assert!(phone.fonso("ada").run.is_none());
                assert!(phone.fonso("ada").silent_since.is_none());
            }
        }
    }
}

#[test]
fn a_sure_rest_at_a_move_epoch_locates_the_fonso() {
    in_every_order(&[resting("ada", 3)], rest_on("first"));
}

#[test]
fn a_sure_rest_at_zero_locates_the_fonso() {
    in_every_order(&[resting("ada", 0)], rest_on("first"));
}

#[test]
fn an_empty_reason_does_not_make_an_elsewhere_answer_a_rest() {
    in_every_order(
        &[APlace {
            rests: Some(String::new()),
            ..resting("ada", 3)
        }],
        Location::Elsewhere {
            name: None,
            not_paired: false,
        },
    );
}

#[test]
fn a_sure_later_move_beats_a_rest() {
    in_every_order(&[resting("ada", 1), here("ada", 2)], on_key("second"));
    in_every_order(
        &[resting("ada", 1), here("ada", 2), on("ada", 2, "second")],
        on_key("second"),
    );
}

#[test]
fn a_sure_here_beats_a_rest_at_the_same_epoch() {
    in_every_order(&[resting("ada", 3), here("ada", 3)], on_key("second"));
    in_every_order(
        &[resting("ada", 3), here("ada", 3), on("ada", 3, "first")],
        on_key("second"),
    );
    in_every_order(
        &[resting("ada", 3), here("ada", 3), resting("ada", 3)],
        on_key("second"),
    );
}

#[test]
fn a_peer_repeating_where_the_fonso_is_does_not_end_its_rest() {
    in_every_order(
        &[resting("ada", 3), on("ada", 3, "first")],
        rest_on("first"),
    );
    in_every_order(
        &[
            resting("ada", 3),
            on("ada", 3, "first"),
            on("ada", 3, "first"),
        ],
        rest_on("first"),
    );
}

#[test]
fn unclaimed_answers_from_peers_do_not_end_a_rest_at_zero() {
    in_every_order(&[resting("ada", 0), unclaimed("ada")], rest_on("first"));
    in_every_order(
        &[resting("ada", 0), unclaimed("ada"), unclaimed("ada")],
        rest_on("first"),
    );
}

#[test]
fn the_later_of_two_rests_wins() {
    in_every_order(&[resting("ada", 3), resting("ada", 4)], rest_on("second"));
    in_every_order(
        &[resting("ada", 3), resting("ada", 4), on("ada", 4, "second")],
        rest_on("second"),
    );
}

#[test]
fn two_rests_at_the_same_epoch_disagree() {
    in_every_order(&[resting("ada", 3), resting("ada", 3)], Location::Unknown);
    in_every_order(
        &[resting("ada", 3), resting("ada", 3), on("ada", 3, "first")],
        Location::Unknown,
    );
}

#[test]
fn independent_contradictions_still_disagree() {
    in_every_order(&[resting("ada", 3), archived("ada", 3)], Location::Unknown);
    in_every_order(
        &[resting("ada", 3), here("ada", 3), here("ada", 3)],
        Location::Unknown,
    );
}

#[test]
fn an_unsure_rest_needs_a_prior_claim_at_its_epoch_or_earlier() {
    in_every_order(&[stale(resting("ada", 3))], Location::Unknown);
    in_every_order(
        &[stale(resting("ada", 0)), unclaimed("ada")],
        Location::Unknown,
    );
    in_every_order(
        &[stale(resting("ada", 3)), on("ada", 3, "first")],
        rest_on("first"),
    );
    let confirmed = Phone::new([named("first").at([here("ada", 3)])]).memory;
    for (epoch, expected) in [
        (2, Location::Unknown),
        (3, rest_on("first")),
        (4, rest_on("first")),
    ] {
        let phone = Phone::with_memory(
            [named("first").at([stale(resting("ada", epoch))])],
            confirmed.clone(),
        );
        assert_eq!(phone.fonso("ada").location, expected);
    }
}

#[test]
fn a_remembered_rest_does_not_turn_into_a_holder_during_silence_or_startup() {
    for epoch in [0, 3] {
        let phone = Phone::new([named("first").at([resting("ada", epoch)])]);
        let saved = phone.memory.saved();
        assert!(saved.holders.is_empty());
        assert_eq!(
            saved.rests,
            [SavedRest {
                fonso: "ada".into(),
                computer: "first".into(),
                epoch
            }]
        );
        let restored = Memory::from_saved(saved.clone());
        assert_eq!(restored.saved(), saved);
        for memory in [phone.memory, restored] {
            let mut phone = Phone::with_memory(
                [named("first").runs([running("ada", "old run")]).silent(5)],
                memory,
            );
            assert_eq!(phone.fonso("ada").location, rest_on("first"));
            assert!(phone.fonso("ada").run.is_none());
            for answer in [
                stale(unclaimed("ada")),
                stale(here("ada", epoch)),
                stale(resting("ada", epoch)),
            ] {
                phone.hears("first", |computer| computer.at([answer]));
                assert_eq!(phone.fonso("ada").location, rest_on("first"));
                assert!(phone.fonso("ada").epoch.is_none());
            }
        }
    }
}

#[test]
fn a_sure_here_from_the_resting_computer_ends_the_rest_at_the_same_epoch() {
    let restored = Phone::new([named("first").at([resting("ada", 3)])]).memory;
    for memory in [restored.clone(), Memory::from_saved(restored.saved())] {
        let peer = named("second").at([on("ada", 3, "first")]);
        let mut phone = Phone::with_memory([named("first"), peer], memory);
        assert_eq!(phone.fonso("ada").location, rest_on("first"));
        phone.hears("first", |computer| {
            computer
                .at([here("ada", 3)])
                .runs([running("ada", "resumed")])
        });
        assert_eq!(phone.fonso("ada").location, on_key("first"));
        assert_eq!(phone.fonso("ada").epoch, Some(3));
        assert_eq!(session_in(&phone.list, "ada"), Some("resumed"));
        assert!(phone.memory.saved().rests.is_empty());
    }
}

#[test]
fn an_older_save_cannot_override_a_new_rest_or_prevent_resumption() {
    let old = SavedMemory {
        holders: vec![SavedHolder {
            fonso: "ada".into(),
            computer: "first".into(),
            epoch: 5,
        }],
        ..SavedMemory::default()
    };
    let mut phone = Phone::with_memory(
        [named("first").at([resting("ada", 3)]), named("second")],
        Memory::from_saved(old.clone()),
    );
    assert_eq!(phone.fonso("ada").location, rest_on("first"));
    assert!(phone.memory.saved().holders.is_empty());
    phone.hears("first", |computer| computer.at([here("ada", 3)]));
    assert_eq!(phone.fonso("ada").location, on_key("first"));
    let after_rest = Phone::with_memory(
        [named("first").at([here("ada", 3)]), named("second")],
        Memory::from_saved(old),
    );
    assert_eq!(after_rest.fonso("ada").location, on_key("first"));
    assert_eq!(after_rest.fonso("ada").epoch, Some(3));
}

#[test]
fn a_sure_unclaimed_from_the_resting_computer_returns_to_the_unclaimed_rules() {
    let first = named("first").runs([stopped("ada")]);
    let second = named("second").at([unclaimed("ada")]).runs([]);
    let fresh = first.clone().at([unclaimed("ada")]);
    assert_eq!(
        merged([fresh.clone(), second.clone()]).fonsos[0].location,
        Location::NotRunning
    );
    let mut phone = Phone::new([first.at([resting("ada", 0)]), second]);
    phone.starts_again().hears("first", |_| fresh);
    assert_eq!(phone.fonso("ada").location, Location::NotRunning);
    assert!(phone.memory.saved().rests.is_empty());
}

#[test]
fn a_later_move_back_to_the_resting_computer_can_confirm_its_unsure_here() {
    let memory = Phone::new([named("first").at([resting("ada", 1)])]).memory;
    let answers = [stale(here("ada", 3)), on("ada", 2, "first")];
    for arrivals in orders(answers.len()) {
        let mut phone = Phone::with_memory(KEYS[..2].iter().map(|key| named(key)), memory.clone());
        for index in arrivals {
            phone.hears(KEYS[index], |computer| {
                computer.at([answers[index].clone()])
            });
        }
        assert_eq!(phone.fonso("ada").location, on_key("first"));
        assert_eq!(phone.fonso("ada").epoch, Some(3));
    }
}

#[test]
fn unpairing_a_resting_computer_drops_its_rest_and_the_moves_before_it() {
    let mut phone = Phone::new([
        named("first").at([here("ada", 2)]),
        named("second").at([resting("ada", 3)]),
        named("third").at([unclaimed("ada")]),
    ]);
    phone.hears("first", |mut computer| {
        computer.places = None;
        computer
    });
    assert_eq!(phone.fonso("ada").location, rest_on("second"));
    phone.unpairs("second");
    assert_eq!(phone.fonso("ada").location, Location::Unknown);
    assert!(phone.memory.saved().holders.is_empty() && phone.memory.saved().rests.is_empty());
}

#[test]
fn resting_keeps_the_same_bell_dock_and_room_rules_as_elsewhere() {
    let lists = |place| {
        merged([named("first")
            .at([place])
            .runs([running("ada", "old run")])
            .asks([ask("question on the computer", "ada")])
            .approvals([card("el_local", "ada")])
            .rooms([room("shared", 1, None)])
            .silent(5)])
    };
    let (rest, away) = (lists(resting("ada", 3)), lists(elsewhere("ada", 3)));
    assert_eq!(rest.fonsos[0].location, rest_on("first"));
    assert_eq!(rest.fonsos[0].badge, away.fonsos[0].badge);
    assert_eq!(rest.questions, away.questions);
    assert_eq!(rest.approvals, away.approvals);
    assert_eq!(rest.questions_may_be_missing, away.questions_may_be_missing);
    assert_eq!(rest.bell, away.bell);
    assert_eq!(rest.dock_view(|_| true), away.dock_view(|_| true));
    assert_eq!(rest.rooms, away.rooms);
    assert!(rest.fonsos[0].epoch.is_none() && rest.fonsos[0].run.is_none());
}
