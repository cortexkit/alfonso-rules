//! The card changes, ends or is replaced while it's open, and replies overtake each other.

use phone_approval::{
    Action, Age, By, Came, Checked, Ending, Event, Gone, Line, Names, Place, Reading, Silence,
    State, Who,
};
use serde_json::{Value, json};

use crate::support::{
    MINUTE, OTHER, Phone, SECOND, START, answered, bytes, card, check_of, choosing, ended, json_of,
    no, read_of, with,
};

const OPEN: State = State::Open { without: None };

fn ending(phone: &Phone) -> (Ending, By) {
    match phone.state() {
        State::Settled(settled) => (settled.how, settled.by),
        other => panic!("it has ended: {other:?}"),
    }
}

/// From a request that was made this long ago.
fn from_before(phone: &Phone, card: &Value, ago: i64) -> Event {
    Event::Came(Came {
        age: Age {
            asked: phone.now.steady - ago,
            clock_ahead: None,
        },
        ..phone.came(card)
    })
}

#[test]
fn an_identical_reading_touches_nothing() {
    let mut phone = Phone::with(&card());
    let before = phone.page();
    phone.lists(&[card()]);
    phone.hears(&card());
    // The one who asks has renewed its wait, and the computer has a clock.
    phone.hears(&with(card(), |card| {
        card["servedAtMs"] = json!(START + SECOND + 300);
        card["somethingNew"] = json!(1);
    }));
    assert_eq!(phone.page(), before);
}

#[test]
fn what_is_no_change() {
    let mut phone = Phone::with(&card());
    let before = phone.page();
    let changes: [(&str, Value); 5] = [
        ("blockUntilMs", json!(START + MINUTE)),
        ("expiresAtMs", json!(START + 20 * MINUTE)),
        ("noAnswer", json!("It waits.")),
        ("requesterName", json!("Another name")),
        (
            "subject",
            json!({"agentId": "agent-lark", "label": "Lark the Second"}),
        ),
    ];
    let mut now = card();
    for (member, value) in changes {
        now[member] = value;
        phone.hears(&now);
        let page = phone.page();
        assert_eq!(
            (page.version, page.line),
            (before.version, None),
            "{member}"
        );
    }
    assert_eq!(
        phone.page().silence,
        Silence::Words(phone_approval::CardText {
            text: "It waits.".into(),
            at: phone_approval::At::Card("no_answer".into())
        })
    );

    // It needs a check now, because the person has switched that on for all cards. The button's words are others, and what a yes
    // allows is the same, so nobody has to wait for the button again.
    now["requirePresence"] = json!(true);
    phone.hears(&now);
    assert_eq!(phone.page().version, before.version);
    assert!(phone.offer("allow").needs_check);
    assert_eq!(phone.page().line, None);
}

#[test]
fn the_request_cannot_rename_a_known_fonso() {
    let mut phone = Phone::with(&card());
    let originally = phone.page();
    phone.hears(&with(card(), |card| {
        card["subject"]["label"] = json!("Someone Else")
    }));
    let page = phone.page();
    assert_eq!(page.who, originally.who);
    assert_eq!(
        page.request_calls_itself,
        Some(phone_approval::CardText {
            text: "Someone Else".into(),
            at: phone_approval::At::AsWritten
        })
    );
    assert_eq!(page.version, originally.version);
}

#[test]
fn what_is_a_change() {
    let changes: [(&str, Value); 11] = [
        // Somebody else asks.
        ("subject", json!({"agentId": "agent-owl", "label": "Owl"})),
        (
            "subject",
            json!({"agentId": "agent-lark", "label": "Lark", "viaWorker": true}),
        ),
        ("requesterLabel", json!("reserved:other")),
        ("title", json!("Another title")),
        ("prompt", json!("Another question")),
        ("target", json!({"kind": "app", "label": "Another"})),
        ("facts", json!([])),
        ("preview", json!({"label": "Draft", "text": "Text"})),
        ("explanation", json!({"label": "Why", "text": "Text"})),
        (
            "options",
            json!([{"id": "deny", "label": "No", "effect": "decline"}]),
        ),
        ("appliesTo", json!("every_computer")),
    ];
    for (member, value) in changes {
        let mut phone = Phone::with(&card());
        let before = phone.page();
        phone.hears(&with(card(), |card| card[member] = value));
        assert!(phone.page().version > before.version, "{member}");
        assert_eq!(phone.page().line, Some(Line::Changed), "{member}");
        assert_eq!(phone.taps("allow"), [], "{member}");
    }
}

