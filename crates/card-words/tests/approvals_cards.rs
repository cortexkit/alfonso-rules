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

/// The recorded cards of version 0.89.0, and beside them those of the recording of commands outside the sandbox. They stay on people's
/// devices for a long time.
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

/// The recordings of version 0.90.0 that have words.
const NEWER: [&str; 6] = [
    "card-words-v1.1",
    "phone-ordinary-cards-v1.7",
    "sandbox-escape-desktop-v1.4",
    "sandbox-escape-v1.6",
    "sandbox-escape-worker-title-v1.1",
    "session-cards-v1.5",
];

const TAGGED: [&str; 9] = [
    "card-words-v1-0.98.0",
    "../../phone-approval/fixtures/card-check-setting-v1-0.98.0",
    "../../phone-approval/fixtures/phone-ordinary-cards-v1-0.98.0",
    "../../phone-approval/fixtures/sandbox-escape-v1-0.98.0",
    "../../phone-approval/fixtures/sandbox-escape-worker-title-v1-0.98.0",
    "../../phone-approval/fixtures/served-time-v1-0.98.0",
    "../../phone-approval/fixtures/session-cards-v1-0.98.0",
    "../../phone-approval/fixtures/tool-permission-v1.1-0.98.0",
    "../../phone-approval/fixtures/windows-paths-v1-0.98.0",
];

/// All cards with words that Approvals wrote itself in those recordings, each called by its place. The same recording has cards of other
/// modules, too.
fn recorded_newer(folders: &[&str]) -> Vec<(String, Value)> {
    fn cards(value: &Value, place: &str, found: &mut Vec<(String, Value)>) {
        let is_ours = ["tool_permission", "macos_permission", "sandbox_escape"]
            .iter()
            .any(|kind| value["kind"] == *kind);
        match value {
            Value::Object(card)
                if is_ours && card.contains_key("elicitationId") && card.contains_key("words") =>
            {
                let mut card = value.clone();
                as_written_by_the_asker(&mut card["words"]);
                found.push((place.to_owned(), card));
            }
            Value::Object(fields) => {
                for (name, one) in fields {
                    cards(one, &format!("{place} {name}"), found);
                }
            }
            Value::Array(all) => {
                for (at, one) in all.iter().enumerate() {
                    cards(one, &format!("{place} {at}"), found);
                }
            }
            _ => {}
        }
    }
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut found = Vec::new();
    for folder in folders {
        let mut files: Vec<String> = fs::read_dir(fixtures.join(folder))
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .filter(|file| file.ends_with(".json"))
            .collect();
        files.sort();
        let set = Path::new(folder).file_name().unwrap().to_str().unwrap();
        for file in files {
            let recording = json_at(&format!("fixtures/{folder}/{file}"));
            let name = file.strip_suffix(".json").unwrap();
            cards(&recording, &format!("{set} {name}"), &mut found);
        }
    }
    found
}

/// The module that asked has filed its reason and the text for no answer with phrases that were invented for the recording. No list has
/// them, so here they count as its own words, as they do on the older cards.
fn as_written_by_the_asker(words: &mut Value) {
    match words {
        Value::Object(phrase) if phrase.get("code").is_some_and(Value::is_string) => {
            if phrase.get("module").is_none_or(|one| one != "cingulate") {
                *words = json!("as_written");
            }
        }
        Value::Object(fields) => fields.values_mut().for_each(as_written_by_the_asker),
        Value::Array(all) => all.iter_mut().for_each(as_written_by_the_asker),
        _ => {}
    }
}

/// The first of all newer cards that read alike: the same card is recorded for several readers, and again after its answer.
fn different_newer(folders: &[&str]) -> Vec<(String, Value)> {
    let mut before = BTreeSet::new();
    let mut cards = recorded_newer(folders);
    cards.retain(|(_, card)| {
        let texts = [
            "title",
            "prompt",
            "target",
            "facts",
            "options",
            "commandNote",
            "noAnswer",
            "words",
        ]
        .map(|name| card[name].to_string());
        before.insert(texts)
    });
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
    let newer = recorded_newer(&NEWER);
    let texts = whole_cards::prove(FILED_BY, &newer, zone());
    assert_eq!((newer.len(), texts), (54, 378));

    let words = explain(&served(DIFFERENT), FILED_BY, &reader(Language::English)).unwrap();
    let different: Vec<_> = words.differences(zone()).collect();
    let [prompt] = &different[..] else {
        panic!("one text: {different:?}")
    };
    assert_eq!(prompt.path, "prompt");
    assert_eq!(prompt.filed.replace(", D:", " and D:"), prompt.rendered);

    let tagged = recorded_newer(&TAGGED);
    assert!(!tagged.is_empty());
    whole_cards::prove(FILED_BY, &tagged, zone());
}

