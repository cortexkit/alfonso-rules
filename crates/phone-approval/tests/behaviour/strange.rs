//! What this version doesn't understand. Then only a no is offered, or nothing at all.

use phone_approval::{Action, Event, OnlyDecline, Place, State, Without};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{Phone, answer_of, card, choosing, dangerous, ended, id, json_of, with};

#[test]
fn a_signed_part_cannot_fall_back_to_an_ordinary_yes() {
    let data = with(card(), |card| {
        card["configPlan"] = json!({"unreadable": true})
    });
    only_no(&data, OnlyDecline::NotBuilt);
}

#[test]
fn a_signed_kind_without_its_own_part_cannot_offer_a_yes() {
    for wrong_part in [false, true] {
        let data = with(card(), |card| {
            card["kind"] = json!("config_plan");
            if wrong_part {
                card["secretUse"] = json!({"items": []});
            }
        });
        let mut phone = Phone::with(&data);
        assert_eq!(phone.offered(), ["deny"]);
        assert!(answer_of(&phone.taps("allow")).is_none());
        assert!(answer_of(&phone.taps("deny")).is_some());
    }
}

fn only_no(card: &Value, why: OnlyDecline) {
    let mut phone = Phone::with(card);
    assert_eq!(phone.page().only_decline, Some(why), "{card}");
    assert_eq!(phone.offered(), ["deny"], "{card}");
    assert_eq!(phone.taps("allow"), [], "{card}");
    assert!(
        answer_of(&phone.taps("deny")).is_some(),
        "a no works: {card}"
    );
}

fn nothing(card: &Value, why: Option<OnlyDecline>) {
    let phone = Phone::with(card);
    assert_eq!(phone.page().only_decline, why, "{card}");
    assert_eq!(phone.offered(), [""; 0], "{card}");
    let state = State::Open {
        without: Some(Without::Elsewhere),
    };
    assert_eq!(phone.state(), state, "{card}");
}

#[test]
fn unknown_kinds_and_choices() {
    only_no(
        &with(card(), |card| card["kind"] = json!("someday")),
        OnlyDecline::UnknownKind,
    );
    for effect in [json!("choose"), json!("GRANT"), json!(1), json!(null)] {
        let strange = with(dangerous(), |card| card["options"][2]["effect"] = effect);
        only_no(&strange, OnlyDecline::UnknownChoice);
    }
    // One unknown choice is enough. The known yes beside it may mean something else then.
    let missing = with(dangerous(), |card| {
        card["options"][2].as_object_mut().unwrap().remove("effect");
    });
    only_no(&missing, OnlyDecline::UnknownChoice);
}

/// A signature or a key that this version doesn't have. The no needs neither.
#[test]
fn cards_that_need_a_signature_nobody_can_give_here() {
    let marked = with(card(), |card| card["grant"] = json!({}));
    only_no(&marked, OnlyDecline::NotBuilt);
}

/// The page for it is outside of this crate and reads the card itself. A no from here, or a second reader who understands it in another way,
/// would only do harm. It's the same for a card that has ended: that page knows what has become of the file.
#[test]
fn a_card_with_a_page_of_its_own_offers_nothing_here_and_is_not_read_again() {
    let recovery = with(card(), |card| {
        card["kind"] = json!("vault_recovery_passkey")
    });
    let has_ended = ended(&recovery, "withdrawn");
    for its in [&recovery, &has_ended] {
        // Nothing is known of it but its id, as when an alert has led here. One reading tells what it is.
        let mut phone = Phone::new();
        phone.opens(None, id(its));
        phone.reads(its);
        assert_eq!(phone.state(), State::HasItsOwnPage);
        let what = phone.page().what.expect("the card is there");
        assert_eq!(what.kind.own_page(), Some("vault_recovery_passkey"));
        phone.waits(1_000);
        assert_eq!(phone.offered(), Vec::<String>::new());
        assert_eq!(phone.taps("deny"), []);
        // It changes, its time is over, and the person looks at it again.
        assert_eq!(phone.hears(&has_ended), []);
        assert_eq!(phone.waits(3_600_000), []);
        assert_eq!(phone.does(Event::LookAgain), []);
        assert_eq!(phone.state(), State::HasItsOwnPage);
    }
}

