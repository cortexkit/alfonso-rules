use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use phone_approval::{
    Action, Answered, Checked, Event, Field, FieldState, Line, OnlyDecline, Sealed, State, Tap,
};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{Phone, SECOND, answer_of, bytes, check_of, id, sample_card, with};

const CORPUS: &str = "sealed-text-v1.2";
const TEXT: &[u8] = b"invented-sudo-password";

fn card() -> Value {
    sample_card(&format!("{CORPUS}/phone-card-reply.json"), "")
}

fn on(card: &Value) -> Phone {
    let mut phone = Phone::new();
    phone.now.real = card["createdAtMs"].as_i64().unwrap();
    phone.opens(Some(card), id(card));
    phone.reads(card);
    phone.waits(SECOND);
    phone
}

fn field(phone: &Phone) -> Field {
    phone.page().what.unwrap().field.clone().unwrap()
}

#[test]
fn sealed_field_names_the_requesting_service_not_the_subject() {
    let mut raw = card();
    let phone = on(&raw);
    assert!(matches!(
        phone.page().who,
        Some(phone_approval::Who::Fonso(_))
    ));
    assert_eq!(
        field(&phone).requester.unwrap().text,
        raw["requesterName"].as_str().unwrap()
    );
    raw.as_object_mut().unwrap().remove("requesterName");
    assert!(field(&on(&raw)).requester.is_none());
}

fn types(phone: &mut Phone, bytes: usize) {
    phone.does(Event::FieldChanged {
        version: field(phone).version,
        bytes,
    });
}

fn submission(phone: &Phone, option: &str) -> Event {
    let page = phone.page();
    let tap = Tap {
        version: page.version,
        choices: page.choices,
        option: option.to_owned(),
    };
    Event::Send(tap)
}

fn seal(phone: &mut Phone, actions: Vec<Action>, bytes: usize) -> Vec<Action> {
    let Some(Action::Seal(what)) = actions.first() else {
        return actions;
    };
    assert_eq!(actions.len(), 1);
    let fixture = sample(&format!("{CORPUS}/approve-request.json"));
    let input = &fixture["params"]["inputs"][0];
    let sealed = Sealed {
        enc: input["enc"].as_str().unwrap().to_owned(),
        ciphertext: if bytes == TEXT.len() {
            input["ciphertext"].as_str().unwrap().to_owned()
        } else {
            URL_SAFE_NO_PAD.encode(vec![91; bytes + 16])
        },
    };
    phone.does(Event::Sealed {
        version: what.version,
        sealed: Some(sealed),
    })
}

fn sends(phone: &mut Phone, option: &str) -> Vec<Action> {
    types(phone, TEXT.len());
    let actions = phone.does(submission(phone, option));
    seal(phone, actions, TEXT.len())
}

fn compare_request(params: &Value, name: &str) {
    let mut expected = sample(&format!("{CORPUS}/{name}-request.json"))["params"].clone();
    expected["clientFeatures"] = json!(phone_approval::CLIENT_FEATURES);
    assert_eq!(params, &expected);
}

