//! "For an hour" on the card of a permission, which this phone finishes at the yes.

use cortexkit_fleet_records::{Record, Signer, signing_input};
use phone_signed::{CantSign, Lasts, OnlyNo, Reach, SIGNED_CARD_FEATURES, SignedCard, TimeState};
use serde_json::{Map, Value, json};

use crate::{
    recorded::small,
    support::{Phone, alternatives_card, at, bare, decode, sample, signed, without_features},
};

const FILES: [&str; 2] = ["key-card", "login-card-in-its-last-hour"];
const ROUTES: [&str; 3] = ["paired-phone", "paired-desktop", "local-desktop"];
const ISSUED: i64 = 1_700_000_000_000;
const DAY: i64 = 24 * 60 * 60_000;
const NEW: &str = "39393939393939393939393939393939";
const ALONE: &str = "37373737373737373737373737373737";
const WITH_WORKERS: &str = "38383838383838383838383838383838";

fn grant(id: &str) -> String {
    format!("grant:{id}")
}

fn recorded(file: &str) -> Value {
    sample(&format!("grant-hour-v1-pretag/{file}.json"))
}

/// The first recorded card as a paired phone gets it.
fn card() -> Value {
    recorded("key-card")["paired-phone"]["get"]["reply"]["result"].clone()
}

/// What an app sends for this choice at this time, with the signature that was recorded. The crate looks whether it fits the bytes.
fn answers(card: &SignedCard, recorded: &Value, now: i64) -> (Vec<u8>, Phone) {
    let mut expected: Map<String, Value> = without_features(&recorded["params"]);
    let one = &mut expected["grantSignatures"][0];
    let signer = one["signer"].as_str().unwrap().to_owned();
    let phone = [7, 8].map(Phone::new);
    let phone = phone.into_iter().find(|it| it.key().as_str() == signer);
    let phone = phone.expect("a key of the recordings");
    let signature = decode(&one["signature_b64url"]);
    one["signature_b64url"] = small(&one["signature_b64url"]);
    let choice = recorded["params"]["choiceId"].as_str().unwrap();
    let to_sign = card.prepare(choice, bare(&phone.key()), at(now)).unwrap();
    assert!(!to_sign.is_for_the_vault());
    let answer = to_sign.answer(&signature, &phone.public());
    assert_eq!(answer.unwrap(), expected);
    (to_sign.bytes().to_vec(), phone)
}

fn issued(answer: &Value) -> i64 {
    answer["params"]["issuedAtMs"].as_i64().unwrap()
}

#[test]
fn the_hour_stands_among_the_choices_and_says_where_it_counts() {
    for file in FILES {
        for route in ROUTES {
            let card = signed(&recorded(file)[route]["get"]["reply"]["result"]);
            assert_eq!(card.only_no(), [], "{file} {route}");
            assert_eq!(card.ends_at_ms(), Some(ISSUED + DAY));
            let choices: Vec<_> = (card.choices())
                .map(|choice| (choice.id.clone(), choice.lasts.unwrap(), choice.workers))
                .collect();
            let expected = [
                ("once".to_owned(), Lasts::Once, Some(false)),
                (grant(NEW), Lasts::HourFromNow, Some(false)),
                ("session".to_owned(), Lasts::Day, Some(false)),
                (grant(ALONE), Lasts::UntilRevoked, Some(false)),
                (grant(WITH_WORKERS), Lasts::UntilRevoked, Some(true)),
            ];
            assert_eq!(choices, expected);
            let hour = card.choices().find(|choice| choice.id == grant(NEW));
            let hour = hour.unwrap();
            assert_eq!(hour.reach, Reach::ListedComputers);
            assert!(!hour.reaches_far);
            assert_eq!(hour.grant_id.as_deref(), Some(NEW));
        }
    }
}

/// The hour begins with the yes, five minutes after the question and in the last hour of its day.
#[test]
fn the_yes_signs_the_record_that_the_computer_makes_of_the_same_card() {
    for file in FILES {
        for route in ROUTES {
            let case = &recorded(file)[route];
            let card = signed(&case["get"]["reply"]["result"]);
            let answer = &case["answer"];
            let (bytes, phone) = answers(&card, answer, issued(answer));
            let built = Record::decode(&decode(&case["built"]["record_b64url"])).unwrap();
            let signer = Signer::Device {
                fingerprint: phone.key().as_str().to_owned(),
            };
            assert_eq!(bytes, signing_input(&built, &signer), "{file} {route}");
            assert_eq!(case["the_same_again"]["params"], answer["params"]);
            // A second yes, a minute later, is another permission with the same id. The computer doesn't take it any more.
            let another = &case["another_time"];
            let (other, _) = answers(&card, another, issued(another));
            assert_ne!(bytes, other);
        }
    }
}