#[test]
fn choices_that_still_exist_stay() {
    let mut phone = Phone::with(&choosing());
    phone.picks("calendars", "a", true);
    phone.picks("calendars", "b", true);
    phone.picks("chats", "x", true);
    phone.hears(&with(choosing(), |card| {
        card["picksDigest"] = json!("digest two");
        card["cardPicks"]["sections"][0]["options"]
            .as_array_mut()
            .unwrap()
            .remove(0);
        card["cardPicks"]["sections"]
            .as_array_mut()
            .unwrap()
            .remove(1);
    }));
    let page = phone.page();
    assert_eq!(page.sections.len(), 1);
    assert_eq!(page.sections[0].chosen, ["b"]);
    assert_eq!(
        page.line,
        Some(Line::ChoicesGone {
            names: ["Orchard", "Garden Club"]
                .map(|name| phone_approval::CardText {
                    text: name.into(),
                    at: phone_approval::At::AsWritten
                })
                .to_vec(),
            more: 0,
        })
    );
}

#[test]
fn a_retained_choice_with_a_changed_meaning_requires_review() {
    let mut phone = Phone::with(&choosing());
    phone.picks("calendars", "a", true);
    phone.picks("calendars", "b", true);
    phone.hears(&with(choosing(), |card| {
        card["picksDigest"] = json!("digest two");
        let options = card["cardPicks"]["sections"][0]["options"]
            .as_array_mut()
            .unwrap();
        options.remove(0);
        options[0]["label"] = json!("Whole calendar");
    }));
    assert_eq!(phone.page().line, Some(Line::Changed));
}

/// A slow list from before must never bring a card back.
#[test]
fn an_end_is_an_end() {
    let mut phone = Phone::with(&card());
    phone.hears(&answered(&card(), "deny", Some(OTHER)));
    let after = phone.page();
    assert_eq!(ending(&phone).1, By::AnotherDevice);
    phone.lists(&[card()]);
    phone.hears(&card());
    phone.lists(&[]);
    let old = from_before(&phone, &card(), 30 * SECOND);
    phone.does(old);
    phone.waits(MINUTE);
    assert_eq!(phone.page(), after);

    // Even an end that was asked for earlier beats a list of now.
    let mut phone = Phone::with(&card());
    let old = from_before(&phone, &ended(&card(), "withdrawn"), 30 * SECOND);
    phone.does(old);
    assert_eq!(ending(&phone), (Ending::Withdrawn, By::Nobody));
}

#[test]
fn what_was_asked_for_later_counts() {
    let mut phone = Phone::with(&card());
    phone.waits(MINUTE);
    let new = with(card(), |card| card["prompt"] = json!("The new question"));
    phone.hears(&new);
    let after = phone.page();
    let old = from_before(&phone, &card(), 30 * SECOND);
    phone.does(old);
    assert_eq!(phone.page(), after);
}

/// The list is told anew when any card has changed. The row of this one is then as old as before.
#[test]
fn an_old_row_in_a_new_list_is_no_news() {
    let mut phone = Phone::new();
    phone.lists(&[card()]);
    phone.opens(Some(&card()), "el_1");
    phone.lists(&[card()]);
    let new = with(card(), |card| card["prompt"] = json!("The new question"));
    phone.reads(&new);
    phone.waits(SECOND);
    let after = phone.page();
    let other = with(card(), |card| card["elicitationId"] = json!("el_9"));
    phone.lists(&[card(), other]);
    assert_eq!(phone.page(), after);
}

/// It isn't in the list any more. Most likely it has ended, so nothing can be tapped until it's read.
#[test]
fn a_card_that_leaves_the_list() {
    let mut phone = Phone::with(&card());
    let actions = phone.lists(&[]);
    assert!(read_of(&actions).is_some());
    assert_eq!(phone.state(), State::Looking);
    phone.waits(SECOND);
    assert_eq!(phone.taps("allow"), []);
    phone.reads(&answered(&card(), "allow", Some(OTHER)));
    assert_eq!(ending(&phone).1, By::AnotherDevice);

    // It does still wait.
    let mut phone = Phone::with(&card());
    phone.lists(&[]);
    phone.reads(&card());
    assert_eq!(phone.state(), OPEN);

    // A list from before the card was read says nothing.
    let mut phone = Phone::with(&card());
    let before = phone.page();
    let age = Age {
        asked: phone.now.steady - MINUTE,
        clock_ahead: None,
    };
    let list = phone_approval::Listed {
        computer: crate::support::STUDIO.to_owned(),
        cards: Vec::new(),
        age,
    };
    assert_eq!(phone.does(Event::Listed(list)), []);
    assert_eq!(phone.page(), before);
}

