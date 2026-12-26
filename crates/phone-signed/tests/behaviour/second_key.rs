//! The phone's second key: how the first one introduces it, and what it signs.

use phone_signed::{
    CantSign, ChoiceGrant, Introduction, NoAnswer, PublicKey, sign_by_tap, sign_choice,
};
use serde_json::{Value, json};

use crate::choices::{
    anna, behind_options, behind_ticks, card, grant, the_one, whole_plugin, with,
};
use crate::recorded::small;
use crate::support::{FILED, MINUTE, Phone, at, bare, decode, encode, place, sample};

/// The permission in this payload, with this word of the computer for the key that it takes.
fn behind(payload: &Value, signing: &Value) -> ChoiceGrant {
    let grant = with(grant(payload), |grant| grant["signing"] = signing.clone());
    the_one(&card(grant)).unwrap()
}

/// An everyday permission with this word.
fn says(signing: &Value) -> ChoiceGrant {
    behind(&whole_plugin(), signing)
}

/// The same bytes as the computer's own code has signed, and its signature is good for them.
#[test]
fn the_recorded_statement_is_made_byte_for_byte() {
    let all = sample("tap-key-v1/cases.json");
    let mut made = 0;
    for case in all["statements"].as_array().unwrap() {
        // A phone's first key is never an RSA key, as a desktop's can be.
        if case["first_key_form"] != "p256_sec1" {
            continue;
        }
        let first = PublicKey::new(&decode(&case["first_public_key_b64url"])).unwrap();
        let second = PublicKey::new(&decode(&case["second_public_key_b64url"])).unwrap();
        assert_eq!(
            second.fingerprint().as_str(),
            case["second_key_fingerprint"]
        );
        let ours = Introduction::new(&first, &second).unwrap();
        assert_eq!(encode(ours.bytes()), case["params"]["statement"]);
        assert_eq!(
            std::str::from_utf8(ours.bytes()).unwrap(),
            case["statement_text"]
        );
        let signature = decode(&case["params"]["signature"]);
        let signed = ours.signed(&signature, &first).unwrap();
        assert_eq!(encode(&signed), small(&case["params"]["signature"]));
        assert_eq!(ours.signed(&signature, &second), Err(NoAnswer::Wrong));
        let own = decode(&case["params"]["tap_key_signature"]);
        let signed = ours.signed(&own, &second).unwrap();
        assert_eq!(encode(&signed), small(&case["params"]["tap_key_signature"]));
        assert_eq!(ours.signed(&own, &first), Err(NoAnswer::Wrong));
        made += 1;
    }
    assert!(made > 0);
}

/// Another key has signed in place of the second one. Computers refuse that, and this phone sees it before it sends anything.
#[test]
fn a_statement_that_the_second_key_has_not_signed_is_noticed() {
    let all = sample("tap-key-v1/cases.json");
    let mut cases = all["paired"].as_array().unwrap().iter();
    let case = cases.find(|case| case["name"] == "tap_key_signature");
    let params = &case.expect("it's recorded")["request"]["params"];
    let statement = decode(&params["statement"]);
    let says: Value = serde_json::from_slice(&statement).unwrap();
    let second = PublicKey::new(&decode(&says["tap_public_key_b64url"])).unwrap();
    let first = &all["statements"][0]["first_public_key_b64url"];
    let first = PublicKey::new(&decode(first)).unwrap();
    let ours = Introduction::new(&first, &second).unwrap();
    assert_eq!(ours.bytes(), statement);
    assert!(ours.signed(&decode(&params["signature"]), &first).is_ok());
    let own = decode(&params["tap_key_signature"]);
    assert_eq!(ours.signed(&own, &second), Err(NoAnswer::Wrong));
}

#[test]
fn no_key_introduces_itself() {
    let (one, other) = (Phone::new(1).public(), Phone::new(2).public());
    assert_eq!(Introduction::new(&one, &one), None);
    let introduction = Introduction::new(&one, &other).unwrap();
    assert_eq!(format!("{introduction:?}"), "Introduction(..)");
}

