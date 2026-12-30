use phone_approval::{Event, Who, glance};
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
fn a_saved_key_request_always_uses_the_signed_fonso() {
    let mut phone = Phone::signs(&claimed(json!(" Harbour\u{202e} House ")));
    let page = phone.page();
    assert!(matches!(page.who, Some(Who::Fonso(fonso)) if fonso.name.as_deref() == Some("Lark")));

    let mut names = all_names();
    names.computers.own_fonsos.clear();
    phone.does(Event::Names(names));
    assert!(
        matches!(phone.page().who, Some(Who::Fonso(fonso)) if fonso.id == "agent-lark" && fonso.name.as_deref() != Some("Harbour"))
    );
}

#[test]
fn the_unsigned_label_does_not_change_the_page_glance_or_yes() {
    let plain = claimed(Value::Null);
    let other = claimed(json!("Harbour"));
    let mut phone = Phone::signs(&plain);
    let before = phone.page();
    phone.hears(&other);
    let after = phone.page();
    assert_eq!(after, before);
    assert_eq!(
        glance(&json_of(&plain), &all_names()),
        glance(&json_of(&other), &all_names())
    );

    let with_label = phone.allows_for_sure();
    let without_label = Phone::signs(&plain).allows_for_sure();
    assert_eq!(
        (with_label.words, with_label.bytes),
        (without_label.words, without_label.bytes)
    );
}

#[test]
fn neither_a_project_label_nor_another_name_changes_the_signed_page() {
    for label in [
        Value::Null,
        json!(""),
        json!("\u{200b}"),
        json!("   "),
        json!("  Lark  "),
        json!("lArK"),
        json!("Lark in project Garden"),
        json!("Harbour in project Lark"),
        json!("Harbour\u{202e} House"),
    ] {
        let phone = Phone::signs(&claimed(label.clone()));
        assert_eq!(
            phone.page(),
            Phone::signs(&claimed(Value::Null)).page(),
            "{label:?}"
        );
    }
}
