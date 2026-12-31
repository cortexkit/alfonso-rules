//! What the computer's word makes of an answer, and what is said when there is no word.

use phone_approval::{
    Action, AnswerId, Answered, By, CardText, Ending, Event, Gone, Line, Reading, State,
};
use serde_json::{Value, json};

use crate::support::{
    MINUTE, OTHER, OWN, Phone, SECOND, answer_of, answered, bytes, card, choosing, ended, no,
    read_of, with, yes,
};

const OPEN: State = State::Open { without: None };

/// A phone whose yes to this card is on its way.
fn sending(card: &Value) -> (Phone, AnswerId) {
    let mut phone = Phone::with(card);
    if !card["cardPicks"].is_null() {
        phone.picks("calendars", "a", true);
    }
    let (number, _) = answer_of(&phone.taps("allow")).expect("it goes out");
    phone.waits(SECOND);
    (phone, number)
}

fn settled(phone: &Phone) -> (Ending, By) {
    match phone.state() {
        State::Settled(settled) => (settled.how, settled.by),
        other => panic!("it has ended: {other:?}"),
    }
}

fn allowed() -> Ending {
    Ending::Allowed(Some(CardText {
        text: "Allow once".to_owned(),
        at: phone_approval::At::Card("options/allow/label".into()),
    }))
}

#[test]
fn recorded_by_the_computer() {
    let (mut phone, number) = sending(&card());
    phone.is_answered(number, yes(&answered(&card(), "allow", Some(OWN))));
    assert_eq!(settled(&phone), (allowed(), By::ThisPhone));
    assert_eq!(phone.offered(), [""; 0]);

    // The same choice, but another device made it.
    let (mut phone, number) = sending(&card());
    let reply = json!({"ok": true, "alreadyAnswered": true, "elicitation": answered(&card(), "allow", Some(OTHER))});
    phone.is_answered(number, bytes(&reply));
    assert_eq!(settled(&phone), (allowed(), By::AnotherDevice));
}

/// A computer mustn't put other words under a yes or a no that was given here. If it ever does, nobody here has answered that.
#[test]
fn an_answer_to_other_words_is_not_ours() {
    let who = |change: &dyn Fn(&mut Value)| {
        let (mut phone, number) = sending(&card());
        let reply = with(answered(&card(), "allow", Some(OWN)), |card| change(card));
        phone.is_answered(number, yes(&reply));
        settled(&phone)
    };
    assert_eq!(who(&|_| ()), (allowed(), By::ThisPhone));
    // What was only about tapping it can be gone.
    let over = who(&|card| {
        for option in card["options"].as_array_mut().unwrap() {
            option.as_object_mut().unwrap().remove("once");
        }
    });
    assert_eq!(over, (allowed(), By::ThisPhone));
    let changes: [&dyn Fn(&mut Value); 3] = [
        &|card| card["prompt"] = json!("Delete the whole calendar?"),
        &|card| card["target"] = json!({"kind": "file", "label": "Another file"}),
        &|card| card["options"][0]["detail"] = json!("For every calendar"),
    ];
    for change in changes {
        assert_eq!(who(change).1, By::Somebody);
    }
}

/// A permission card names no device. Then only the reply to this very call says who it was.
#[test]
fn you_is_said_only_when_it_is_sure() {
    let permission = with(card(), |card| card["kind"] = json!("tool_permission"));
    let done = with(answered(&permission, "allow", None), |card| {
        card["answeredBy"] = json!("user");
    });
    let (mut phone, number) = sending(&permission);
    phone.is_answered(number, yes(&done));
    assert_eq!(settled(&phone), (allowed(), By::ThisPhone));

    // The notice about it is faster than the reply.
    let (mut phone, number) = sending(&permission);
    phone.hears(&done);
    assert_eq!(settled(&phone), (allowed(), By::Somebody));
    phone.is_answered(number, yes(&done));
    assert_eq!(settled(&phone), (allowed(), By::ThisPhone));

    // The reply is lost.
    let (mut phone, number) = sending(&permission);
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    phone.reads(&done);
    assert_eq!(settled(&phone), (allowed(), By::Somebody));

    // Somebody has allowed it before, with the same option.
    let (mut phone, number) = sending(&permission);
    phone.is_answered(number, no("conflict", Some(&done)));
    assert_eq!(settled(&phone), (allowed(), By::Somebody));

    // It was this phone, but with other choices than those on this page.
    let (mut phone, number) = sending(&choosing());
    let other = with(answered(&choosing(), "allow", Some(OWN)), |card| {
        card["selections"] = json!({"calendars": ["b"], "chats": []});
    });
    phone.is_answered(number, no("conflict", Some(&other)));
    assert_eq!(settled(&phone), (allowed(), By::Somebody));
}

