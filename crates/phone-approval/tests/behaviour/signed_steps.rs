//! From the tap to the answer: one signature for all of the card, everything looked at anew after it, and nothing leaves twice.

use phone_approval::{
    Action, Age, Answered, Event, Handed, Line, NoCheck, NoYes, NotHere, Note, SignEnd, SignedLine,
    State,
};
use phone_signed::NoAnswer;
use serde_json::{Value, json};

use crate::signed_support::{
    Key, connection, decode, digest, digests_in, fleet_request, handed_of, install, list_text,
    own_key, permission, request, settings, sign_of, uses,
};
use crate::support::{
    MINUTE, OTHER, OWN, Phone, SECOND, START, answer_of, answered, ended, no, with, yes,
};

const OPEN: State = State::Open { without: None };
const CHANGED: Line = Line::Signed(SignedLine::ChangedMeanwhile);

/// An automation with three permissions.
fn three() -> Value {
    let all = [1, 2, 3].map(|number| permission(number, START));
    install(&all, &[])
}

/// What the owner's list has for this app. Written out here, so that a feature that goes missing is noticed.
#[test]
fn what_this_version_declares() {
    let expected = [
        "option-group",
        "sandbox-escape-approval",
        "sandbox-escape-always",
        "sandbox-escape-always-label",
        "served-time",
        "transient-preview",
        "transient-preview-once",
        "option-presence",
        "option-grant",
        "grant-card",
        "grant-card-groups",
        "grant-card-secrets",
        "grant-card-alternatives",
        "secret-rule-port",
        "grant-card-batch",
        "grant-card-batch-64",
        "config-plan",
        "config-plan-files",
        "secret-use-approval",
        "secret-use-envelope",
        "secret-hour",
        "grant-hour",
        "secret-sign-in",
        "flow-install-grants",
        "flow-install-entry-statements",
        "flow-install-fleet-statements",
        "vault-access-approval",
        "vault-recovery-passkey",
    ];
    assert_eq!(phone_approval::CLIENT_FEATURES, expected);
}

/// The person has all three on one screen, so Android asks once.
#[test]
fn one_prompt_for_everything_on_the_card() {
    let mut phone = Phone::signs(&three());
    let sign = phone.allows_for_sure();
    let state = State::Signing {
        length: "allow".to_owned(),
    };
    assert_eq!(phone.state(), state);
    let secrets = three()["flowInstall"]["secrets"].clone();
    let records = secrets.as_array().unwrap().iter();
    let mut digests: Vec<String> = records
        .map(|one| digest(&decode(&one["grant"]["record_b64url"])))
        .collect();
    digests.sort_unstable();
    let own = own_key().public().fingerprint().as_str().to_owned();
    assert_eq!(sign.bytes, list_text(&digests, &own));

    let actions = phone.gives(&sign);
    assert_eq!(actions.len(), 1);
    let (_, params) = answer_of(&actions).expect("the answer");
    let list = &params["grantListSignature"];
    assert_eq!(digests_in(list), digests);
    assert_eq!(list["signer"], own);
    assert!(own_key().fits(&sign.bytes, &decode(&list["signature_b64url"])));
    // Not one member more than the contract allows.
    let mut names: Vec<&String> = params.as_object().unwrap().keys().collect();
    names.sort();
    let expected = [
        "choiceId",
        "clientFeatures",
        "elicitationId",
        "grantListSignature",
    ];
    assert_eq!(names, expected);
    let sending = State::Sending {
        option: "allow".to_owned(),
    };
    assert_eq!(phone.state(), sending);
    // The end once more, and another tap.
    assert_eq!(phone.gives(&sign), []);
    phone.waits(SECOND);
    assert_eq!(phone.allows(), []);
}

/// With one permission nothing is listed. The computer refuses a list of one.
#[test]
fn a_single_permission_has_its_own_signature() {
    let mut phone = Phone::signs(&install(&[permission(1, START)], &[]));
    let (_, params) = answer_of(&phone.allows_and_signs()).unwrap();
    assert_eq!(params["grantSignatures"].as_array().unwrap().len(), 1);
    assert_eq!(params.get("grantListSignature"), None);
}

#[test]
fn a_signed_answer_ends_like_every_other() {
    let card = settings(0);
    let mut phone = Phone::signs(&card);
    let (number, params) = answer_of(&phone.allows_and_signs()).unwrap();
    assert_eq!(params["expectedRound"], 0);
    assert!(params.get("statement").is_some() && params.get("signature_b64url").is_some());
    phone.is_answered(number, yes(&answered(&card, "approve", Some(OWN))));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.by, phone_approval::By::ThisPhone);
    // Nobody has signed the option's words.
    assert_eq!(settled.how, phone_approval::Ending::Allowed(None));

    // A doubt: the card is read, and it still waits. The person may do it again, and it's signed anew.
    let mut phone = Phone::signs(&card);
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    assert_eq!(phone.state(), State::Unsure);
    phone.reads(&card);
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::NotAnswered))
    );
    phone.waits(SECOND);
    assert!(sign_of(&phone.allows()).is_some());
}

