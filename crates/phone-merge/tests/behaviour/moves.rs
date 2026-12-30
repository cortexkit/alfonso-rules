//! One move of a Fonso with an open question, with the answers in every order that can happen, and with a computer that
//! falls silent before each of them.

use crate::support::*;

type Answer = fn(AComputer) -> AComputer;

fn has_claimed(computer: &AComputer) -> bool {
    let mut places = computer.places.iter().flatten();
    places.any(|place| place.epoch == 3 && place.status == phone_merge::PlaceStatus::HeldHere)
}

/// What the two computers say in the course of the move from `old` to `new`. The question has gone over with the claim,
/// so `new` lists it only in a list that was read after that.
const ANSWERS: [(&str, Answer); 5] = [
    ("old", |old| old.at([on("ada", 3, "new")])),
    ("new", |new| new.at([here("ada", 3)])),
    ("new", |new| {
        new.runs([ARun {
            pending_ask_count: Some(1),
            ..running("ada", "ses_new")
        }])
    }),
    ("old", |old| old.asks([])),
    ("new", |new| {
        if has_claimed(&new) {
            new.asks([ask("q", "ada")])
        } else {
            new.asks([])
        }
    }),
];

fn before_the_move() -> Phone {
    Phone::new([
        computer("old")
            .names(1, &["ada"])
            .runs([ARun {
                pending_ask_count: Some(1),
                ..running("ada", "ses_old")
            }])
            .at([here("ada", 2)])
            .asks([ask("q", "ada")])
            .approvals([]),
        computer("new")
            .names(1, &["ada"])
            .runs([])
            .at([on("ada", 2, "old")])
            .asks([])
            .approvals([]),
    ])
}

fn permutations(items: &[usize]) -> Vec<Vec<usize>> {
    if items.is_empty() {
        return vec![vec![]];
    }
    let mut all = Vec::new();
    for (index, first) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(index);
        all.extend(permutations(&rest).into_iter().map(|mut order| {
            order.insert(0, *first);
            order
        }));
    }
    all
}

/// The place of a Fonso doesn't go by a word that its computer isn't sure of, so the questions of a silent one don't either.
#[test]
fn an_unsure_word_takes_no_question_of_a_silent_computer_away() {
    for is_sure in [true, false] {
        let mut phone = before_the_move();
        phone.hears("old", |old| old.silent(100));
        let claim = here("ada", 3);
        let claim = if is_sure { claim } else { stale(claim) };
        phone.hears("new", |new| new.at([claim]).asks([]));
        let expected: (&str, &[&str]) = if is_sure {
            ("new", &[])
        } else {
            ("old", &["q"])
        };
        assert_eq!((&*phone.place("ada"), &*phone.questions()), expected);
    }
}

/// A computer that has just started isn't sure yet what it has, and delivers its questions all the same, once. That list has to do when
/// the word is sure, or the app would say "at least" about the Fonso until something changes.
#[test]
fn a_list_from_the_first_moments_after_a_start_counts_later() {
    let studio = || {
        computer("studio")
            .names(1, &["ada"])
            .runs([running("ada", "ses")])
            .approvals([])
    };
    let mut phone = Phone::new([studio()]);
    phone.hears("studio", |its| {
        its.at([stale(here("ada", 3))]).asks([ask("q", "ada")])
    });
    phone.hears("studio", |its| its.at([here("ada", 3)]));
    assert_eq!(
        (phone.badge("ada").waiting, phone.badge("ada").exact),
        (1, true)
    );

    // It's known to have had her, so its first word after the next start is enough.
    phone.hears("studio", |its| its.at([stale(here("ada", 3))]).asks([]));
    assert_eq!(
        (phone.badge("ada").waiting, phone.badge("ada").exact),
        (0, true)
    );
}

/// The same between two computers: once the new one is sure, what it delivered before takes the question of the silent one away.
#[test]
fn a_word_that_becomes_sure_takes_the_question_away() {
    let mut phone = before_the_move();
    phone.hears("old", |old| old.silent(100));
    phone.hears("new", |new| new.at([stale(here("ada", 3))]).asks([]));
    assert_eq!(
        (&*phone.place("ada"), &*phone.questions()),
        ("old", &["q"][..])
    );
    phone.hears("new", |new| new.at([here("ada", 3)]));
    assert_eq!((&*phone.place("ada"), phone.questions().len()), ("new", 0));
}

#[test]
fn a_silent_computer_at_every_point_of_a_move() {
    let mut runs = 0;
    for order in permutations(&[0, 1, 2, 3, 4]) {
        // Before anybody says that the Fonso has moved, a question that goes from the list counts as answered. So the
        // old computer's empty list comes after one of the two answers about the place.
        let at = |answer: usize| {
            order
                .iter()
                .position(|other| *other == answer)
                .expect("each is in there")
        };
        if at(3) < at(0).min(at(1)) {
            continue;
        }
        for silent in ["nobody", "old", "new"] {
            for from in 0..=order.len() {
                // A lost answer about the place is the same case as above.
                let lost = |answer: usize| ANSWERS[answer].0 == silent && at(answer) >= from;
                let told = (0..2).filter(|answer| !lost(*answer)).map(at).min();
                if !lost(3) && told.is_none_or(|told| told > at(3)) {
                    continue;
                }
                move_with(&order, silent, from);
                runs += 1;
            }
        }
    }
    assert!(runs > 1_000, "only {runs} cases were run");
}

fn move_with(order: &[usize], silent: &str, from: usize) {
    let case = format!("answers in the order {order:?}, {silent} silent from {from}");
    let mut phone = before_the_move();
    let mut has_moved = false;
    for step in 0..=order.len() {
        if step == from && silent != "nobody" {
            phone.hears(silent, |computer| computer.silent(100));
        }
        if let Some(answer) = order.get(step)
            && let (key, answer) = ANSWERS[*answer]
            && !(key == silent && step >= from)
        {
            phone.hears(key, answer);
        }
        let place = phone.place("ada");
        assert!(
            place == "new" || (place == "old" && !has_moved),
            "{case}: at step {step} the Fonso is at {place}"
        );
        has_moved = place == "new";
        assert_eq!(
            phone.questions(),
            ["q"],
            "{case}: the open question went at step {step}"
        );
        assert_eq!(
            phone.badge("ada").waiting,
            1,
            "{case}: the badge blinked at step {step}"
        );
        assert!(!phone.list.bell.nothing_waits);
    }

    if silent != "new" {
        // The question is answered on the new computer. Then it's gone, whatever a silent old one still lists.
        phone.hears("new", |new| new.asks([ask("q", "ada")]));
        assert_eq!(phone.question("q").computer, "new".into(), "{case}");
        phone.hears("new", |new| new.asks([]));
        assert!(
            phone.questions().is_empty(),
            "{case}: the answered question stayed"
        );
        assert_eq!(phone.badge("ada").waiting, 0, "{case}");
        phone.hears("new", |new| new.silent(200));
        assert!(
            phone.questions().is_empty(),
            "{case}: the answered question came back"
        );
    }
}
