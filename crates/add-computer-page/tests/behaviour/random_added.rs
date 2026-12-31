//! Worlds for the card on another device: its row changes between the reading and the press of the check, and answers come late, twice or never.

use std::collections::BTreeSet;

use add_computer_page::{Added, Do, Event, News, Press, Refusal, Standing, TakenBack, Title};

use crate::{
    app::{COMPUTER, PHONE},
    random::Dice,
};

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
        for _ in 0..60 {
            let page = card.page();
            for button in [page.main, page.second].into_iter().flatten() {
                if !keys.contains(&button.key) {
                    keys.push(button.key);
                }
            }
            let event = match dice.below(10) {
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
                _ if dice.once_in(5) => Event::Closed,
                _ => continue,
            };
            for order in card.handle(now, event) {
                let mut answer = |make: &dyn Fn() -> Event| {
                    for _ in 0..dice.of(&[0, 1, 1, 1, 1, 2]) {
                        answers.push((now + dice.delay(), make()));
                    }
                };
                match order {
                    Do::ReadAdds { number, .. } => {
                        let state = match row {
                            Row::Waiting => "waiting",
                            Row::Joined => "joined",
                            Row::Cancelled => "cancelled",
                            Row::Expired => "expired",
                        };
                        answer(&|| {
                            Event::Standing(number, Standing::read(is_listed.then_some(state)))
                        });
                    }
                    Do::TakeBack { number, .. } => {
                        let answers_with = match (row, now % 5) {
                            (_, 0) => TakenBack::Stopped,
                            (_, 1) => TakenBack::NoAnswer,
                            (Row::Joined, _) => TakenBack::Joined,
                            (Row::Expired, _) => TakenBack::Refused(Refusal::NoRequest),
                            (Row::Waiting | Row::Cancelled, _) => TakenBack::Done,
                        };
                        // It counts, also when nobody hears the answer.
                        if row == Row::Waiting && now % 5 != 0 {
                            row = Row::Cancelled;
                        }
                        answer(&|| Event::TakenBack(number, answers_with));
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
    }
    println!("{worlds} worlds of the card: {reached:?}");
    assert_eq!(reached.len(), 2);
}