/// A signed sort of card without its signed part. Nothing of the rest is shown, because it could say anything.
#[test]
fn signed_cards_without_what_is_signed() {
    for kind in [
        "grant",
        "secret_use",
        "config_plan",
        "vault_access",
        "flow_install",
    ] {
        let mut phone = Phone::with(&with(card(), |card| card["kind"] = json!(kind)));
        let page = phone.page();
        let signed = page.signed.expect("it's a signed one");
        assert_eq!(signed.facts, None, "{kind}");
        assert_eq!(signed.no_yes, Some(phone_approval::NoYes::OnlyNo), "{kind}");
        assert!(!signed.only_no.is_empty() && signed.yes.is_none(), "{kind}");
        assert_eq!(
            (phone.offered(), page.only_decline),
            (vec!["deny".to_owned()], None)
        );
        let (_, params) = answer_of(&phone.taps("deny")).expect("a no works");
        assert_eq!(params["choiceId"], "deny");
    }
}

#[test]
fn broken_members() {
    let members: [(&str, Value); 23] = [
        ("title", json!(1)),
        ("prompt", json!(null)),
        ("prompt", json!("")),
        ("prompt", json!(" \u{200B}")),
        ("target", json!("Garden calendar")),
        ("target", json!({"kind": "app"})),
        ("facts", json!({})),
        ("facts", json!([{"label": "Reads"}])),
        ("facts", json!([{"label": "Reads", "value": 7}])),
        ("preview", json!("text")),
        ("explanation", json!({"label": "Why"})),
        ("changes", json!({"label": "New", "text": null})),
        ("source", json!({"language": "x"})),
        (
            "dryRunText",
            json!({"summary": "x", "would": [1], "problems": []}),
        ),
        ("escalationNote", json!([])),
        ("requirePresence", json!("true")),
        ("requirePresence", json!(null)),
        ("appliesTo", json!(["every_computer"])),
        ("expiresAtMs", json!("soon")),
        ("subject", json!("Lark")),
        ("requesterName", json!(5)),
        ("cardPicks", json!(null)),
        ("transientPreview", json!({"label": "Draft", "bytes": 0})),
    ];
    for (member, value) in members {
        only_no(
            &with(card(), |card| card[member] = value),
            OnlyDecline::NotReadable,
        );
    }
    for input in [
        json!({}),
        json!([{"kind": "sealed_text", "id": "password", "label": "Password"}]),
    ] {
        only_no(
            &with(card(), |card| card["inputs"] = input),
            OnlyDecline::Input,
        );
    }
    assert_eq!(
        Phone::with(&with(card(), |card| card["inputs"] = json!([]))).offered(),
        ["allow", "deny"]
    );
}

#[test]
fn choices_that_are_not_clear() {
    type Change = fn(&mut Value);
    let changes: [Change; 14] = [
        |card| card["picksDigest"] = json!(""),
        |card| card["picksDigest"] = json!(7),
        |card| {
            card.as_object_mut().unwrap().remove("picksDigest");
        },
        |card| {
            card.as_object_mut().unwrap().remove("cardPicks");
        },
        |card| card["cardPicks"]["sections"] = json!([]),
        |card| card["cardPicks"]["sections"][1]["key"] = json!("calendars"),
        |card| card["cardPicks"]["sections"][0]["min"] = json!(3),
        |card| card["cardPicks"]["sections"][0]["max"] = json!(4),
        |card| card["cardPicks"]["sections"][0]["min"] = json!(-1),
        |card| card["cardPicks"]["sections"][0]["label"] = json!(""),
        |card| card["cardPicks"]["sections"][0]["options"][1]["id"] = json!("a"),
        |card| card["cardPicks"]["sections"][0]["options"][1]["label"] = json!(null),
        |card| card["cardPicks"]["sections"][0]["preselected"] = json!("a"),
        |card| card["kind"] = json!("tool_permission"),
    ];
    for change in changes {
        only_no(&with(choosing(), change), OnlyDecline::NotReadable);
    }
}