#[test]
fn a_conflict_shows_what_counts() {
    let ends = [
        (
            answered(&card(), "deny", Some(OTHER)),
            Ending::Declined(Some(CardText {
                text: "Not now".to_owned(),
                at: phone_approval::At::Card("options/deny/label".into()),
            })),
            By::AnotherDevice,
        ),
        (ended(&card(), "expired"), Ending::Expired, By::Nobody),
        (ended(&card(), "withdrawn"), Ending::Withdrawn, By::Nobody),
        // The option isn't among those that this phone is shown.
        (
            answered(&card(), "secret", Some(OTHER)),
            Ending::Unclear(None),
            By::AnotherDevice,
        ),
    ];
    for (card_now, how, by) in ends {
        let (mut phone, number) = sending(&card());
        phone.is_answered(number, no("conflict", Some(&card_now)));
        assert_eq!(settled(&phone), (how, by));
    }
}

/// Each line of the table, once as a reply with the card beside it and once as an error without one.
#[test]
fn every_refusal() {
    let looking = State::Looking;
    let not_there = State::Gone(Gone::NotThere);
    type Row = (&'static str, State, Option<Line>, State, Option<Line>);
    let rows: [Row; 16] = [
        (
            "elicitation_card_changed",
            OPEN,
            Some(Line::Changed),
            looking.clone(),
            Some(Line::Changed),
        ),
        (
            "elicitation_pick_invalid",
            OPEN,
            Some(Line::NotAnswered),
            looking.clone(),
            Some(Line::NotAnswered),
        ),
        (
            "elicitation_presence_required",
            OPEN,
            Some(Line::ConfirmationNowNeeded),
            looking.clone(),
            Some(Line::ConfirmationNowNeeded),
        ),
        (
            "elicitation_option_group_required",
            OPEN,
            Some(Line::NotOffered),
            looking.clone(),
            Some(Line::NotOffered),
        ),
        (
            "elicitation_choice_not_offered",
            OPEN,
            Some(Line::NotOffered),
            looking.clone(),
            Some(Line::NotOffered),
        ),
        (
            "elicitation_invalid_choice",
            OPEN,
            Some(Line::NotOffered),
            looking,
            Some(Line::NotOffered),
        ),
        (
            "elicitation_not_found",
            not_there.clone(),
            None,
            not_there.clone(),
            None,
        ),
        ("not_found", not_there.clone(), None, not_there, None),
        (
            "access_wrong_leg",
            State::Gone(Gone::FonsoDecides),
            None,
            State::Gone(Gone::FonsoDecides),
            None,
        ),
        (
            "elicitation_operator_required",
            OPEN,
            Some(Line::PhoneNotAccepted),
            OPEN,
            Some(Line::PhoneNotAccepted),
        ),
        (
            "peer_build_not_production",
            OPEN,
            Some(Line::YesNotAccepted),
            OPEN,
            Some(Line::YesNotAccepted),
        ),
        ("elicitation_expired", State::Over, None, State::Over, None),
        (
            "consent_unavailable",
            OPEN,
            Some(Line::NotAnswered),
            OPEN,
            Some(Line::NotAnswered),
        ),
        // These can come after the answer was recorded, and so can one that nobody knows.
        ("cancelled", State::Unsure, None, State::Unsure, None),
        (
            "elicitation_store_error",
            State::Unsure,
            None,
            State::Unsure,
            None,
        ),
        ("someday", State::Unsure, None, State::Unsure, None),
    ];
    for (code, state, line, bare_state, bare_line) in rows {
        let (mut phone, number) = sending(&card());
        phone.is_answered(number, no(code, Some(&card())));
        assert_eq!((phone.state(), phone.page().line), (state, line), "{code}");

        let (mut phone, number) = sending(&card());
        phone.does(Event::Answered(
            number,
            Answered::Refused {
                code: code.to_owned(),
                message: String::new(),
            },
        ));
        assert_eq!(
            (phone.state(), phone.page().line),
            (bare_state, bare_line),
            "{code}"
        );
        // Whatever it was, the same answer never goes out again by itself.
        let actions = phone.waits(10 * MINUTE);
        assert_eq!(answer_of(&actions), None, "{code}");
    }
}

/// "You can still decline" would be wrong after a no that the computer didn't take.
#[test]
fn only_a_refused_yes_says_that_a_no_still_counts() {
    for (option, line) in [
        ("allow", Line::YesNotAccepted),
        ("deny", Line::PhoneNotAccepted),
    ] {
        let mut phone = Phone::with(&card());
        let (number, _) = answer_of(&phone.taps(option)).expect("it goes out");
        phone.is_answered(number, no("peer_build_not_production", None));
        assert_eq!(phone.state(), OPEN, "{option}");
        assert_eq!(phone.page().line, Some(line), "{option}");
    }
}

#[test]
fn a_refusal_without_a_card_reads_it_before_anything_can_be_tapped() {
    let (mut phone, number) = sending(&card());
    let actions = phone.does(Event::Answered(
        number,
        Answered::Refused {
            code: "elicitation_invalid_choice".to_owned(),
            message: String::new(),
        },
    ));
    assert!(read_of(&actions).is_some());
    phone.waits(SECOND);
    assert_eq!(phone.offered(), [""; 0]);
    assert_eq!(phone.taps("allow"), []);
    let changed = with(card(), |card| {
        card["options"].as_array_mut().unwrap().remove(0);
    });
    phone.reads(&changed);
    assert_eq!(phone.offered(), ["deny"]);
}

/// A refusal comes with the card or without it, and the card can be another one by then. What the page says is the same.
#[test]
fn both_forms_of_a_refusal_say_the_same() {
    let changed = with(card(), |card| card["prompt"] = json!("Another question"));
    for code in [
        "elicitation_card_changed",
        "elicitation_pick_invalid",
        "elicitation_presence_required",
        "elicitation_choice_not_offered",
        "elicitation_invalid_choice",
        "elicitation_operator_required",
        "consent_unavailable",
        "someday",
    ] {
        for now in [card(), changed.clone()] {
            let ends = [
                Answered::Refused {
                    code: code.to_owned(),
                    message: "Any words".to_owned(),
                },
                Answered::Answered(no(code, None), Phone::new().age()),
                Answered::Answered(no(code, Some(&now)), Phone::new().age()),
                Answered::Answered(
                    bytes(&json!({"code": code, "message": "Any words"})),
                    Phone::new().age(),
                ),
            ];
            let pages = ends.map(|end| {
                let (mut phone, number) = sending(&card());
                phone.waits(SECOND);
                let actions = phone.does(Event::Answered(number, end));
                if read_of(&actions).is_some() {
                    phone.reads(&now);
                } else {
                    phone.hears(&now);
                }
                (phone.state(), phone.page().line, phone.page().what)
            });
            assert!(
                pages.iter().all(|page| *page == pages[0]),
                "{code}: {pages:#?}"
            );
        }
    }
}

#[test]
fn surely_not_sent() {
    let (mut phone, number) = sending(&card());
    phone.does(Event::Answered(number, Answered::NotSent));
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::NotSent))
    );
    // The person may tap again, and only then does it go out again.
    phone.waits(SECOND);
    let (second, _) = answer_of(&phone.taps("allow")).expect("it goes out");
    assert_ne!(second, number);
}

