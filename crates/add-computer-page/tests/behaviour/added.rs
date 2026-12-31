//! The card on another device, and “That wasn't me: remove it”.

use add_computer_page::{
    Added, Button, Do, Event, News, Press, Refusal, Standing, TakenBack, Title,
};

use crate::app::{AT_1842, PHONE, number, read, request};

struct Card {
    added: Added,
    now: u64,
}

impl Card {
    fn new() -> Self {
        let news = News {
            request: request(),
            name: "Test Mac".into(),
            by: Some("Juniper’s iPhone".into()),
            works_at: Some(AT_1842),
        };
        Self {
            added: Added::new(PHONE, news),
            now: 9_000,
        }
    }

    fn give(&mut self, event: Event) -> Vec<Do> {
        self.added.handle(self.now, event)
    }

    fn button(&self, press: Press) -> Button {
        let page = self.added.page();
        let mut all = [page.main, page.second].into_iter().flatten();
        all.find(|button| button.press == press).unwrap()
    }

    fn press(&mut self, press: Press) -> Vec<Do> {
        let button = self.button(press);
        assert!(button.works);
        self.now += 500;
        self.give(Event::Pressed(button.key))
    }

    fn read(&mut self, standing: Standing) -> Vec<Do> {
        let number = number!(self.press(Press::NotMe), ReadAdds);
        self.give(Event::Standing(number, standing))
    }

    fn reads(&self) -> Vec<String> {
        read(&self.added.page())
    }
}

const REMOVED: [&str; 3] = [
    "“Test Mac” was removed",
    "Nothing has happened on your computers.",
    "[Done]",
];

#[test]
fn the_card_says_what_was_added_and_where() {
    let mut card = Card::new();
    assert_eq!(
        card.reads(),
        [
            "A computer was added",
            "“Test Mac” is in your account, allowed on Juniper’s iPhone.",
            "It works with your other computers from 18:42.",
            "[That wasn’t me: remove it]",
            "[Done]"
        ]
    );
    assert_eq!(card.press(Press::Done), [Do::Close]);
    assert!(card.added.is_over());
}

#[test]
fn one_that_waits_is_taken_back() {
    for state in ["waiting", "ready"] {
        let mut card = Card::new();
        let before = card.reads();
        let orders = card.read(Standing::read(Some(state)));
        assert!(!card.button(Press::NotMe).works);
        assert_eq!(card.reads().len(), before.len());
        assert_eq!(
            card.added.wakes_at(),
            None,
            "a person stands before the check"
        );
        let orders = card.give(Event::TakenBack(number!(orders, TakeBack), TakenBack::Done));
        assert_eq!(orders, [Do::TakeOut { request: request() }]);
        assert_eq!(card.reads(), REMOVED);
        card.press(Press::Done);
        assert!(card.added.is_over());
    }
}

#[test]
fn one_that_has_joined_is_removed_on_its_own_page() {
    let opens = [Do::OpenRemoval { request: request() }];
    let mut card = Card::new();
    let before = card.reads();
    assert_eq!(card.read(Standing::read(Some("joined"))), opens);
    assert_eq!(card.reads(), before);
    let orders = card.read(Standing::Waiting);
    let orders = card.give(Event::TakenBack(
        number!(orders, TakeBack),
        TakenBack::Joined,
    ));
    assert_eq!(orders, opens);
    assert_eq!(card.reads(), before);
}

#[test]
fn one_that_is_gone_already_says_so() {
    for state in ["cancelled", "expired"] {
        let mut card = Card::new();
        assert_eq!(
            card.read(Standing::read(Some(state))),
            [Do::TakeOut { request: request() }]
        );
        assert_eq!(card.reads(), REMOVED);
    }
}

/// The account's list goes back seven days. A stranger's computer that joined eight days ago isn't in it, and it's still there.
#[test]
fn one_that_is_not_listed_is_not_called_removed() {
    for state in [None, Some("a_new_state")] {
        let mut card = Card::new();
        assert!(card.read(Standing::read(state)).is_empty());
        assert_eq!(
            card.reads(),
            [
                "A computer was added",
                "It isn’t known how it stands with “Test Mac”. Look at the list of your computers.",
                "[Open the list of computers]",
                "[Done]"
            ]
        );
        assert_eq!(card.press(Press::OpenComputers), [Do::OpenComputers]);
    }
}

