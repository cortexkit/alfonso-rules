use card_words::filed;
use sentences::Language;

use crate::{
    links::{ACCESS, EXTRAS, github_list},
    support::*,
};

fn aft() -> Vec<Value> {
    let response: Value =
        serde_json::from_str(include_str!("../../fixtures/permission-rows-v1/aft.json")).unwrap();
    response["grants"].as_array().unwrap().clone()
}

fn one_aft() -> Value {
    aft().into_iter().next().unwrap()
}

fn with_aft(rows: &[Value]) -> Permissions {
    let mut list = paired(1);
    let mut on = computer(0);
    on.modules = [Module {
        id: "aft".into(),
        name: "Agent Foundational Toolkit".into(),
    }]
    .into();
    list.set_computers(vec![on]);
    hears(&mut list, 0, &answer("v1", &[module("aft", rows)]), NOW);
    list
}

fn scope(row: &Row) -> String {
    filed::plain(row.read.as_ref().unwrap().scope.as_ref().unwrap())
}

#[test]
fn recorded_permission_words_change_the_display_and_search_but_not_the_row_key() {
    let mut list = with_aft(&aft());
    let english = all_rows(&list);
    let index = english
        .iter()
        .position(|row| {
            row.sentence
                .as_ref()
                .is_some_and(|text| text.as_str() == "read files in /Users/example/garden")
        })
        .unwrap();
    let id = english[index].key.clone();
    assert_eq!(
        scope(&english[index]),
        "read files in /Users/example/garden"
    );
    assert!(!list.search("read files", NOW).is_empty());

    list.set_language(Language::German);
    let german = all_rows(&list);
    assert_eq!(
        english.iter().map(|row| &row.key).collect::<Vec<_>>(),
        german.iter().map(|row| &row.key).collect::<Vec<_>>()
    );
    assert_eq!(
        scope(&german[index]),
        "Dateien in /Users/example/garden lesen"
    );
    assert!(list.search("read files", NOW).is_empty());
    assert!(
        list.search("dateien lesen", NOW)
            .iter()
            .flat_map(|found| &found.rows)
            .any(|row| row.key == id)
    );
}

#[test]
fn recorded_permission_words_are_read_from_disk_in_the_current_language() {
    let list = with_aft(&[one_aft()]);
    let kept = list.to_keep(&key(0)).unwrap();
    let mut restarted = paired(1);
    restarted.set_language(Language::German);
    assert!(restarted.restore(&key(0), &kept));
    assert_eq!(
        scope(&only(&restarted)),
        "Dateien in /Users/example/garden lesen"
    );

    let old = one_with(&[row("a")]).to_keep(&key(0)).unwrap();
    let mut restarted = paired(1);
    restarted.set_language(Language::German);
    assert!(restarted.restore(&key(0), &old));
    assert!(only(&restarted).read.is_none());
}

#[test]
fn a_recorded_legacy_last_read_row_keeps_its_plain_labels() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/permissions-legacy-last-read-v1-cingulate-v0.86.0/stopped-phone.json"
    ))
    .unwrap();
    let mut list = paired(1);
    list.set_language(Language::German);
    let reply = &sample["stopped"]["reply"];
    let taken = hears(&mut list, 0, reply.to_string().as_bytes(), NOW);
    assert!(taken.list_changed && taken.unexpected.is_none());
    let rows = all_rows(&list);
    let row = rows.iter().find(|row| row.offer == Offer::Revoke).unwrap();
    assert_eq!(row.subject.as_str(), "Send email");
    assert_eq!(
        row.sentence.as_ref().unwrap().as_str(),
        "Send email to mail.example.test"
    );
    assert!(row.read.is_none());
    assert_eq!(row.places[0].seen, Seen::NotSince(Some(1_060_000)));
    assert!(!row.places[0].can_confirm);
}