/// Nothing was sent, and the page is as before.
#[test]
fn a_prompt_that_ends_without_a_signature_ends_all() {
    let key_gone = Line::NoCheck(NoCheck::KeyGone);
    for (end, line) in [
        (SignEnd::Cancelled, Line::NothingApproved),
        (
            SignEnd::NotPossible(NoCheck::NoScreenLock),
            Line::NoCheck(NoCheck::NoScreenLock),
        ),
        (
            SignEnd::NotPossible(NoCheck::NoFinger),
            Line::NoCheck(NoCheck::NoFinger),
        ),
        (
            SignEnd::NotPossible(NoCheck::Other),
            Line::NoCheck(NoCheck::Other),
        ),
        (SignEnd::KeyGone, key_gone.clone()),
        (SignEnd::NotPossible(NoCheck::KeyGone), key_gone.clone()),
    ] {
        let mut phone = Phone::signs(&three());
        let sign = phone.allows_for_sure();
        assert_eq!(phone.is_signed(sign.id, end.clone()), []);
        assert_eq!(
            (phone.state(), phone.page().line),
            (OPEN, Some(line.clone()))
        );
        assert_eq!(phone.gives(&sign), [], "it's too late for that one");
        phone.waits(SECOND);
        if line == key_gone {
            // Until somebody has set it up again.
            let why = Some(NoYes::NotHere(NotHere::Preparing));
            assert_eq!(phone.signed().no_yes, why);
        } else {
            // The person can do it again.
            assert_ne!(phone.allows_for_sure().id, sign.id);
        }
    }
}

/// The device may stop the whole app right after the check. Whoever has the device when it goes on hasn't been checked.
#[test]
fn a_signature_that_has_waited_too_long_sends_nothing() {
    for card in [three(), uses(&[request(1)])] {
        for (waited, goes_out) in [(10 * SECOND - 1, true), (10 * SECOND, false), (-1, false)] {
            let mut phone = Phone::signs(&card);
            let sign = phone.allows_for_sure();
            let signature = SignEnd::Signature(own_key().sign(&sign.bytes));
            let at = phone.now.steady + (-waited).max(0);
            phone.passes(waited.max(0));
            let actions = phone.does(Event::Signed(sign.id, signature, at));
            let sent = answer_of(&actions).is_some() || handed_of(&actions).is_some();
            assert_eq!(sent, goes_out, "{waited}");
            if !goes_out {
                assert_eq!(actions, []);
                assert_eq!(phone.page().line, Some(Line::NothingApproved));
                assert_eq!(phone.state(), OPEN);
            }
        }
    }
}

#[test]
fn a_wrong_signature_sends_nothing() {
    let mut phone = Phone::signs(&three());
    let sign = phone.allows_for_sure();
    let wrong = SignEnd::Signature(Key::new(9).sign(&sign.bytes));
    let actions = phone.is_signed(sign.id, wrong);
    assert_eq!(
        actions,
        [Action::Note(Note::WrongSignature(NoAnswer::Wrong))]
    );
    let line = Line::Signed(SignedLine::WrongSignature);
    assert_eq!((phone.state(), phone.page().line), (OPEN, Some(line)));
    // One that isn't a signature at all, on a card for the vault.
    let mut phone = Phone::signs(&uses(&[request(1)]));
    let sign = phone.allows_for_sure();
    let actions = phone.is_signed(sign.id, SignEnd::Signature(vec![1, 2, 3]));
    assert_eq!(
        actions,
        [Action::Note(Note::WrongSignature(NoAnswer::Wrong))]
    );
    assert_eq!(phone.state(), OPEN);
}

