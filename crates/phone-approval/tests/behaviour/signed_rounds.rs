//! A change of settings that is filed again under the same id, because the last approval of it came to nothing.

use phone_approval::{Action, Answered, Event, Line, SignedLine, State};
use serde_json::{Value, json};

use crate::signed_support::{settings, sign_of, unverified};
use crate::support::{MINUTE, OWN, Phone, SECOND, answer_of, answered, ended, yes};

const OPEN: State = State::Open { without: None };

fn round_of(phone: &mut Phone) -> Value {
    phone.waits(SECOND);
    let (_, params) = answer_of(&phone.allows_and_signs()).expect("it goes out");
    params["expectedRound"].clone()
}

/// The only way out of an end: the same settings wait again, and they need a new yes with new bytes.
#[test]
fn a_higher_round_opens_an_ended_card_again() {
    let first = settings(0);
    let mut phone = Phone::signs(&first);
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    phone.is_answered(number, yes(&answered(&first, "approve", Some(OWN))));
    assert!(matches!(phone.state(), State::Settled(_)));
    // The same round once more is an old list.
    phone.lists(&[first]);
    assert!(matches!(phone.state(), State::Settled(_)));
    phone.hears(&unverified(1));
    let line = Line::Signed(SignedLine::NotVerified);
    assert_eq!((phone.state(), phone.page().line), (OPEN, Some(line)));
    // The session has to be told anew, too: while nothing could be signed, nobody has kept it up to date.
    phone.is_ready();
    assert_eq!(phone.allows(), [], "nobody can have read it");
    assert_eq!(round_of(&mut phone), json!(1));
}

#[test]
fn a_higher_round_leads_out_of_every_state() {
    let first = settings(0);
    let not_verified = Line::Signed(SignedLine::NotVerified);
    type Way = (&'static str, fn(&mut Phone), Line);
    let ways: [Way; 6] = [
        ("open", |_| {}, Line::Signed(SignedLine::NotVerified)),
        (
            "over",
            |phone| {
                phone.waits(11 * MINUTE);
                assert_eq!(phone.state(), State::Over);
            },
            not_verified.clone(),
        ),
        (
            "sending",
            |phone| {
                phone.allows_and_signs();
            },
            not_verified.clone(),
        ),
        (
            "unsure",
            |phone| {
                let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
                phone.does(Event::Answered(number, Answered::NotKnown(None)));
                assert_eq!(phone.state(), State::Unsure);
            },
            not_verified.clone(),
        ),
        (
            "ended elsewhere",
            |phone| {
                phone.hears(&ended(&settings(0), "withdrawn"));
            },
            not_verified,
        ),
        (
            "signing",
            |phone| {
                phone.allows_for_sure();
            },
            Line::Signed(SignedLine::ChangedMeanwhile),
        ),
    ];
    for (name, goes, line) in ways {
        let mut phone = Phone::signs(&first);
        goes(&mut phone);
        let mut next = unverified(1);
        next["expiresAtMs"] = json!(crate::support::START + 60 * MINUTE);
        let actions = phone.hears(&next);
        assert_eq!(
            (phone.state(), phone.page().line),
            (OPEN, Some(line)),
            "{name}"
        );
        let ends = actions
            .iter()
            .any(|action| matches!(action, Action::EndSign(_)));
        assert_eq!(ends, name == "signing");
        phone.is_ready();
        assert_eq!(round_of(&mut phone), json!(1), "{name}");
    }
    // Without the computer's word that something couldn't be checked, it's simply another one.
    let mut phone = Phone::signs(&first);
    phone.hears(&settings(1));
    assert_eq!(phone.page().line, Some(Line::Changed));
}

/// The page may be opened only after the computer has filed the change again, and then nothing on it has changed.
#[test]
fn a_card_that_was_filed_again_says_why_from_the_beginning() {
    let not_verified = Some(Line::Signed(SignedLine::NotVerified));
    let mut phone = Phone::signs(&unverified(1));
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, not_verified.clone())
    );
    phone.hears(&unverified(1));
    assert_eq!(
        phone.page().line,
        not_verified,
        "the next reading says the same"
    );
    assert_eq!(round_of(&mut phone), json!(1));
    assert_eq!(Phone::signs(&settings(1)).page().line, None);
}

/// A lower round than the one on the page is an old reading, whenever it was asked for.
#[test]
fn a_lower_round_is_dropped() {
    let mut phone = Phone::signs(&settings(2));
    let page = phone.page();
    phone.waits(SECOND);
    for old in [
        settings(1),
        ended(&settings(1), "expired"),
        answered(&settings(0), "approve", Some(OWN)),
    ] {
        phone.hears(&old);
        assert_eq!(phone.page(), page);
    }
}

/// The end of an answer to the last round comes when the next one is there already. It's about the last one.
#[test]
fn a_late_end_of_the_last_round() {
    let first = settings(0);
    for is_closed in [false, true] {
        let mut phone = Phone::signs(&first);
        let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
        if is_closed {
            phone.opens(None, "el_1");
            assert!(matches!(phone.state(), State::Sending { .. }));
        }
        phone.hears(&unverified(1));
        phone.is_ready();
        assert_eq!(phone.state(), OPEN, "{is_closed}");
        let page = phone.page();
        phone.is_answered(number, yes(&answered(&first, "approve", Some(OWN))));
        assert_eq!(phone.page(), page);
        phone.waits(SECOND);
        assert!(sign_of(&phone.allows()).is_some());
    }
}
