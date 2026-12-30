//! Cards that have the facts of their texts beside the English.

use std::{collections::BTreeMap, path::Path};

use phone_approval::{At, CardText, Change, Comparison, DryRun, GlanceLine, Page, Silence, glance};
use serde_json::{Value, json, value::to_raw_value};

use crate::support::{Phone, card, names};

#[test]
fn the_option_path_is_for_the_label_the_person_reads() {
    let mut card = card();
    card["options"][0]["id"] = json!("allow/a~b");
    card["options"][0]["local_label"] = json!("This is for this computer only");
    let phone = Phone::with(&card);
    let label = phone.offer("allow/a~b").label;
    assert_eq!(label.at, At::Card("options/allow~1a~0b/label".into()));
    assert_eq!(label.text, card["options"][0]["label"]);
    assert_ne!(label.text, card["options"][0]["local_label"]);
}

/// All served cards in a JSON file of requests and replies, wherever they lie in it.
fn cards(value: &Value, found: &mut Vec<Value>) {
    match value {
        Value::Object(members) => {
            let is_card = ["elicitationId", "kind", "state"]
                .iter()
                .all(|name| members.contains_key(*name));
            if is_card {
                found.push(value.clone());
            }
            members.values().for_each(|value| cards(value, found));
        }
        Value::Array(all) => all.iter().for_each(|value| cards(value, found)),
        _ => {}
    }
}

fn read(folder: &Path, found: &mut Vec<(String, Value)>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for path in entries.map(|entry| entry.unwrap().path()) {
        if path.is_dir() {
            read(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "json") {
            let mut all = Vec::new();
            cards(
                &serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap(),
                &mut all,
            );
            found.extend(
                all.into_iter()
                    .map(|card| (path.display().to_string(), card)),
            );
        }
    }
}

fn recordings() -> Vec<(String, Value)> {
    let mut found = Vec::new();
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for folder in [
        "fixtures",
        "../card-words/fixtures",
        "../phone-signed/fixtures",
    ] {
        read(&here.join(folder), &mut found);
    }
    found
}

/// A separate reading of the card's members, using card-words paths rather than how phone-approval reads the JSON.
fn filed<'a>(card: &'a Value, path: &str) -> Option<&'a str> {
    let of_id = |list: &'a Value, key: &str, id: &str| {
        let id = id.replace("~1", "/").replace("~0", "~");
        list.as_array()?.iter().find(|row| row[key] == id)
    };
    let mut at = card;
    let mut parts = path.split('/');
    while let Some(part) = parts.next() {
        at = match part {
            "options" | "inputs" => of_id(at.get(part)?, "id", parts.next()?)?,
            "picks" => of_id(at.get("cardPicks")?.get("sections")?, "key", parts.next()?)?,
            "rows" if path.starts_with("picks/") => of_id(at.get("options")?, "id", parts.next()?)?,
            "command_note" => at.get("commandNote")?,
            "no_answer" => at.get("noAnswer")?,
            "dry_run_text" => at.get("dryRunText")?,
            "transient_preview" => at.get("transientPreview")?,
            _ if at.is_array() => at.get(part.parse::<usize>().ok()?)?,
            _ => at.get(part)?,
        };
    }
    at.as_str()
}

fn detail_texts<'a>(
    comparison: Option<&'a Comparison>,
    dry: Option<&'a DryRun>,
    into: &mut Vec<&'a CardText>,
) {
    if let Some(comparison) = comparison {
        into.push(&comparison.against);
        into.extend(&comparison.note);
        for row in &comparison.rows {
            into.push(&row.label);
            match &row.change {
                Change::Changed { before, after } => into.extend(before.iter().chain([after])),
                Change::Added(text) | Change::Removed(text) => into.push(text),
                Change::Other(all) => into.extend(all),
            }
        }
    }
    if let Some(dry) = dry {
        into.push(&dry.summary);
        into.extend(dry.would.iter().chain(&dry.problems));
    }
}

fn page_texts(page: &Page) -> Vec<&CardText> {
    let mut texts = Vec::new();
    if let Some(what) = &page.what {
        texts.extend(what.title.iter().chain(&what.prompt).chain(&what.note));
        texts.extend(what.target.iter().map(|target| &target.label));
        texts.extend(&what.warnings);
        for row in what.facts.iter().chain(&what.capabilities) {
            texts.extend([&row.label, &row.value]);
        }
        for labeled in [&what.explanation, &what.changes, &what.preview]
            .into_iter()
            .flatten()
        {
            texts.extend([&labeled.label, &labeled.text]);
        }
        detail_texts(what.comparison.as_ref(), what.dry_run.as_ref(), &mut texts);
        texts.extend(what.command.iter().flat_map(|command| &command.note));
        texts.extend(what.field.iter().map(|field| &field.label));
    }
    if let Some(own) = page
        .signed
        .as_ref()
        .and_then(|signed| signed.says_itself.as_ref())
    {
        texts.extend(own.title.iter().chain(&own.warnings));
        for row in own.facts.iter().chain(&own.capabilities) {
            texts.extend([&row.label, &row.value]);
        }
        for labeled in [&own.explanation, &own.changes, &own.preview]
            .into_iter()
            .flatten()
        {
            texts.extend([&labeled.label, &labeled.text]);
        }
        detail_texts(own.comparison.as_ref(), own.dry_run.as_ref(), &mut texts);
    }
    if let Silence::Option(text) | Silence::Words(text) = &page.silence {
        texts.push(text);
    }
    for section in &page.sections {
        texts.push(&section.section.label);
        for row in &section.section.options {
            texts.extend([&row.label, &row.title]);
            texts.extend(&row.detail);
        }
    }
    for option in &page.options {
        texts.push(&option.label);
        texts.extend(&option.detail);
    }
    if let phone_approval::State::Settled(settled) = &page.state
        && let phone_approval::Ending::Allowed(label)
        | phone_approval::Ending::Declined(label)
        | phone_approval::Ending::Unclear(label) = &settled.how
    {
        texts.extend(label);
    }
    texts.extend(page.text.iter().map(|text| &text.label));
    texts
}

