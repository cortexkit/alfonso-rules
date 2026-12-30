//! Which reply says what, when a computer is asked, and what "Ask again" does.

use approval_standing::{
    Action, AskAgain, AskEnd, AskFailed, Event, Front, Note, Number, PhoneKey, Reply, Session,
    Standing, View, read, verify,
};
use serde_json::{Value, json};

const KEY: &str = "256b1be32745d1d1c9d49121cc87bc451c4f2dfa756d89b4c910afaeb6258ae0";
const OTHER_KEY: &str = "550baec2e009d8c4ba938306605e9c55657d613e13ee25e208736c90567b6d88";

const ALL: [Standing; 5] = [
    Standing::Counts,
    Standing::Waits,
    Standing::NotListed,
    Standing::NotKnown,
    Standing::NoKey,
];

fn recorded(case: &str) -> Vec<u8> {
    let file = include_str!("../fixtures/approval-key-standing-v1-pretag/paired.json");
    let all: Value = serde_json::from_str(file).unwrap();
    let paired = all["paired"].as_object().unwrap();
    assert_eq!(paired.len(), 5, "a new case needs a line below");
    paired[case].to_string().into_bytes()
}

fn session(id: u64) -> Session {
    Session {
        id,
        pairing: "pairing:1".to_owned(),
        account: "account-1".to_owned(),
        key: Some(KEY.to_owned()),
        offers_standing: true,
        offers_register: true,
    }
}

fn card(id: &str) -> Front {
    Front::Settings {
        card: id.to_owned(),
    }
}

fn read_in(actions: &[Action]) -> Option<Number> {
    match actions {
        [Action::Read { number, .. }] => Some(*number),
        [] => None,
        other => panic!("not a question: {other:?}"),
    }
}

/// A phone in a session with this page in front, and its question.
fn asking(front: Front) -> (PhoneKey, Number) {
    let mut phone = PhoneKey::default();
    assert_eq!(phone.handle(Event::Session(Some(session(1)))), []);
    let number = read_in(&phone.handle(Event::Front(Some(front)))).expect("it asks");
    (phone, number)
}

fn answer(phone: &mut PhoneKey, number: Number, case: &str) {
    let reply = Some(recorded(case));
    assert_eq!(phone.handle(Event::Answered { number, reply }), []);
}

/// The computer's page after a no on the computer.
fn after_a_no() -> PhoneKey {
    let (mut phone, number) = asking(Front::Computer);
    answer(&mut phone, number, "not_listed");
    phone
}

fn registration(actions: &[Action]) -> Option<Number> {
    match actions {
        [
            Action::Register {
                number,
                key,
                session: 1,
            },
        ] => {
            assert_eq!(key, KEY);
            Some(*number)
        }
        [] => None,
        other => panic!("not a registration: {other:?}"),
    }
}

#[test]
fn every_recorded_reply() {
    for (case, standing) in [
        ("counts", Standing::Counts),
        ("waits", Standing::Waits),
        ("not_listed", Standing::NotListed),
        ("not_known", Standing::NotKnown),
        ("no_key", Standing::NoKey),
    ] {
        let fingerprint = (case != "no_key").then(|| KEY.to_owned());
        let expected = Reply {
            standing,
            fingerprint,
        };
        assert_eq!(read(&recorded(case)), expected, "{case}");
        let (mut phone, number) = asking(card("el_1"));
        answer(&mut phone, number, case);
        assert_eq!(phone.view().standing, standing, "{case}");
    }
}

#[test]
fn what_is_not_understood_is_not_known() {
    for reply in [
        json!({"approving": "sometimes", "fingerprint": KEY}),
        json!({"approving": "waits", "fingerprint": KEY, "until": 5}),
        json!({"approving": "not_listed"}),
        json!({"approving": "counts", "fingerprint": null}),
        json!({"approving": "no_key", "fingerprint": KEY}),
        json!({"approving": "not_listed", "fingerprint": KEY.to_uppercase()}),
        json!({"approving": "not_listed", "fingerprint": "256b"}),
        json!({"approving": true, "fingerprint": KEY}),
        json!({"fingerprint": KEY}),
        json!([]),
    ] {
        let reply = reply.to_string().into_bytes();
        assert_eq!(read(&reply).standing, Standing::NotKnown);
    }
    let twice = br#"{"approving":"counts","approving":"waits"}"#;
    assert_eq!(read(twice), Reply::default());
    assert_eq!(read(b""), Reply::default());
}

/// A yes that would be dropped is never offered, and nothing else changes that sheet.
#[test]
fn verify_its_you() {
    for standing in ALL {
        let shown = verify(standing);
        let note = match standing {
            Standing::Waits => Some(Note::Waits),
            Standing::NotListed => Some(Note::NotListed),
            _ => None,
        };
        assert_eq!(shown.note, note, "{standing:?}");
        assert_eq!(shown.may_say_yes, note.is_none(), "{standing:?}");
    }
}