#[test]
fn recorded_sealed_field_answer_and_repeat_use_the_envelope_unchanged() {
    let mut phone = on(&card());
    let first = sends(&mut phone, "allow_once");
    let (number, params) = answer_of(&first).unwrap();
    compare_request(&params, "approve");

    let repeat = phone.does(Event::Answered(number, Answered::NotKnown(None)));
    let (number, repeat_params) = answer_of(&repeat).unwrap();
    compare_request(&repeat_params, "approve-repeat");
    let wire = |actions: Vec<Action>| {
        actions
            .into_iter()
            .find_map(|action| match action {
                Action::Answer { call, until, .. } => Some((call.params, until)),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(wire(first), wire(repeat));
    phone.is_answered(
        number,
        bytes(&sample(&format!("{CORPUS}/approve-repeat-reply.json"))),
    );
    assert!(matches!(phone.state(), State::Settled(_)));
    assert!(phone.page().what.unwrap().field.is_none());
}

#[test]
fn recorded_sealed_field_forms_can_send_or_decline() {
    for (name, pointer) in [
        ("get-pending", "/result"),
        ("list-pending", "/result/records/0"),
        ("watch-created", "/card"),
        ("desktop-get-pending", "/result"),
        ("desktop-list-pending", "/result/records/0"),
    ] {
        for prefix in ["sudo-typed", "ssh-passphrase"] {
            let file = format!("local-secret-cards-served-v1.3/{prefix}-{name}.json");
            let card = sample_card(&file, pointer);
            let mut phone = on(&card);
            assert_eq!(
                field(&phone).label.text,
                card["inputs"][0]["label"].as_str().unwrap()
            );
            assert_eq!(field(&phone).state, FieldState::Empty);
            assert!(!phone.offer("send").is_ready);
            assert!(answer_of(&sends(&mut phone, "send")).is_some());
        }
    }
    let mut phone = on(&card());
    let (number, params) = answer_of(&phone.taps("deny")).unwrap();
    compare_request(&params, "decline");
    phone.is_answered(
        number,
        bytes(&sample(&format!("{CORPUS}/decline-reply.json"))),
    );
    assert!(matches!(phone.state(), State::Settled(_)));
    assert!(phone.page().what.unwrap().field.is_none());
}

#[test]
fn sealed_field_tracks_only_fit_and_clears_on_check_or_change() {
    let mut raw = card();
    raw["requirePresence"] = true.into();
    raw["inputs"][0]["max_bytes"] = 2.into();
    let mut phone = on(&raw);
    types(&mut phone, "éa".len());
    assert_eq!(field(&phone).state, FieldState::TooLong);
    assert!(phone.does(submission(&phone, "allow_once")).is_empty());
    types(&mut phone, "é".len());
    assert!(
        phone.taps("allow_once").is_empty(),
        "a plain tap can't send a value"
    );
    let actions = phone.does(submission(&phone, "allow_once"));
    let submitted = seal(&mut phone, actions, "é".len());
    let check = check_of(&submitted).unwrap();
    assert!(answer_of(&submitted).is_none());
    assert_eq!(field(&phone).state, FieldState::Empty);
    assert!(field(&phone).cleared);
    assert!(phone.is_checked(check, Checked::Cancelled).is_empty());
    assert!(field(&phone).cleared);
    phone.waits(SECOND);

    for (member, value) in [("label", json!("A different field")), ("round", json!(1))] {
        types(&mut phone, 1);
        let stale = submission(&phone, "allow_once");
        if member == "round" {
            raw[member] = value;
        } else {
            raw["inputs"][0][member] = value;
        }
        phone.hears(&raw);
        phone.waits(SECOND);
        assert!(field(&phone).cleared);
        assert!(phone.does(stale).is_empty());
    }
    types(&mut phone, 1);
    phone.does(Event::InFront(false));
    assert_eq!(field(&phone).state, FieldState::Empty);
    assert!(field(&phone).cleared);
}

/// The line below the field says who can open what is typed. The same words for another one's eyes have to be typed anew.
#[test]
fn a_sealed_field_is_emptied_when_somebody_else_asks_for_the_same() {
    let raw = card();
    let mut phone = on(&raw);
    types(&mut phone, TEXT.len());
    let first = field(&phone);
    assert_eq!(first.state, FieldState::Ready);
    let send = submission(&phone, "allow_once");
    phone.hears(&raw);
    assert_eq!(field(&phone), first, "the same card again changes nothing");

    let other = with(raw, |card| card["requesterName"] = json!("Another service"));
    phone.hears(&other);
    let now = field(&phone);
    assert_eq!(now.requester.unwrap().text, "Another service");
    assert!(now.cleared && now.state == FieldState::Empty && now.version != first.version);
    assert_eq!(phone.does(send), []);
}

#[test]
fn a_stale_send_cannot_request_a_seal_and_malformed_envelopes_cannot_send() {
    let mut raw = card();
    let mut phone = on(&raw);
    let before = field(&phone).version;
    types(&mut phone, 1);
    let stale = submission(&phone, "allow_once");
    raw["round"] = 1.into();
    phone.hears(&raw);
    phone.waits(SECOND);
    assert_ne!(field(&phone).version, before);
    types(&mut phone, 1);
    assert!(phone.does(stale).is_empty());

    let enc = URL_SAFE_NO_PAD.encode([91; 32]);
    let ciphertext = URL_SAFE_NO_PAD.encode([91; 17]);
    for (enc, ciphertext) in [
        (format!("{enc}="), ciphertext.clone()),
        (format!("{}F", "A".repeat(42)), ciphertext),
        (enc, URL_SAFE_NO_PAD.encode([91; 18])),
    ] {
        types(&mut phone, 1);
        let actions = phone.does(submission(&phone, "allow_once"));
        let [Action::Seal(what)] = &actions[..] else {
            panic!("a fresh press can ask to seal")
        };
        let actions = phone.does(Event::Sealed {
            version: what.version,
            sealed: Some(Sealed { enc, ciphertext }),
        });
        assert!(actions.is_empty());
        assert_eq!(phone.page().line, Some(Line::NotSent));
        assert_ne!(field(&phone).version, what.version);
    }
}

#[test]
fn unknown_sealed_field_shapes_only_offer_decline() {
    let good = card()["inputs"][0].clone();
    let changed = |key: &str, value: Value| {
        let mut field = good.clone();
        field[key] = value;
        json!([field])
    };
    for inputs in [
        json!([good, good]),
        changed("max_bytes", json!(4097)),
        changed("max_bytes", json!(0)),
        changed("max_bytes", json!(3.0)),
        changed("label", json!("Invisible\u{200b}")),
        changed("id", json!(" ")),
        changed("extra", json!(true)),
        changed("hpke", json!({"suite": "other", "public_key": "AQ"})),
    ] {
        let mut raw = card();
        raw["inputs"] = inputs;
        let phone = on(&raw);
        assert_eq!(phone.offered(), ["deny"]);
        assert_eq!(phone.page().only_decline, Some(OnlyDecline::Input));
        assert!(phone.page().what.unwrap().field.is_none());
    }
}

#[test]
fn an_uncertain_sealed_field_is_not_repeated_for_another_round_or_after_deadline() {
    for change_round in [true, false] {
        let mut raw = card();
        let mut phone = on(&raw);
        let (number, _) = answer_of(&sends(&mut phone, "allow_once")).unwrap();
        if change_round {
            raw["round"] = 1.into();
            phone.hears(&raw);
        } else {
            phone.passes(30 * SECOND);
        }
        let actions = phone.does(Event::Answered(number, Answered::NotKnown(None)));
        assert!(answer_of(&actions).is_none());
        assert!(crate::support::read_of(&actions).is_some());
    }
}

#[test]
fn a_random_world_of_sealed_fields() {
    use crate::support::{Random, cases, read_of, yes};

    cases("a_random_world_of_sealed_fields", 160, |seed| {
        let mut random = Random::new(seed);
        let mut raw = card();
        let needs_check = random.one_in(2);
        raw["requirePresence"] = needs_check.into();
        let max = random.below(8) as usize + 1;
        raw["inputs"][0]["max_bytes"] = max.into();
        let mut phone = on(&raw);
        let value = "é".repeat(random.below(6) as usize);
        types(&mut phone, value.len());
        let expected = match value.len() {
            0 => FieldState::Empty,
            len if len > max => FieldState::TooLong,
            _ => FieldState::Ready,
        };
        assert_eq!(field(&phone).state, expected);
        let submit = submission(&phone, "allow_once");
        if random.one_in(4) {
            phone.does(Event::InFront(false));
            assert_eq!(field(&phone).state, FieldState::Empty);
            assert!(phone.does(submit).is_empty());
            return;
        }
        let actions = phone.does(submit);
        if expected != FieldState::Ready {
            assert!(actions.is_empty());
            return;
        }
        let Some(Action::Seal(what)) = actions.first() else {
            panic!("a valid press must ask to seal")
        };
        if random.one_in(4) {
            let version = what.version;
            assert!(
                phone.does(submission(&phone, "allow_once")).is_empty(),
                "another press cannot cut in"
            );
            let end = phone.does(Event::Sealed {
                version,
                sealed: None,
            });
            assert!(end.is_empty());
            assert_eq!(phone.page().line, Some(Line::NotSent));
            assert_ne!(field(&phone).version, version);
            return;
        }
        let actions = seal(&mut phone, actions, value.len());
        let actions = if needs_check {
            let check = check_of(&actions).unwrap();
            if random.one_in(3) {
                assert!(phone.is_checked(check, Checked::Cancelled).is_empty());
                assert_eq!(field(&phone).state, FieldState::Empty);
                return;
            }
            phone.is_checked(check, Checked::Verified)
        } else {
            actions
        };
        let (first, original) = answer_of(&actions).unwrap();
        assert_eq!(original["userPresence"] == "verified", needs_check);
        assert_eq!(field(&phone).state, FieldState::Empty);
        let number = if random.one_in(2) {
            let actions = phone.does(Event::Answered(first, Answered::NotKnown(None)));
            let (retry, params) = answer_of(&actions).unwrap();
            assert_eq!(params, original);
            if random.one_in(2) {
                let actions = phone.does(Event::Answered(retry, Answered::NotSent));
                assert!(answer_of(&actions).is_none());
                assert!(read_of(&actions).is_some());
                return;
            }
            retry
        } else {
            first
        };
        let ended = crate::support::answered(&raw, "allow_once", Some(crate::support::OWN));
        phone.is_answered(number, yes(&ended));
        assert!(matches!(phone.state(), State::Settled(_)));
        assert!(phone.page().what.unwrap().field.is_none());
    });
}

#[test]
fn recorded_sealed_field_refusals_do_not_approve() {
    for (name, code) in [
        ("bad-suite", "elicitation_invalid_request"),
        ("input-on-secret-use", "elicitation_invalid_request"),
        ("max-bytes-out-of-range", "elicitation_invalid_request"),
        ("two-inputs", "elicitation_invalid_request"),
        ("ciphertext-too-long", "elicitation_invalid_answer"),
        ("missing-input-on-approve", "elicitation_invalid_answer"),
        ("wrong-enc-length", "elicitation_invalid_answer"),
    ] {
        let reply = sample(&format!("{CORPUS}/{name}-reply.json"));
        assert_eq!(reply["code"], code);
        let mut phone = on(&card());
        let (number, _) = answer_of(&sends(&mut phone, "allow_once")).unwrap();
        phone.is_answered(number, bytes(&reply));
        let expected = if code == "elicitation_invalid_answer" {
            Line::NotOffered
        } else {
            Line::NotAnswered
        };
        assert_eq!(phone.page().line, Some(expected), "{name}");
        assert!(!matches!(phone.state(), State::Settled(_)));
    }
}
