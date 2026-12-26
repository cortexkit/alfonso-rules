//! Choices on an ordinary card that count on several computers.

use std::collections::BTreeSet;

use p256::ecdsa::Signature;
use phone_approval::{
    Action, Answered, By, End, Ending, Event, Line, NoCheck, NotHere, Pale, ReadId, Reading, Rows,
    SignEnd, SignedLine, Signer, SigningHere, State, Tap, TicksAllow,
};
use phone_signed::{Facts, OnlyNo, OwnName, PublicKey};
use serde_json::{Map, Value, json};

use crate::choice_support::{
    FIRST, asks_always, asks_who, behind, grant, grant_id, question_of, row, to_anna,
};
use crate::signed_support::{all_names, decode, encode, own_key, recorded, sign_of, signer};
use crate::support::{
    MINUTE, OWN, Phone, SECOND, START, answer_of, answered, bytes, check_of, id, read_of, with, yes,
};
use crate::texts::opening_of;

/// Opens this card from the list.
fn opening(phone: &Phone, card: &Value) -> Event {
    Event::Open(phone_approval::Opening {
        computer: crate::support::STUDIO.to_owned(),
        id: id(card).to_owned(),
        card: Some(phone.came(card)),
        names: all_names(),
        own_device: None,
    })
}

/// The sentences on an option.
fn words(phone: &Phone, option: &str) -> Vec<String> {
    let choice = phone.offer(option).signs.and_then(|signs| signs.choice);
    let choice = choice.expect("something stands behind it");
    choice.lines.iter().map(|line| line.text.clone()).collect()
}

/// The sentences of what the ticks allow.
fn said(ticks: Option<&TicksAllow>) -> Vec<String> {
    match ticks {
        Some(TicksAllow::These(grants)) => (grants.iter())
            .flat_map(|its| its.lines.iter())
            .map(|line| line.text.clone())
            .collect(),
        other => panic!("not read: {other:?}"),
    }
}

/// The signature in an answer with one permission, if it's one of these bytes by the phone's key.
fn signature_in(params: &Value, number: u64, bytes: &[u8]) -> Value {
    let [one] = params["grantSignatures"]
        .as_array()
        .expect("one")
        .as_slice()
    else {
        panic!("one permission: {params}")
    };
    assert_eq!(one["grant_id"], json!(grant_id(number)));
    let signature = decode(&one["signature_b64url"]);
    assert!(own_key().fits(bytes, &signature));
    assert_eq!(params.get("userPresence"), None, "the signature says it");
    one["signature_b64url"].clone()
}

// ---- Behind an option ----

#[test]
fn the_words_on_a_choice_are_those_that_are_signed() {
    let mut phone = Phone::signs(&to_anna());
    let offer = phone.offer("always");
    assert_eq!(
        words(&phone, "always"),
        ["Cedar may send email with Gmail to anna@example.com."]
    );
    assert!((offer.is_ready, offer.needs_check, offer.takes_two_taps) == (true, true, false));
    // Nothing that nobody has signed stands on it. The other options are the card's own.
    assert_eq!((offer.label.0.as_str(), &offer.detail), ("", &None));
    assert!(!format!("{:?}", phone.page()).contains("UNSIGNED"));
    assert_eq!(phone.offer("once").label.0, "Send it once");
    let computers = offer.signs.unwrap().choice.unwrap();
    let computers = computers.permission.computers.iter();
    let names: Vec<_> = computers.map(|its| its.name.clone().unwrap()).collect();
    assert_eq!(names, ["studio", "home-pc"]);

    // One tap, one prompt, one answer.
    let sign = phone.asks_to_sign("always");
    let State::Signing { length } = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(length, "always");
    assert!(matches!(
        sign.words.facts.as_deref(),
        Some(Facts::Permission(_))
    ));
    let (number, params) = answer_of(&phone.gives(&sign)).unwrap();
    assert_eq!(params["choiceId"], "always");
    signature_in(&params, 1, &sign.bytes);

    let card = answered(&to_anna(), "always", Some(OWN));
    phone.is_answered(number, yes(&card));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(
        (settled.how, settled.by),
        (Ending::Allowed(None), By::ThisPhone)
    );
    let lines: Vec<&str> = settled.lasting.iter().map(|line| &*line.text).collect();
    assert_eq!(
        lines,
        ["Cedar may send email with Gmail to anna@example.com."]
    );
}

#[test]
fn a_choice_that_cannot_be_signed_stands_there_pale_and_the_others_work() {
    let broken = |change: fn(&mut Value)| with(to_anna(), |card| change(&mut card["options"][1]));
    let unreadable = [
        (
            broken(|option| option["grant"]["record_b64url"] = json!("?")),
            OnlyNo::Unreadable("grant"),
        ),
        (
            with(to_anna(), |card| {
                card["requesterLabel"] = json!("reserved:cerebellum");
            }),
            OnlyNo::Contradiction("requesterLabel"),
        ),
        // Only an ordinary card has such choices.
        (
            with(to_anna(), |card| card["kind"] = json!("tool_permission")),
            OnlyNo::Unreadable("grant"),
        ),
    ];
    for (card, why) in unreadable {
        let mut phone = Phone::with(&card);
        let offer = phone.offer("always");
        assert_eq!(offer.pale, Some(Pale::CannotBeSigned(why)));
        // Only here stands the card's own word, so that somebody sees what is missing. It's on nothing that can be tapped.
        assert_eq!(offer.label.0, "UNSIGNED always");
        assert!(!offer.is_ready);
        assert_eq!(phone.taps("always"), [], "{why:?}");
        let (_, params) = answer_of(&phone.taps("once")).expect("the other one works");
        assert_eq!(params["choiceId"], "once");
    }

    for why in [
        NotHere::Preparing,
        NotHere::NoScreenLock,
        NotHere::NotAccepted,
    ] {
        let mut phone = Phone::signs(&to_anna());
        phone.cannot(why.clone());
        phone.waits(SECOND);
        let offer = phone.offer("always");
        assert_eq!(
            (offer.pale, offer.is_ready),
            (Some(Pale::NotHere(why)), false)
        );
        assert!(phone.offer("once").is_ready && phone.offer("deny").is_ready);
        assert_eq!(phone.taps("always"), []);
        assert!(answer_of(&phone.taps("once")).is_some());
    }
}

