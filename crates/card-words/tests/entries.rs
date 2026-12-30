//! Entries in the history of answers. The invented ones take phrases of another kind; the recorded ones have their own.

use std::{fs, path::Path};

use card_words::{
    Difference, Reader, Text, Unreadable, Where, Why, Words, explain_entry, on_computer, read_entry,
};
use cause_words::PhraseProblem;
use sentences::{EnglishZone, Language, english};
use serde_json::{Value, json};

const KEEPER: &str = "cingulate";
const GETS_NONE: &str = "Mara isn’t receiving messages.";
const STAYS: &str = "Messages in shared rooms don’t leave this computer.";

const fn reader(language: Language) -> Reader<'static> {
    Reader {
        language,
        names: &(),
    }
}

fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 1_798_365_600_000,
    }
}

fn gets_none() -> Value {
    json!({"module": "prefrontal", "code": "fonso_gets_no_messages", "values": {"fonso": {"id": "head-a", "name": "Mara"}}})
}

fn stays() -> Value {
    json!({"module": "prefrontal", "code": "rooms_stuck"})
}

/// An entry as it comes, with every text that can have words. The phrases are of another kind than those of a real history.
fn good() -> Value {
    json!({
        "id": "el_7", "kind": "grant", "answeredAtMs": 1000,
        "answeredBy": {"kind": "person", "device": "phone-1", "deviceName": "Zoe's phone"},
        "title": "Allow this access?", "prompt": "Review what is asked.",
        "target": {"kind": "grant", "label": "Grant"},
        "subject": {"label": "Credential Vault"},
        "summary": GETS_NONE,
        "details": [{"label": "Mara", "value": STAYS}, {"label": GETS_NONE, "value": "Studio, Laptop"}],
        "refused": [{"label": "seed-shop-key", "value": STAYS}],
        "facts": [{"label": STAYS, "value": "Use this secret"}],
        "picked": ["Garden beds", GETS_NONE],
        "choice": {"id": "allow", "effect": "grant", "label": "Allow", "answer": STAYS, "standing": true},
        "words": {
            "summary": gets_none(),
            "details": [{"label": "as_written", "value": stays()}, {"label": gets_none(), "value": "as_written"}],
            "refused": [{"label": "as_written", "value": stays()}],
            "facts": [{"label": stays(), "value": "as_written"}],
            "picked": ["as_written", gets_none()],
            "choice": {"answer": stays()},
        },
    })
}

fn german(entry: &Value) -> Option<Words> {
    read_entry(entry, KEEPER, &Where::Here, &reader(Language::German))
}

fn said(text: Option<&Text>) -> String {
    let Some(Text::Ours(paragraphs)) = text else {
        panic!("a text of ours, not {text:?}")
    };
    let lines = paragraphs.iter().flat_map(|one| &one.lines);
    lines.map(|line| english(line, zone())).collect()
}

fn refused(change: fn(&mut Value), path: &str, reason: Why) {
    let mut entry = good();
    change(&mut entry);
    assert_eq!(german(&entry), None, "{path}");
    let why = explain_entry(&entry, KEEPER, &Where::Here, &reader(Language::German));
    let path = path.to_owned();
    assert_eq!(why, Err(Unreadable { path, reason }));
}

#[test]
fn an_entry_is_read_as_a_whole() {
    let words = german(&good()).unwrap();
    assert!(said(words.summary()).contains("Mara"));
    assert!(said(words.answer()).contains("Computer"));
    let (label, value) = words.detail(0).unwrap();
    assert_eq!(label, &Text::AsWritten);
    assert!(said(Some(value)).contains("Computer"));
    let (label, value) = words.detail(1).unwrap();
    assert!(said(Some(label)).contains("Mara"));
    assert_eq!(value, &Text::AsWritten);
    assert_eq!(words.detail(2), None);
    assert!(said(words.refused(0).map(|(_, value)| value)).contains("Computer"));
    assert!(said(words.fact(0).map(|(label, _)| label)).contains("Computer"));
    assert_eq!(words.picked(0), Some(&Text::AsWritten));
    assert!(said(words.picked(1)).contains("Mara"));
}