/// Whatever ends a check of the person ends a signature, too.
#[test]
fn a_card_that_changes_or_ends_during_the_prompt() {
    let other = with(three(), |card| {
        let more = permission(4, START);
        let secrets = card["flowInstall"]["secrets"].as_array_mut().unwrap();
        secrets[2] = more;
    });
    let expired = ended(&three(), "expired");
    let elsewhere = answered(&three(), "decline", Some(OTHER));
    type Change<'a> = (&'a str, Box<dyn Fn(&mut Phone) -> Vec<Action> + 'a>);
    let changes: [Change<'_>; 7] = [
        ("another card", Box::new(|phone| phone.hears(&other))),
        ("expired", Box::new(|phone| phone.hears(&expired))),
        ("elsewhere", Box::new(|phone| phone.hears(&elsewhere))),
        ("not in the list", Box::new(|phone| phone.lists(&[]))),
        ("closed", Box::new(|phone| phone.does(Event::Close))),
        (
            "its time is over",
            Box::new(|phone| phone.waits(10 * MINUTE)),
        ),
        (
            "unreadable",
            Box::new(|phone| phone.hears(&json!({"elicitationId": "el_1"}))),
        ),
    ];
    for (name, change) in changes {
        let mut phone = Phone::signs(&three());
        let sign = phone.allows_for_sure();
        let actions = change(&mut phone);
        assert!(actions.contains(&Action::EndSign(sign.id)), "{name}");
        // The person was faster than the closing.
        assert_eq!(phone.gives(&sign), [], "{name}");
        match name {
            "another card" => {
                assert_eq!((phone.state(), phone.page().line), (OPEN, Some(CHANGED)));
            }
            "closed" => assert_eq!(phone.approval.page(), None),
            _ => assert!(!matches!(phone.state(), State::Signing { .. }), "{name}"),
        }
    }
}

/// A new end of the card or a new word of the asker isn't another card.
#[test]
fn what_is_no_change_does_not_end_a_signature() {
    let mut phone = Phone::signs(&three());
    let sign = phone.allows_for_sure();
    phone.hears(&with(three(), |card| {
        card["expiresAtMs"] = json!(START + 20 * MINUTE);
        card["blockUntilMs"] = json!(START + 2 * MINUTE);
        card["prompt"] = json!("Another prompt");
    }));
    assert!(answer_of(&phone.gives(&sign)).is_some());
}

/// Bytes that old are refused anyway.
#[test]
fn it_ends_by_itself_after_three_minutes() {
    let mut phone = Phone::signs(&three());
    let sign = phone.allows_for_sure();
    assert_eq!(phone.waits(179 * SECOND), []);
    let actions = phone.waits(SECOND);
    assert_eq!(actions, [Action::EndSign(sign.id)]);
    let line = Some(Line::NothingApproved);
    assert_eq!((phone.state(), phone.page().line), (OPEN, line));
    // Android has stopped the app meanwhile, and the signature is in the queue. It's too late all the same.
    let mut phone = Phone::signs(&uses(&[request(1)]));
    let sign = phone.allows_for_sure();
    phone.passes(3 * MINUTE);
    assert_eq!(phone.gives(&sign), [Action::EndSign(sign.id)]);
    assert_eq!(phone.state(), OPEN);
}

/// The three minutes are over, and the first thing that the machine hears is a tap from the page that said "signing". It was
/// made on a button that stood still, so it begins nothing.
#[test]
fn a_tap_on_a_page_that_was_signing_begins_nothing() {
    let mut phone = Phone::signs(&three());
    let sign = phone.allows_for_sure();
    phone.passes(3 * MINUTE);
    assert_eq!(phone.allows(), [Action::EndSign(sign.id)]);
    assert_eq!(phone.state(), OPEN);
}

/// Behind the finger on the sensor an answer waits only shortly for the computer, and never longer than the card.
#[test]
fn a_signed_answer_waits_only_shortly() {
    let mut phone = Phone::signs(&three());
    let actions = phone.allows_and_signs();
    let Some(Action::Answer { until, .. }) = actions.first() else {
        panic!("{actions:?}")
    };
    assert_eq!(*until, phone.now.steady + 10 * SECOND);
}

/// For the vault it isn't an answer. The chain gets everything that it needs, and only once.
#[test]
fn a_yes_for_the_vault_is_handed_over() {
    let card = install(&[permission(1, START)], &[connection(2, true)]);
    let mut phone = Phone::signs(&card);
    let tapped = phone.now.steady;
    let sign = phone.allows_for_sure();
    phone.waits(30 * SECOND);
    phone.now.real += MINUTE;
    let actions = phone.gives(&sign);
    let yes = handed_of(&actions).expect("it's for the vault");
    assert_eq!(actions.len(), 1);
    assert_eq!(
        (yes.computer.as_str(), yes.id.as_str()),
        ("computer-studio", "el_1")
    );
    assert_eq!(
        (yes.round, yes.tapped, yes.all_or_nothing),
        (0, tapped, true)
    );
    // The request ends nine minutes after it was made, by the vault's clock, and the phone's was set a minute on.
    let left = START + 9 * MINUTE - (phone.now.real - MINUTE);
    assert_eq!(yes.until - phone.now.real, left);
    let answer: Value = serde_json::from_str(&yes.answer).unwrap();
    // Both calls carry the one signature, over the envelope and the permission together.
    let call: Value = serde_json::from_str(&yes.params).unwrap();
    let list = &answer["grantListSignature"];
    assert_eq!(digests_in(list), digests_in(&call));
    assert_eq!(list["signature_b64url"], call["signature_b64url"]);
    assert_eq!(phone.gives(&sign), []);
    phone.waits(SECOND);
    assert_eq!(phone.taps("decline"), []);
}