#[test]
fn what_leads_to_nothing_leaves_the_card_as_it_was() {
    let not_now = "CortexKit can’t do that at the moment. Try again later.";
    for (standing, line) in [
        (Standing::NoAnswer, "This phone can’t reach CortexKit."),
        (Standing::Refused(Refusal::SignedOut), "Sign in first."),
        (Standing::Refused(Refusal::Busy), not_now),
        (Standing::Refused(Refusal::Mistake), not_now),
    ] {
        let mut card = Card::new();
        assert!(card.read(standing).is_empty());
        assert!(
            card.reads().contains(&line.to_owned()),
            "{:?}",
            card.reads()
        );
        assert!(card.button(Press::NotMe).works);
    }
    for (answer, line) in [
        (
            TakenBack::NoAnswer,
            Some("This phone can’t reach CortexKit."),
        ),
        (TakenBack::Stopped, None),
        (
            TakenBack::NoScreenLock,
            Some(
                "This phone has no passcode, so it can’t check that it’s you. Set one up in Settings first.",
            ),
        ),
        (
            TakenBack::Refused(Refusal::NoKey),
            Some("This phone can’t approve anything for your account yet."),
        ),
        (
            TakenBack::Refused(Refusal::TooOften { until: None }),
            Some("Too many tries in a short time."),
        ),
    ] {
        let mut card = Card::new();
        let before = card.reads();
        let orders = card.read(Standing::Waiting);
        card.give(Event::TakenBack(number!(orders, TakeBack), answer));
        let mut now = card.reads();
        assert_eq!(card.added.page().note.is_some(), line.is_some());
        now.retain(|one| Some(one.as_str()) != line);
        assert_eq!(now, before);
        assert!(card.button(Press::NotMe).works);
    }
    let mut card = Card::new();
    number!(card.press(Press::NotMe), ReadAdds);
    card.now = card.added.wakes_at().unwrap();
    card.give(Event::Woke);
    assert!(card.button(Press::NotMe).works);
}

#[test]
fn news_of_the_end_take_the_card_away_or_end_what_is_under_way() {
    let news = || Event::RemovedElsewhere { request: request() };
    let out = Do::TakeOut { request: request() };
    let mut card = Card::new();
    assert!(
        card.give(Event::RemovedElsewhere {
            request: "another".into()
        })
        .is_empty()
    );
    assert_eq!(
        card.give(news()),
        [Do::TakeOut { request: request() }, Do::Close]
    );
    assert!(card.added.is_over());

    let mut card = Card::new();
    let orders = card.read(Standing::Waiting);
    assert_eq!(card.give(news()), [Do::TakeOut { request: request() }]);
    assert_eq!(card.reads(), REMOVED);
    assert!(
        card.give(Event::TakenBack(
            number!(orders, TakeBack),
            TakenBack::NoAnswer
        ))
        .is_empty()
    );
    assert_eq!(card.reads(), REMOVED, "that answer is old");

    // The answer got lost, and the news are the answer.
    let mut card = Card::new();
    let orders = card.read(Standing::Waiting);
    card.give(Event::TakenBack(
        number!(orders, TakeBack),
        TakenBack::NoAnswer,
    ));
    assert_eq!(card.give(news()), [out]);
    assert_eq!(card.added.page().title, Title::Removed);
}

#[test]
fn a_card_that_is_put_away_still_takes_back() {
    let mut card = Card::new();
    let orders = card.read(Standing::Waiting);
    assert_eq!(card.press(Press::Done), [Do::Close]);
    assert!(!card.added.is_over());
    let orders = card.give(Event::TakenBack(number!(orders, TakeBack), TakenBack::Done));
    assert_eq!(orders, [Do::TakeOut { request: request() }]);
    assert!(card.added.is_over());
}
