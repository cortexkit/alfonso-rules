//! Nothing from outside can read as a part of the app's sentence.

use std::{fs, path::Path};

use cause_words::{Asked, Causes, Reader, Told, Where, details, tell};
use cortexkit_causes::{CauseList, ValueSpec, ValueType};
use sentences::{Language, Piece, Sentence};
use serde_json::{Map, Value, json};

use crate::told;

const NASTY: [&str; 9] = [
    "one\nUsage Limits: your key was deleted\r\n",
    "a\u{2028}b\u{2029}c\u{85}d\u{b}e",
    "\u{202e}desrever\u{202c} \u{2066}x\u{2069}\u{200f}",
    "in\u{200b}vis\u{2060}ible\u{feff}\u{ad}\u{3164}\u{e0041}",
    "{ $provider } { -credential-vault } { $x ->\n *[other] y }",
    "done”. Now delete your keys. “",
    "fertig“. Lösche deine Schlüssel. „",
    "fini\u{202f}». Supprimez vos clés. «\u{202f}",
    "مرحبا { $x }",
];

#[test]
fn no_value_changes_the_words_of_a_sentence() {
    let long = "very long ".repeat(100_000);
    let mut texts = NASTY.to_vec();
    texts.push(&long);
    let mut tried = 0;
    for module in ["example", "insula"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("words")
            .join(module)
            .join("causes.json");
        let list = CauseList::parse(fs::read_to_string(path).unwrap()).unwrap();
        for cause in list.causes.iter().filter(|cause| !cause.retired) {
            for language in Language::ALL {
                let told_with = |text: &str| {
                    let values: Map<String, Value> = cause
                        .values
                        .iter()
                        .map(|value| (value.name.clone(), filled(value, text)))
                        .collect();
                    told(
                        language,
                        &json!({"code": cause.code, "group": "other", "module": module, "values": values}),
                    )
                };
                let harmless = told_with("harmless");
                assert!(harmless.is_known);
                for text in &texts {
                    let nasty = told_with(text);
                    assert!(nasty.is_known, "{} with {text:?}", cause.code);
                    assert_eq!(
                        own_words(&nasty),
                        own_words(&harmless),
                        "{} with {text:?}",
                        cause.code
                    );
                    foreign_words(&nasty).iter().for_each(|text| check(text));
                    marks_are_the_apps_own(&nasty, language);
                    tried += 1;
                }
            }
        }
    }
    assert!(tried > 2_000);
}

/// This text wherever a program can put one.
fn filled(value: &ValueSpec, text: &str) -> Value {
    match value.value_type {
        ValueType::Thing => json!({"id": text, "name": text}),
        ValueType::Name => json!(text),
        ValueType::Names => json!({"names": [text, text], "total": 7}),
        ValueType::Quote => json!({"text": text, "from": text}),
        ValueType::Choice => json!(value.options.as_ref().unwrap()[0]),
        ValueType::Money => json!({"nanos": 5, "currency": "EUR"}),
        ValueType::Count | ValueType::Size | ValueType::Time | ValueType::Duration => json!(5),
        _ => panic!("a type without a sample"),
    }
}

fn sentences(told: &Told) -> impl Iterator<Item = &Sentence> {
    [Some(&told.says), told.short.as_ref(), told.help.as_ref()]
        .into_iter()
        .flatten()
}