/// The answer was lost, and the card is being read. Then a list comes without it. A reading from before that list can only say
/// how it ended, and not that it still waits.
#[test]
fn a_reading_from_before_the_card_left_the_list() {
    let lost = || {
        let mut phone = Phone::new();
        phone.lists(&[card()]);
        phone.opens(Some(&card()), "el_1");
        phone.reads(&card());
        phone.waits(SECOND);
        let actions = phone.taps("deny");
        let (number, _) = crate::support::answer_of(&actions).unwrap();
        phone.does(Event::Answered(
            number,
            phone_approval::Answered::NotKnown(None),
        ));
        assert_eq!(phone.state(), State::Unsure);
        phone.lists(&[]);
        phone
    };
    let mut phone = lost();
    phone.reads(&card());
    assert_eq!(phone.state(), State::Unsure);
    assert_eq!(phone.taps("deny"), []);
    // The one after it began later.
    phone.reads(&ended(&card(), "withdrawn"));
    assert_eq!(ending(&phone), (Ending::Withdrawn, By::Nobody));

    let mut phone = lost();
    phone.reads(&card());
    phone.reads(&card());
    assert_eq!(phone.state(), OPEN);

    let mut phone = lost();
    phone.reads(&ended(&card(), "withdrawn"));
    assert_eq!(ending(&phone), (Ending::Withdrawn, By::Nobody));
}

/// An app can read the card itself once an answer is lost, and hands that reading in as the answer's end. Meanwhile a list came without
/// the card, and the reading was asked for before it.
#[test]
fn a_lost_answer_with_a_reading_from_before_the_card_left_the_list() {
    let lost = |asked_after_the_list: bool| {
        let mut phone = Phone::new();
        phone.lists(&[card()]);
        phone.opens(Some(&card()), "el_1");
        phone.reads(&card());
        phone.waits(SECOND);
        let actions = phone.taps("deny");
        let (number, _) = crate::support::answer_of(&actions).unwrap();
        phone.waits(SECOND);
        let before = phone.now.steady;
        phone.waits(SECOND);
        phone.lists(&[]);
        phone.waits(SECOND);
        let now = phone.now.steady;
        let came = Came {
            age: Age {
                asked: if asked_after_the_list { now } else { before },
                clock_ahead: None,
            },
            ..phone.came(&card())
        };
        phone.does(Event::Answered(
            number,
            phone_approval::Answered::NotKnown(Some(came)),
        ));
        phone
    };
    let mut phone = lost(false);
    assert_eq!(phone.state(), State::Unsure);
    assert_eq!(phone.taps("deny"), []);
    phone.reads(&ended(&card(), "withdrawn"));
    assert_eq!(ending(&phone), (Ending::Withdrawn, By::Nobody));

    // One that was asked for later is newer than the list.
    assert_eq!(lost(true).state(), OPEN);
}

#[test]
fn a_card_that_comes_back_to_the_person() {
    let mut phone = Phone::with(&card());
    let actions = phone.taps("allow");
    let (number, _) = crate::support::answer_of(&actions).unwrap();
    phone.is_answered(number, no("access_wrong_leg", None));
    assert_eq!(phone.state(), State::Gone(Gone::FonsoDecides));
    let old = from_before(&phone, &card(), SECOND);
    phone.does(old);
    assert_eq!(phone.state(), State::Gone(Gone::FonsoDecides));
    phone.waits(SECOND);
    phone.hears(&card());
    assert_eq!(phone.state(), OPEN);
}