/// A newer computer may draw a permission in other words. The option has those that are made from the bytes, and works.
#[test]
fn a_choice_that_is_drawn_in_other_words_can_be_signed() {
    let drawn = with(to_anna(), |card| {
        let grant = &mut card["options"][1]["grant"];
        grant["card"]["title"] = json!("UNSIGNED title");
        grant["card"]["rows"][0]["sends"][0] = json!("UNSIGNED label");
        grant["card"]["new"] = json!(true);
    });
    let without = with(to_anna(), |card| {
        let grant = card["options"][1]["grant"].as_object_mut().unwrap();
        grant.remove("card");
    });
    for (card, thing) in [(drawn, "Gmail"), (without, "@example/plugin-gmail")] {
        let mut phone = Phone::signs(&card);
        assert_eq!(
            words(&phone, "always"),
            [format!(
                "Cedar may send email with {thing} to anna@example.com."
            )]
        );
        assert!(!format!("{:?}", phone.page()).contains("UNSIGNED"));
        phone.asks_to_sign("always");
    }
}

/// The words are read by a person, and that takes time after each change of them.
#[test]
fn a_card_that_is_replaced_needs_a_new_look_and_a_new_signature() {
    let mut phone = Phone::signs(&to_anna());
    let page = phone.page();
    let sign = phone.asks_to_sign("always");
    let other = asks_always(grant(2, &[row("cedar", "press@example.com")], START));
    let actions = phone.hears(&other);
    assert!(actions.contains(&Action::EndSign(sign.id)));
    let late = SignEnd::Signature(own_key().sign(&sign.bytes));
    assert_eq!(answer_of(&phone.does(Event::Signed(sign.id, late))), None);
    assert_eq!(
        words(&phone, "always"),
        ["Cedar may send email with Gmail to press@example.com."]
    );
    // A tap on the old page, and one at once on the new.
    let old = Tap {
        version: page.version,
        choices: page.choices,
        option: "always".to_owned(),
    };
    assert_eq!(phone.does(Event::Tap(old)), []);
    assert_eq!(phone.taps("always"), []);
    phone.waits(SECOND);
    let new = phone.asks_to_sign("always");
    assert_ne!(new.bytes, sign.bytes);
}

/// The names of the computers are among the words that are pressed.
#[test]
fn a_computer_with_another_name_needs_a_new_look() {
    let mut phone = Phone::signs(&to_anna());
    let sign = phone.asks_to_sign("always");
    let mut names = all_names();
    names.computers.own_names = vec![OwnName {
        machine_id: FIRST.to_owned(),
        name: "workshop".to_owned(),
    }];
    let actions = phone.does(Event::Names(names));
    assert!(actions.contains(&Action::EndSign(sign.id)));
    let choice = phone.offer("always").signs.unwrap().choice.unwrap();
    let first = &choice.permission.computers[0];
    assert_eq!(first.name.as_deref(), Some("workshop"));
    assert_eq!(phone.taps("always"), []);
}

/// Another computer is paired whose first hello says the same id. From then on the page names neither, and what was read before doesn't count.
#[test]
fn a_computer_whose_id_another_one_has_too_loses_its_name() {
    let mut phone = Phone::signs(&to_anna());
    let first = |phone: &Phone| {
        let choice = phone.offer("always").signs.unwrap().choice.unwrap();
        choice.permission.computers[0].clone()
    };
    assert_eq!(first(&phone).name.as_deref(), Some("studio"));
    let sign = phone.asks_to_sign("always");
    let mut names = all_names();
    names.computers.own_names = ["studio", "attic"]
        .map(|name| OwnName {
            machine_id: FIRST.to_owned(),
            name: name.to_owned(),
        })
        .into();
    let actions = phone.does(Event::Names(names));
    assert!(actions.contains(&Action::EndSign(sign.id)));
    let computer = first(&phone);
    assert_eq!((&computer.name, computer.needs_id), (&None, true));
    assert_eq!(phone.taps("always"), []);
}

#[test]
fn a_prompt_that_ends_without_a_signature_allows_nothing() {
    let ends = [
        (SignEnd::Cancelled, Line::NothingApproved),
        (
            SignEnd::NotPossible(NoCheck::Other),
            Line::NoCheck(NoCheck::Other),
        ),
        (SignEnd::KeyGone, Line::NoCheck(NoCheck::KeyGone)),
        (
            SignEnd::Signature(own_key().sign(b"something else")),
            Line::Signed(SignedLine::WrongSignature),
        ),
    ];
    for (end, line) in ends {
        let mut phone = Phone::signs(&to_anna());
        let sign = phone.asks_to_sign("always");
        assert_eq!(answer_of(&phone.does(Event::Signed(sign.id, end))), None);
        assert_eq!(phone.page().line, Some(line));
        assert_eq!(phone.state(), State::Open { without: None });
    }
}

/// A check that the card asks for is the signature itself, and nobody is asked twice.
#[test]
fn a_signature_stands_for_the_check() {
    let careful = with(to_anna(), |card| card["requirePresence"] = json!(true));
    let mut phone = Phone::signs(&careful);
    let (_, params) = phone.taps_and_signs("always");
    assert_eq!(params.get("userPresence"), None);
    // The choice without a permission takes the check as before.
    let mut phone = Phone::signs(&careful);
    assert!(check_of(&phone.taps("once")).is_some());
}

