//! What stays behind when a person always allows one kind of change in Calendar, Contacts, Reminders or Notes: a row for each list, calendar,
//! place or folder.

use card_words::filed;
use sentences::Language;

use crate::support::*;

const MODULE: &str = "cerebellum";

fn recorded() -> Vec<Value> {
    serde_json::from_str(include_str!(
        "../../fixtures/ability-changes-v1/permissions.json"
    ))
    .unwrap()
}

fn reply(case: &str) -> Value {
    let cases = recorded();
    let found = cases.iter().find(|one| one["case"] == case);
    found.unwrap_or_else(|| panic!("no case {case}"))["reply"].clone()
}

/// What Approvals makes of a reply of the module's own list.
fn list(reply: &Value) -> Vec<u8> {
    let module = with(
        json!({"module": MODULE, "status": "ok"}),
        json!({"grants": reply["grants"], "incomplete": reply["incomplete"] == true}),
    );
    answer("v1", &[module])
}

/// What Approvals tells the phone about a module's answer to a revoke. It has its own words for two of them: a removal that isn't confirmed
/// yet is `pending`, and a permission that isn't there any more is `already_gone`.
fn served(reply: &Value) -> Value {
    let outcome = match reply["outcome"].as_str() {
        Some("save_unconfirmed") => "pending",
        Some("not_found") => "already_gone",
        Some(same) => same,
        None => panic!("no outcome: {reply}"),
    };
    with(reply.clone(), json!({"outcome": outcome}))
}

/// The recorded permission, and the same one for a second calendar.
fn two_calendars() -> Vec<u8> {
    let mut reply = reply("a standing rule");
    let rows = reply["grants"].as_array_mut().unwrap();
    let mut second = rows[0].clone();
    second["id"] = json!(format!("change-rule-{}", "2".repeat(64)));
    second["scope_label"] = json!("The calendar “Work” (An account)");
    second["words"]["scope_label"]["values"]["place"] = json!("Work");
    rows.push(second);
    list(&reply)
}

fn hearing(body: &[u8]) -> Permissions {
    let mut all = paired(1);
    let taken = hears(&mut all, 0, body, NOW);
    assert_eq!(taken.unexpected, None);
    all
}

fn asks(all: &mut Permissions, row: &RowKey, body: &[u8]) -> Question {
    for ask in all.press(row) {
        let _ = all.heard(ask.id, Came::Answer(body), NOW);
    }
    question(all)
}

fn read(text: &Option<PermissionText>) -> [String; 2] {
    let text = text.as_ref().expect("words in the language of the app");
    [&text.subject, &text.scope].map(|one| filed::plain(one.as_ref().unwrap()))
}

#[test]
fn one_kind_of_change_in_two_calendars_is_two_rows_and_only_the_pressed_one_goes() {
    let body = two_calendars();
    let mut all = hearing(&body);
    let rows = all_rows(&all);
    assert_eq!(rows.len(), 2);
    let places = ["A calendar", "Work"].map(|name| format!("The calendar “{name}” (An account)"));
    for (row, place) in rows.iter().zip(&places) {
        assert_eq!(row.subject.as_str(), "Edit events");
        assert_eq!(row.sentence.as_ref().unwrap().as_str(), place);
        assert_eq!(row.offer, Offer::Revoke);
    }

    let asked = asks(&mut all, &rows[1].key, &body);
    assert_eq!(asked.subject.as_str(), "Edit events");
    assert_eq!(asked.sentence.as_ref().unwrap().as_str(), places[1]);
    assert_eq!(asked.choices.len(), 1);
    let calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(calls.len(), 1);
    let sent: Value = serde_json::from_str(&calls[0].params).unwrap();
    assert_eq!(sent["id"], format!("change-rule-{}", "2".repeat(64)));
    assert_eq!(sent["module"], MODULE);
    let _ = all.ended(
        calls[0].id,
        End::Answer(reply("a rule is removed").to_string().as_bytes()),
    );
    let rows = all_rows(&all);
    assert_eq!(states(&rows[0]), [PlaceState::Allowed]);
    assert!(matches!(states(&rows[1])[0], PlaceState::Revoked { .. }));
}

/// The question says what is taken away in the same words as the row on which the person pressed, also when the app changes its language
/// while the question is open.
#[test]
fn the_question_before_a_revoke_has_the_words_of_its_row() {
    let body = two_calendars();
    let mut all = hearing(&body);
    let mut seen = std::collections::BTreeSet::new();
    let row = all_rows(&all)[1].key.clone();
    asks(&mut all, &row, &body);
    for language in Language::ALL {
        all.set_language(language);
        let on_the_row = read(&all_rows(&all)[1].read);
        assert_eq!(read(&question(&all).read), on_the_row, "{language:?}");
        assert!(on_the_row[1].contains("Work") && on_the_row[1].contains("An account"));
        assert!(seen.insert(on_the_row), "{language:?}");
    }
}

#[test]
fn each_recorded_answer_to_a_revoke_is_understood() {
    let body = list(&reply("a standing rule"));
    let mut revokes = 0;
    for sample in recorded() {
        let case = sample["case"].as_str().unwrap();
        if sample["request"]["method"] != "permissions.revoke" {
            let reply = &sample["reply"];
            let all = hearing(&list(reply));
            assert_eq!(
                all_rows(&all).len(),
                reply["grants"].as_array().unwrap().len(),
                "{case}"
            );
            let notes = all.page().notes;
            let is_said = (notes.iter()).any(|one| matches!(one, Note::ModuleIncomplete { .. }));
            assert_eq!(is_said, reply["incomplete"] == true, "{case}");
            continue;
        }
        revokes += 1;
        let mut all = hearing(&body);
        let row = only(&all).key;
        let asked = asks(&mut all, &row, &body);
        let calls = all.confirm(asked.id, &asked.choices[0]);
        let sent: Value = serde_json::from_str(&calls[0].params).unwrap();
        assert_eq!(sent["id"], sample["request"]["params"]["id"], "{case}");
        let ended = all.ended(
            calls[0].id,
            End::Answer(served(&sample["reply"]).to_string().as_bytes()),
        );
        assert_eq!(ended.unexpected, None, "{case}");
        // A sentence of the computer about what became of it is shown, wherever the state has its place for it.
        if let Some(message) = sample["reply"]["message"].as_str() {
            let on_the_row = match &states(&only(&all))[0] {
                PlaceState::Pending { message, .. } => message.clone(),
                _ => None,
            };
            let said = all.page().said;
            let mut shown = said.iter().map(|one| &one.message).chain(&on_the_row);
            assert!(shown.any(|one| one.as_str() == message), "{case}");
        }
    }
    assert_eq!(revokes, 4);
}