#[test]
fn the_cards_of_approvals_read_whole_in_every_language() {
    let mut cards = recorded();
    cards.extend(own());
    cards.extend(different_newer(&NEWER));
    whole_cards::pages("approvals-cards", FILED_BY, &cards, zone());
    whole_cards::pages(
        "approvals-cards-pretag",
        FILED_BY,
        &different_newer(&TAGGED),
        zone(),
    );
}

/// The recorded replies whose entries have words, as paths below this crate's `Cargo.toml`.
fn history_replies() -> Vec<String> {
    let of = |folder: &str, names: &[&str]| -> Vec<String> {
        let path = |name| format!("fixtures/{folder}/{name}.json");
        names.iter().map(path).collect()
    };
    let words = [
        "deleted",
        "lifted",
        "permission-requests",
        "reported",
        "saved-answers",
    ];
    let newer = ["deleted", "given", "members", "pages"];
    [
        of("answer-history-words-v1", &words),
        of("answer-history-v1.5", &newer),
        of(
            "../../phone-history/fixtures/answer-history-words-v1-0.98.0",
            &words,
        ),
        of(
            "../../phone-history/fixtures/answer-history-words-v1-0.99.0",
            &["reported", "warned"],
        ),
        of("../../phone-history/fixtures/answer-history-v1", &newer),
        vec!["tests/filings/program-entries.json".to_owned()],
        of(
            "history-given-v1.2",
            &[
                "calendar-swap",
                "commands",
                "denial-everywhere-without-by",
                "denial-here",
                "ends-with-holder",
                "more-choices",
                "plugin-on",
                "server-added",
            ],
        ),
        of("plugin-levels-v1", &["only-read", "read-and-write"]),
    ]
    .concat()
}

/// The words of everything that has this member: entries of the history have `answeredAtMs`, rows of permissions have `scope_label`.
/// What a service had reported before stands in a recording, too, and isn't read by an app.
fn words_in(value: &Value, of: &str, found: &mut Vec<Value>) {
    match value {
        Value::Object(fields) if fields.contains_key(of) => {
            found.extend(fields.get("words").cloned());
        }
        Value::Object(fields) => (fields.values()).for_each(|one| words_in(one, of, found)),
        Value::Array(all) => (all.iter()).for_each(|one| words_in(one, of, found)),
        _ => {}
    }
}