#[test]
fn a_yes_that_the_chain_does_not_take() {
    let card = uses(&[request(1)]);
    let mut phone = Phone::signs(&card);
    let yes = handed_of(&phone.allows_and_signs()).unwrap();
    phone.does(Event::Handed(yes.number, Handed::NotSent));
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::NotSent))
    );
    // The end comes only once, and a new one is a new yes.
    phone.waits(SECOND);
    let again = handed_of(&phone.allows_and_signs()).unwrap();
    assert_ne!(again.number, yes.number);
    let state = phone.state();
    assert_eq!(phone.does(Event::Handed(yes.number, Handed::NotSent)), []);
    assert_eq!(phone.state(), state);

    // Nobody knows whether it's written down. The next start of the app could still send it.
    let mut phone = Phone::signs(&card);
    let yes = handed_of(&phone.allows_and_signs()).unwrap();
    phone.does(Event::Handed(yes.number, Handed::NotKnown));
    let may_be = State::AtTheVault(phone_approval::AtVault::MayBeAllowed);
    assert_eq!((phone.state(), phone.offered()), (may_be, vec![]));
}

/// A no to a signed card names its round and carries no signature.
#[test]
fn the_no_needs_no_signature() {
    let mut phone = Phone::with(&settings(3));
    let (number, params) = answer_of(&phone.taps("decline")).unwrap();
    let expected = json!({
        "elicitationId": "el_1", "choiceId": "decline", "expectedRound": 3,
        "clientFeatures": phone_approval::CLIENT_FEATURES,
    });
    assert_eq!(params, expected);
    phone.is_answered(number, yes(&answered(&settings(3), "decline", Some(OWN))));
    assert!(matches!(phone.state(), State::Settled(_)));
}

/// The filing has changed meanwhile, or the statement has counted before. The card is read, and nothing goes out by itself.
#[test]
fn refusals_of_settings_lead_to_reading() {
    for (code, line) in [
        ("round_changed", Line::Changed),
        ("statement_reused", Line::NotAnswered),
    ] {
        let mut phone = Phone::signs(&settings(0));
        let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
        let actions = phone.is_answered(number, no(code, None));
        assert!(matches!(actions[..], [Action::Read(..)]), "{code}");
        assert_eq!(phone.state(), State::Looking);
        assert_eq!(phone.reads(&settings(0)), []);
        assert_eq!((phone.state(), phone.page().line), (OPEN, Some(line)));
    }
}

/// With a signature these bytes are a permission. So neither they nor a signature stand anywhere that a log could take them
/// from.
#[test]
fn nothing_of_a_signature_is_in_debug() {
    let mut seen = String::new();
    let mut secrets: Vec<Vec<u8>> = Vec::new();
    for card in [
        settings(0),
        three(),
        uses(&[fleet_request(1)]),
        uses(&[request(1)]),
        install(&[permission(1, START)], &[connection(2, true)]),
    ] {
        let mut phone = Phone::signs(&card);
        let sign = phone.allows_for_sure();
        let signature = own_key().sign(&sign.bytes);
        secrets.extend([sign.bytes.clone(), signature.clone()]);
        seen += &format!("{sign:?} {:?} {:?}", phone.approval, phone.page());
        let event = Event::Signed(sign.id, SignEnd::Signature(signature), phone.now.steady);
        seen += &format!("{event:?}");
        let actions = phone.does(event);
        seen += &format!("{actions:?} {:?}", phone.approval);
    }
    assert_eq!(secrets.len(), 10);
    for secret in secrets {
        let base64 = crate::signed_support::encode(&secret);
        let base64 = base64.as_str().unwrap();
        assert!(!seen.contains(base64));
        assert!(!seen.contains(&format!("{secret:?}")));
        assert!(!seen.contains(&*String::from_utf8_lossy(&secret)));
    }
    assert!(!seen.contains("envelope_b64url") && !seen.contains("signature_b64url"));
}

/// The yes that was given on a page doesn't get lost with it. When the page is opened again, it knows.
#[test]
fn a_page_that_is_closed_and_opened_again() {
    let card = three();
    let mut phone = Phone::signs(&card);
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    phone.does(Event::Close);
    phone.opens(Some(&card), "el_1");
    assert!(matches!(phone.state(), State::Sending { .. }));
    let age = Age {
        asked: phone.now.steady,
        clock_ahead: None,
    };
    let reply = yes(&answered(&card, "allow", Some(OWN)));
    phone.does(Event::Answered(number, Answered::Answered(reply, age)));
    assert!(matches!(phone.state(), State::Settled(_)));
}