#[test]
fn what_the_summary_says_too_can_lack_words_and_is_left_out_then() {
    let words = german(&good()).unwrap();
    for path in ["title", "prompt", "target/label", "subject/label"] {
        assert_eq!(words.get(path), None, "{path}");
    }
    let mut entry = good();
    entry["words"]["title"] = stays();
    entry["words"]["subject"] = json!({"label": gets_none()});
    entry["title"] = json!(STAYS);
    entry["subject"]["label"] = json!(GETS_NONE);
    let words = german(&entry).unwrap();
    assert!(said(words.get("title")).contains("Computer"));
    assert!(said(words.get("subject/label")).contains("Mara"));
}

/// A service that is newer than this version may say more. An app of this version doesn't show that, so the rest stays in its language.
#[test]
fn a_text_that_this_version_does_not_know_is_left_out() {
    let mut entry = good();
    entry["place"] = json!("At home.");
    entry["words"]["place"] = json!({"code": "from_next_year"});
    assert_eq!(german(&entry).unwrap(), german(&good()).unwrap());
}

#[test]
fn an_entry_with_a_gap_stays_english() {
    let none = |entry: &mut Value| drop(entry.as_object_mut().unwrap().remove("words"));
    refused(none, "", Why::MissingWords);
    let summary = |entry: &mut Value| entry["words"]["summary"] = Value::Null;
    refused(summary, "summary", Why::BadText);
    let answer = |entry: &mut Value| drop(entry["words"].as_object_mut().unwrap().remove("choice"));
    refused(answer, "choice/answer", Why::MissingText);
    let none_filed = |entry: &mut Value| {
        entry["words"].as_object_mut().unwrap().remove("choice");
        entry["choice"].as_object_mut().unwrap().remove("answer");
    };
    refused(none_filed, "choice/answer", Why::MissingText);
    let row = |entry: &mut Value| drop(entry["words"]["details"].as_array_mut().unwrap().pop());
    refused(row, "details/1/label", Why::MissingText);
    let picked = |entry: &mut Value| {
        entry["words"]["picked"]
            .as_array_mut()
            .unwrap()
            .push(json!("as_written"));
    };
    refused(picked, "picked/2", Why::ExtraText);
    let button = |entry: &mut Value| entry["words"]["choice"]["label"] = json!("as_written");
    refused(button, "choice/label", Why::ExtraText);
}

#[test]
fn a_phone_says_which_computer_it_is_also_in_english() {
    let english = reader(Language::English);
    assert_eq!(read_entry(&good(), KEEPER, &Where::Here, &english), None);
    let studio = on_computer("Studio", Some("c-studio"), Language::English);
    let words = read_entry(&good(), KEEPER, &studio, &english).unwrap();
    assert_eq!(
        said(words.answer()),
        "Messages in shared rooms don’t leave Studio."
    );
    let words = explain_entry(&good(), KEEPER, &Where::Here, &english).unwrap();
    assert_eq!(words.first_difference(zone()), None);
}

/// Every entry in the replies of one recording, whether it has words or not.
fn recorded(recording: &str) -> Vec<(String, Value)> {
    fn find(value: &Value, file: &str, found: &mut Vec<(String, Value)>) {
        match value {
            Value::Object(fields) if fields.contains_key("answeredAtMs") => {
                found.push((format!("{file} {}", value["id"]), value.clone()));
            }
            Value::Object(fields) => (fields.values()).for_each(|one| find(one, file, found)),
            Value::Array(all) => (all.iter()).for_each(|one| find(one, file, found)),
            _ => {}
        }
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(recording);
    let mut found = Vec::new();
    for file in fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|ends| ends == "json") {
            let reply: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            let name = path.file_stem().unwrap().to_str().unwrap();
            find(&reply, name, &mut found);
        }
    }
    found
}

/// The reader has no phrases for Orchard Tools because the service was invented for the recordings.
fn as_the_maker_wrote_it(words: &mut Value, in_a_join: bool) {
    match words {
        Value::Object(fields) if fields.get("module") == Some(&json!("orchard-tools")) => {
            let text = match fields["code"].as_str() {
                Some("read_notes") => "Read the orchard notes.".to_owned(),
                Some("send_notes") => "Send the orchard notes.".to_owned(),
                Some("read_notes_in") => format!(
                    "Read the orchard notes in {}.",
                    fields["values"]["places"].as_str().unwrap()
                ),
                other => panic!("{other:?}"),
            };
            *words = if in_a_join {
                json!({ "written": text })
            } else {
                json!("as_written")
            };
        }
        Value::Object(fields) => {
            for (name, value) in fields {
                as_the_maker_wrote_it(value, name == "of");
            }
        }
        Value::Array(all) => {
            for one in all {
                as_the_maker_wrote_it(one, in_a_join);
            }
        }
        _ => {}
    }
}

