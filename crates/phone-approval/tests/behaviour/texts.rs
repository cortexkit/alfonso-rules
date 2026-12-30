//! Cards with a text that has to be read first: when it's opened, when a yes is there, what the yes carries, and what drops the
//! text again.

use phone_approval::{
    Action, AnswerId, Answered, By, Checked, Ending, Event, Line, OnlyDecline, OpenedText,
    Paragraph, Part, State, TextEnd, TextId, TextIs,
};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{
    Phone, SECOND, START, answer_of, answered, bytes, card, check_of, ended, no, read_of, with, yes,
};

const TEXT: &str = "To: \"Zoë\" <zoe@example.com>\nSubject: Café\n\n\tHi Zoë";
const WORD: &str = "a-challenge";
const YES: &str = "allow";
const NO: &str = "deny";

/// An ordinary card that has this text.
fn with_text(text: &str) -> Value {
    with(card(), |card| {
        card["transientPreview"] = json!({"label": "Draft", "bytes": text.len()});
    })
}

fn mail() -> Value {
    with_text(TEXT)
}

fn body(label: &str, text: &str, challenge: &str) -> TextEnd {
    let result = json!({"label": label, "text": text, "challenge": challenge});
    TextEnd::Answered(bytes(&json!({ "result": result })))
}

/// The opening that begins, with its parameters.
pub fn opening_of(actions: &[Action]) -> Option<(TextId, Value)> {
    actions.iter().find_map(|action| match action {
        Action::OpenText(number, call) => {
            let names = (call.service, call.operation);
            assert_eq!(names, ("cingulate", "consent.preview_open"));
            let params = serde_json::from_str(&call.params).expect("the parameters are JSON");
            Some((*number, params))
        }
        _ => None,
    })
}

/// The text that is handed out.
fn shown_in(actions: &[Action]) -> Option<&OpenedText> {
    actions.iter().find_map(|action| match action {
        Action::ShowText(text) => Some(&**text),
        _ => None,
    })
}

