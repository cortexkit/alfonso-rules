//! The cards that Approvals writes itself, in all languages: a file, a folder or a command that a Fonso asks for, a folder that macOS
//! keeps closed, and a command outside the sandbox.

mod whole_cards;

use std::{collections::BTreeSet, fs, path::Path};

use card_words::{Reader, Text, Why, explain, read};
use cause_words::{Phrase, PhraseProblem, phrase};
use sentences::{EnglishZone, Language, text};
use serde_json::{Value, json};

/// The module that files these cards. It adds only the reason and the text for no answer.
const FILED_BY: &str = "aft";

fn json_at(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn served(name: &str) -> Value {
    json_at(&format!("fixtures/approvals-cards-v1/{name}.json"))
}

fn sandbox(file: &str, case: &str) -> Value {
    json_at(&format!("fixtures/sandbox-escape-v1.5/{file}.json"))[case]["reply"]["result"].take()
}

/// The recorded cards, and beside them those of the recording of commands outside the sandbox.
fn recorded() -> Vec<(String, Value)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/approvals-cards-v1");
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|file| {
            file.unwrap()
                .path()
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    names.sort();
    let mut cards: Vec<_> = names
        .into_iter()
        .map(|name| {
            let card = served(&name);
            (name, card)
        })
        .collect();
    for (file, case) in [
        ("always", "get-with-feature"),
        ("always", "get-without-feature"),
        ("partly-read", "phone-get"),
    ] {
        cards.push((format!("sandbox-{file}-{case}"), sandbox(file, case)));
    }
    cards
}

/// Invented cards for the phrases that no recorded card has.
fn own() -> Vec<(String, Value)> {
    let cases = json_at("tests/filings/approvals-cards.json");
    let cases = cases.as_array().unwrap().iter();
    cases
        .map(|one| {
            (
                one["case"].as_str().unwrap().to_owned(),
                one["card"].clone(),
            )
        })
        .collect()
}

fn reader(language: Language) -> Reader<'static> {
    Reader {
        language,
        names: &(),
    }
}

/// None of these texts depends on the clock or time zone.
fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    }
}

/// The one recorded card whose English isn't what its words say: its question joins two paths with a comma, and a list of names ends with
/// "and".
const DIFFERENT: &str = "separate-folders";

#[test]
fn the_cards_of_approvals_say_exactly_what_their_words_say() {
    let mut cards = recorded();
    cards.retain(|(name, _)| name != DIFFERENT);
    let texts = whole_cards::prove(FILED_BY, &cards, zone());
    assert_eq!((cards.len(), texts), (14, 133));
    whole_cards::prove(FILED_BY, &own(), zone());

    let words = explain(&served(DIFFERENT), FILED_BY, &reader(Language::English)).unwrap();
    let different: Vec<_> = words.differences(zone()).collect();
    let [prompt] = &different[..] else {
        panic!("one text: {different:?}")
    };
    assert_eq!(prompt.path, "prompt");
    assert_eq!(prompt.filed.replace(", D:", " and D:"), prompt.rendered);
}

#[test]
fn the_cards_of_approvals_read_whole_in_every_language() {
    let mut cards = recorded();
    cards.extend(own());
    whole_cards::pages("approvals-cards", FILED_BY, &cards, zone());
}