#[test]
fn a_newer_request_takes_its_place() {
    let first = with(card(), |card| card["dedupKey"] = json!("garden"));
    let named = |id: &str, change: fn(&mut Value)| {
        with(first.clone(), |card| {
            card["elicitationId"] = json!(id);
            card["createdAtMs"] = json!(START);
            change(card);
        })
    };
    let next = named("el_2", |_| {});
    let others = [
        named("el_3", |card| card["dedupKey"] = json!("other")),
        named("el_4", |card| {
            card["requesterLabel"] = json!("reserved:other")
        }),
        named("el_5", |card| {
            card["createdAtMs"] = json!(START - 2 * MINUTE)
        }),
    ];
    let mut phone = Phone::with(&first);
    let mut list = others.to_vec();
    phone.lists(&list);
    phone.hears(&ended(&first, "withdrawn"));
    let replaced_by = |phone: &Phone| match phone.state() {
        State::Settled(settled) => settled.replaced_by,
        other => panic!("{other:?}"),
    };
    assert_eq!(replaced_by(&phone), None);
    list.push(next.clone());
    phone.lists(&list);
    assert_eq!(replaced_by(&phone).as_deref(), Some("el_2"));
    // It's only offered. The page stays the one of the first card, and nothing on it can be tapped.
    assert_eq!(phone.page().id, "el_1");
    assert_eq!(phone.offered(), [""; 0]);

    // An answered card wasn't replaced.
    let mut phone = Phone::with(&first);
    phone.lists(&[next]);
    phone.hears(&answered(&first, "deny", Some(OTHER)));
    assert_eq!(replaced_by(&phone), None);
}

/// Each computer counts its cards for itself.
#[test]
fn another_computer_has_no_say() {
    let mut phone = Phone::with(&card());
    let before = phone.page();
    let came = Came {
        computer: "computer-attic".to_owned(),
        ..phone.came(&answered(&card(), "allow", Some(OTHER)))
    };
    phone.does(Event::Came(came));
    let list = phone_approval::Listed {
        computer: "computer-attic".to_owned(),
        cards: vec![],
        age: phone.age(),
    };
    phone.does(Event::Listed(list));
    let other = with(card(), |card| card["elicitationId"] = json!("el_7"));
    phone.hears(&other);
    assert_eq!(phone.page(), before);
}

#[test]
fn a_reading_that_brings_something_else() {
    let mut phone = Phone::new();
    let number = phone.opens(None, "el_1");
    assert_eq!(phone.state(), State::Looking);
    let other = with(card(), |card| card["elicitationId"] = json!("el_7"));
    let end = Reading::Answered(bytes(&json!({"result": other})), phone.age());
    phone.does(Event::Read(number, end));
    assert_eq!(phone.state(), State::Away);
    phone.does(Event::LookAgain);
    phone.reads(&card());
    assert_eq!(phone.state(), OPEN);
}

/// Something came for this card that can't be read. What stands on the page may be wrong.
#[test]
fn a_card_that_cannot_be_read_any_more() {
    let mut phone = Phone::with(&card());
    let came = Came {
        card: json_of(&json!({"elicitationId": "el_1", "state": 5})),
        ..phone.came(&card())
    };
    phone.does(Event::Came(came));
    assert_eq!(phone.state(), State::Unreadable);
    assert_eq!(phone.taps("deny"), []);
    phone.hears(&card());
    assert_eq!(phone.state(), OPEN);
}

#[test]
fn names_come_later() {
    let mut phone = Phone::with(&card());
    let before = phone.page();
    phone.does(Event::Names(Names {
        computer: "attic".to_owned(),
        ..Names::default()
    }));
    let page = phone.page();
    assert_eq!(page.place, Place::On("attic".to_owned()));
    let Some(Who::Fonso(fonso)) = page.who else {
        panic!("a Fonso asks");
    };
    // The card knows a name, too.
    assert_eq!(fonso.name.as_deref(), Some("Lark"));
    assert_eq!(page.version, before.version);
}

/// The computer is always named. As long as nobody has said its name, there's no yes.
#[test]
fn a_computer_without_a_name() {
    let mut phone = Phone::with(&card());
    phone.does(Event::Names(Names::default()));
    phone.waits(SECOND);
    assert_eq!(phone.offered(), ["deny"]);
    let why = phone.page().only_decline;
    assert_eq!(why, Some(phone_approval::OnlyDecline::NoComputerName));
    phone.does(Event::Names(crate::support::names()));
    assert_eq!(phone.taps("allow"), [], "the option is new");
    assert_eq!(phone.offered(), ["allow", "deny"]);
}