/// An answer names only the id of an option. If two share one, a no could be a yes.
#[test]
fn options_that_share_an_id() {
    let same = with(card(), |card| card["options"][1]["id"] = json!("allow"));
    nothing(&same, Some(OnlyDecline::NotReadable));
    // Not even the choices beside them count.
    let further = with(card(), |card| {
        let more = json!({"id": "allow", "label": "Allow all", "effect": "grant"});
        card["options"].as_array_mut().unwrap().push(more);
    });
    nothing(&further, Some(OnlyDecline::NotReadable));
    // An option whose id can't be read could be any.
    let hidden = with(card(), |card| card["options"][0]["id"] = json!(1));
    nothing(&hidden, Some(OnlyDecline::NotReadable));
    for options in [json!(null), json!("deny"), json!([1])] {
        nothing(
            &with(card(), |card| card["options"] = options),
            Some(OnlyDecline::NotReadable),
        );
    }
    let without = with(card(), |card| {
        card.as_object_mut().unwrap().remove("options");
    });
    nothing(&without, Some(OnlyDecline::NotReadable));
}

#[test]
fn a_card_that_leaves_no_no() {
    let only_yes = with(card(), |card| {
        card["options"].as_array_mut().unwrap().remove(1);
    });
    nothing(&only_yes, Some(OnlyDecline::NoDecline));
    let unreadable = with(card(), |card| card["options"][1]["label"] = json!(""));
    nothing(&unreadable, Some(OnlyDecline::UnknownChoice));
}