#[test]
fn no_other_choice_names_a_time() {
    let get = recorded("key-card");
    let all = recorded("key-card-other-choices");
    for route in ROUTES {
        let card = signed(&get[route]["get"]["reply"]["result"]);
        for choice in ["until-you-revoke-it", "until-you-revoke-it-with-workers"] {
            let answer = &all[route][choice]["answer"];
            assert!(answer["params"].get("issuedAtMs").is_none());
            answers(&card, answer, ISSUED + 300_000);
        }
        let no = &all[route]["decline"]["answer"]["params"];
        assert_eq!(card.decline().unwrap(), without_features(no));
    }
}

/// An app that doesn't declare the feature gets the card all the same, and can only decline it. So the reader has it in its list.
#[test]
fn the_feature_is_one_that_an_app_has_to_declare() {
    assert!(SIGNED_CARD_FEATURES.contains(&"grant-hour"));
    let all = recorded("app-without-the-feature");
    for route in ROUTES {
        let card = signed(&all[route]["get"]["reply"]["result"]);
        let no = &all[route]["decline"]["params"];
        assert_eq!(card.decline().unwrap(), without_features(no));
    }
}

/// The card comes back with the computer's time, and by that one the next yes is right. This phone never names a moment before the card,
/// which is one of the three that the computer refuses.
#[test]
fn after_a_refused_time_the_next_one_is_accepted() {
    let all = recorded("time-refusals");
    for code in ["signed_before_card", "signed_ahead", "hour_over"] {
        let refused = &all[code]["refused"]["reply"]["result"];
        assert_eq!(refused["code"], code);
        let card = signed(&refused["elicitation"]);
        let again = &all[code]["signed_again"];
        answers(&card, again, issued(again));
    }

    let card = signed(&card());
    let phone = Phone::new(7);
    let signs = |now| card.prepare(&grant(NEW), bare(&phone.key()), at(now));
    let to_sign = signs(ISSUED - 60_000).unwrap();
    let answer = to_sign.answer(&phone.sign(to_sign.bytes()), &phone.public());
    assert_eq!(answer.unwrap()["issuedAtMs"], ISSUED);
    let wrong = CantSign::Time(TimeState::CheckClock);
    assert_eq!(signs(ISSUED - 6 * 60_000).unwrap_err(), wrong);
    let over = CantSign::Time(TimeState::RequestOver);
    assert_eq!(signs(ISSUED + DAY).unwrap_err(), over);
}

/// Each of these would sign something else than what stands on the page, or leave the person to guess. The computer files none of them.
#[test]
fn a_card_that_contradicts_itself_about_the_hour_can_only_be_declined() {
    let all = recorded("filing-refusals");
    let all = all.as_object().unwrap();
    assert_eq!(all.len(), 10);
    for (name, filing) in all {
        let card = signed(&alternatives_card(&filing["params"]["grant"]));
        let expected = match name.as_str() {
            // The card itself is right. That another one waits with the same id is something that only the computer knows.
            "id-waits-on-another-card" => None,
            "beside-a-local-hour" | "local-hour-alone" => Some(OnlyNo::Unreadable("local_choices")),
            "unknown-member" => Some(OnlyNo::Unreadable("hour")),
            _ => Some(OnlyNo::Contradiction("hour")),
        };
        assert_eq!(card.only_no(), expected.as_slice(), "{name}");
        assert_eq!(card.choices().count() == 0, expected.is_some(), "{name}");
        assert!(card.decline().is_some(), "{name}");
    }

    let refused = |change: fn(&mut Value)| {
        let mut card = card();
        change(&mut card);
        signed(&card).only_no().to_vec()
    };
    let unreadable = [OnlyNo::Unreadable("hour")];
    let hour = |card: &mut Value, hour: Value| card["grant"]["hour"] = hour;
    let mut without = card();
    hour(&mut without, json!({"grant_id": NEW}));
    assert_eq!(signed(&without).only_no(), unreadable);
    assert_eq!(
        refused(|card| card["grant"]["hour"] = json!("an hour")),
        unreadable
    );
    // The option and the hour belong together.
    let no_hour = |card: &mut Value| {
        card["grant"].as_object_mut().unwrap().remove("hour");
    };
    assert_eq!(refused(no_hour), [OnlyNo::Choices]);
    let no_option = |card: &mut Value| {
        let options = card["options"].as_array_mut().unwrap();
        options.retain(|option| option["duration"] != "hour");
    };
    assert_eq!(refused(no_option), [OnlyNo::Choices]);
}

/// A new filing with another id is another card: a choice that somebody has already made doesn't go over to it.
#[test]
fn another_id_for_the_hour_is_another_card() {
    let first = card();
    let text = first.to_string().replace(NEW, &"34".repeat(16));
    let other: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(signed(&other).only_no(), []);
    assert!(signed(&first).is_same(&signed(&first)));
    assert!(!signed(&first).is_same(&signed(&other)));
}