/// Seven rows don't fit on the card. The yes waits in the sheet until the last one was on the screen.
#[test]
fn more_than_six_rows_have_to_be_read_to_the_end() {
    let rows = |count: usize| -> Vec<Value> {
        (0..count)
            .map(|number| row("cedar", &format!("p{number}@example.com")))
            .collect()
    };
    let phone = Phone::signs(&asks_always(grant(1, &rows(6), START)));
    let offer = phone.offer("always");
    assert!(offer.is_ready && offer.signs.unwrap().rows.is_none());

    let mut phone = Phone::signs(&asks_always(grant(1, &rows(7), START)));
    let first = rows_of(&phone, "always").unwrap();
    assert!(first.on_a_sheet && !first.was_read);
    let offer = phone.offer("always");
    assert!(!offer.is_ready && offer.waits_for_the_end);
    assert_eq!(phone.offer("always").pale, None);
    assert_eq!(phone.taps("always"), []);
    // One that was read before is of no use for another.
    phone.hears(&asks_always(grant(2, &rows(8), START)));
    phone.does(Event::RowsWereRead(first.id));
    let second = rows_of(&phone, "always").unwrap();
    assert!(second.id != first.id && !second.was_read);
    phone.waits(SECOND);
    phone.does(Event::RowsWereRead(second.id));
    assert!(phone.offer("always").is_ready);
    assert_eq!(phone.taps("always"), [], "the button has just come to life");
    phone.waits(SECOND);
    phone.asks_to_sign("always");
}

fn rows_of(phone: &Phone, option: &str) -> Option<Rows> {
    phone.offer(option).signs.and_then(|signs| signs.rows)
}

/// The rows stand below the ticks, and the button at the foot of the screen. Even a single row could be out of sight, so the yes waits
/// until it was on the screen, and the page says why.
#[test]
fn one_row_behind_a_tick_has_to_be_on_the_screen() {
    let card = asks_who();
    let mut phone = Phone::signs(&card);
    phone.has_a_small_screen = true;
    let is_told = |phone: &mut Phone, ticked: &[&str], number: ReadId| {
        phone.is_told(number, &behind(&card, 1, ticked, START));
        phone.waits(SECOND);
    };
    let (number, _) = phone.ticks(&["cedar"]);
    assert!(!phone.offer("allow").waits_for_the_end, "nothing is there");
    is_told(&mut phone, &["cedar"], number);
    let first = rows_of(&phone, "allow").unwrap();
    assert_eq!((first.on_a_sheet, first.was_read), (false, false));
    let offer = phone.offer("allow");
    assert_eq!((offer.is_ready, offer.waits_for_the_end), (false, true));
    assert_eq!(phone.taps("allow"), []);
    let no = phone.offer("deny");
    assert!(no.is_ready && !no.waits_for_the_end);

    // Other ticks are other words.
    let (number, _) = phone.ticks(&["marble"]);
    is_told(&mut phone, &["cedar", "marble"], number);
    let second = rows_of(&phone, "allow").unwrap();
    assert_ne!(second.id, first.id);
    phone.does(Event::RowsWereRead(first.id));
    phone.waits(SECOND);
    assert_eq!(phone.taps("allow"), []);

    phone.does(Event::RowsWereRead(second.id));
    let offer = phone.offer("allow");
    assert_eq!((offer.is_ready, offer.waits_for_the_end), (true, false));
    assert_eq!(phone.taps("allow"), [], "the button has just come to life");
    phone.waits(SECOND);
    // The same card once more leaves the same words, and they stay read.
    phone.hears(&card);
    assert!(rows_of(&phone, "allow").unwrap().was_read);
    phone.asks_to_sign("allow");

    let mut phone = Phone::signs(&card);
    phone.has_a_small_screen = true;
    let (number, _) = phone.ticks(&["cedar"]);
    is_told(&mut phone, &["cedar"], number);
    assert!(
        answer_of(&phone.taps("deny")).is_some(),
        "a no needs nothing"
    );
}

/// The words of an option's own permission are the button itself. With a tick beside it, the same yes signs more than that.
#[test]
fn an_option_of_its_own_needs_the_rows_of_the_ticks_too() {
    for (own, needs) in [(1, false), (5, false), (6, true)] {
        let rows: Vec<Value> = (0..own)
            .map(|number| row("cedar", &format!("p{number}@example.com")))
            .collect();
        let card = with(asks_who(), |card| {
            card["options"] = asks_always(grant(1, &rows, START))["options"].clone();
            card["signatureList"] = json!(true);
        });
        let mut phone = Phone::signs(&card);
        phone.has_a_small_screen = true;
        assert_eq!(rows_of(&phone, "always"), None);
        assert!(phone.offer("always").is_ready, "{own}");
        let (number, _) = phone.ticks(&["marble"]);
        phone.is_told(number, &behind(&card, 2, &["marble"], START));
        phone.waits(SECOND);
        let always = rows_of(&phone, "always").unwrap();
        let once = rows_of(&phone, "once").unwrap();
        assert_eq!((always.on_a_sheet, once.on_a_sheet), (needs, false));
        // What stands below the ticks is read once for all options. A sheet has more in it, and is read by itself.
        assert_eq!(always.id == once.id, !needs);
        phone.does(Event::RowsWereRead(once.id));
        phone.waits(SECOND);
        assert!(phone.offer("once").is_ready);
        assert_eq!(phone.offer("always").waits_for_the_end, needs, "{own}");
        phone.does(Event::RowsWereRead(always.id));
        phone.waits(SECOND);
        phone.asks_to_sign("always");
    }
}