/// The paragraphs as one text again.
fn joined(paragraphs: &[Paragraph]) -> String {
    let lines = paragraphs.iter().map(|paragraph| {
        let parts = paragraph.parts.iter();
        parts
            .map(|(Part::Words(part) | Part::Code(part) | Part::Lookalike(part))| part.as_str())
            .collect::<String>()
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// The card on a page that has just been read. Its text is being opened.
fn opens(card: &Value) -> (Phone, TextId) {
    let mut phone = Phone::new();
    let id = card["elicitationId"].as_str().unwrap();
    phone.opens(None, id);
    let actions = phone.reads(card);
    let (number, _) = opening_of(&actions).expect("it's opened by itself");
    assert_eq!(is(&phone), TextIs::Opening);
    (phone, number)
}

fn is(phone: &Phone) -> TextIs {
    phone.page().text.expect("the card has a text").is
}

fn comes(phone: &mut Phone, number: TextId, text: &str) {
    let actions = phone.does(Event::TextCame(number, body("Draft", text, WORD)));
    let shown = shown_in(&actions).expect("it's handed out");
    assert_eq!(shown.number, number);
}

fn is_read(phone: &mut Phone, number: TextId) {
    assert_eq!(phone.does(Event::TextWasRead(number)), []);
    phone.waits(SECOND);
}

/// The card with its text read to the end.
fn read(card: &Value) -> (Phone, TextId) {
    let (mut phone, number) = opens(card);
    comes(&mut phone, number, TEXT);
    is_read(&mut phone, number);
    (phone, number)
}

/// The yes goes out at the tap.
fn allows(phone: &mut Phone) -> (AnswerId, Value) {
    let actions = phone.taps(YES);
    answer_of(&actions).expect("it goes out")
}

fn cannot_allow(phone: &mut Phone) {
    phone.waits(SECOND);
    if phone.offered().iter().any(|offer| offer == YES) {
        assert!(!phone.offer(YES).is_ready);
    }
    assert_eq!(phone.taps(YES), []);
    assert!(phone.offer(NO).is_ready, "the no is always there");
}

fn without_features(params: &Value) -> Value {
    with(params.clone(), |params| {
        params.as_object_mut().unwrap().remove("clientFeatures");
    })
}

// ---- The way of a yes ----

/// An option that asks for a check. An app that doesn't declare the feature doesn't get it at all, and nobody would see that
/// something is missing.
#[test]
fn a_choice_that_asks_for_the_check_is_there_and_answered_with_it() {
    let has = |feature| phone_approval::CLIENT_FEATURES.contains(&feature);
    assert!(has("option-presence") && has("option-grant"));
    let all = sample("option-presence-v1/phone.json");
    let without = &all["old_reader_get"]["reply"]["result"];
    let opens_then = |card: &Value| {
        let mut phone = Phone::new();
        phone.now.real = 10_000;
        phone.opens(None, "el_1");
        let (number, _) = opening_of(&phone.reads(card)).expect("its text is opened by itself");
        (phone, number)
    };
    let (phone, _) = opens_then(without);
    assert_eq!(phone.offered(), ["approve", "deny"]);

    let (mut phone, number) = opens_then(&all["get"]["reply"]["result"]);
    assert_eq!(phone.offered(), ["approve", "always_exact", "deny"]);
    let opened = TextEnd::Answered(bytes(&all["preview_open"]["reply"]));
    phone.does(Event::TextCame(number, opened));
    is_read(&mut phone, number);
    assert!(phone.offer("always_exact").needs_check);
    let actions = phone.taps("always_exact");
    assert_eq!(answer_of(&actions), None);
    let check = check_of(&actions).expect("Android is asked");
    let (_, params) = answer_of(&phone.is_checked(check, Checked::Verified)).expect("it goes out");
    let mut expected = all["answer"]["params"].clone();
    expected["clientFeatures"] = json!(phone_approval::CLIENT_FEATURES);
    assert_eq!(params, expected);
}

/// Every recorded walk, from the card to the end of its yes and of its no.
#[test]
fn the_recorded_ways() {
    let once = sample("transient-preview-once-v1/phone.json");
    for (steps, yes) in [
        (sample("transient-preview-v1/phone.json"), "create_once"),
        (
            sample("transient-preview-v1/cut-notice.json"),
            "create_once",
        ),
        (
            sample("transient-preview-v1/mail-sized.json"),
            "create_once",
        ),
        (once["new_reader"].clone(), "send"),
        (once["old_reader"].clone(), "send"),
    ] {
        let card = &steps["get"]["reply"]["result"];
        let mut phone = Phone::new();
        phone.now.real = 10_000;
        phone.opens(None, "el_1");
        let (number, params) = opening_of(&phone.reads(card)).unwrap();
        let recorded = &steps["preview_open"];
        assert_eq!(
            without_features(&params),
            without_features(&recorded["params"])
        );
        let end = TextEnd::Answered(bytes(&recorded["reply"]));
        let actions = phone.does(Event::TextCame(number, end));
        let text = shown_in(&actions).expect("it's handed out");
        let filed = &recorded["reply"]["result"]["text"];
        assert_eq!(joined(&text.paragraphs), filed.as_str().unwrap());
        phone.waits(SECOND);
        assert_eq!(phone.taps(yes), [], "nobody has read it yet");

        is_read(&mut phone, number);
        let actions = phone.taps(yes);
        let (answer, params) = answer_of(&actions).unwrap();
        let recorded = &steps["approve"];
        assert_eq!(
            without_features(&params),
            without_features(&recorded["params"])
        );
        phone.is_answered(answer, bytes(&recorded["reply"]));
        let State::Settled(settled) = phone.state() else {
            panic!("{:?}", phone.state())
        };
        assert!(matches!(settled.how, Ending::Allowed(Some(_))));
        assert_eq!(phone.page().text, None);
    }
    // The no doesn't wait for the text, and carries nothing of it.
    let decline = &sample("transient-preview-once-v1/decline.json")["decline"];
    let card = &once["new_reader"]["get"]["reply"]["result"];
    let mut phone = Phone::new();
    phone.now.real = 10_000;
    phone.opens(None, "el_1");
    phone.reads(card);
    phone.waits(SECOND);
    let (_, params) = answer_of(&phone.taps("deny")).unwrap();
    assert_eq!(
        without_features(&params),
        without_features(&decline["params"])
    );
}

#[test]
fn recorded_mail_send_offers_the_body_and_checks_the_wider_yes() {
    let gmail = "gmail-send-card-served-v2";
    for (folder, name, get, open) in [
        (gmail, "phone-answer", "phone-get", "phone-preview-open"),
        (
            "apple-mail-send-card-served-v1",
            "phone-answer",
            "phone-get",
            "phone-preview-open",
        ),
        (
            gmail,
            "always-allow-phone-answer-send",
            "always-allow-phone-get",
            "always-allow-phone-preview-open",
        ),
        (
            gmail,
            "always-allow-phone-answer",
            "always-allow-phone-get",
            "always-allow-phone-preview-open",
        ),
    ] {
        let card = sample(&format!("{folder}/{get}.json"))["reply"]["result"].clone();
        let opened = sample(&format!("{folder}/{open}.json"));
        let expected = sample(&format!("{folder}/{name}.json"));
        let option = expected["params"]["choiceId"].as_str().unwrap();
        let mut phone = Phone::new();
        phone.now.real = card["createdAtMs"].as_i64().unwrap();
        phone.opens(None, card["elicitationId"].as_str().unwrap());
        let (text, params) = opening_of(&phone.reads(&card)).unwrap();
        assert_eq!(
            without_features(&params),
            without_features(&opened["params"])
        );
        let actions = phone.does(Event::TextCame(
            text,
            TextEnd::Answered(bytes(&opened["reply"])),
        ));
        assert_eq!(
            joined(&shown_in(&actions).unwrap().paragraphs),
            opened["reply"]["result"]["text"]
        );
        phone.waits(SECOND);
        assert!(phone.taps(option).is_empty());
        is_read(&mut phone, text);
        let mut actions = phone.taps(option);
        if phone.offer(option).is_armed {
            assert!(actions.is_empty());
            phone.waits(SECOND);
            actions = phone.taps(option);
        }
        let check = check_of(&actions);
        assert_eq!(
            check.is_some(),
            expected["params"]["userPresence"] == "verified"
        );
        if let Some(check) = check {
            let refusal = sample(&format!(
                "{folder}/always-allow-phone-answer-unverified.json"
            ));
            assert_eq!(
                refusal["reply"]["result"]["code"],
                "elicitation_presence_required"
            );
            actions = phone.is_checked(check, Checked::Verified);
        }
        let (answer, params) = answer_of(&actions).unwrap();
        assert_eq!(
            without_features(&params),
            without_features(&expected["params"])
        );
        phone.is_answered(answer, bytes(&expected["reply"]));
        assert!(matches!(phone.state(), State::Settled(_)));
        assert!(phone.page().text.is_none());
    }
}

/// The two reasons why the button can't be tapped yet are told apart, and a button that has just come can't be tapped at once.
#[test]
fn a_yes_is_there_when_the_end_was_on_the_screen() {
    let (mut phone, number) = opens(&mail());
    cannot_allow(&mut phone);
    comes(&mut phone, number, TEXT);
    let here = |was_read| TextIs::Here {
        text: number,
        was_read,
    };
    assert_eq!(is(&phone), here(false));
    cannot_allow(&mut phone);
    phone.does(Event::TextWasRead(TextId(number.0 + 1)));
    assert_eq!(is(&phone), here(false), "that was another text");
    phone.does(Event::TextWasRead(number));
    assert_eq!(is(&phone), here(true));
    assert!(phone.offer(YES).is_ready);
    assert_eq!(phone.taps(YES), [], "the button has just changed");
    phone.waits(SECOND);
    let (_, params) = allows(&mut phone);
    assert_eq!(params["previewChallenge"], WORD);
}

/// "Verify it's you" takes the app out of the front, and the connection can break behind it. The yes needs the challenge after it.
#[test]
fn during_a_check_the_text_stays() {
    let presence = with(mail(), |card| card["requirePresence"] = json!(true));
    let (mut phone, number) = read(&presence);
    let check = check_of(&phone.taps(YES)).unwrap();
    phone.does(Event::InFront(false));
    phone.does(Event::ConnectionEnded);
    let here = TextIs::Here {
        text: number,
        was_read: true,
    };
    assert_eq!(is(&phone), here);
    phone.does(Event::InFront(true));
    let actions = phone.is_checked(check, Checked::Verified);
    let (_, params) = answer_of(&actions).unwrap();
    assert_eq!(params["previewChallenge"], WORD);
    assert_eq!(params["userPresence"], "verified");

    // Whoever cancels it has still read the text.
    let (mut phone, _) = read(&presence);
    let check = check_of(&phone.taps(YES)).unwrap();
    phone.is_checked(check, Checked::Cancelled);
    phone.waits(SECOND);
    assert!(check_of(&phone.taps(YES)).is_some());

    // But if the app is in the back by then, the text goes.
    let (mut phone, _) = read(&presence);
    let check = check_of(&phone.taps(YES)).unwrap();
    phone.does(Event::InFront(false));
    phone.is_checked(check, Checked::Cancelled);
    assert_eq!(is(&phone), TextIs::Opening);
    assert!(opening_of(&phone.does(Event::InFront(true))).is_some());
}

/// The whole text was read, and the yes allows it a single time. So a second tap would only be in the way.
#[test]
fn a_complete_text_spares_the_second_tap_of_a_single_yes() {
    for (complete, once, taps) in [
        (true, true, 1),
        (true, false, 2),
        (false, true, 2),
        (false, false, 2),
    ] {
        let card = with(mail(), |card| {
            if complete {
                card["transientPreview"]["complete"] = json!(true);
            }
            card["options"][0]["group"] = json!("danger");
            if once {
                card["options"][0]["once"] = json!(true);
            }
        });
        let (mut phone, _) = read(&card);
        let offer = phone.offer(YES);
        assert_eq!(
            (offer.is_dangerous, offer.takes_two_taps),
            (true, taps == 2)
        );
        if taps == 2 {
            assert_eq!(phone.taps(YES), []);
            phone.waits(SECOND);
        }
        allows(&mut phone);
    }
}

// ---- What drops it ----

/// Something that drops a text.
type Way = dyn Fn(&mut Phone) -> Vec<Action>;

#[test]
fn the_back_the_connection_and_another_card_drop_the_text() {
    let leaves = |phone: &mut Phone| {
        phone.does(Event::InFront(false));
        assert_eq!(phone.waits(SECOND), [], "nothing is opened in the back");
        phone.does(Event::LookAgain);
        phone.does(Event::InFront(true))
    };
    let breaks = |phone: &mut Phone| phone.does(Event::ConnectionEnded);
    let changes = |phone: &mut Phone| {
        phone.hears(&with(mail(), |card| {
            card["prompt"] = json!("Send another mail?")
        }))
    };
    let becomes_longer = |phone: &mut Phone| phone.hears(&with_text("another text"));
    let ways: [&Way; 4] = [&leaves, &breaks, &changes, &becomes_longer];
    for (place, happens) in ways.into_iter().enumerate() {
        // The text was read, it's there, or it's on its way.
        for step in 0..3 {
            let (mut phone, old) = opens(&mail());
            if step > 0 {
                comes(&mut phone, old, TEXT);
            }
            if step > 1 {
                is_read(&mut phone, old);
            }
            let actions = happens(&mut phone);
            let (new, _) = opening_of(&actions).unwrap_or_else(|| panic!("{place} {step}"));
            assert_ne!(new, old);
            assert_eq!(is(&phone), TextIs::Opening);
            // What still comes of the old one is thrown away.
            let late = phone.does(Event::TextCame(old, body("Draft", TEXT, WORD)));
            assert_eq!(late, []);
            phone.does(Event::TextWasRead(old));
            cannot_allow(&mut phone);
            let text = if place == 3 { "another text" } else { TEXT };
            comes(&mut phone, new, text);
            cannot_allow(&mut phone);
            is_read(&mut phone, new);
            allows(&mut phone);
        }
    }
}

/// A list or a reading that says the same is no reason to begin again.
#[test]
fn the_same_card_keeps_the_text() {
    let (mut phone, number) = read(&mail());
    assert_eq!(phone.hears(&mail()), []);
    assert_eq!(phone.lists(&[mail()]), []);
    phone.does(Event::LookAgain);
    let here = TextIs::Here {
        text: number,
        was_read: true,
    };
    assert_eq!(is(&phone), here);
    allows(&mut phone);
}

#[test]
fn a_page_that_was_closed_hears_nothing_of_its_text() {
    let (mut phone, old) = opens(&mail());
    phone.does(Event::Close);
    assert_eq!(
        phone.does(Event::TextCame(old, body("Draft", TEXT, WORD))),
        []
    );
    phone.opens(None, "el_1");
    let (new, _) = opening_of(&phone.reads(&mail())).unwrap();
    assert_eq!(
        phone.does(Event::TextCame(old, body("Draft", TEXT, WORD))),
        []
    );
    comes(&mut phone, new, TEXT);

    // In the back, a page that is opened waits with it.
    let mut phone = Phone::new();
    phone.does(Event::InFront(false));
    phone.opens(None, "el_1");
    assert_eq!(opening_of(&phone.reads(&mail())), None);
    assert!(opening_of(&phone.does(Event::InFront(true))).is_some());
}

/// A yes that has left goes on. Only its text is dropped.
#[test]
fn a_yes_on_its_way_goes_on_without_the_text() {
    let (mut phone, _) = read(&mail());
    let (answer, _) = allows(&mut phone);
    phone.does(Event::InFront(false));
    phone.does(Event::ConnectionEnded);
    assert!(matches!(phone.state(), State::Sending { .. }));
    phone.is_answered(answer, yes(&answered(&mail(), YES, None)));
    assert!(matches!(phone.state(), State::Settled(_)));
}

#[test]
fn a_card_that_has_ended_has_no_text() {
    for state in ["withdrawn", "expired"] {
        let (mut phone, number) = read(&mail());
        phone.hears(&with(ended(&mail(), state), |card| {
            card.as_object_mut().unwrap().remove("transientPreview");
        }));
        assert_eq!(phone.page().text, None);
        phone.does(Event::TextWasRead(number));
        assert_eq!(phone.taps(YES), []);
    }
    // Its time is over by the phone's reckoning.
    let (mut phone, _) = read(&mail());
    phone.waits(11 * 60 * SECOND);
    assert_eq!(phone.state(), State::Over);
    assert_eq!(phone.page().text, None);
}

// ---- What the computer refuses ----

/// The computer has recorded nothing. The person has to read once more, and to the end.
#[test]
fn a_refused_yes_opens_the_text_once_more() {
    let recorded = sample("transient-preview-v1/approve-refusals.json");
    for (step, code) in [
        ("without_challenge", "elicitation_preview_required"),
        ("another_cards_challenge", "elicitation_card_changed"),
        ("another_devices_challenge", "elicitation_card_changed"),
    ] {
        let reply = &recorded[step]["reply"];
        assert_eq!(reply["result"]["code"], code);
        let card = reply["result"]["elicitation"].clone();
        let mut phone = Phone::new();
        phone.now.real = 10_000;
        phone.opens(None, "el_1");
        let (number, _) = opening_of(&phone.reads(&card)).unwrap();
        let text = &recorded["open_a"]["reply"];
        phone.does(Event::TextCame(number, TextEnd::Answered(bytes(text))));
        is_read(&mut phone, number);
        let (answer, _) = answer_of(&phone.taps("create_once")).unwrap();
        let actions = phone.is_answered(answer, bytes(reply));
        let (new, _) = opening_of(&actions).expect("it's opened by itself");
        assert_eq!(phone.page().line, Some(Line::TextChanged));
        phone.does(Event::TextCame(new, TextEnd::Answered(bytes(text))));
        phone.waits(SECOND);
        assert_eq!(phone.taps("create_once"), []);
        is_read(&mut phone, new);
        assert!(answer_of(&phone.taps("create_once")).is_some());
    }
    // The same without the card, or as an error of the call: it's read first.
    for code in ["elicitation_preview_required", "elicitation_card_changed"] {
        let (mut phone, _) = read(&mail());
        let (answer, _) = allows(&mut phone);
        let refused = Answered::Refused {
            code: code.to_owned(),
            message: String::new(),
        };
        let actions = phone.does(Event::Answered(answer, refused));
        assert!(read_of(&actions).is_some());
        let actions = phone.reads(&mail());
        assert!(opening_of(&actions).is_some());
        assert_eq!(phone.page().line, Some(Line::TextChanged));
    }
}

/// The person has the card open on the phone and on a computer. Each device has a challenge of its own, a second opening replaces the
/// first one of the same device, and in the end the computer was quicker.
#[test]
fn one_card_on_two_devices() {
    let recorded = sample("transient-preview-v1/two-devices.json");
    let card = sample("transient-preview-v1/phone.json")["get"]["reply"]["result"].clone();
    let reply = |step: &str| bytes(&recorded[step]["reply"]);
    let mut phone = Phone::new();
    phone.now.real = 10_000;
    phone.opens(None, "el_1");
    let (first, _) = opening_of(&phone.reads(&card)).unwrap();
    phone.does(Event::TextCame(
        first,
        TextEnd::Answered(reply("phone_open")),
    ));
    is_read(&mut phone, first);
    let (answer, params) = answer_of(&phone.taps("create_once")).unwrap();
    let old = &recorded["phone_replaced_challenge"]["params"];
    assert_eq!(params["previewChallenge"], old["previewChallenge"]);
    // This device has opened it once more meanwhile, from another page that the computer remembers.
    let actions = phone.is_answered(answer, reply("phone_replaced_challenge"));
    assert_eq!(phone.page().line, Some(Line::TextChanged));
    let (second, _) = opening_of(&actions).unwrap();
    phone.does(Event::TextCame(
        second,
        TextEnd::Answered(reply("phone_reopen")),
    ));
    is_read(&mut phone, second);
    let (answer, params) = answer_of(&phone.taps("create_once")).unwrap();
    let new = &recorded["phone_repeat_after_settlement"]["params"];
    assert_eq!(params["previewChallenge"], new["previewChallenge"]);
    phone.is_answered(answer, reply("phone_repeat_after_settlement"));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.by, By::AnotherDevice, "it was allowed there");
}

#[test]
fn the_recorded_first_challenge_can_now_settle_the_card() {
    let recorded = sample("transient-preview-v1-0.98.0/two-devices.json");
    let card = sample("transient-preview-v1/phone.json")["get"]["reply"]["result"].clone();
    let mut phone = Phone::new();
    phone.now.real = card["createdAtMs"].as_i64().unwrap();
    phone.opens(None, card["elicitationId"].as_str().unwrap());
    let (text, _) = opening_of(&phone.reads(&card)).unwrap();
    let opened = &recorded["phone_open"]["reply"];
    phone.does(Event::TextCame(text, TextEnd::Answered(bytes(opened))));
    is_read(&mut phone, text);
    let (answer, params) = answer_of(&phone.taps("create_once")).unwrap();
    let taken = &recorded["phone_approve_with_first_challenge"];
    assert_eq!(
        without_features(&params),
        without_features(&taken["params"])
    );
    phone.is_answered(answer, bytes(&taken["reply"]));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!(settled.by, By::ThisPhone);
}

/// Nobody knows whether the yes has arrived. If the card still waits, another yes needs the text once more.
#[test]
fn after_a_doubt_the_text_is_opened_anew() {
    let (mut phone, _) = read(&mail());
    let (answer, _) = allows(&mut phone);
    let actions = phone.does(Event::Answered(answer, Answered::NotKnown(None)));
    assert!(read_of(&actions).is_some());
    assert_eq!(opening_of(&actions), None, "first the card");
    let actions = phone.reads(&mail());
    let (new, _) = opening_of(&actions).unwrap();
    assert_eq!(phone.page().line, Some(Line::NotAnswered));
    cannot_allow(&mut phone);
    comes(&mut phone, new, TEXT);
    is_read(&mut phone, new);
    allows(&mut phone);

    // The same when it surely wasn't sent, and when it was refused for another reason.
    let ends = [
        Answered::NotSent,
        Answered::Answered(no("elicitation_invalid_choice", Some(&mail())), phone.age()),
    ];
    for end in ends {
        let (mut phone, _) = read(&mail());
        let (answer, _) = allows(&mut phone);
        let actions = phone.does(Event::Answered(answer, end));
        assert!(opening_of(&actions).is_some());
    }
    // A no has used nothing up.
    let (mut phone, number) = read(&mail());
    let (answer, _) = answer_of(&phone.taps(NO)).unwrap();
    let actions = phone.does(Event::Answered(answer, Answered::NotSent));
    assert_eq!(actions, []);
    let here = TextIs::Here {
        text: number,
        was_read: true,
    };
    assert_eq!(is(&phone), here);
}

#[test]
fn a_text_that_cannot_be_opened_leaves_the_no() {
    let refused = |code: &str| TextEnd::Refused(code.to_owned());
    let error = |code: &str| TextEnd::Answered(bytes(&json!({"code": code, "message": "x"})));
    for (end, is_read_again, shown) in [
        (TextEnd::Failed, false, TextIs::Failed),
        (body("Draft", "another text", WORD), false, TextIs::Failed),
        (body("Letter", TEXT, WORD), false, TextIs::Failed),
        (body("Draft", TEXT, ""), false, TextIs::Failed),
        (TextEnd::Answered(b"{".to_vec()), false, TextIs::Failed),
        (refused("consent_unavailable"), false, TextIs::Failed),
        (refused("elicitation_not_pending"), true, TextIs::Failed),
        (error("elicitation_not_pending"), true, TextIs::Failed),
        (refused("elicitation_not_found"), true, TextIs::Failed),
        (refused("elicitation_invalid_request"), true, TextIs::Failed),
        (
            refused("elicitation_operator_required"),
            false,
            TextIs::NotOnThisPhone,
        ),
    ] {
        let (mut phone, number) = opens(&mail());
        let actions = phone.does(Event::TextCame(number, end.clone()));
        assert_eq!(read_of(&actions).is_some(), is_read_again, "{end:?}");
        assert_eq!(opening_of(&actions), None, "not in a loop");
        assert_eq!((is(&phone), phone.offered()), (shown, vec![NO.to_owned()]));
        if is_read_again {
            assert_eq!(opening_of(&phone.reads(&mail())), None, "{end:?}");
        }
        cannot_allow(&mut phone);
        // "Try again".
        let (new, _) = opening_of(&phone.does(Event::LookAgain)).unwrap();
        comes(&mut phone, new, TEXT);
        is_read(&mut phone, new);
        allows(&mut phone);
    }
    // The computer never answers.
    let (mut phone, _) = opens(&mail());
    phone.waits(61 * SECOND);
    assert_eq!(is(&phone), TextIs::Failed);
}

/// Approvals has forgotten the text with its restart, and the card is over.
#[test]
fn a_restart_of_approvals_ends_the_card() {
    for set in ["transient-preview-v1", "transient-preview-v1-0.98.0"] {
        restart(sample(&format!("{set}/restart.json")));
    }
}

fn restart(recorded: Value) {
    let ended = &recorded["get_after_restart"]["reply"]["result"];
    let mut card = sample("transient-preview-v1/phone.json")["get"]["reply"]["result"].clone();
    card["expiresAtMs"] = json!(START + 60 * SECOND);
    let (mut phone, number) = opens(&card);
    let error = &recorded["preview_open_after_restart"]["reply"]["error"];
    let end = TextEnd::Refused(error["code"].as_str().unwrap().to_owned());
    assert!(read_of(&phone.does(Event::TextCame(number, end))).is_some());
    phone.reads(ended);
    let withdrawn = |phone: &Phone| match phone.state() {
        State::Settled(settled) => assert_eq!(settled.how, Ending::Withdrawn),
        state => panic!("{state:?}"),
    };
    withdrawn(&phone);

    // The yes was on its way just then.
    let (mut phone, number) = opens(&card);
    let text = &recorded["preview_open"]["reply"];
    phone.does(Event::TextCame(number, TextEnd::Answered(bytes(text))));
    is_read(&mut phone, number);
    let (answer, _) = answer_of(&phone.taps("create_once")).unwrap();
    let reply = &recorded["approve_after_restart"]["reply"];
    phone.is_answered(answer, bytes(reply));
    withdrawn(&phone);
}

// ---- The cards of Service Connections ----

/// The card that a phone reads, made from what Service Connections files, and its text.
fn plugin_card(file: &str) -> (Value, Option<(String, String)>) {
    let filed = sample(&format!("plugin-cards/{file}.json"));
    let mut card = json!({
        "elicitationId": "el_1", "state": "pending", "createdAtMs": START,
        "expiresAtMs": START + filed["expires_in_ms"].as_i64().unwrap(),
        "requesterLabel": "reserved:plexus", "requesterName": "Service Connections",
        "materialDamage": filed["material_damage"], "onExpiry": filed["on_expiry"],
        "lateExecution": filed["late_execution"], "dedupKey": filed["dedup_key"],
        "argsDigest": filed["args_digest"],
    });
    for name in [
        "default", "facts", "kind", "options", "prompt", "target", "title", "urgency", "preview",
    ] {
        if let Some(value) = filed.get(name) {
            card[name] = value.clone();
        }
    }
    let Some(preview) = filed.get("transient_preview") else {
        return (card, None);
    };
    let (label, text) = (&preview["label"], preview["text"].as_str().unwrap());
    card["transientPreview"] = json!({"label": label, "bytes": text.len()});
    if preview["complete"] == true {
        card["transientPreview"]["complete"] = json!(true);
    }
    let label = label.as_str().unwrap();
    (card, Some((label.to_owned(), text.to_owned())))
}

/// Each from its marker to a yes. What Service Connections has written, codes included, comes to the screen letter for letter.
#[test]
fn the_cards_of_service_connections() {
    for (file, count) in [
        ("short", None),
        ("many-lines", Some(1_780)),
        ("long-line", Some(1)),
        ("cut", None),
        ("withheld-word", None),
        ("unseen-characters", None),
        ("reviewed-connection", None),
    ] {
        let (card, text) = plugin_card(file);
        let (label, text) = text.unwrap();
        let (mut phone, number) = opens(&card);
        assert_eq!(phone.page().only_decline, None);
        assert_eq!(phone.approval.unknown(), [""; 0]);
        let actions = phone.does(Event::TextCame(number, body(&label, &text, WORD)));
        let shown = shown_in(&actions).unwrap();
        assert_eq!(joined(&shown.paragraphs), text, "{file}");
        let has_codes = shown.paragraphs.iter().any(|paragraph| {
            let mut parts = paragraph.parts.iter();
            parts.any(|part| matches!(part, Part::Code(_)))
        });
        assert!(!has_codes, "{file}: its codes are ordinary text");
        if let Some(count) = count {
            let lines = shown.paragraphs.len();
            assert!((count..count + 5).contains(&lines), "{file}: {lines}");
        }
        assert_eq!(phone.page().text.unwrap().label.text, label);
        phone.waits(SECOND);
        assert_eq!(phone.taps("approve"), []);
        is_read(&mut phone, number);
        let (answer, params) = answer_of(&phone.taps("approve")).unwrap();
        assert_eq!(params["previewChallenge"], WORD);
        let end = with(answered(&card, "approve", None), |card| {
            card.as_object_mut().unwrap().remove("transientPreview");
        });
        phone.is_answered(answer, yes(&end));
        assert!(matches!(phone.state(), State::Settled(_)));
    }
    // Older versions have filed a short text as an ordinary preview, and nobody has to open that.
    let (mut card, text) = plugin_card("reviewed-connection");
    let (label, text) = text.unwrap();
    card.as_object_mut().unwrap().remove("transientPreview");
    card["preview"] = json!({"label": label, "text": text});
    let mut phone = Phone::with(&card);
    let page = phone.page();
    assert_eq!(page.text, None);
    assert!(page.what.unwrap().preview.is_some());
    let (_, params) = answer_of(&phone.taps("approve")).unwrap();
    assert_eq!(params.get("previewChallenge"), None);
}

// ---- What the card says about it ----

#[test]
fn a_mark_of_another_shape_leaves_only_the_no() {
    let long = "x".repeat(121);
    for marker in [
        json!(null),
        json!([]),
        json!({"label": "Draft"}),
        json!({"bytes": 5}),
        json!({"label": "", "bytes": 5}),
        json!({"label": long, "bytes": 5}),
        json!({"label": "Draft", "bytes": 0}),
        json!({"label": "Draft", "bytes": 81_921}),
        json!({"label": "Draft", "bytes": "5"}),
        json!({"label": "Draft", "bytes": 5, "complete": false}),
        json!({"label": "Draft", "bytes": 5, "complete": "true"}),
    ] {
        let card = with(card(), |card| card["transientPreview"] = marker);
        let phone = Phone::with(&card);
        let page = phone.page();
        assert_eq!(page.only_decline, Some(OnlyDecline::NotReadable), "{card}");
        assert_eq!((page.text, phone.offered()), (None, vec![NO.to_owned()]));
    }
    for marker in [
        json!({"label": "é".repeat(120), "bytes": 81_920}),
        json!({"label": "D", "bytes": 1, "complete": true}),
    ] {
        let card = with(card(), |card| card["transientPreview"] = marker);
        assert_eq!(opens(&card).0.page().only_decline, None);
    }
    let odd = with(mail(), |card| card["options"][0]["once"] = json!("yes"));
    let page = Phone::with(&odd).page();
    assert_eq!(page.only_decline, Some(OnlyDecline::UnknownChoice));
    // Only an ordinary card has one.
    let tool = with(mail(), |card| card["kind"] = json!("tool_permission"));
    let page = Phone::with(&tool).page();
    assert_eq!(page.only_decline, Some(OnlyDecline::NotReadable));
}

/// Nothing that anybody could write down has a word of the text or the challenge.
#[test]
fn no_word_of_the_text_is_in_a_record() {
    let secret = "ORCHARD";
    let text = format!("{secret}\u{202e}{secret}");
    let word = "WORD-OF-THE-COMPUTER";
    let is_clean = |what: &dyn std::fmt::Debug| {
        let what = format!("{what:?}");
        assert!(!what.contains(secret) && !what.contains(word), "{what}");
    };
    let (mut phone, number) = opens(&with_text(&text));
    let event = Event::TextCame(number, body("Draft", &text, word));
    is_clean(&event);
    let actions = phone.does(event);
    is_clean(&actions);
    is_clean(&shown_in(&actions).unwrap().paragraphs[0].parts);
    is_clean(&phone.approval);
    is_read(&mut phone, number);
    is_clean(&phone.page());
    let actions = phone.taps(YES);
    is_clean(&actions);
    is_clean(&phone.approval);
    assert_eq!(answer_of(&actions).unwrap().1["previewChallenge"], word);
}
