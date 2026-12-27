//! What a tap does, and which taps do nothing.

use phone_approval::{Action, End, Event, Line, OnlyDecline, State, Tap, Version};
use serde_json::json;

use crate::support::{MINUTE, Phone, SECOND, START, answer_of, card, choosing, dangerous, with};

const OPEN: State = State::Open { without: None };

#[test]
fn one_tap_sends_once() {
    let mut phone = Phone::with(&card());
    let (number, params) = answer_of(&phone.taps("allow")).expect("it goes out");
    let expected = json!({
        "elicitationId": "el_1",
        "choiceId": "allow",
        "clientFeatures": phone_approval::CLIENT_FEATURES,
    });
    assert_eq!(params, expected);
    let sending = State::Sending {
        option: "allow".to_owned(),
    };
    assert_eq!(phone.state(), sending);
    // The buttons stand still, and none of them does anything.
    assert_eq!(phone.offered(), ["allow", "deny"]);
    phone.waits(5 * SECOND);
    assert_eq!(phone.taps("allow"), []);
    assert_eq!(phone.taps("deny"), []);
    let _ = number;
}

#[test]
fn an_answer_waits_30_seconds_and_never_longer_than_the_card() {
    let until = |actions: &[Action]| match actions {
        [Action::Answer { until, .. }] => *until,
        other => panic!("it goes out: {other:?}"),
    };
    let mut phone = Phone::with(&card());
    let now = phone.now.steady;
    assert_eq!(until(&phone.taps("allow")), now + 30 * SECOND);

    let mut phone = Phone::with(&with(card(), |card| {
        card["expiresAtMs"] = json!(START + 11 * SECOND);
    }));
    let End::At(end) = phone.page().end else {
        panic!("it ends");
    };
    assert_eq!(until(&phone.taps("allow")), end);
}

#[test]
fn a_tap_that_comes_too_early_does_nothing() {
    let mut phone = Phone::new();
    phone.opens(Some(&card()), "el_1");
    assert_eq!(phone.state(), OPEN);
    phone.waits(699);
    assert_eq!(phone.taps("allow"), []);
    phone.waits(1);
    assert!(answer_of(&phone.taps("allow")).is_some());
}

#[test]
fn a_tap_on_an_older_page_does_nothing() {
    let mut phone = Phone::with(&card());
    let old = phone.page();
    phone.hears(&with(card(), |card| {
        card["prompt"] = json!("Something else")
    }));
    phone.waits(SECOND);
    let tap = |version, choices| {
        Event::Tap(Tap {
            version,
            choices,
            option: "allow".to_owned(),
        })
    };
    assert_eq!(phone.does(tap(old.version, old.choices)), []);
    assert_eq!(phone.does(tap(Version(0), old.choices)), []);
    let new = phone.page();
    assert_eq!(new.line, Some(Line::Changed));
    assert!(answer_of(&phone.does(tap(new.version, new.choices))).is_some());
}

/// The page of a card is closed and another one opened under the finger. Both cards are called the same.
#[test]
fn a_tap_never_reaches_another_card() {
    let mut phone = Phone::with(&card());
    let old = phone.page();
    phone.does(Event::Close);
    phone.opens(Some(&card()), "el_1");
    phone.waits(SECOND);
    let tap = Tap {
        version: old.version,
        choices: old.choices,
        option: "allow".to_owned(),
    };
    assert_eq!(phone.does(Event::Tap(tap)), []);
    assert_eq!(phone.state(), OPEN);
}

#[test]
fn a_dangerous_option_takes_two_taps() {
    let mut phone = Phone::with(&dangerous());
    let first = phone.page().version;
    assert_eq!(phone.taps("all"), []);
    assert!(phone.offer("all").is_armed);
    assert!(phone.page().version > first, "the button is a new one");
    // Two quick taps are never a yes.
    phone.waits(500);
    assert_eq!(phone.taps("all"), []);
    assert!(phone.offer("all").is_armed);
    phone.waits(200);
    let (_, params) = answer_of(&phone.taps("all")).expect("it goes out");
    assert_eq!(params["choiceId"], "all");
}

#[test]
fn the_first_of_two_taps_is_forgotten() {
    // After ten seconds.
    let mut phone = Phone::with(&dangerous());
    phone.taps("all");
    phone.waits(9_999);
    assert!(phone.offer("all").is_armed);
    phone.waits(1);
    assert!(!phone.offer("all").is_armed);
    phone.waits(SECOND);
    assert_eq!(phone.taps("all"), []);

    // By a change of the card.
    phone.waits(SECOND);
    let changed = with(dangerous(), |card| card["prompt"] = json!("Something else"));
    phone.hears(&changed);
    assert!(!phone.offer("all").is_armed);

    // By another option.
    let two = with(dangerous(), |card| {
        let more =
            json!({"id": "more", "label": "Everything", "effect": "grant", "group": "danger"});
        card["options"].as_array_mut().unwrap().push(more);
    });
    let mut phone = Phone::with(&two);
    phone.taps("all");
    phone.waits(SECOND);
    assert_eq!(phone.taps("more"), []);
    assert!(!phone.offer("all").is_armed);
    assert!(phone.offer("more").is_armed);

    // By folding them away.
    phone.waits(SECOND);
    assert_eq!(phone.does(Event::Folded), []);
    assert!(!phone.offer("more").is_armed);
    phone.waits(SECOND);
    assert_eq!(phone.taps("more"), []);
}