#[test]
fn each_phrase_of_approvals_stands_on_a_card() {
    fn walk(value: &Value, codes: &mut BTreeSet<String>, levels: &mut BTreeSet<String>) {
        match value {
            Value::Object(fields) => {
                for (name, found) in [("code", &mut *codes), ("level", &mut *levels)] {
                    found.extend(fields.get(name).and_then(Value::as_str).map(str::to_owned));
                }
                fields.values().for_each(|one| walk(one, codes, levels));
            }
            Value::Array(all) => all.iter().for_each(|one| walk(one, codes, levels)),
            _ => {}
        }
    }
    let list = json_at("../cause-words/words/cingulate/causes.json");
    let listed: BTreeSet<_> = list["phrases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["code"].as_str().unwrap().to_owned())
        .collect();
    let (mut codes, mut levels) = (BTreeSet::new(), BTreeSet::new());
    for (_, card) in recorded().into_iter().chain(own()) {
        walk(&card["words"], &mut codes, &mut levels);
    }
    assert_eq!(listed.len(), 54);
    assert_eq!(codes, listed);
    assert_eq!(levels.len(), 3);
}

fn say(code: &str, language: Language) -> String {
    let mut asked = Phrase::new(code);
    let values = match code {
        _ if code.contains("_in") => Some(("folder", "orchard")),
        _ if code.contains("_like") => Some(("pattern", "wc *")),
        _ if code.contains("covered") || code.contains("command") => None,
        _ => Some(("file", "plan.md")),
    };
    if let Some((name, value)) = values {
        asked = asked.with_value(name, cortexkit_causes::Value::String(value.to_owned()));
    }
    text(&phrase(&asked, "cingulate", None, &reader(language)).unwrap())
}

/// One yes lasts until the person takes it back, the other until a helper has done its one job. In each language the button begins with
/// that, and what follows is the same in both, so that nobody has to compare two sentences.
#[test]
fn the_two_lasting_answers_differ_where_the_button_begins() {
    for (language, always, for_worker, covers) in [
        (
            Language::Turkish,
            "Her zaman ",
            "Bu yardımcı ajanın işi bitene kadar ",
            "“Kapsam”",
        ),
        (
            Language::Spanish,
            "Permitir siempre ",
            "Hasta que termine este agente auxiliar, permitir ",
            "«Se aplica a»",
        ),
        (
            Language::German,
            "Immer erlauben: ",
            "Bis dieser Hilfsagent fertig ist, erlauben: ",
            "„Gilt für“",
        ),
        (
            Language::French,
            "Toujours autoriser\u{a0}: ",
            "Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser\u{a0}: ",
            "«\u{202f}S’applique à\u{202f}»",
        ),
        (
            Language::SimplifiedChinese,
            "始终允许",
            "在这个辅助智能体结束工作之前允许",
            "“适用范围”",
        ),
    ] {
        for what in [
            "reading",
            "reading_in",
            "reading_covered",
            "changes",
            "changes_in",
            "changes_covered",
            "commands_in",
            "commands_like",
            "every_command",
            "this_command",
        ] {
            let lasting = say(&format!("always_allow_{what}"), language);
            let worker = say(&format!("allow_{what}_for_worker"), language);
            let rest = lasting
                .strip_prefix(always)
                .unwrap_or_else(|| panic!("{lasting}"));
            assert_eq!(worker.strip_prefix(for_worker), Some(rest), "{worker}");
            // The button names the label of a fact on the same card.
            assert_eq!(rest.contains(covers), what.ends_with("covered"), "{rest}");
        }
        let marks = language.quotes();
        let label =
            text(&phrase(&Phrase::new("covers"), "cingulate", None, &reader(language)).unwrap());
        assert_eq!(
            covers.trim_matches([marks.open, marks.close, '\u{202f}']),
            label
        );
    }
}

/// With one gap anywhere, the whole card stays as it came.
#[test]
fn a_card_of_approvals_with_a_gap_stays_english() {
    let refused = |name: &str, change: fn(&mut Value), path: &str, reason: Why| {
        let mut card = served(name);
        assert!(read(&card, FILED_BY, &reader(Language::German)).is_some());
        change(&mut card);
        let why = explain(&card, FILED_BY, &reader(Language::German)).unwrap_err();
        assert_eq!((why.path.as_str(), why.reason), (path, reason), "{name}");
        assert!(read(&card, FILED_BY, &reader(Language::German)).is_none());
    };
    refused(
        "sandbox",
        |card| {
            drop(
                card["words"]
                    .as_object_mut()
                    .unwrap()
                    .remove("command_note"),
            )
        },
        "command_note",
        Why::MissingText,
    );
    refused(
        "sandbox",
        |card| drop(card.as_object_mut().unwrap().remove("commandNote")),
        "command_note",
        Why::ExtraText,
    );
    refused(
        "sandbox",
        |card| card["words"]["prompt"]["values"]["level"] = json!("vault"),
        "prompt",
        Why::Phrase(PhraseProblem::Value("level".into())),
    );
    refused(
        "sandbox",
        |card| card["words"]["sandbox_escape"] = json!({"reason": "as_written"}),
        "sandbox_escape",
        Why::ExtraText,
    );
    refused(
        "command",
        |card| {
            card["commandNote"] = json!("Look twice.");
            card["words"]["command_note"] = json!("as_written");
        },
        "command_note",
        Why::ExtraText,
    );
    refused(
        "command",
        |card| drop(card["words"]["facts"].as_array_mut().unwrap().pop()),
        "facts/4/label",
        Why::MissingText,
    );
    refused(
        "command",
        |card| card["words"]["prompt"]["values"]["command"] = json!("ls\nrm plan.md"),
        "prompt",
        Why::BadText,
    );
    refused(
        "file",
        |card| card["words"]["prompt"]["values"]["path"] = json!("a".repeat(401)),
        "prompt",
        Why::BadText,
    );
    // Somebody has a name, but the words say that nobody knows it.
    refused(
        "file-after-name",
        |card| card["words"]["prompt"]["values"]["who"] = json!("unnamed"),
        "prompt",
        Why::Phrase(PhraseProblem::Unused("asker".into())),
    );
    refused(
        "macos",
        |card| card["words"]["steps"] = json!("as_written"),
        "steps",
        Why::ExtraText,
    );
    refused(
        "macos",
        |card| card["kind"] = json!("windows_permission"),
        "",
        Why::UnsupportedKind,
    );
}

/// What an app draws from facts of its own has no words, and changes nothing about the texts.
#[test]
fn facts_beside_the_texts_need_no_words() {
    let mut card = served("command");
    let before = read(&card, FILED_BY, &reader(Language::German));
    for (name, value) in [
        ("command", json!("ls -a")),
        ("paths", json!(["/example/elsewhere"])),
        ("pattern", json!("ls *")),
        ("reason", json!("Another reason.")),
        (
            "commandNote",
            json!("Only for a command outside the sandbox."),
        ),
    ] {
        card[name] = value;
    }
    assert!(before.is_some());
    assert_eq!(read(&card, FILED_BY, &reader(Language::German)), before);
}

/// The module that asked and later reads its own card gets no words. A reason with words that this version doesn't have keeps all of the card
/// in English.
#[test]
fn cards_without_all_words_stay_english() {
    let of_the_asker = sandbox("always", "requester-get");
    let mut with_a_newer_reason = served("file");
    with_a_newer_reason["words"]["facts"][2]["value"] = json!({"code": "from_next_year"});
    for (card, path, reason) in [
        (of_the_asker, "", Why::MissingWords),
        (
            with_a_newer_reason,
            "facts/2/value",
            Why::Phrase(PhraseProblem::Unknown),
        ),
    ] {
        let why = explain(&card, FILED_BY, &reader(Language::Turkish)).unwrap_err();
        assert_eq!((why.path.as_str(), why.reason), (path, reason));
    }
}

#[test]
fn the_note_about_a_command_has_a_place_of_its_own() {
    let words = |name| read(&served(name), FILED_BY, &reader(Language::French)).unwrap();
    assert!(matches!(
        words("sandbox").command_note(),
        Some(Text::Ours(_))
    ));
    assert_eq!(words("sandbox-without-note").command_note(), None);
}