#[test]
fn recorded_words_keep_the_same_permission_when_its_module_stops() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/permissions-last-read-v1/row-words.json"
    ))
    .unwrap();
    let mut list = paired(1);
    list.set_language(Language::German);
    let mut row_key = None;
    for (recording, seen) in [
        ("live", Seen::WithTheList),
        ("one_stopped", Seen::NotSince(Some(1_060_000))),
    ] {
        let reply = &sample[recording]["reply"];
        let taken = hears(&mut list, 0, reply.to_string().as_bytes(), NOW);
        assert!(
            taken.list_changed && taken.unexpected.is_none(),
            "{recording}"
        );
        let rows = all_rows(&list);
        assert_eq!(rows.len(), 3, "{recording}");
        let grove = rows
            .iter()
            .find(|row| row.subject.as_str() == "Grove settings")
            .unwrap();
        // The invented provider has no phrase catalog, so the recorded label is shown as written.
        assert_eq!(grove.sentence.as_ref().unwrap().as_str(), "Check the grove");
        assert_eq!(grove.places[0].seen, seen);
        assert_eq!(grove.offer, Offer::Revoke);
        assert!(!grove.places[0].can_confirm);
        if let Some(row_key) = &row_key {
            assert_eq!(row_key, &grove.key);
        } else {
            row_key = Some(grove.key.clone());
        }
    }
    assert!(matches!(
        &list.page().notes[..],
        [Note::ModuleOff { module, read_at: Some(1_060_000), .. }]
            if module.id.as_ref() == "grove-tools"
    ));
    let kept: Value = serde_json::from_slice(&list.to_keep(&key(0)).unwrap()).unwrap();
    let grove = kept["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "grove-tools")
        .unwrap();
    assert_eq!(
        grove["rows"][0]["phrases"]["words"],
        json!({"scope_label": {"code": "check_grove"}, "subject_label": "as_written"})
    );
}

#[test]
fn an_address_only_inside_permission_words_keeps_the_whole_row_off_disk() {
    let mut private = one_aft();
    private["words"]["scope_label"]["values"]["folder"] = json!("private@post.example");
    let list = with_aft(&[private]);
    assert_eq!(all_rows(&list).len(), 1);
    let kept = list.to_keep(&key(0)).unwrap();
    assert!(!String::from_utf8_lossy(&kept).contains("private@post.example"));
    let mut restarted = paired(1);
    assert!(restarted.restore(&key(0), &kept));
    assert!(all_rows(&restarted).is_empty());
}

const GERMAN_ACCESS: &str = "Lesen, Ändern, Senden, Testläufe abbrechen und wiederholen";
const GERMAN_EXTRAS: [&str; 3] = [
    "Schädliche Kommentare von Personen ohne Berechtigungen im Repository löschen",
    "Labels an Issues anderer Personen hinzufügen und entfernen",
    "Testläufe starten und Versionen veröffentlichen",
];

#[test]
fn the_vaults_names_of_actions_are_read_in_the_persons_language() {
    let mut all = paired(1);
    hears(&mut all, 0, &github_list("before-main"), NOW);
    // In English the row itself says it.
    let english = all_rows(&all);
    assert!(english.iter().all(|row| row.read.is_none()));

    all.set_language(Language::German);
    let german = all_rows(&all);
    let scopes: Vec<_> = german.iter().map(scope).collect();
    assert_eq!(scopes[0], GERMAN_ACCESS);
    assert_eq!(scopes[1..], GERMAN_EXTRAS);
    for (before, after) in english.iter().zip(&german) {
        assert_eq!(before.key, after.key);
        assert_eq!(before.sentence, after.sentence);
    }
    assert!(!all.search("abbrechen wiederholen", NOW).is_empty());

    // The question before a revoke speaks about the same rows.
    for ask in all.press(&german[0].key) {
        let _ = all.heard(ask.id, Came::Answer(&github_list("before-main")), NOW);
    }
    let asked = question(&all);
    assert_eq!(asked.sentence.as_ref().unwrap().as_str(), ACCESS);
    assert!(asked.names_actions);
    let ends: Vec<_> = (asked.also_ends.iter())
        .map(|end| (end.row.words.as_str(), end.row.names_actions))
        .collect();
    assert_eq!(ends, EXTRAS.map(|words| (words, true)));
}

/// Half a translation would say that nothing else is allowed.
#[test]
fn one_unknown_name_keeps_the_whole_row_in_english() {
    let row = |names: &str| {
        with(
            row("bot"),
            json!({"scope": "fleet-grant", "scope_label": names}),
        )
    };
    let read = |module_id: &str, row: Value| {
        let mut all = paired(1);
        let row = with(row, json!({"module": module_id}));
        hears(
            &mut all,
            0,
            &answer("v1", &[module(module_id, &[row])]),
            NOW,
        );
        all.set_language(Language::German);
        only(&all).read
    };
    assert!(read("claustrum", row("Read, Send")).is_some());
    assert_eq!(read("claustrum", row("Read, Merge everything, Send")), None);
    // Another service, or another kind of row of the vault, can mean something else by the same word.
    assert_eq!(read("plexus", row("Read, Send")), None);
    let other = with(row("Read, Send"), json!({"scope": "api_key"}));
    assert_eq!(read("claustrum", other), None);
}