/// With a text to read first, the yes carries both.
#[test]
fn a_text_to_read_and_a_signature_go_together() {
    let card = with(to_anna(), |card| {
        card["transientPreview"] = json!({"label": "Draft", "bytes": 5});
    });
    let mut phone = Phone::new();
    let actions = phone.does(opening(&phone, &card));
    let (number, _) = opening_of(&actions).expect("it's opened at once");
    phone.reads(&card);
    phone.is_ready();
    let opened = json!({"result": {"label": "Draft", "text": "Hello", "challenge": "word"}});
    let end = phone_approval::TextEnd::Answered(bytes(&opened));
    phone.does(Event::TextCame(number, end));
    phone.waits(SECOND);
    assert_eq!(phone.taps("always"), [], "nobody has read the text");
    phone.does(Event::TextWasRead(number));
    phone.waits(SECOND);
    let sign = phone.asks_to_sign("always");
    // Android's page may end the connection and take the app out of the front.
    phone.does(Event::InFront(false));
    phone.does(Event::ConnectionEnded);
    phone.does(Event::InFront(true));
    let (_, params) = answer_of(&phone.gives(&sign)).expect("it goes out");
    assert_eq!(params["previewChallenge"], "word");
    signature_in(&params, 1, &sign.bytes);
}

/// Changed settings may wait without an end. A permission can't: its record says until when the computers take it in, also where the
/// card itself says nothing.
#[test]
fn a_card_without_an_end_ends_with_its_record_all_the_same() {
    let card = with(to_anna(), |card| {
        card.as_object_mut().unwrap().remove("expiresAtMs");
    });
    let mut phone = Phone::signs(&card);
    assert_eq!(phone.page().end, End::Never);
    phone.asks_to_sign("always");

    let mut phone = Phone::signs(&card);
    phone.passes(2 * 60 * MINUTE);
    phone.is_ready();
    phone.waits(SECOND);
    let actions = phone.taps("always");
    assert_eq!((sign_of(&actions), answer_of(&actions)), (None, None));
    assert!(answer_of(&phone.taps("once")).is_some());
}

/// Only a change of settings names the cards that it stands for, and the page goes over to it. An ordinary card that says the same is
/// never opened in the place of another: somebody could be about to press the yes of the first.
#[test]
fn a_choice_never_gives_way_to_a_card_that_names_it() {
    let mut phone = Phone::signs(&to_anna());
    let sign = phone.asks_to_sign("always");
    let other = with(
        asks_always(grant(2, &[row("cedar", "press@example.com")], START)),
        |card| {
            card["elicitationId"] = json!("el_2");
            card["replaces"] = json!(["el_1"]);
        },
    );
    assert_eq!(phone.hears(&other), []);
    phone.lists(&[to_anna(), other]);
    assert_eq!(phone.page().id, "el_1");
    assert!(answer_of(&phone.gives(&sign)).is_some());

    // A withdrawal is said at once and not only after a wait for a newer one.
    let mut phone = Phone::signs(&to_anna());
    phone.hears(&crate::support::ended(&to_anna(), "withdrawn"));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.how, Ending::Withdrawn);
}

// ---- After a lost answer ----

/// The computer takes the same answer again, and calls another signature a conflict.
#[test]
fn after_a_lost_answer_the_same_bytes_go_again() {
    let card = to_anna();
    let ends = [
        Answered::NotKnown(None),
        // It couldn't look at the signature, has stored nothing, and wants the same answer once more.
        Answered::Refused {
            code: "consent_unavailable".to_owned(),
            message: String::new(),
        },
    ];
    for end in ends {
        let mut phone = Phone::signs(&card);
        let (number, first) = phone.taps_and_signs("always");
        phone.does(Event::Answered(number, end));
        if phone.state() != (State::Open { without: None }) {
            phone.reads(&card);
        }
        assert_eq!(phone.page().line, Some(Line::NotAnswered));
        phone.waits(SECOND);
        let actions = phone.taps("always");
        assert_eq!(sign_of(&actions), None, "nobody is asked again");
        let (number, second) = answer_of(&actions).expect("the same goes again");
        assert_eq!(second, first);
        let recorded = json!({"result": {
            "ok": true, "alreadyAnswered": true, "elicitation": answered(&card, "always", Some(OWN)),
        }});
        phone.is_answered(number, bytes(&recorded));
        assert!(matches!(phone.state(), State::Settled(its) if its.by == By::ThisPhone));
    }
}

/// It's only for the very same yes, and only as long as it may have arrived.
#[test]
fn a_signature_is_never_used_for_anything_else() {
    let card = to_anna();
    let other = asks_always(grant(2, &[row("cedar", "anna@example.com")], START));
    let mut phone = Phone::signs(&card);
    let (number, _) = phone.taps_and_signs("always");
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    phone.reads(&other);
    phone.waits(SECOND);
    phone.asks_to_sign("always");

    // It surely never left. Whoever has the phone by now may be somebody else.
    let mut phone = Phone::signs(&card);
    let (number, _) = phone.taps_and_signs("always");
    phone.does(Event::Answered(number, Answered::NotSent));
    phone.waits(SECOND);
    phone.asks_to_sign("always");

    // The phone has another key by now.
    let mut phone = Phone::signs(&card);
    let (number, _) = phone.taps_and_signs("always");
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    phone.reads(&card);
    let key = crate::signed_support::Key::new(8).public();
    phone.may_sign(SigningHere::Ready(Box::new(Signer { key, ..signer() })));
    phone.waits(SECOND);
    phone.asks_to_sign("always");
}