#[test]
fn a_programs_arguments_stay_verbatim_and_no_arguments_has_its_own_word() {
    // The paired phone's approval and refusal entries, with and without program arguments.
    let entries: [Value; 2] =
        serde_json::from_str(include_str!("filings/program-entries.json")).unwrap();
    for (index, entry) in entries.iter().enumerate() {
        for language in Language::ALL {
            let words = explain_entry(entry, KEEPER, &Where::Here, &reader(language)).unwrap();
            if language == Language::English {
                assert!(words.differences(zone()).next().is_none());
            }
            assert_ne!(words.summary().unwrap(), &Text::AsWritten);
            // A command may name a link. The file that runs has its own label.
            let program = said(words.detail(1).map(|(label, _)| label));
            let file = said(words.detail(2).map(|(label, _)| label));
            assert_ne!(program, file, "{language:?}");
            if language == Language::English {
                assert_eq!(program, "Program");
                assert_eq!(file, "Actual program file");
            }
            for path in [1, 2] {
                let (label, value) = words.detail(path).unwrap();
                assert_ne!(label, &Text::AsWritten);
                assert_eq!(value, &Text::AsWritten);
            }
            let (label, value) = words.detail(3).unwrap();
            assert_ne!(label, &Text::AsWritten);
            assert_eq!(value == &Text::AsWritten, index == 0);
        }
    }
}

#[test]
fn only_a_verified_command_identifies_a_person() {
    let rows = recorded("history-given-v1.2");
    assert_eq!(rows.len(), 11);
    let mut verified = 0;
    let mut unknown = 0;
    let mut unknown_provider = 0;
    for (name, entry) in rows {
        // An unknown Calendar or Maps phrase requires the original English entry
        // in full. Translating only the surrounding labels could change its meaning.
        let provider = &entry["words"]["summary"]["of"][1];
        let invented = matches!(
            (provider["module"].as_str(), provider["code"].as_str()),
            (Some("cerebellum"), Some("calendars")) | (Some("plexus"), Some("may_use_map"))
        );
        unknown_provider += usize::from(invented);
        for language in Language::ALL {
            if invented {
                let why =
                    explain_entry(&entry, KEEPER, &Where::Here, &reader(language)).unwrap_err();
                assert_eq!(why.path, "summary/of/1");
                assert_eq!(why.reason, Why::Phrase(PhraseProblem::Unknown));
                assert!(read_entry(&entry, KEEPER, &Where::Here, &reader(language)).is_none());
                continue;
            }
            let words = explain_entry(&entry, KEEPER, &Where::Here, &reader(language))
                .unwrap_or_else(|why| panic!("{name} in {language:?}: {why:?}"));
            if language == Language::English && name.starts_with("commands ") {
                let expected = if entry["answeredBy"]["verified"] == true {
                    verified += 1;
                    "Using the command line"
                } else {
                    unknown += 1;
                    assert_eq!(entry["answeredBy"]["kind"], "command");
                    "A command (who ran it isn’t known)"
                };
                assert_eq!(said(words.detail(0).map(|(_, value)| value)), expected);
            }
        }
    }
    assert_eq!((verified, unknown, unknown_provider), (1, 2, 4));
}

/// Every recorded entry with words reads whole in every language, and its English is the one that came.
#[test]
fn the_recorded_entries_say_exactly_what_their_words_say() {
    let mut named = Vec::new();
    for (recording, with_words) in [
        ("answer-history-words-v1", 44),
        ("answer-history-v1.5", 13),
        ("../../phone-history/fixtures/answer-history-v1", 13),
        (
            "../../phone-history/fixtures/answer-history-words-v1-0.98.0",
            44,
        ),
        (NEWEST_WORDS, 45),
    ] {
        let mut read = 0;
        for (name, mut entry) in recorded(recording) {
            // The long reports have their own character-by-character check below.
            if long_report_ending(&entry).is_some() {
                continue;
            }
            let Some(words) = entry.get_mut("words") else {
                assert_eq!(german(&entry), None, "{name}");
                continue;
            };
            as_the_maker_wrote_it(words, false);
            let words = explain_entry(&entry, KEEPER, &Where::Here, &reader(Language::English));
            let words = words.unwrap_or_else(|wrong| panic!("{name}: {wrong:?}"));
            let different: Vec<_> = (words.differences(zone()))
                .map(|one| (one.filed, one.rendered.clone()))
                .collect();
            // Approvals wrote "This computer" for itself, and its words name that computer, because they are read on phones, too.
            match different.as_slice() {
                [] => {}
                [("This computer", ours)] if ours == "Studio" => named.push(name.clone()),
                other => panic!("{name}: {other:?}"),
            }
            for language in Language::ALL {
                let has = read_entry(&entry, KEEPER, &Where::Here, &reader(language)).is_some();
                assert_eq!(has, language != Language::English, "{name}");
            }
            read += 1;
        }
        assert_eq!(read, with_words, "{recording}");
    }
    assert_eq!(named, ["saved-answers \"el_orchard_15\""; 3]);
}