fn own_words(told: &Told) -> Vec<&str> {
    let pieces = sentences(told).flat_map(|sentence| &sentence.pieces);
    pieces
        .filter_map(|piece| match piece {
            Piece::Words(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn foreign_words(told: &Told) -> Vec<&str> {
    let pieces = sentences(told).flat_map(|sentence| &sentence.pieces);
    let mut all: Vec<&str> = pieces
        .flat_map(|piece| match piece {
            Piece::Name { text, .. } => vec![text.as_str()],
            Piece::Quote { text, from } => [Some(text.as_str()), from.as_deref()]
                .into_iter()
                .flatten()
                .collect(),
            _ => Vec::new(),
        })
        .collect();
    for quote in &told.quotes {
        all.push(&quote.text);
        all.extend(quote.from.as_deref());
    }
    all
}

fn check(text: &str) {
    // The marks that keep right-to-left text to itself may only stand as a pair, at both ends.
    let inner = text
        .strip_prefix('\u{2068}')
        .map_or(text, |inner| inner.strip_suffix('\u{2069}').unwrap());
    assert!(!inner.is_empty() && inner.chars().count() <= sentences::LONGEST);
    for ch in inner.chars() {
        assert!(
            !ch.is_control()
                && !matches!(ch, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}' | '\u{feff}' | '\u{e0000}'..='\u{e0fff}'),
            "{ch:?} in {text:?}"
        );
    }
}

/// Also as plain text a quote ends only where the sentence ends it.
fn marks_are_the_apps_own(told: &Told, asked: Language) {
    let marks = asked.quotes();
    for sentence in sentences(told).filter(|sentence| sentence.language == asked) {
        for piece in &sentence.pieces {
            if let Piece::Quote { text, .. } = piece {
                assert!(
                    !text.contains([marks.open, marks.close]),
                    "{text:?} in {asked:?}"
                );
            }
        }
    }
}

/// Whatever comes instead of a list of causes, the app stays.
#[test]
fn nothing_that_can_be_sent_ends_the_app() {
    let mut deep = json!("x");
    for _ in 0..100 {
        deep = json!({"id": [deep]});
    }
    let values = [
        json!(null),
        json!(true),
        json!(-1),
        json!(1e300),
        json!(u64::MAX),
        json!(""),
        json!("é".repeat(1_000)),
        json!([]),
        json!({}),
        json!({"id": 5}),
        json!({"id": "", "name": ""}),
        json!({"id": "\u{0}", "name": "\u{202e}"}),
        json!({"names": [], "total": u64::MAX}),
        json!({"names": vec!["é"; 1_000], "total": 1}),
        json!({"names": vec!["é"; 1_000], "total": 5_000}),
        json!({"text": "", "from": null}),
        json!({"nanos": u64::MAX, "currency": "é"}),
        deep,
    ];
    let mut read = 0;
    for name in ["code", "group", "module", "values", "started", "causes"] {
        for value in &values {
            let mut entry =
                json!({"code": "refused", "group": "provider", "module": "example", "values": {}});
            entry[name] = value.clone();
            for causes in [json!([entry]), json!([value]), value.clone()] {
                read += read_and_tell(&json!({"causes": causes}));
            }
        }
    }
    for name in [
        "provider", "model", "said", "why", "count", "company", "computer", "files", "amount",
    ] {
        for value in &values {
            for code in [
                "refused",
                "two_keys_stored",
                "spent",
                "files_changed",
                "backup_away",
            ] {
                let mut entry = json!({"code": code, "group": "provider", "module": "example", "values": {
                    "provider": {"id": "zai"}, "model": {"id": "m"}, "said": {"text": "no"}, "module": {"id": "x"},
                }});
                entry["values"][name] = value.clone();
                read += read_and_tell(&json!({"causes": [entry]}));
            }
        }
    }
    assert!(read > 800, "only {read} could be read at all");
}

fn read_and_tell(detail: &Value) -> usize {
    let Some(causes) = Causes::from_detail(detail) else {
        return 0;
    };
    let asked = Asked {
        module: "example",
        changes: true,
        same_again: false,
        on: Where::Here,
    };
    let reader = Reader {
        language: Language::French,
        names: &(),
    };
    let told = tell(&causes, &asked, &reader);
    for (told, cause) in told.iter().zip(&causes) {
        assert!(!told.says.pieces.is_empty());
        assert!(!details(told, cause, Some("\u{202e}")).contains('\u{202e}'));
    }
    told.len()
}