/// Two options with the same ticks beside them have the same bytes to sign, and still they are two answers.
#[test]
fn another_option_needs_a_signature_of_its_own() {
    let card = with(asks_who(), |card| {
        let wide = json!({"id": "wide", "label": "Allow for everything", "effect": "grant"});
        card["options"].as_array_mut().unwrap().push(wide);
    });
    let mut phone = Phone::signs(&card);
    let (number, _) = phone.ticks(&["cedar"]);
    phone.is_told(number, &behind(&card, 1, &["cedar"], START));
    phone.waits(SECOND);
    let sign = phone.asks_to_sign("allow");
    let (number, _) = answer_of(&phone.gives(&sign)).unwrap();
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    phone.reads(&card);
    phone.waits(SECOND);
    let other = phone.asks_to_sign("wide");
    assert_eq!(other.bytes, sign.bytes);
    phone.does(Event::Signed(other.id, SignEnd::Cancelled));
    phone.waits(SECOND);
    let again = answer_of(&phone.taps("allow"));
    assert_eq!(
        again.expect("the first one is still good").1["choiceId"],
        "allow"
    );
}

// ---- Behind the ticks ----

#[test]
fn the_computer_is_asked_once_after_the_last_tick() {
    let card = asks_who();
    let mut phone = Phone::signs(&card);
    assert_eq!(phone.page().ticks_allow, None);
    assert!(
        phone.offer("allow").is_ready,
        "without a tick it's the plain yes"
    );

    phone.picks("mail", "cedar", true);
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::Reading));
    assert_eq!(question_of(&phone.waits(299)), None);
    phone.picks("mail", "marble", true);
    assert_eq!(question_of(&phone.waits(299)), None);
    let (number, params) = question_of(&phone.waits(1)).expect("now it is");
    assert_eq!(
        params,
        json!({
            "elicitationId": "el_1", "picksDigest": "digest one", "selections": {"mail": ["cedar", "marble"]},
            "clientFeatures": phone_approval::CLIENT_FEATURES,
        })
    );
    // Whatever is tapped meanwhile waits, but for the no.
    phone.waits(SECOND);
    assert_eq!(phone.taps("allow"), []);
    phone.is_told(number, &behind(&card, 1, &["cedar", "marble"], START));
    assert_eq!(
        said(phone.page().ticks_allow.as_ref()),
        [
            "Cedar may send email with Gmail to anna@example.com.",
            "Marble may send email with Gmail to anna@example.com.",
        ]
    );
    // These words have just come, and nobody can have read them.
    assert_eq!(phone.taps("allow"), []);
    phone.waits(700);
    let sign = phone.asks_to_sign("allow");
    let (_, params) = answer_of(&phone.gives(&sign)).unwrap();
    signature_in(&params, 1, &sign.bytes);
    assert_eq!(params["selections"], json!({"mail": ["cedar", "marble"]}));
    assert_eq!(params["picksDigest"], "digest one");
}

/// The rows of earlier ticks, and an answer to an earlier question.
#[test]
fn the_yes_belongs_to_the_ticks_that_its_rows_were_read_for() {
    let card = asks_who();
    let mut phone = Phone::signs(&card);
    let (first, _) = phone.ticks(&["cedar"]);
    phone.is_told(first, &behind(&card, 1, &["cedar"], START));
    phone.waits(SECOND);
    let page = phone.page();

    phone.picks("mail", "marble", true);
    assert!(!phone.offer("allow").is_ready);
    assert_eq!(phone.taps("allow"), [], "nobody has read what this allows");
    // The finger comes down on what was on the screen a moment ago.
    let old = |option: &str| {
        Event::Tap(Tap {
            version: page.version,
            choices: page.choices,
            option: option.to_owned(),
        })
    };
    assert_eq!(phone.does(old("allow")), []);
    let (second, _) = question_of(&phone.waits(300)).unwrap();
    // The tick goes again, and then the answer for two comes.
    phone.picks("mail", "marble", false);
    phone.is_told(second, &behind(&card, 1, &["cedar", "marble"], START));
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::Reading));
    let (third, params) = question_of(&phone.waits(300)).unwrap();
    assert_eq!(params["selections"], json!({"mail": ["cedar"]}));
    // An answer to the first question says nothing about the third.
    phone.is_told(first, &behind(&card, 1, &["cedar"], START));
    assert!(!phone.offer("allow").is_ready);
    phone.is_told(third, &behind(&card, 1, &["cedar"], START));
    phone.waits(SECOND);
    assert_eq!(
        phone.does(old("allow")),
        [],
        "the page has other words since"
    );
    phone.asks_to_sign("allow");
}

/// The rows come while the finger is on its way. The no says nothing about them.
#[test]
fn the_no_waits_for_nothing() {
    let card = asks_who();
    let mut phone = Phone::signs(&card);
    let page = phone.page();
    let (number, _) = phone.ticks(&["cedar"]);
    phone.is_told(number, &behind(&card, 1, &["cedar"], START));
    let (_, params) = answer_of(&phone.does(Event::Tap(Tap {
        version: page.version,
        choices: page.choices,
        option: "deny".to_owned(),
    })))
    .expect("the no goes out");
    let members: BTreeSet<&str> = (params.as_object().unwrap().keys())
        .map(String::as_str)
        .collect();
    let expected = ["choiceId", "clientFeatures", "elicitationId"];
    assert_eq!(members, expected.into());
}

#[test]
fn ticks_with_nothing_behind_them_give_the_plain_yes() {
    let card = asks_who();
    let mut phone = Phone::signs(&card);
    let (_, params) = answer_of(&phone.taps("allow")).expect("nobody is ticked");
    assert_eq!(params["selections"], json!({"mail": []}));
    assert_eq!(params.get("grantSignatures"), None);

    let mut phone = Phone::signs(&card);
    let (number, _) = phone.ticks(&["birch"]);
    phone.is_told(number, &behind(&card, 1, &["birch"], START));
    assert_eq!(phone.page().ticks_allow, None);
    phone.waits(SECOND);
    let (_, params) = answer_of(&phone.taps("allow")).expect("nothing is to be signed");
    assert_eq!(params["selections"], json!({"mail": ["birch"]}));
    assert_eq!(params.get("grantSignatures"), None);
}