/// The computer is unpaired while Android asks for the person. The check closes, and its end does nothing any more.
#[test]
fn a_computer_goes_while_the_person_is_being_checked() {
    let careful = with(card(), |card| card["requirePresence"] = json!(true));
    let mut phone = Phone::with(&careful);
    let check = check_of(&phone.taps("allow")).expect("a check");
    let actions = phone.does(Event::Names(Names::default()));
    assert_eq!(actions, [Action::EndCheck(check)]);
    assert_eq!(phone.state(), OPEN);
    assert_eq!(phone.is_checked(check, Checked::Verified), []);
    assert_eq!(phone.offered(), ["deny"]);
}

/// Something that can't be read, and then another card: the page says that it's another one, and says it only once.
#[test]
fn a_change_behind_something_unreadable() {
    let mut phone = Phone::with(&card());
    phone.hears(&json!({"elicitationId": "el_1", "state": 5}));
    let changed = with(card(), |card| card["prompt"] = json!("Another question"));
    phone.hears(&changed);
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::Changed))
    );
    phone.waits(SECOND);
    let (number, _) = crate::support::answer_of(&phone.taps("allow")).unwrap();
    phone.does(Event::Answered(number, phone_approval::Answered::NotSent));
    assert_eq!(phone.page().line, Some(Line::NotSent));
}

/// A moment from the future would make every later reading look old.
#[test]
fn a_card_from_the_future() {
    let mut phone = Phone::with(&card());
    let wrong = from_before(&phone, &card(), -MINUTE);
    phone.does(wrong);
    phone.lists(&[]);
    phone.reads(&ended(&card(), "withdrawn"));
    assert_eq!(ending(&phone), (Ending::Withdrawn, By::Nobody));
    let mut phone = Phone::with(&card());
    let wrong = from_before(&phone, &card(), -MINUTE);
    phone.does(wrong);
    phone.hears(&with(card(), |card| {
        card["prompt"] = json!("Another question")
    }));
    assert_eq!(phone.page().line, Some(Line::Changed));
}

/// While an answer is on its way the page stands still. What has changed meanwhile is told afterwards.
#[test]
fn a_change_during_the_sending() {
    let mut phone = Phone::with(&card());
    let (number, _) = crate::support::answer_of(&phone.taps("allow")).unwrap();
    phone.waits(SECOND);
    phone.hears(&with(card(), |card| {
        card["prompt"] = json!("Another question")
    }));
    assert!(matches!(phone.state(), State::Sending { .. }));
    phone.does(Event::Answered(number, phone_approval::Answered::NotSent));
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::Changed))
    );
    assert_eq!(phone.taps("allow"), [], "it's a new page");

    // It has left the list meanwhile.
    let mut phone = Phone::with(&card());
    let (number, _) = crate::support::answer_of(&phone.taps("allow")).unwrap();
    phone.lists(&[]);
    let actions = phone.does(Event::Answered(number, phone_approval::Answered::NotSent));
    assert!(matches!(actions[..], [Action::Read(..)]), "{actions:?}");
    assert_eq!(phone.state(), State::Looking);
}

/// The computer takes an answer by its option's id. One that has waited for the connection would then allow what nobody has read.
#[test]
fn an_answer_that_waits_leaves_only_for_what_was_read() {
    let waits = |change: &dyn Fn(&mut Phone)| {
        let mut phone = Phone::with(&card());
        let (number, _) = crate::support::answer_of(&phone.taps("allow")).unwrap();
        assert!(phone.approval.may_leave(number));
        phone.waits(SECOND);
        change(&mut phone);
        phone.approval.may_leave(number)
    };
    let hears = |change: &'static dyn Fn(&mut Value)| {
        waits(&|phone| {
            phone.hears(&with(card(), |card| change(card)));
        })
    };
    assert!(hears(&|_| {}), "the same card once more");
    assert!(!hears(&|card| card["prompt"] = json!("Another question")));
    assert!(!hears(
        &|card| card["options"][0]["label"] = json!("Always allow")
    ));
    assert!(
        !hears(&|card| card["round"] = json!(7)),
        "it was filed again"
    );
    assert!(!hears(&|card| card["state"] = json!("withdrawn")));
    assert!(
        !waits(&|phone| {
            phone.lists(&[]);
        }),
        "it has left the list"
    );

    // Closing the page takes nothing back. Opened again, it knows of the change as soon as the card is read.
    assert!(waits(&|phone| {
        phone.does(Event::Close);
    }));
}