/// Even when the machine isn't woken in time, a first tap of long ago isn't one.
#[test]
fn an_old_first_tap_does_not_count_after_a_sleep() {
    let mut phone = Phone::with(&dangerous());
    phone.taps("all");
    phone.passes(MINUTE);
    assert_eq!(phone.taps("all"), []);
}

#[test]
fn a_group_that_is_not_known_counts_as_dangerous() {
    let mut phone = Phone::with(&with(dangerous(), |card| {
        card["options"][2]["group"] = json!("someday");
    }));
    assert!(phone.offer("all").is_dangerous);
    assert_eq!(phone.taps("all"), []);
    assert_eq!(phone.approval.unknown(), ["group.someday"]);

    let phone = Phone::with(&with(dangerous(), |card| {
        card["options"][2]["group"] = json!(7)
    }));
    assert_eq!(phone.offered(), ["allow", "deny"]);
    assert_eq!(phone.page().only_decline, None);
}

#[test]
fn choices_have_to_be_complete() {
    let mut phone = Phone::with(&choosing());
    let page = phone.page();
    assert!(
        page.sections
            .iter()
            .all(|section| section.chosen.is_empty())
    );
    assert_eq!(phone.taps("allow"), []);
    assert_eq!(phone.state(), OPEN);

    phone.picks("calendars", "b", true);
    assert_eq!(phone.page().version, page.version, "nothing has moved");
    assert!(phone.offer("allow").is_ready);
    phone.picks("calendars", "a", true);
    // There's no room for a third one, and a thing or a section that isn't there changes nothing.
    phone.picks("calendars", "c", true);
    phone.picks("calendars", "nothing", true);
    phone.picks("nothing", "a", true);
    // Where only one can be chosen, the new one takes the place of the old one.
    phone.picks("chats", "x", true);
    phone.picks("chats", "y", true);

    // The person saw a page without the last choice.
    let old = Tap {
        version: page.version,
        choices: page.choices,
        option: "allow".to_owned(),
    };
    assert_eq!(phone.does(Event::Tap(old)), []);
    let (_, params) = answer_of(&phone.taps("allow")).expect("it goes out");
    assert_eq!(
        params["selections"],
        json!({"calendars": ["a", "b"], "chats": ["y"]})
    );
    assert_eq!(params["picksDigest"], "digest one");
}

/// The service refuses a no with choices.
#[test]
fn a_no_carries_no_choices_and_needs_nothing() {
    let mut phone = Phone::with(&with(choosing(), |card| {
        card["requirePresence"] = json!(true)
    }));
    phone.picks("calendars", "b", true);
    assert!(!phone.offer("deny").needs_check);
    let (_, params) = answer_of(&phone.taps("deny")).expect("it goes out");
    let expected = json!({
        "elicitationId": "el_1",
        "choiceId": "deny",
        "clientFeatures": phone_approval::CLIENT_FEATURES,
    });
    assert_eq!(params, expected);
}

#[test]
fn what_the_card_chooses_is_chosen_at_first() {
    let preselected = with(choosing(), |card| {
        card["cardPicks"]["sections"][0]["preselected"] = json!(["c"]);
    });
    let mut phone = Phone::with(&preselected);
    assert_eq!(phone.page().sections[0].chosen, ["c"]);
    phone.picks("calendars", "c", false);
    // The person has taken it back, and another reading doesn't bring it.
    phone.hears(&with(preselected.clone(), |card| {
        card["picksDigest"] = json!("digest two")
    }));
    assert_eq!(phone.page().sections[0].chosen, [""; 0]);

    // A choice in advance that isn't there: nobody knows what it would allow.
    let wrong = with(preselected, |card| {
        card["cardPicks"]["sections"][0]["preselected"] = json!(["c", "d"]);
    });
    let phone = Phone::with(&wrong);
    assert_eq!(phone.page().only_decline, Some(OnlyDecline::NotReadable));
}

#[test]
fn everything_that_the_reader_of_signed_cards_knows_is_declared() {
    for feature in phone_signed::SIGNED_CARD_FEATURES {
        assert!(
            phone_approval::CLIENT_FEATURES.contains(feature),
            "{feature}"
        );
    }
}