/// "Couldn't read what this allows. Try again."
#[test]
fn without_an_answer_there_is_no_yes() {
    let card = asks_who();
    type Ends = fn(&mut Phone, phone_approval::ReadId);
    let ends: [Ends; 4] = [
        |phone, number| {
            phone.does(Event::Read(number, Reading::Failed));
        },
        // An older computer doesn't know the question.
        |phone, number| {
            let end = Reading::Refused("unknown_method".to_owned(), phone.age());
            phone.does(Event::Read(number, end));
        },
        |phone, number| {
            let end = Reading::Answered(b"?".to_vec(), phone.age());
            phone.does(Event::Read(number, end));
        },
        // Nothing ever comes.
        |phone, _| {
            phone.waits(MINUTE);
        },
    ];
    for end in ends {
        let mut phone = Phone::signs(&card);
        let (number, _) = phone.ticks(&["cedar"]);
        end(&mut phone, number);
        assert_eq!(phone.page().ticks_allow, Some(TicksAllow::NotRead));
        phone.waits(SECOND);
        assert_eq!(phone.taps("allow"), []);
        assert!(phone.offer("deny").is_ready);
        let (again, _) = question_of(&phone.does(Event::LookAgain)).expect("another try");
        phone.is_told(again, &behind(&card, 1, &["cedar"], START));
        phone.waits(SECOND);
        phone.asks_to_sign("allow");
    }
    // What isn't understood whole isn't signed, however often it's tapped.
    let mut phone = Phone::signs(&card);
    let (number, _) = phone.ticks(&["cedar"]);
    phone.is_told(number, &behind(&card, 1, &["cedar", "marble"], START));
    let why = OnlyNo::Contradiction("holder");
    assert_eq!(
        phone.page().ticks_allow,
        Some(TicksAllow::CannotBeSigned(why))
    );
    phone.waits(SECOND);
    assert_eq!(phone.taps("allow"), []);
}

/// A tick while Android asks would be another yes. The page takes none then, and a changed card ends the prompt.
#[test]
fn nothing_can_be_ticked_under_the_prompt() {
    let card = asks_who();
    let mut phone = Phone::signs(&card);
    let (number, _) = phone.ticks(&["cedar"]);
    phone.is_told(number, &behind(&card, 1, &["cedar"], START));
    phone.waits(SECOND);
    let sign = phone.asks_to_sign("allow");
    phone.picks("mail", "marble", true);
    assert_eq!(phone.page().sections[0].chosen, ["cedar"]);

    let other = with(card, |card| card["picksDigest"] = json!("digest two"));
    let actions = phone.hears(&other);
    assert!(actions.contains(&Action::EndSign(sign.id)));
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::Reading));
    let (_, params) = question_of(&actions).expect("it's asked anew at once");
    assert_eq!(params["picksDigest"], "digest two");
    phone.waits(SECOND);
    assert_eq!(phone.taps("allow"), []);
}

/// An option and a tick together are two things, and both go under one signature. Its computer has to take that.
#[test]
fn an_option_and_a_tick_go_under_one_signature() {
    let both = |takes_a_list: bool| {
        with(asks_who(), |card| {
            card["options"] = to_anna()["options"].clone();
            if takes_a_list {
                card["signatureList"] = json!(true);
            }
        })
    };
    let ticked = |card: &Value| {
        let mut phone = Phone::signs(card);
        let (number, _) = phone.ticks(&["marble"]);
        phone.is_told(number, &behind(card, 2, &["marble"], START));
        phone.waits(SECOND);
        phone
    };
    let mut phone = ticked(&both(true));
    let sign = phone.asks_to_sign("always");
    let Some(Facts::Permissions(all)) = sign.words.facts.as_deref() else {
        panic!("{:?}", sign.words)
    };
    assert_eq!(all.len(), 2);
    let (_, params) = answer_of(&phone.gives(&sign)).unwrap();
    let list = &params["grantListSignature"];
    assert_eq!(list["digests"].as_array().unwrap().len(), 2);
    assert!(own_key().fits(&sign.bytes, &decode(&list["signature_b64url"])));
    assert_eq!(params.get("grantSignatures"), None);
    // The option without a permission has only the tick to sign.
    let mut phone = ticked(&both(true));
    let sign = phone.asks_to_sign("once");
    let (_, params) = answer_of(&phone.gives(&sign)).unwrap();
    signature_in(&params, 2, &sign.bytes);

    let mut phone = ticked(&both(false));
    assert_eq!(phone.offer("always").pale, Some(Pale::ComputerTooOld));
    assert_eq!(phone.taps("always"), []);
    assert_eq!(phone.offer("once").pale, None, "one thing needs no list");
    // The computer was updated. No notice comes for it, so the card is read when the person comes back.
    assert!(read_of(&phone.does(Event::LookAgain)).is_some());
    phone.reads(&both(true));
    phone.waits(SECOND);
    phone.asks_to_sign("always");
}

/// What the card itself has ticked in advance is asked for as soon as the page is there.
#[test]
fn what_is_ticked_in_advance_is_asked_for_at_once() {
    let card = with(asks_who(), |card| {
        card["cardPicks"]["sections"][0]["preselected"] = json!(["cedar"]);
    });
    let mut phone = Phone::new();
    let actions = phone.does(opening(&phone, &card));
    let (_, params) = question_of(&actions).expect("asked at once");
    assert_eq!(params["selections"], json!({"mail": ["cedar"]}));
}