/// Both have to say so: the computer, and what this phone reads in the bytes.
#[test]
fn a_tap_is_enough_only_when_the_computer_and_the_phone_say_so() {
    let tap = json!("tap");
    assert!(says(&tap).takes_a_tap());
    for other in [
        json!("check"),
        json!("Tap"),
        json!("nothing"),
        json!(null),
        json!(true),
    ] {
        assert!(!says(&other).takes_a_tap(), "{other}");
    }
    let nothing = with(grant(&whole_plugin()), |grant| {
        grant.as_object_mut().unwrap().remove("signing");
    });
    assert!(!the_one(&card(nothing)).unwrap().takes_a_tap());
    // To send email to an address isn't an everyday thing, whatever the computer says.
    assert!(!behind(&anna(), &tap).takes_a_tap());
    // And one row of that kind is enough for a no.
    let mixed = with(whole_plugin(), |payload| {
        let to_anna = anna()["rows"][0].clone();
        payload["rows"].as_array_mut().unwrap().push(to_anna);
    });
    assert!(!behind(&mixed, &tap).takes_a_tap());
}

/// A card that is open stays the same when only the word for the key changes.
#[test]
fn the_word_for_the_key_makes_no_other_permission() {
    assert_eq!(says(&json!("tap")), says(&json!("check")));
}

#[test]
fn a_tap_can_allow_the_browser_on_all_public_websites() {
    let second = Phone::new(2).public();
    let now = at(FILED + MINUTE);
    for holder in [
        json!({"kind": "agent", "agent_id": "agent-cedar"}),
        json!({"kind": "project", "project_root": "/work/garden"}),
    ] {
        let payload = with(whole_plugin(), |payload| {
            payload["rows"][0] = json!({
                "holder": holder,
                "subject": {"kind": "ability", "id": "browser"},
                "resource": {"kind": "website", "key": "public", "label": "all public websites"},
                "actions": [{"id": "browser.browse", "effect": "change", "label": "Browse", "definition_digest": "de".repeat(32)}],
            });
        });
        let offered = behind(&payload, &json!("tap"));
        assert!(sign_by_tap(&offered, &second, now).is_ok());
        let checked = behind(&payload, &json!("check"));
        assert_eq!(
            sign_by_tap(&checked, &second, now).unwrap_err(),
            CantSign::NotOffered
        );
    }
}

#[test]
fn the_second_key_signs_one_everyday_permission_and_nothing_else() {
    let (first, second) = (Phone::new(1), Phone::new(2));
    let now = at(FILED + MINUTE);
    let refused = |grant: &ChoiceGrant| sign_by_tap(grant, &second.public(), now).unwrap_err();
    assert_eq!(refused(&says(&json!("check"))), CantSign::NotOffered);
    let to_anna = behind(&anna(), &json!("tap"));
    assert_eq!(refused(&to_anna), CantSign::NotOffered);

    let grant = says(&json!("tap"));
    let to_sign = sign_by_tap(&grant, &second.public(), now).unwrap();
    let signature = second.sign(to_sign.bytes());
    let answer = Value::Object(to_sign.answer(&signature, &second.public()).unwrap());
    let one = &answer["grantSignatures"][0];
    assert_eq!(one["signer"], second.key().as_str());
    assert_eq!(answer.as_object().unwrap().len(), 1);
    assert!(
        second
            .public()
            .has_signed(to_sign.bytes(), &decode(&one["signature_b64url"]))
    );

    // The first key signs other bytes for the same permission, because they name whoever signs.
    let by_check = sign_choice(&[&grant], bare(&first.key()), now).unwrap();
    assert_ne!(by_check.bytes(), to_sign.bytes());
    let wrong = to_sign.answer(&first.sign(to_sign.bytes()), &second.public());
    assert_eq!(wrong, Err(NoAnswer::Wrong));
}

