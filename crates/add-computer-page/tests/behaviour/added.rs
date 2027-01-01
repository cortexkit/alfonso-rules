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
        // After a lost answer it may be gone, and the card doesn't hide that.
        let is_open = answer == TakenBack::NoAnswer;
        assert_eq!(now.contains(&MAYBE.to_owned()), is_open);
        now.retain(|one| one != MAYBE);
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

const NOT_YET: &str = "This phone hasn’t removed it yet. You can try again.";
const MAYBE: &str = "It isn’t known yet whether it was removed. You can try again.";
const FAR_AWAY: &str = "This phone can’t reach CortexKit.";

impl Card {
    /// Lets time go by, and wakes the card each time that it wants to.
    fn wait(&mut self, ms: u64) -> Vec<Do> {
        let end = self.now + ms;
        let mut orders = Vec::new();
        while let Some(at) = self.added.wakes_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            orders.extend(self.give(Event::Woke));
        }
        self.now = end;
        orders
    }

    /// The person has pressed, and stands before the check.
    fn checking() -> (Self, u64) {
        let mut card = Self::new();
        let number = number!(card.read(Standing::Waiting), TakeBack);
        (card, number)
    }

    #[track_caller]
    fn says(&self, line: &str) {
        assert!(
            self.reads().contains(&line.to_owned()),
            "{:#?}",
            self.reads()
        );
    }
}

/// The card was closed while it was taken back, and it isn't known what became of it, or it's known that nothing did.
#[test]
fn a_card_that_was_put_away_comes_back_if_it_is_not_known_to_be_over() {
    for (answer, line) in [
        (TakenBack::NoAnswer, FAR_AWAY),
        (TakenBack::NotSent, NOT_YET),
        (TakenBack::Stopped, NOT_YET),
        (
            TakenBack::NoScreenLock,
            "This phone has no passcode, so it can’t check that it’s you. Set one up in Settings first.",
        ),
        (TakenBack::Refused(Refusal::SignedOut), "Sign in first."),
        (
            TakenBack::Refused(Refusal::Busy),
            "CortexKit can’t do that at the moment. Try again later.",
        ),
    ] {
        let (mut card, number) = Card::checking();
        card.give(Event::Closed);
        assert!(!card.added.is_shown() && !card.added.is_over());
        assert!(card.give(Event::TakenBack(number, answer)).is_empty());
        assert!(!card.added.is_over(), "{answer:?}");
        assert!(card.added.is_shown(), "{answer:?}");
        assert!(card.button(Press::NotMe).works);
        card.says(line);
        number!(card.press(Press::NotMe), ReadAdds);
    }
    // The same while the list is read.
    let mut card = Card::new();
    let number = number!(card.press(Press::NotMe), ReadAdds);
    card.press(Press::Done);
    assert!(!card.added.is_over());
    card.give(Event::Standing(number, Standing::NoAnswer));
    assert!(card.added.is_shown());
    card.says(FAR_AWAY);
}

#[test]
fn a_known_end_puts_the_card_away() {
    for (answer, orders) in [
        (TakenBack::Done, vec![Do::TakeOut { request: request() }]),
        (
            TakenBack::Joined,
            vec![Do::OpenRemoval { request: request() }],
        ),
        (TakenBack::Refused(Refusal::NoRequest), Vec::new()),
    ] {
        let (mut card, number) = Card::checking();
        card.press(Press::Done);
        assert_eq!(card.give(Event::TakenBack(number, answer)), orders);
        assert!(card.added.is_over() && !card.added.is_shown());
        assert_eq!(card.added.wakes_at(), None);
    }
}