/// The yes of a section with too few ticks can't be given, and the computer wouldn't take the question either.
#[test]
fn ticks_that_do_not_fit_are_not_asked_for() {
    let card = with(asks_who(), |card| {
        card["cardPicks"]["sections"][0]["min"] = json!(2);
    });
    let mut phone = Phone::signs(&card);
    phone.picks("mail", "cedar", true);
    assert_eq!(question_of(&phone.waits(SECOND)), None);
    assert_eq!(phone.page().ticks_allow, None);
    assert!(!phone.offer("allow").is_ready);
    phone.picks("mail", "marble", true);
    assert!(question_of(&phone.waits(SECOND)).is_some());
}

// ---- As it was recorded ----

pub fn small(signature: &Value) -> Value {
    let signature = Signature::from_der(&decode(signature)).unwrap();
    let signature = signature.normalize_s().unwrap_or(signature);
    encode(signature.to_der().as_bytes())
}

pub fn without_features(params: &Value) -> Map<String, Value> {
    let mut params = params.as_object().unwrap().clone();
    assert!(params.remove("clientFeatures").is_some());
    params
}

/// The parameters of a recorded call as this phone sends them: with the ticks in the order of the card, and with the smaller one of
/// the two forms that a signature has.
pub fn as_sent(params: &Value) -> Map<String, Value> {
    let mut params = without_features(params);
    for ticks in params
        .get_mut("selections")
        .and_then(Value::as_object_mut)
        .into_iter()
        .flat_map(|all| all.values_mut())
    {
        let order = ["cedar", "marble", "birch"];
        let place = |its: &Value| order.iter().position(|id| *its == json!(id));
        ticks.as_array_mut().unwrap().sort_by_key(place);
    }
    if let Some(one) = params.get_mut("grantSignatures") {
        one[0]["signature_b64url"] = small(&one[0]["signature_b64url"]);
    }
    if let Some(list) = params.get_mut("grantListSignature") {
        list["signature_b64url"] = small(&list["signature_b64url"]);
    }
    params
}

/// Opens a recorded card at the time of its recording, for a phone with the recorded key.
fn opens_recorded(case: &Value) -> Phone {
    let card = &case["get"]["reply"]["result"];
    let mut phone = Phone::new();
    phone.now.real = 10_000 - SECOND;
    phone.opens(Some(card), id(card));
    phone.reads(card);
    if phone.approval.signs_for().is_some()
        && let Some(signed) = case.get("signed")
    {
        let key = PublicKey::new(&decode(&signed["public_key_b64url"])).unwrap();
        phone.may_sign(SigningHere::Ready(Box::new(Signer {
            key,
            pairing: None,
            session: None,
        })));
    }
    phone.waits(SECOND);
    phone
}

/// Ticks what was ticked there, compares the question for it, and gives the recorded reply.
pub fn ticks_as_recorded(phone: &mut Phone, asked: &Value) {
    let ticks = asked["params"]["selections"].as_object().unwrap();
    for (section, ticked) in ticks {
        for id in ticked.as_array().unwrap() {
            phone.picks(section, id.as_str().unwrap(), true);
        }
    }
    if ticks.values().all(|ticked| ticked == &json!([])) {
        return;
    }
    let (number, params) = question_of(&phone.waits(300)).expect("the computer is asked");
    assert_eq!(without_features(&params), as_sent(&asked["params"]));
    phone.does(Event::Read(
        number,
        Reading::Answered(bytes(&asked["reply"]), phone.age()),
    ));
    phone.waits(SECOND);
}

/// The answer that goes out for a tap, with the recorded signature if it takes one.
fn answers_as_recorded(phone: &mut Phone, params: &Value) -> (phone_approval::AnswerId, Value) {
    let signs = phone.offer(params["choiceId"].as_str().unwrap()).signs;
    if let Some(rows) = signs.and_then(|signs| signs.rows) {
        // Nine permissions don't fit on the card.
        phone.does(Event::RowsWereRead(rows.id));
        phone.waits(SECOND);
    }
    let actions = phone.taps(params["choiceId"].as_str().unwrap());
    let signature = [
        &params["grantSignatures"][0]["signature_b64url"],
        &params["grantListSignature"]["signature_b64url"],
    ];
    let signature = signature.into_iter().find(|its| its.is_string());
    let actions = match (sign_of(&actions), signature) {
        (Some(sign), Some(signature)) => {
            let end = SignEnd::Signature(decode(signature));
            phone.does(Event::Signed(sign.id, end))
        }
        (None, None) => actions,
        (sign, _) => panic!("{sign:?} for {params}\n{:#?}", phone.page()),
    };
    answer_of(&actions).unwrap_or_else(|| panic!("{actions:?}\n{:#?}", phone.page()))
}

#[test]
fn every_recorded_answer_of_the_phone_goes_out_as_recorded() {
    let all = recorded("option-grant-v1/phone.json");
    let mut told = Vec::new();
    for (name, case) in all.as_object().unwrap() {
        let Some(answer) = case.get("answer") else {
            continue;
        };
        if name == "option_as_local_choice" {
            // An app that doesn't declare the feature. This one never answers so.
            continue;
        }
        let mut phone = opens_recorded(case);
        if let Some(asked) = case.get("picked_grants") {
            ticks_as_recorded(&mut phone, asked);
        }
        let (number, params) = answers_as_recorded(&mut phone, &answer["params"]);
        assert_eq!(
            params["clientFeatures"],
            json!(phone_approval::CLIENT_FEATURES)
        );
        assert_eq!(
            without_features(&params),
            as_sent(&answer["params"]),
            "{name}"
        );
        // The computer keeps the ticks as they were sent, and there they were sent in another order.
        let reply = with(answer["reply"].clone(), |reply| {
            if let Some(sent) = params.get("selections") {
                reply["result"]["elicitation"]["selections"] = sent.clone();
            }
        });
        phone.is_answered(number, bytes(&reply));
        let State::Settled(settled) = phone.state() else {
            panic!("{name}: {:?}", phone.state())
        };
        assert_eq!(settled.by, By::ThisPhone, "{name}");
        let how = format!("{:?}", settled.how);
        assert_eq!(
            how.starts_with("Allowed"),
            name != "option_declined",
            "{name}"
        );
        told.push((name.as_str(), settled.lasting.len()));
    }
    // How many sentences the page has for what was allowed for good. What was ticked isn't on the card any more.
    let expected = [
        ("filed_again", 1),
        ("nine_sections", 0),
        ("option", 1),
        ("option_declined", 0),
        ("option_that_replaces", 1),
        ("option_with_check", 1),
        ("option_with_two_rows", 2),
        ("section", 0),
        ("section_nobody", 0),
    ];
    assert_eq!(told, expected);
}

