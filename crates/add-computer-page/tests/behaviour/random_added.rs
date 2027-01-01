//! Worlds for the card on another device: its row changes between the reading and the press of the check, and answers come late, twice or never.
//! The person closes it at any moment.
//!
//! What they promise: after the press only a known end puts the card away, or the person who closes it when nothing is tried any more and nothing
//! may have gone out. A card that is hidden is still at work, and no check comes without its card.

use std::collections::BTreeSet;

use add_computer_page::{Added, Do, Event, News, Press, Refusal, Standing, TakenBack, Title};

use crate::{
    app::{COMPUTER, PHONE},
    random::Dice,
};

const DAY: u64 = 86_400_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Row {
    Waiting,
    Joined,
    Cancelled,
    Expired,
}

#[test]
fn a_card_opens_and_says_only_what_the_service_has_said() {
    let worlds: u64 = std::env::var("WORLDS")
        .ok()
        .map_or(10_000, |text| text.parse().unwrap());
    let mut reached = BTreeSet::new();
    for world in 0..worlds {
        let mut dice = Dice::new(world);
        let mut row = Row::Waiting;
        let mut is_listed = true;
        let news = News {
            request: "one".into(),
            name: "Test Mac".into(),
            by: None,
            works_at: None,
        };
        let mut card = Added::new(if dice.once_in(2) { PHONE } else { COMPUTER }, news);
        let mut now = 0;
        let mut answers: Vec<(u64, Event)> = Vec::new();
        let mut keys = Vec::new();
        let mut was_joined = false;
        // When the person pressed, as long as nothing has ended that, and whether something may have gone out without an answer.
        let mut pressed: Option<u64> = None;
        let mut may_be_removed = false;
        let mut checks: Option<u64> = None;
        for step in 0..3_000 {
            // In the end nobody presses any more, and everything is answered.
            let is_end = step >= 60;
            if is_end && answers.is_empty() && card.wakes_at().is_none() {
                break;
            }
            let page = card.page();
            for button in [page.main, page.second].into_iter().flatten() {
                if !keys.contains(&button.key) {
                    keys.push(button.key);
                }
            }
            let event = match dice.below(12) {
                _ if is_end && answers.is_empty() => {
                    now = now.max(card.wakes_at().unwrap());
                    Event::Woke
                }
                _ if is_end => {
                    now = now.max(answers[0].0);
                    answers.remove(0).1
                }
                0..=3 => {
                    if answers.is_empty() {
                        continue;
                    }
                    let which = usize::try_from(dice.below(answers.len() as u64)).unwrap();
                    if answers[which].0 > now {
                        now = answers[which].0;
                    }
                    answers.swap_remove(which).1
                }
                4..=6 => match page.main {
                    Some(main) if !dice.once_in(6) && main.press != Press::Done => {
                        Event::Pressed(main.key)
                    }
                    _ => Event::Pressed(dice.of(&keys)),
                },
                7 => {
                    now += dice.delay();
                    Event::Woke
                }
                8 => {
                    // Joining and ending are for good.
                    if row == Row::Waiting {
                        row = dice.of(&[Row::Waiting, Row::Joined, Row::Cancelled, Row::Expired]);
                        was_joined |= row == Row::Joined;
                    }
                    is_listed &= !dice.once_in(6);
                    if row != Row::Cancelled {
                        continue;
                    }
                    Event::RemovedElsewhere {
                        request: "one".into(),
                    }
                }
                9 if dice.once_in(3) => Event::Online,
                10 if card.wakes_at().is_some() => {
                    now = now.max(card.wakes_at().unwrap());
                    Event::Woke
                }
                _ if dice.once_in(3) => Event::Closed,
                _ => continue,
            };
            let (event, mut ends) = match event {
                Event::Standing(number, standing) => {
                    let ends = matches!(
                        standing,
                        Standing::Gone | Standing::Joined | Standing::NotListed
                    );
                    // The list says that it's still there, so nothing has arrived.
                    may_be_removed &= standing != Standing::Waiting;
                    (Event::Standing(number, standing), ends)
                }
                Event::TakenBack(number, answer) => {
                    if checks == Some(number) {
                        checks = None;
                        may_be_removed = matches!(
                            answer,
                            TakenBack::NoAnswer | TakenBack::Refused(Refusal::Busy)
                        );
                    }
                    let ends = matches!(
                        answer,
                        TakenBack::Done
                            | TakenBack::Joined
                            | TakenBack::Refused(Refusal::NoRequest)
                    );
                    (Event::TakenBack(number, answer), ends)
                }
                event => {
                    let ends = matches!(event, Event::RemovedElsewhere { .. });
                    (event, ends)
                }
            };
            // The person closes a card that only waits for them.
            let is_idle = card.wakes_at().is_none() && checks.is_none();
            let is_day_over = pressed.is_some_and(|at| now >= at + DAY);
            ends |= matches!(event, Event::Closed | Event::Pressed(_))
                && is_idle
                && (!may_be_removed || is_day_over);
            let was_shown = card.is_shown();
            let orders = card.handle(now, event);
            if card.is_over() {
                assert!(
                    pressed.is_none() || ends,
                    "world {world}: a press is forgotten"
                );
                pressed = None;
            } else if !card.is_shown() {
                assert!(
                    card.wakes_at().is_some()
                        || checks.is_some()
                        || orders
                            .iter()
                            .any(|order| matches!(order, Do::TakeBack { .. })),
                    "world {world}: it's hidden, and nothing goes on"
                );
                reached.insert("hidden");
            } else if !was_shown {
                reached.insert("came back");
            }
            if matches!(card.page().title, Title::Removed) || (ends && card.wakes_at().is_none()) {
                (pressed, may_be_removed) = (None, false);
            }
            for order in orders {
                match order {
                    Do::ReadAdds { number, .. } => {
                        pressed.get_or_insert(now);
                        let state = match row {
                            Row::Waiting => "waiting",
                            Row::Joined => "joined",
                            Row::Cancelled => "cancelled",
                            Row::Expired => "expired",
                        };
                        let standing = if dice.once_in(4) {
                            dice.of(&[
                                Standing::NoAnswer,
                                Standing::NoAnswer,
                                Standing::Refused(Refusal::Busy),
                                Standing::Refused(Refusal::SignedOut),
                            ])
                        } else {
                            Standing::read(is_listed.then_some(state))
                        };
                        for _ in 0..dice.of(&[0, 1, 1, 1, 1, 2]) {
                            answers.push((now + dice.delay(), Event::Standing(number, standing)));
                        }
                    }
                    Do::TakeBack { number, .. } => {
                        assert!(card.is_shown(), "world {world}: a check without its card");
                        checks = Some(number);
                        // The list has just said that it's still there.
                        may_be_removed = false;
                        let not_sent = [
                            TakenBack::Stopped,
                            TakenBack::NoScreenLock,
                            TakenBack::NotSent,
                            TakenBack::NotSent,
                            TakenBack::Refused(Refusal::TooOften { until: None }),
                        ];
                        let answers_with = match (row, dice.below(5)) {
                            (_, 0 | 1) => dice.of(&not_sent),
                            (_, 2) => {
                                dice.of(&[TakenBack::NoAnswer, TakenBack::Refused(Refusal::Busy)])
                            }
                            (Row::Joined, _) => TakenBack::Joined,
                            (Row::Expired, _) => TakenBack::Refused(Refusal::NoRequest),
                            (Row::Waiting | Row::Cancelled, _) => TakenBack::Done,
                        };
                        // It counts, also when nobody hears the answer. But sometimes it was lost before it arrived.
                        let is_sent = !not_sent.contains(&answers_with);
                        let is_lost = answers_with == TakenBack::NoAnswer && dice.once_in(2);
                        if row == Row::Waiting && is_sent && !is_lost {
                            row = Row::Cancelled;
                        }
                        // Somebody stands before the check, and sooner or later the app says what came of it.
                        answers.push((now + dice.delay(), Event::TakenBack(number, answers_with)));
                    }
                    Do::OpenRemoval { .. } => {
                        assert!(was_joined, "world {world}: it hasn't joined");
                        reached.insert("opened");
                    }
                    Do::TakeOut { .. } => {
                        assert!(
                            matches!(row, Row::Cancelled | Row::Expired),
                            "world {world}"
                        );
                    }
                    Do::Close | Do::OpenComputers => {}
                    other => panic!("world {world}: {other:?}"),
                }
            }
            if card.page().title == Title::Removed {
                assert!(
                    matches!(row, Row::Cancelled | Row::Expired),
                    "world {world}: not removed"
                );
                reached.insert("removed");
            }
        }
        assert!(
            card.is_over() || card.is_shown(),
            "world {world}: it ends without a card"
        );
    }
    println!("{worlds} worlds of the card: {reached:?}");
    for what in ["opened", "removed", "hidden", "came back"] {
        assert!(reached.contains(what), "no world has {what:?}");
    }
}