const TAGGED_WORDS: &str = "../../phone-history/fixtures/answer-history-words-v1-0.98.0";
const NEWEST_WORDS: &str = "../../phone-history/fixtures/answer-history-words-v1-0.99.0";

fn long_report_ending(entry: &Value) -> Option<&'static str> {
    match entry["id"].as_str() {
        Some("rm_report_orchard-tools:long-1") => Some(" · and 3 more"),
        Some("rm_report_orchard-tools:long-0") => Some(""),
        _ => None,
    }
}

#[test]
fn the_two_long_reported_summaries_keep_their_beginning_and_ending() {
    let entries: Vec<_> = recorded(TAGGED_WORDS)
        .into_iter()
        .filter_map(|(_, entry)| Some((long_report_ending(&entry)?, entry)))
        .collect();
    assert_eq!(entries.len(), 2);
    let english = reader(Language::English);
    for (ending, mut entry) in entries {
        let name = entry["id"].as_str().unwrap().to_owned();
        assert_eq!(
            explain_entry(&entry, KEEPER, &Where::Here, &english).unwrap_err(),
            Unreadable {
                path: "summary/of/1".to_owned(),
                reason: Why::Phrase(PhraseProblem::Unknown),
            },
            "{name}: the invented provider's words are unknown without the test substitution"
        );
        for language in Language::ALL {
            assert!(
                read_entry(&entry, KEEPER, &Where::Here, &reader(language)).is_none(),
                "{name}: {language:?}"
            );
        }
        as_the_maker_wrote_it(&mut entry["words"], false);
        let words = explain_entry(&entry, KEEPER, &Where::Here, &english).unwrap();
        let filed = entry["summary"].as_str().unwrap();
        let rendered = said(words.summary());

        let (prefix, suffix) = filed.split_once('…').unwrap();
        assert_eq!(suffix, ending, "{name}");
        let uncut = rendered.strip_suffix(ending).unwrap();
        // Only the permission wording can be cut. The rendered summary still has its action and permission before any count.
        assert_eq!(uncut.split(" · ").count(), 2, "{name}");
        let budget = 120 - 1 - suffix.chars().count();
        assert!(uncut.chars().count() > budget, "{name}");
        let at_cut: String = uncut.chars().take(budget).collect();
        assert_eq!(prefix, at_cut.trim_end_matches(' '), "{name}");
        assert!((119..=120).contains(&filed.chars().count()), "{name}");

        assert_eq!(
            words.differences(zone()).collect::<Vec<_>>(),
            [Difference {
                path: "summary",
                filed,
                rendered,
                index: prefix.chars().count(),
            }],
            "{name}: even an intentional cut is an exact diagnostic difference"
        );
    }
}

/// "This computer" in a removal is the one that keeps the history, and a phone says its name.
#[test]
fn a_phone_says_on_which_computer_a_permission_was_revoked() {
    for recording in ["answer-history-words-v1", TAGGED_WORDS, NEWEST_WORDS] {
        revoked_on_computer(recording);
    }
}

fn revoked_on_computer(recording: &str) {
    let all = recorded(recording);
    let (_, entry) = all
        .iter()
        .find(|(name, _)| name.ends_with("\"rm_1799827200000_1\""))
        .unwrap();
    let on = |language, on: &Where| {
        let words = explain_entry(entry, KEEPER, on, &reader(language)).unwrap();
        ["details/1/label", "details/1/value"].map(|path| said(words.get(path)))
    };
    let studio = on_computer("Studio", Some("c-studio"), Language::English);
    assert_eq!(
        on(Language::English, &Where::Here),
        ["Revoked on", "This computer"]
    );
    assert_eq!(on(Language::English, &studio), ["Revoked on", "Studio"]);
    assert_eq!(on(Language::German, &studio), ["Widerrufen auf", "Studio"]);
}