/// Every end after a doubt: with the card that was read afterwards, and with a reading of one's own.
#[test]
fn nobody_knows() {
    let ends = [
        (card(), None, Some(Line::NotAnswered)),
        (
            answered(&card(), "allow", Some(OWN)),
            Some((allowed(), By::ThisPhone)),
            None,
        ),
        (
            answered(&card(), "allow", Some(OTHER)),
            Some((allowed(), By::AnotherDevice)),
            None,
        ),
        (
            ended(&card(), "expired"),
            Some((Ending::Expired, By::Nobody)),
            None,
        ),
        (
            ended(&card(), "withdrawn"),
            Some((Ending::Withdrawn, By::Nobody)),
            None,
        ),
    ];
    for (now, end, line) in ends {
        let is = |phone: &Phone| {
            assert_eq!(phone.page().line, line);
            match &end {
                Some(end) => assert_eq!(settled(phone), *end),
                None => assert_eq!(phone.state(), OPEN),
            }
        };
        let (mut phone, number) = sending(&card());
        let came = phone.came(&now);
        phone.does(Event::Answered(number, Answered::NotKnown(Some(came))));
        is(&phone);

        let (mut phone, number) = sending(&card());
        phone.does(Event::Answered(number, Answered::NotKnown(None)));
        assert_eq!(phone.state(), State::Unsure);
        assert_eq!(phone.offered(), [""; 0]);
        phone.reads(&now);
        is(&phone);
    }
}