/// It reads the list first, so a lost answer needs no second check.
#[test]
fn it_tries_again_by_itself() {
    let (mut card, number) = Card::checking();
    card.give(Event::TakenBack(number, TakenBack::NoAnswer));
    card.says(MAYBE);
    let page = card.added.page();
    for pause in [1_000, 2_000, 4_000] {
        assert_eq!(card.added.wakes_at(), Some(card.now + pause));
        let number = number!(card.wait(pause), ReadAdds);
        assert_eq!(card.added.page(), page, "nothing moves for that");
        assert!(
            card.give(Event::Standing(number, Standing::NoAnswer))
                .is_empty()
        );
    }
    let number = number!(card.give(Event::Online), ReadAdds);
    assert_eq!(
        card.give(Event::Standing(number, Standing::Gone)),
        [Do::TakeOut { request: request() }]
    );
    assert_eq!(card.reads(), REMOVED);

    // The list says that it's still there.
    let (mut card, number) = Card::checking();
    card.give(Event::TakenBack(number, TakenBack::NotSent));
    card.says(NOT_YET);
    let number = number!(card.wait(1_000), ReadAdds);
    let orders = card.give(Event::Standing(number, Standing::Waiting));
    assert!(!card.button(Press::NotMe).works);
    card.give(Event::TakenBack(number!(orders, TakeBack), TakenBack::Done));
    assert_eq!(card.reads(), REMOVED);
}

#[test]
fn a_card_that_is_closed_while_it_tries_goes_on_and_comes_back_before_a_check() {
    let (mut card, number) = Card::checking();
    card.give(Event::TakenBack(number, TakenBack::NoAnswer));
    assert_eq!(card.press(Press::Done), [Do::Close]);
    assert!(!card.added.is_over());
    for _ in 0..8 {
        let number = number!(
            {
                card.now = card.added.wakes_at().unwrap();
                card.give(Event::Woke)
            },
            ReadAdds
        );
        card.give(Event::Standing(number, Standing::NoAnswer));
        assert!(!card.added.is_shown(), "it doesn't come back for each try");
    }
    let number = number!(card.give(Event::Online), ReadAdds);
    let orders = card.give(Event::Standing(number, Standing::Waiting));
    number!(orders, TakeBack);
    assert!(card.added.is_shown(), "the check has its card");
}

#[test]
fn closing_is_the_end_only_if_nothing_may_have_gone_out() {
    for answer in [
        TakenBack::Stopped,
        TakenBack::NoScreenLock,
        TakenBack::Refused(Refusal::SignedOut),
    ] {
        let (mut card, number) = Card::checking();
        card.give(Event::TakenBack(number, answer));
        assert!(!card.added.is_over());
        assert_eq!(card.added.wakes_at(), None, "the person decides");
        assert!(card.give(Event::Online).is_empty());
        card.give(Event::Closed);
        assert!(card.added.is_over());
    }
    // The service may have stored it behind this refusal. So it's looked up, and no check comes by itself.
    let (mut card, number) = Card::checking();
    let busy = TakenBack::Refused(Refusal::Busy);
    card.give(Event::TakenBack(number, busy));
    card.says(MAYBE);
    card.give(Event::Closed);
    assert!(!card.added.is_over());
    let number = number!(card.wait(1_000), ReadAdds);
    assert!(
        card.give(Event::Standing(number, Standing::Waiting))
            .is_empty()
    );
    assert!(card.added.is_shown());
    card.says(NOT_YET);
    assert!(!card.reads().contains(&MAYBE.to_owned()));
    card.press(Press::Done);
    assert!(card.added.is_over());
}

#[test]
fn after_a_day_without_an_answer_it_says_so() {
    let (mut card, number) = Card::checking();
    card.give(Event::TakenBack(number, TakenBack::NoAnswer));
    card.give(Event::Closed);
    for _ in 0..2_000 {
        let Some(at) = card.added.wakes_at() else {
            break;
        };
        card.now = card.now.max(at);
        for order in card.give(Event::Woke) {
            if let Do::ReadAdds { number, .. } = order {
                card.give(Event::Standing(number, Standing::NoAnswer));
            }
        }
    }
    assert!(card.added.is_shown());
    assert_eq!(card.added.wakes_at(), None);
    card.says("It isn’t known whether “Test Mac” was removed. Look at the list of your computers.");
    assert!(card.button(Press::NotMe).works);
    card.press(Press::Done);
    assert!(card.added.is_over());
}