#[test]
fn recorded_text_paths_name_the_words_that_were_filed() {
    let mut checked = 0;
    for (sample, card) in recordings() {
        // A settled card already in hand needn't start another read. Replay a reply to an open read instead.
        let mut phone = Phone::new();
        phone.opens(None, card["elicitationId"].as_str().unwrap());
        phone.reads(&card);
        let page = phone.page();
        let row = glance(&to_raw_value(&card).unwrap().into(), &names());
        let row = match &row.glance().line {
            GlanceLine::Question(question) => Some(question),
            _ => None,
        };
        for text in page_texts(&page).into_iter().chain(row) {
            let At::Card(path) = &text.at else { continue };
            let english = filed(&card, path).unwrap_or_else(|| panic!("{sample}: missing {path}"));
            let english = if path.as_ref() == "transient_preview/label" {
                phone_approval::unseen::line(english)
            } else {
                english.to_owned()
            };
            assert_eq!(text.text, english, "{sample}: {path}");
            checked += 1;
        }
    }
    assert!(checked > 100, "checked {checked} texts");
}

#[test]
fn a_tap_for_the_old_words_does_not_count() {
    let mut before = card();
    before["requesterLabel"] = json!("reserved:cingulate");
    before["words"] = json!({"title": "as_written"});
    let mut phone = Phone::with(&before);
    phone.waits(crate::support::SECOND);
    let reading = phone.approval.reading().unwrap();
    let first = reading.page().clone();
    assert_eq!(reading.served().unwrap().card(), &before);
    assert_eq!(reading.served().unwrap().filed_by(), Some("cingulate"));
    let tap = phone_approval::Tap {
        version: first.version,
        choices: first.choices,
        option: "allow".into(),
    };

    let mut after = before.clone();
    after["words"]["title"] = json!({"code": "card_title"});
    phone.hears(&after);
    phone.waits(crate::support::SECOND);
    assert_eq!(phone.does(phone_approval::Event::Tap(tap)), []);
    let reading = phone.approval.reading().unwrap();
    assert_ne!(reading.page().version, first.version);
    assert_eq!(reading.page().what, first.what);
    assert_eq!(reading.served().unwrap().card(), &after);
    assert!(matches!(
        phone.taps("allow").as_slice(),
        [phone_approval::Action::Answer { .. }]
    ));

    let row = |card| glance(&to_raw_value(card).unwrap().into(), &names());
    assert_eq!(row(&before).glance(), row(&after).glance());
    assert_ne!(row(&before), row(&after));
    assert_eq!(row(&after).served().unwrap().card(), &after);
}

#[test]
fn no_served_card_when_there_is_nothing_to_show_or_the_yes_is_signed() {
    use phone_approval::{Event, Reading, State};

    let mut phone = Phone::new();
    assert!(phone.approval.reading().is_none());
    let read = phone.opens(None, "el_1");
    assert!(phone.approval.reading().unwrap().served().is_none());
    phone.hears(&card());
    assert!(phone.approval.reading().unwrap().served().is_some());
    phone.does(Event::Read(
        read,
        Reading::Refused("elicitation_not_found".to_owned(), phone.age()),
    ));
    assert!(matches!(phone.page().state, State::Gone(_)));
    assert!(phone.approval.reading().unwrap().served().is_none());

    let signed = crate::signed_support::settings(1);
    let phone = Phone::signs(&signed);
    assert!(phone.page().signed.is_some());
    assert!(phone.approval.reading().unwrap().served().is_none());
    assert!(
        glance(&to_raw_value(&signed).unwrap().into(), &names())
            .served()
            .is_none()
    );
}

/// The facts that give a card's texts in another language do not change its English or its options.
#[test]
fn the_facts_of_the_texts_do_not_change_the_filed_english_or_options() {
    let found: Vec<_> = recordings()
        .into_iter()
        .filter(|(_, card)| card.get("words").is_some())
        .collect();
    let mut kinds = BTreeMap::<String, usize>::new();
    for (path, card) in &found {
        let mut without = card.clone();
        without.as_object_mut().unwrap().remove("words");
        let kind = card["kind"].as_str().unwrap();
        *kinds.entry(kind.to_owned()).or_default() += 1;
        let (with, without) = (Phone::with(card), Phone::with(&without));
        assert_eq!(with.page(), without.page(), "{path}");
        // They aren't in the app's record of what it doesn't know, either.
        assert_eq!(
            with.approval.unknown(),
            without.approval.unknown(),
            "{path}"
        );
    }
    // The three kinds whose texts Approvals writes itself, and others.
    for kind in [
        "tool_permission",
        "macos_permission",
        "sandbox_escape",
        "consent",
        "package",
    ] {
        assert!(kinds.contains_key(kind), "{kinds:?}");
    }
    assert!(found.len() > 20, "{kinds:?}");
}