#[test]
fn a_doubt_that_cannot_be_settled() {
    // The card isn't kept any more.
    let (mut phone, number) = sending(&card());
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    let end = Reading::Refused("elicitation_not_found".to_owned(), phone.age());
    phone.does(Event::Read(phone.reading.unwrap(), end));
    assert_eq!(phone.state(), State::NotKnown);

    // The computer isn't there, and then it is.
    let (mut phone, number) = sending(&card());
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    phone.does(Event::Read(phone.reading.unwrap(), Reading::Failed));
    assert_eq!(phone.state(), State::NotKnown);
    assert_eq!(phone.waits(MINUTE), []);
    let actions = phone.does(Event::LookAgain);
    assert!(read_of(&actions).is_some());
    assert_eq!(phone.state(), State::Unsure);
    phone.reads(&answered(&card(), "allow", Some(OWN)));
    assert_eq!(settled(&phone), (allowed(), By::ThisPhone));
}

/// A card that was read before the doubt still waited then. That says nothing.
#[test]
fn an_older_reading_does_not_settle_a_doubt() {
    let mut phone = Phone::new();
    let early = phone.opens(Some(&card()), "el_1");
    let asked = phone.age();
    phone.waits(SECOND);
    let (number, _) = answer_of(&phone.taps("allow")).unwrap();
    let actions = phone.does(Event::Answered(number, Answered::NotKnown(None)));
    assert_eq!(read_of(&actions), None, "one reading at a time");
    let old = Reading::Answered(bytes(&json!({"result": card()})), asked);
    let actions = phone.does(Event::Read(early, old));
    assert_eq!(phone.state(), State::Unsure);
    assert!(read_of(&actions).is_some(), "the next one begins");
    // Nor does a list that still has it.
    phone.lists(&[card()]);
    phone.hears(&card());
    assert_eq!(phone.state(), State::Unsure);
    phone.reads(&card());
    assert_eq!(phone.state(), OPEN);
}