/// Everything that the owner's own code has signed with a tap or with the check. On a computer where a tap is enough, its word and what this
/// phone reads in the bytes have to agree for each permission.
#[test]
fn what_was_recorded_with_a_tap_is_signed_byte_for_byte() {
    let all = sample("option-grant-v1/tap.json");
    let key = |list: &str| {
        let key = &all["key_book"][list][0]["public_key_b64url"];
        PublicKey::new(&decode(key)).unwrap()
    };
    let (first, second) = (key("devices"), key("tap_devices"));
    let now = at(10_000);
    let (mut by_tap, mut by_check) = (Vec::new(), Vec::new());
    for (name, case) in all.as_object().unwrap() {
        if case.get("file").is_none() {
            continue;
        }
        let served = ["list", "get"].iter().find_map(|call| {
            let result = case.get(call)?["reply"]["result"].clone();
            Some(
                result
                    .get("records")
                    .map_or(result.clone(), |all| all[0].clone()),
            )
        });
        let refused = &case["answer_with_tap_refused"]["reply"]["result"]["elicitation"];
        let card = served.unwrap_or_else(|| refused.clone());
        let mut words = Vec::new();
        let mut grants: Vec<ChoiceGrant> = Vec::new();
        for (id, grant) in behind_options(&card, &place()) {
            let mut options = card["options"].as_array().unwrap().iter();
            let option = options.find(|option| option["id"] == id.as_str()).unwrap();
            words.push(option["grant"]["signing"].clone());
            grants.push(grant.unwrap());
        }
        if let Some(asked) = case.get("picked_grants") {
            let reply = &asked["reply"]["result"];
            let selections = serde_json::from_value(asked["params"]["selections"].clone()).unwrap();
            let ticked = behind_ticks(reply, &card, &selections).unwrap();
            let all = reply["grants"].as_array().unwrap().iter();
            words.extend(all.map(|one| one["signing"].clone()));
            grants.extend(ticked.into_iter().map(|one| one.grant));
        }
        assert!(!grants.is_empty(), "{name}");
        for (word, grant) in words.iter().zip(&grants) {
            assert_eq!(json!("tap") == *word, grant.takes_a_tap(), "{name}");
        }
        let grants: Vec<&ChoiceGrant> = grants.iter().collect();
        let text = |signed: &str| decode(&case[signed]["text_b64url"]);
        match (case.get("signed_with_tap"), grants.as_slice()) {
            (Some(_), [only]) if only.takes_a_tap() => {
                let to_sign = sign_by_tap(only, &second, now).unwrap();
                assert_eq!(to_sign.bytes(), text("signed_with_tap"), "{name}");
                let call = case
                    .get("answer_with_tap_refused")
                    .unwrap_or(&case["answer"]);
                let sent = &call["params"]["grantSignatures"][0]["signature_b64url"];
                let answer = to_sign.answer(&decode(sent), &second).unwrap();
                assert_eq!(
                    answer["grantSignatures"][0]["signature_b64url"],
                    small(sent)
                );
                by_tap.push(name.as_str());
            }
            (Some(_), [only]) => {
                let why = sign_by_tap(only, &second, now).unwrap_err();
                assert_eq!(why, CantSign::NotOffered, "{name}");
            }
            // Several take the first key, so nothing here makes such a text for the second one.
            _ => {}
        }
        if case.get("signed_with_check").is_some() {
            let to_sign = sign_choice(&grants, bare(first.fingerprint()), now).unwrap();
            assert_eq!(to_sign.bytes(), text("signed_with_check"), "{name}");
            by_check.push(name.as_str());
        }
        if let Some(call) = case.get("answer_refused") {
            // Such a signature never leaves this phone.
            let sent = &call["params"]["grantSignatures"][0]["signature_b64url"];
            let to_sign = sign_by_tap(grants[0], &second, now).unwrap();
            let wrong = to_sign.answer(&decode(sent), &second);
            assert_eq!(wrong, Err(NoAnswer::Wrong), "{name}");
        }
    }
    assert_eq!(by_tap, ["option", "option_after_stricter_setting"]);
    assert_eq!(
        by_check,
        [
            "option_after_stricter_setting",
            "option_on_card_with_check",
            "sections_with_one_everyday",
            "sections_with_two_everyday",
        ]
    );
}