#[test]
fn every_recorded_refusal_of_an_answer_ends_as_what_it_is() {
    let all = recorded("option-grant-v1/phone.json");
    let refused = |case: &str, call: &str| {
        let case = &all[case];
        let mut phone = opens_recorded(case);
        if let Some(asked) = case.get("picked_grants") {
            ticks_as_recorded(&mut phone, asked);
        }
        let (number, _) = answers_as_recorded(&mut phone, &case["answer"]["params"]);
        let reply = &case[call]["reply"];
        let end = match reply.get("error") {
            Some(error) => Answered::Refused {
                code: error["code"].as_str().unwrap().to_owned(),
                message: error["message"].as_str().unwrap().to_owned(),
            },
            None => Answered::Answered(bytes(reply), phone.age()),
        };
        let actions = phone.does(Event::Answered(number, end));
        (phone, actions)
    };
    // Whatever was wrong with the signature, nothing was allowed, and the card is read before anything else is tapped.
    for call in [
        "answer_without_signature_refused",
        "old_reader_signature_refused",
        "signature_for_another_choice_refused",
    ] {
        let (phone, actions) = refused("option", call);
        assert!(read_of(&actions).is_some(), "{call}");
        assert_eq!(phone.state(), State::Looking);
        assert_eq!(phone.page().line, Some(Line::NotOffered), "{call}");
    }
    // Another signature was first: it's allowed.
    let (phone, _) = refused("option", "other_signature_conflict");
    assert!(matches!(phone.state(), State::Settled(_)));
    let (phone, _) = refused("option", "same_answer_again");
    assert!(matches!(phone.state(), State::Settled(its) if its.by == By::ThisPhone));
    // The computer doesn't know the key that has signed.
    let (phone, _) = refused("option_with_check", "answer_with_wrong_signature");
    assert_eq!(phone.state(), State::Open { without: None });
    assert_eq!(
        phone.page().line,
        Some(Line::Signed(SignedLine::NotVerified))
    );
    // It can't ask just now, and wants the same answer again.
    let (mut phone, _) = refused("option_with_check", "answer_without_key_book");
    assert_eq!(phone.page().line, Some(Line::NotAnswered));
    phone.waits(SECOND);
    let (_, params) = answer_of(&phone.taps("always_exact")).expect("the same again");
    let expected = &all["option_with_check"]["answer"]["params"];
    assert_eq!(without_features(&params), as_sent(expected));
}

#[test]
fn every_recorded_refusal_of_the_question_ends_as_what_it_is() {
    let all = recorded("option-grant-v1/phone.json");
    let case = &all["section_refusals"];
    let get = &all["section_refusals"]["picked_grants_with_old_digest"]["reply"]["result"];
    let card = with(get["elicitation"].clone(), |card| {
        card["signatureList"] = json!(true);
    });
    let asks = |card: &Value| {
        let mut phone = Phone::new();
        phone.now.real = 10_000;
        phone.opens(Some(card), id(card));
        phone.reads(card);
        phone.is_ready();
        phone.waits(SECOND);
        phone.picks("chat", "cedar", true);
        let (number, _) = question_of(&phone.waits(300)).unwrap();
        (phone, number)
    };
    let ends = |phone: &mut Phone, number, call: &str| {
        let reply = &case[call]["reply"];
        let end = match reply.get("error") {
            Some(error) => {
                let code = error["code"].as_str().unwrap().to_owned();
                Reading::Refused(code, phone.age())
            }
            None => Reading::Answered(bytes(reply), phone.age()),
        };
        phone.does(Event::Read(number, end))
    };
    // The card was another one. The one that came along is shown, and what is ticked is asked for anew.
    let old = with(card.clone(), |card| card["picksDigest"] = json!("picks-0"));
    let (mut phone, number) = asks(&old);
    let actions = ends(&mut phone, number, "picked_grants_with_old_digest");
    assert_eq!(phone.page().line, Some(Line::Changed));
    let (_, params) = question_of(&actions).expect("asked anew");
    assert_eq!(params["picksDigest"], "picks-1");

    let (mut phone, number) = asks(&card);
    ends(&mut phone, number, "picked_grants_with_unknown_option");
    let section = "gmail".to_owned();
    assert_eq!(phone.page().line, Some(Line::WrongChoices { section }));
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::NotRead));

    let (mut phone, number) = asks(&card);
    ends(&mut phone, number, "picked_grants_without_feature");
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::NotRead));
    phone.waits(SECOND);
    assert_eq!(phone.taps("install"), []);
}

/// Neither the signature nor the bytes to sign stand in any `Debug`.
#[test]
fn nothing_of_a_signature_is_written_out() {
    let mut phone = Phone::signs(&to_anna());
    let sign = phone.asks_to_sign("always");
    let actions = phone.gives(&sign);
    let (number, params) = answer_of(&actions).unwrap();
    let signature = params["grantSignatures"][0]["signature_b64url"].clone();
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    let written = format!("{actions:?} {:?} {:?}", phone.approval, phone.page());
    assert!(!written.contains(signature.as_str().unwrap()));
}