#[test]
fn it_asks_only_when_something_needs_it_and_the_computer_offers_it() {
    let mut phone = PhoneKey::default();
    assert_eq!(phone.handle(Event::Front(Some(Front::Computer))), []);
    for lacking in [
        Session {
            offers_standing: false,
            ..session(1)
        },
        Session {
            key: None,
            ..session(2)
        },
    ] {
        assert_eq!(phone.handle(Event::Session(Some(lacking))), []);
    }
    let actions = phone.handle(Event::Session(Some(session(2))));
    assert!(matches!(actions[..], [Action::Read { session: 2, .. }]));

    let mut phone = PhoneKey::default();
    assert_eq!(phone.handle(Event::Session(Some(session(1)))), []);
    assert_eq!(phone.handle(Event::Front(None)), []);
}

#[test]
fn it_asks_again_when_a_page_comes_back_and_after_a_new_session() {
    let (mut phone, first) = asking(card("el_1"));
    answer(&mut phone, first, "waits");
    assert_eq!(phone.handle(Event::Front(Some(card("el_1")))), []);
    assert_eq!(phone.handle(Event::Session(Some(session(1)))), []);
    assert_eq!(phone.handle(Event::Front(None)), []);
    assert_eq!(phone.view().standing, Standing::Waits, "it's still known");
    let back = read_in(&phone.handle(Event::Front(Some(card("el_1"))))).unwrap();
    assert_eq!(phone.view().standing, Standing::Waits, "nothing flickers");
    let other = read_in(&phone.handle(Event::Front(Some(Front::Computer)))).unwrap();
    assert!(!phone.may_leave(back) && phone.may_leave(other));
    let anew = phone.handle(Event::Session(Some(session(2))));
    assert!(matches!(anew[..], [Action::Read { session: 2, .. }]));
    assert_eq!(phone.view(), View::default());
}

/// A catalog can come after the session's beginning. That's no new session.
#[test]
fn a_catalog_that_comes_later() {
    let without = Session {
        offers_standing: false,
        ..session(1)
    };
    let mut phone = PhoneKey::default();
    phone.handle(Event::Front(Some(Front::Computer)));
    assert_eq!(phone.handle(Event::Session(Some(without.clone()))), []);
    let number = read_in(&phone.handle(Event::Session(Some(session(1))))).unwrap();
    answer(&mut phone, number, "waits");
    assert_eq!(phone.handle(Event::Session(Some(without))), []);
    assert_eq!(phone.view().standing, Standing::Waits);
}

#[test]
fn it_is_forgotten_with_the_session_the_key_the_pairing_and_the_account() {
    let others = [
        None,
        Some(session(2)),
        Some(Session {
            key: Some(OTHER_KEY.to_owned()),
            ..session(1)
        }),
        Some(Session {
            key: None,
            ..session(1)
        }),
        Some(Session {
            pairing: "pairing:2".to_owned(),
            ..session(1)
        }),
        Some(Session {
            account: "account-2".to_owned(),
            ..session(1)
        }),
    ];
    for other in others {
        let mut phone = after_a_no();
        let ask = registration(&phone.handle(Event::AskAgain)).unwrap();
        phone.handle(Event::Session(other.clone()));
        assert_eq!(phone.view(), View::default(), "{other:?}");
        assert!(!phone.may_leave(ask), "{other:?}");
        let end = AskEnd::Unknown;
        assert_eq!(phone.handle(Event::Asked { number: ask, end }), []);
        assert_eq!(phone.view(), View::default(), "{other:?}");
    }
}

#[test]
fn an_answer_that_counts_for_nothing() {
    // An older question.
    let (mut phone, old) = asking(card("el_1"));
    let new = read_in(&phone.handle(Event::Front(Some(card("el_2"))))).unwrap();
    answer(&mut phone, old, "not_listed");
    assert_eq!(phone.view().standing, Standing::NotKnown);
    answer(&mut phone, new, "waits");
    answer(&mut phone, old, "not_listed");
    answer(&mut phone, new, "counts");
    assert_eq!(phone.view().standing, Standing::Waits);

    // An old session.
    let (mut phone, old) = asking(card("el_1"));
    phone.handle(Event::Session(None));
    answer(&mut phone, old, "not_listed");
    phone.handle(Event::Session(Some(session(1))));
    answer(&mut phone, old, "not_listed");
    assert_eq!(phone.view().standing, Standing::NotKnown);

    // Another key.
    let (mut phone, first) = asking(card("el_1"));
    answer(&mut phone, first, "waits");
    phone.handle(Event::Front(None));
    let number = read_in(&phone.handle(Event::Front(Some(card("el_1"))))).unwrap();
    let reply = json!({"approving": "not_listed", "fingerprint": OTHER_KEY});
    let reply = Some(reply.to_string().into_bytes());
    phone.handle(Event::Answered { number, reply });
    assert_eq!(phone.view().standing, Standing::Waits);
}

/// Without an answer there's no news. An answer that nobody understands is one: then nobody knows it any more.
#[test]
fn no_answer_and_one_that_says_nothing() {
    for (reply, standing) in [
        (None, Standing::Waits),
        (Some(b"{}".to_vec()), Standing::NotKnown),
    ] {
        let (mut phone, first) = asking(card("el_1"));
        answer(&mut phone, first, "waits");
        let number = read_in(&phone.handle(Event::Front(Some(Front::Computer)))).unwrap();
        phone.handle(Event::Answered { number, reply });
        assert_eq!(phone.view().standing, standing);
    }
}

