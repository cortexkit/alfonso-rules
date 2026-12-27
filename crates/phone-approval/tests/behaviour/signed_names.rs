use phone_approval::{CardText, Event, Who, glance};
use serde_json::{Value, json};

use crate::signed_support::{all_names, request, uses};
use crate::support::{Phone, json_of, with};

fn claimed(label: Value) -> Value {
    with(uses(&[request(1)]), |card| {
        card["subject"] = json!({"agentId": "agent-lark"});
        if !label.is_null() {
            card["subject"]["label"] = label;
        }
    })
}

#[test]
fn a_secret_request_warns_of_a_different_name_only_if_its_signed_fonso_is_known() {
    let mut phone = Phone::signs(&claimed(json!(" Harbour\u{202e} House ")));
    let page = phone.page();
    assert!(matches!(page.who, Some(Who::Fonso(fonso)) if fonso.name.as_deref() == Some("Lark")));
    assert_eq!(
        page.request_calls_itself,
        Some(CardText {
            text: "Harbour\\u202e House".into(),
            at: phone_approval::At::AsWritten
        })
    );

    let mut names = all_names();
    names.computers.own_fonsos.clear();
    phone.does(Event::Names(names));
    assert_eq!(phone.page().request_calls_itself, None);
}

#[test]
fn the_unsigned_warning_does_not_change_the_title_glance_or_yes() {
    let plain = claimed(Value::Null);
    let other = claimed(json!("Harbour"));
    let mut phone = Phone::signs(&plain);
    let before = phone.page();
    phone.hears(&other);
    let after = phone.page();
    assert_eq!(
        after.request_calls_itself,
        Some(CardText {
            text: "Harbour".into(),
            at: phone_approval::At::AsWritten
        })
    );
    assert_eq!(
        (after.version, after.who, after.what, after.signed),
        (before.version, before.who, before.what, before.signed)
    );
    assert_eq!(
        glance(&json_of(&plain), &all_names()),
        glance(&json_of(&other), &all_names())
    );

    let with_warning = phone.allows_for_sure();
    let without_warning = Phone::signs(&plain).allows_for_sure();
    assert_eq!(
        (with_warning.words, with_warning.bytes),
        (without_warning.words, without_warning.bytes)
    );
}

#[test]
fn empty_and_equivalent_secret_request_names_give_no_warning() {
    for label in [
        Value::Null,
        json!(""),
        json!("\u{200b}"),
        json!("   "),
        json!("  Lark  "),
        json!("lArK"),
    ] {
        let phone = Phone::signs(&claimed(label.clone()));
        assert_eq!(phone.page().request_calls_itself, None, "{label:?}");
    }
}