#[test]
fn each_phrase_of_approvals_is_recorded_or_rendered_from_typed_facts() {
    fn walk(value: &Value, codes: &mut BTreeSet<String>, levels: &mut BTreeSet<String>) {
        match value {
            Value::Object(fields) => {
                // In an entry of the history, a phrase can belong to the service that kept the permission.
                let somebody_else = |module: &Value| module != "cingulate";
                if !fields.get("module").is_some_and(somebody_else) {
                    for (name, found) in [("code", &mut *codes), ("level", &mut *levels)] {
                        found.extend(fields.get(name).and_then(Value::as_str).map(str::to_owned));
                    }
                }
                (fields.values()).for_each(|one| walk(one, codes, levels));
            }
            Value::Array(all) => (all.iter()).for_each(|one| walk(one, codes, levels)),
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
    let cards = recorded()
        .into_iter()
        .chain(own())
        .chain(recorded_newer(&NEWER))
        .chain(recorded_newer(&TAGGED));
    for (_, card) in cards {
        walk(&card["words"], &mut codes, &mut levels);
    }
    assert_eq!(codes.len(), 77);
    let mut history = Vec::new();
    for reply in history_replies() {
        words_in(&json_at(&reply), "answeredAtMs", &mut history);
    }
    assert_eq!(history.len(), 57 + 59 + 10 + 11 + 2 + 2);
    for words in &history {
        walk(words, &mut codes, &mut levels);
    }
    // Two sentences stand on the rows of other services, whose own phrases were invented for the recording.
    let mut rows = Vec::new();
    let of_rows = json_at("fixtures/permissions-last-read-v1.3/row-words.json");
    words_in(&of_rows["live"], "scope_label", &mut rows);
    for text in ["problem", "removal_note"] {
        (rows.iter()).for_each(|words| walk(&words[text], &mut codes, &mut levels));
    }
    // Apps render these from typed recovery-transfer facts, not from the card or history's words.
    let typed: BTreeSet<_> = [
        "computer_with_id",
        "decline",
        "give_recovery_key",
        "give_recovery_key_question",
        "recovery_key_opens",
        "recovery_key_stays",
        "recovery_transfer",
        "recovery_transfer_from",
        "recovery_transfer_later",
        "recovery_transfer_opens",
        "recovery_transfer_to",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(listed.len(), 215 + typed.len());
    assert!(codes.contains("program_file"));
    assert!(codes.is_disjoint(&typed));
    assert_eq!(
        codes.union(&typed).cloned().collect::<BTreeSet<_>>(),
        listed
    );
    assert_eq!(levels.len(), 3);
}

fn say(code: &str, language: Language) -> String {
    let mut asked = Phrase::new(code);
    let values = match code {
        _ if code.contains("_in") => Some(("folder", "orchard")),
        _ if code.contains("_like") => Some(("pattern", "wc *")),
        _ if code.contains("covered") || code.contains("command") || code.contains("programs") => {
            None
        }
        _ => Some(("file", "plan.md")),
    };
    if let Some((name, value)) = values {
        asked = asked.with_value(name, cortexkit_causes::Value::String(value.to_owned()));
    }
    text(&phrase(&asked, "cingulate", None, &reader(language)).unwrap())
}

/// What a lasting yes covers on the cards of version 0.90.0.
const NEWER_YES: [&str; 6] = [
    "reading",
    "reading_covered",
    "reading_everything_in",
    "changes",
    "changes_covered",
    "changes_to_everything_in",
];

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
        for what in NEWER_YES {
            let lasting = say(&format!("always_allow_{what}"), language);
            let worker = say(&format!("until_worker_ends_{what}"), language);
            let rest = lasting
                .strip_prefix(always)
                .unwrap_or_else(|| panic!("{lasting}"));
            assert_eq!(worker.strip_prefix(for_worker), Some(rest), "{worker}");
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

/// The English of these buttons has the same order: how long, and then what.
#[test]
fn the_english_buttons_of_the_newer_cards_begin_with_how_long() {
    for what in NEWER_YES {
        let lasting = say(&format!("always_allow_{what}"), Language::English);
        let worker = say(&format!("until_worker_ends_{what}"), Language::English);
        let rest = lasting.strip_prefix("Always allow ").unwrap();
        assert_eq!(
            worker.strip_prefix("Until this worker ends, allow "),
            Some(rest)
        );
    }
}

/// Such a yes reaches further than it may seem: to all that is below a folder, and out of the sandbox. The button itself says so.
#[test]
fn a_button_says_how_far_its_yes_reaches() {
    for (language, everything, outside) in [
        (Language::English, "everything in ", "outside the sandbox"),
        (
            Language::Turkish,
            " içindeki her şey",
            "korumalı alanın dışında",
        ),
        (
            Language::Spanish,
            "todo lo que hay en ",
            "fuera del entorno aislado",
        ),
        (Language::German, "allem in ", "außerhalb der Sandbox"),
        (
            Language::French,
            "tout ce qui est dans ",
            "hors du bac à sable",
        ),
        (Language::SimplifiedChinese, " 中的所有内容", "沙盒之外运行"),
    ] {
        for what in ["reading_everything_in", "changes_to_everything_in"] {
            for when in ["always_allow", "until_worker_ends"] {
                let button = say(&format!("{when}_{what}"), language);
                assert!(button.contains(everything), "{button}");
            }
        }
        // The card's title says it in the same words.
        for code in [
            "always_let_programs_run_outside",
            "run_one_command_outside_sandbox",
        ] {
            let said = say(code, language);
            assert!(said.contains(outside), "{said}");
        }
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