/// A reply that isn't what it should be is no reply.
#[test]
fn a_broken_reply_is_a_doubt() {
    let other = with(answered(&card(), "allow", Some(OWN)), |card| {
        card["elicitationId"] = json!("el_2")
    });
    for reply in [
        b"".to_vec(),
        b"no".to_vec(),
        b"[]".to_vec(),
        bytes(&json!({"result": {}})),
        bytes(&json!({"result": {"ok": true}})),
        bytes(
            &json!({"result": {"ok": "true", "elicitation": answered(&card(), "allow", Some(OWN))}}),
        ),
        // It says yes, and the card still waits.
        yes(&card()),
        yes(&other),
        no("conflict", None),
        no("conflict", Some(&card())),
        no("", None),
    ] {
        let (mut phone, number) = sending(&card());
        phone.is_answered(number, reply.clone());
        assert_eq!(
            phone.state(),
            State::Unsure,
            "{:?}",
            String::from_utf8_lossy(&reply)
        );
    }
}

/// Whoever sends doesn't say what became of it. The page says that nobody knows, and the options don't come back as long as
/// the answer can still go out.
#[test]
fn an_answer_without_an_end() {
    let (mut phone, number) = sending(&card());
    let actions = phone.waits(3 * MINUTE);
    assert!(read_of(&actions).is_some());
    assert_eq!(
        phone.state(),
        State::NotKnown,
        "the reading had no end, either"
    );
    let actions = phone.does(Event::LookAgain);
    assert!(read_of(&actions).is_some());
    phone.reads(&card());
    assert_eq!(phone.state(), State::NotKnown);
    assert_eq!(phone.taps("allow"), []);
    phone.does(Event::Answered(number, Answered::NotSent));
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::NotSent))
    );
}

/// The page is closed while the answer is on its way, and opened again. The card still waits, but another answer now could be
/// a second one.
#[test]
fn an_answer_outlives_its_page() {
    let (mut phone, number) = sending(&card());
    phone.does(Event::Close);
    phone.opens(Some(&card()), "el_1");
    phone.reads(&card());
    phone.waits(SECOND);
    let state = State::Sending {
        option: "allow".to_owned(),
    };
    assert_eq!(phone.state(), state);
    assert_eq!(phone.taps("allow"), []);
    phone.is_answered(number, yes(&answered(&card(), "allow", Some(OWN))));
    assert_eq!(settled(&phone), (allowed(), By::ThisPhone));

    // The end comes only once.
    let after = phone.page();
    phone.does(Event::Answered(number, Answered::NotSent));
    assert_eq!(phone.page(), after);

    // It has ended while the page was closed.
    let (mut phone, number) = sending(&card());
    phone.does(Event::Close);
    let actions = phone.is_answered(number, no("elicitation_card_changed", None));
    assert_eq!(actions, []);
    phone.opens(Some(&card()), "el_1");
    assert_eq!(phone.state(), OPEN);
}

/// When the page opens during the sending and nothing is known of the card yet, the end alone isn't enough to go on.
#[test]
fn an_end_before_the_first_reading() {
    let (mut phone, number) = sending(&card());
    phone.does(Event::Close);
    phone.opens(None, "el_1");
    phone.does(Event::Read(phone.reading.unwrap(), Reading::Failed));
    let actions = phone.does(Event::Answered(number, Answered::NotSent));
    assert!(matches!(actions[..], [Action::Read(..)]), "{actions:?}");
    assert_eq!(phone.state(), State::Looking);
    phone.reads(&card());
    assert_eq!(phone.state(), OPEN);
}

#[test]
fn what_became_of_it_comes_later() {
    use phone_approval::Outcome;
    let (mut phone, number) = sending(&card());
    let done = answered(&card(), "allow", Some(OWN));
    phone.is_answered(number, yes(&done));
    let outcome = |phone: &Phone| match phone.state() {
        State::Settled(settled) => settled.outcome,
        other => panic!("{other:?}"),
    };
    assert_eq!(outcome(&phone), None);
    phone.waits(SECOND);
    for (word, meant) in [
        ("outcome_unknown", Outcome::NotKnown),
        ("someday", Outcome::Other("someday".to_owned())),
        ("executed", Outcome::Done),
    ] {
        phone.hears(&with(done.clone(), |card| card["execution"] = json!(word)));
        assert_eq!(outcome(&phone), Some(meant));
        assert_eq!(settled(&phone), (allowed(), By::ThisPhone));
    }
}