/// Two readers could see two different cards in it.
#[test]
fn a_member_that_is_there_twice() {
    let text = card().to_string();
    let twice = [
        text.replacen('{', r#"{"prompt":"Harmless","#, 1),
        // The same name in other letters.
        text.replacen('{', r#"{"pr\u006fmpt":"Harmless","#, 1),
        text.replacen(r#""value":"#, r#""value":"Nothing","value":"#, 1),
    ];
    for text in twice {
        let mut phone = Phone::with(&card());
        let raw: Box<serde_json::value::RawValue> = serde_json::from_str(&text).unwrap();
        let mut came = phone.came(&card());
        came.card = raw.into();
        phone.does(phone_approval::Event::Came(came));
        assert_eq!(
            phone.page().only_decline,
            Some(OnlyDecline::NotReadable),
            "{text}"
        );
        assert_eq!(phone.offered(), ["deny"]);
    }
}

#[test]
fn characters_that_nobody_can_see() {
    let command = sample("sandbox-escape-v1/cases.json")["phone-get"]["reply"]["result"].clone();
    for (member, text) in [
        ("command", "printf example\u{202E}"),
        ("cwd", "/example/\u{200B}orchard"),
        ("cwd", "/example\n/orchard"),
        ("shell", "/bin/sh\u{00A0}"),
        ("reason", "Harmless\u{2066}"),
    ] {
        let phone = Phone::with(&with(command.clone(), |card| {
            card["sandboxEscape"][member] = json!(text)
        }));
        assert_eq!(
            phone.page().only_decline,
            Some(OnlyDecline::HiddenCharacters),
            "{member}"
        );
        assert_eq!(phone.offered(), ["decline"]);
    }
    let tool = with(card(), |card| card["kind"] = json!("tool_permission"));
    only_no(
        &with(tool.clone(), |card| card["command"] = json!("rm \u{202E}x")),
        OnlyDecline::HiddenCharacters,
    );
    only_no(
        &with(tool, |card| card["paths"] = json!(["/a", "/b\u{200D}"])),
        OnlyDecline::HiddenCharacters,
    );
    // In words they do no harm, and they are handed on.
    let words = with(card(), |card| {
        card["prompt"] = json!("Water the 👩‍🌾 garden?")
    });
    assert_eq!(Phone::with(&words).offered(), ["allow", "deny"]);
}

#[test]
fn a_command_that_is_not_whole() {
    let command = sample("sandbox-escape-v1/cases.json")["phone-get"]["reply"]["result"].clone();
    for member in [
        "command",
        "cwd",
        "shell",
        "background",
        "escapes_level",
        "reason",
    ] {
        let less = with(command.clone(), |card| {
            card["sandboxEscape"]
                .as_object_mut()
                .unwrap()
                .remove(member);
        });
        let phone = Phone::with(&less);
        assert_eq!(
            phone.page().only_decline,
            Some(OnlyDecline::NotReadable),
            "{member}"
        );
        assert_eq!(phone.offered(), ["decline"]);
    }
    for member in ["sandboxEscape", "expiresAtMs"] {
        let less = with(command.clone(), |card| {
            card.as_object_mut().unwrap().remove(member);
        });
        assert_eq!(Phone::with(&less).offered(), ["decline"], "{member}");
    }
}

/// Nothing at the computer stops an app that forgets to say it.
#[test]
fn every_computer_is_always_said() {
    let everywhere = with(card(), |card| card["appliesTo"] = json!("every_computer"));
    let place = Place::EveryComputer {
        asked_on: "studio".to_owned(),
    };
    let mut phone = Phone::with(&everywhere);
    assert_eq!(phone.page().place, place);
    phone.taps("allow");
    assert_eq!(phone.page().place, place);
    // It says so from now on, and then it's another request.
    let mut phone = Phone::with(&card());
    let before = phone.page();
    phone.hears(&everywhere);
    assert_eq!(phone.page().place, place);
    assert_ne!(phone.page().version, before.version);
    // An unknown word counts as not given.
    let phone = Phone::with(&with(card(), |card| {
        card["appliesTo"] = json!("some_computers")
    }));
    assert_eq!(phone.page().place, Place::On("studio".to_owned()));
    assert_eq!(phone.offered(), ["allow", "deny"]);
    assert_eq!(phone.approval.unknown(), ["appliesTo.some_computers"]);
}

/// The service promises that a member which changes what a yes allows comes only to an app that has declared it.
#[test]
fn unknown_members_are_ignored_and_noted() {
    let phone = Phone::with(&with(card(), |card| {
        card["someday"] = json!({"a": 1});
        card["options"][0]["someday"] = json!(true);
        // These are the asker's own data.
        card["scope"] = json!({"amount": 5});
        card["duration"] = json!("ever");
        card["argsDigest"] = json!("x");
    }));
    assert_eq!(phone.offered(), ["allow", "deny"]);
    assert_eq!(phone.approval.unknown(), ["card.someday", "option.someday"]);
}

/// `commandNote` is read only on a command outside the sandbox. On another kind it isn't part of what a yes allows,
/// and it is named in `unknown` so its presence isn't silently lost.
#[test]
fn a_command_note_on_another_kind_is_named_in_unknown() {
    for note in [
        json!("Part of the command couldn't be read."),
        json!(7),
        Value::Null,
    ] {
        let phone = Phone::with(&with(card(), |card| card["commandNote"] = note.clone()));
        assert_eq!(phone.offered(), ["allow", "deny"]);
        assert_eq!(phone.approval.unknown(), ["card.commandNote"], "{note}");
        assert!(phone.page().what.unwrap().command.is_none());
    }

    // On `sandbox_escape` the note is read onto the command instead, and nothing is unknown.
    let sandbox =
        sample("sandbox-escape-v1/partly-read.json")["phone-get"]["reply"]["result"].clone();
    let phone = Phone::with(&sandbox);
    assert!(phone.approval.unknown().is_empty());
    let page = phone.page();
    assert!(
        page.what
            .as_ref()
            .unwrap()
            .command
            .as_ref()
            .unwrap()
            .note
            .is_some()
    );
}

/// The caller hands in what isn't a card at all.
#[test]
fn no_card_at_all() {
    for text in [
        "1",
        "[]",
        "{}",
        "\"el_1\"",
        r#"{"elicitationId":"el_1"}"#,
        r#"{"elicitationId":"el_1","state":"someday"}"#,
    ] {
        let raw: Value = serde_json::from_str(text).unwrap();
        let mut phone = Phone::new();
        let mut came = phone.came(&card());
        came.card = json_of(&raw);
        let actions = phone.does(phone_approval::Event::Open(phone_approval::Opening {
            computer: came.computer.clone(),
            id: "el_1".to_owned(),
            card: Some(came),
            names: crate::support::names(),
            own_device: None,
        }));
        assert!(matches!(actions[..], [Action::Read(..)]));
        assert!(
            matches!(phone.state(), State::Looking | State::Unreadable),
            "{text}"
        );
        assert_eq!(phone.offered(), [""; 0]);
    }
}
