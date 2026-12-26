//! Several signed things on one card: whether its computer takes one signature for all of them, and what the page says if not.

use phone_approval::{Event, Line, NoYes, SignedLine, State};
use serde_json::{Value, json};

use crate::signed_support::{connection, install, permission, sign_of};
use crate::support::{Phone, SECOND, START, answer_of, id, no, with};

/// The card of an automation with two permissions, with this word about its computer. `Null`: none at all.
fn two(word: &Value) -> Value {
    with(
        install(&[permission(1, START), permission(2, START)], &[]),
        |card| {
            card["signatureList"] = word.clone();
            if word.is_null() {
                card.as_object_mut().unwrap().remove("signatureList");
            }
        },
    )
}

fn reason(phone: &Phone) -> Option<NoYes> {
    phone.signed().no_yes
}

#[test]
fn without_a_true_there_is_only_the_no() {
    for word in [json!(false), Value::Null, json!("true"), json!(1)] {
        let mut phone = Phone::signs(&two(&word));
        assert_eq!(phone.signed().yes, None, "{word}");
        assert_eq!(reason(&phone), Some(NoYes::ComputerTooOld));
        // It's nothing that is wrong with the card, and all of it is there to be read.
        assert_eq!(phone.signed().only_no, []);
        assert!(phone.signed().facts.is_some());
        let (_, params) = answer_of(&phone.taps("decline")).expect("the no works");
        assert_eq!(params["choiceId"], "decline");
        assert_eq!(params.get("grantListSignature"), None);
    }
    assert_eq!(reason(&Phone::signs(&two(&json!(true)))), None);
    // One thing keeps its own form, and its card has no such word.
    for card in [
        install(&[permission(1, START)], &[]),
        install(&[], &[connection(1, true), connection(2, true)]),
    ] {
        assert_eq!(card.get("signatureList"), None);
        assert_eq!(reason(&Phone::signs(&card)), None);
    }
}

/// The word can change while the card stays the same. The yes comes and goes, and nobody is told that the request has changed.
#[test]
fn the_yes_follows_the_word() {
    let mut phone = Phone::signs(&two(&json!(false)));
    phone.hears(&two(&json!(true)));
    assert_eq!((reason(&phone), phone.page().line), (None, None));
    // A button that has just come up isn't one that the person has seen.
    assert_eq!(phone.allows(), []);
    phone.waits(SECOND);
    assert!(sign_of(&phone.allows()).is_some());
    let actions = phone.hears(&two(&Value::Null));
    assert_eq!(actions.len(), 1, "the prompt is taken back");
    assert_eq!(reason(&phone), Some(NoYes::ComputerTooOld));
    let line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
    assert_eq!(phone.page().line, line);
}

/// A card that waits for several signed things is read again whenever somebody looks. One with a single permission isn't.
#[test]
fn it_is_read_at_each_look() {
    for word in [true, false] {
        let mut phone = Phone::signs(&two(&json!(word)));
        let actions = phone.does(Event::LookAgain);
        assert_eq!(actions.len(), 1, "{word}");
        assert_eq!(phone.state(), State::Open { without: None });
        phone.reads(&two(&json!(!word)));
        assert_eq!(reason(&phone).is_none(), !word);
    }
    let mut phone = Phone::signs(&install(&[permission(1, START)], &[]));
    assert_eq!(phone.does(Event::LookAgain), []);
}

/// The card in the reply to an answer has no word about it, and that isn't a no.
#[test]
fn a_card_in_a_reply_changes_nothing_about_it() {
    let card = two(&json!(true));
    let mut phone = Phone::signs(&card);
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    phone.is_answered(number, no("elicitation_invalid_answer", Some(&card)));
    assert_eq!(phone.page().line, Some(Line::NotOffered));
    assert_eq!(reason(&phone), None);
    phone.waits(SECOND);
    assert!(sign_of(&phone.allows()).is_some());
}

/// The page was opened while an answer was on its way, and the first card that comes is the one in its reply. Nobody has said
/// anything about lists yet, so the page doesn't call the computer too old. It has the card read.
#[test]
fn a_page_that_knows_only_a_reply_has_the_card_read() {
    let card = two(&json!(true));
    let mut phone = Phone::signs(&card);
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    let reading = phone.opens(None, id(&card));
    phone.does(Event::Read(reading, phone_approval::Reading::Failed));
    let actions = phone.is_answered(number, no("elicitation_invalid_answer", Some(&card)));
    assert!(crate::support::read_of(&actions).is_some(), "{actions:?}");
    assert_eq!(reason(&phone), Some(NoYes::NotReadYet));
    phone.reads(&card);
    phone.is_ready();
    assert_eq!(reason(&phone), None);
}