#[test]
fn ask_again_registers_once_and_reads_after_it() {
    let mut phone = after_a_no();
    let free = AskAgain {
        can_press: true,
        is_under_way: false,
        failed: None,
    };
    assert_eq!(phone.view().ask_again, Some(free));
    let ask = registration(&phone.handle(Event::AskAgain)).unwrap();
    assert!(phone.may_leave(ask));
    let busy = AskAgain {
        can_press: false,
        is_under_way: true,
        failed: None,
    };
    assert_eq!(phone.view().ask_again, Some(busy));
    assert_eq!(phone.handle(Event::AskAgain), [], "a second tap");

    let end = AskEnd::Sent;
    let back = read_in(&phone.handle(Event::Asked { number: ask, end })).unwrap();
    assert!(!phone.may_leave(ask));
    assert_eq!(phone.view().ask_again, Some(busy), "it's being read");
    assert_eq!(phone.handle(Event::AskAgain), [], "a tap while it's read");
    assert_eq!(phone.handle(Event::Asked { number: ask, end }), []);
    answer(&mut phone, back, "waits");
    let view = View {
        standing: Standing::Waits,
        ask_again: None,
    };
    assert_eq!(phone.view(), view);
    assert_eq!(phone.handle(Event::AskAgain), []);
}

#[test]
fn ask_again_that_did_not_end_well() {
    for (end, failed) in [
        (AskEnd::Refused, AskFailed::Refused),
        (AskEnd::Unknown, AskFailed::Unknown),
    ] {
        for case in [Some("not_listed"), None] {
            let mut phone = after_a_no();
            let ask = registration(&phone.handle(Event::AskAgain)).unwrap();
            let back = read_in(&phone.handle(Event::Asked { number: ask, end })).unwrap();
            let reply = case.map(recorded);
            let number = back;
            assert_eq!(phone.handle(Event::Answered { number, reply }), []);
            let card = phone.view().ask_again.unwrap();
            assert_eq!(card.failed, Some(failed));
            assert!(card.can_press && !card.is_under_way);
            // The next tap is another one, and the line of the last one goes.
            let again = registration(&phone.handle(Event::AskAgain)).unwrap();
            assert_ne!(again, ask);
            assert_eq!(phone.view().ask_again.unwrap().failed, None);
        }
        let mut phone = after_a_no();
        let ask = registration(&phone.handle(Event::AskAgain)).unwrap();
        let back = read_in(&phone.handle(Event::Asked { number: ask, end })).unwrap();
        answer(&mut phone, back, "waits");
        assert_eq!(phone.view().ask_again, None, "it has arrived after all");
        phone.handle(Event::Front(None));
        let number = read_in(&phone.handle(Event::Front(Some(Front::Computer)))).unwrap();
        answer(&mut phone, number, "not_listed");
        assert_eq!(phone.view().ask_again.unwrap().failed, None);
    }
}

/// A question that was out before the registration ended knows nothing of it.
#[test]
fn an_answer_from_before_the_end_of_a_registration() {
    let mut phone = after_a_no();
    let ask = registration(&phone.handle(Event::AskAgain)).unwrap();
    phone.handle(Event::Front(None));
    let old = read_in(&phone.handle(Event::Front(Some(Front::Computer)))).unwrap();
    let end = AskEnd::Sent;
    let new = read_in(&phone.handle(Event::Asked { number: ask, end })).unwrap();
    answer(&mut phone, new, "waits");
    answer(&mut phone, old, "not_listed");
    assert_eq!(phone.view().standing, Standing::Waits);
}

/// The computer has taken the key once more, so its earlier no is over, even if it can't be read what is now.
#[test]
fn a_registration_that_ended_well_and_no_answer_after_it() {
    let end = AskEnd::Sent;
    let mut phone = after_a_no();
    let ask = registration(&phone.handle(Event::AskAgain)).unwrap();
    let back = read_in(&phone.handle(Event::Asked { number: ask, end })).unwrap();
    phone.handle(Event::Answered {
        number: back,
        reply: None,
    });
    assert_eq!(phone.view(), View::default());

    let mut phone = after_a_no();
    let ask = registration(&phone.handle(Event::AskAgain)).unwrap();
    phone.handle(Event::Front(None));
    assert_eq!(phone.handle(Event::Asked { number: ask, end }), []);
    assert_eq!(phone.view(), View::default(), "the next page asks");
}

#[test]
fn a_computer_that_offers_no_registration() {
    let without = Session {
        offers_register: false,
        ..session(1)
    };
    let mut phone = PhoneKey::default();
    phone.handle(Event::Session(Some(without)));
    let number = read_in(&phone.handle(Event::Front(Some(Front::Computer)))).unwrap();
    answer(&mut phone, number, "not_listed");
    assert!(!phone.view().ask_again.unwrap().can_press);
    assert_eq!(phone.handle(Event::AskAgain), []);
}
