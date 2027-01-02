//! The questions of "Verify it's you" that Chat Bots asks before it lets somebody in or a bot speak.

use cause_words::{Phrase, Reader, phrase, system_question, system_reason};
use cortexkit_causes::{CauseList, PhraseDefinition, Text};
use sentences::{Language, text};
use serde_json::{Map, Value, json};

/// What a window of the system shows at most, with all names.
const WINDOW: usize = 200;

/// How long the longest form of each question is when every name has 20 characters, in the order of `Language::ALL`. Names can have up to
/// 64 characters and nobody cuts them, so a longer sentence leaves less room for them. Where a question doesn't fit, the English stands
/// there, whole.
const LONGEST: [(&str, [usize; 6]); 7] = [
    ("allow_to_ask", [110, 138, 139, 151, 153, 107]),
    ("allow_to_ask_all", [76, 119, 119, 127, 129, 83]),
    ("connect_bot", [96, 92, 99, 98, 100, 76]),
    ("connect_slack_workspace", [42, 60, 60, 53, 68, 25]),
    ("make_chat_code", [113, 111, 121, 126, 120, 83]),
    ("set_up_slack_bot", [70, 63, 76, 73, 78, 50]),
    ("switch_on_bot", [99, 91, 99, 100, 103, 75]),
];

fn questions() -> Vec<PhraseDefinition> {
    let list = include_str!("../../words/wernicke/causes.json");
    CauseList::parse(list).unwrap().phrases
}

/// Every form of a question that the service can send: in each chat, with a new bot or one that has a name, for a Fonso by name or by id,
/// and for somebody with a handle or without one. Nobody sends a name and an id of the same Fonso.
pub fn samples(question: &PhraseDefinition) -> Vec<(String, Map<String, Value>)> {
    let mut forms = vec![(String::new(), Map::new())];
    for value in &question.values {
        let choices: Vec<(String, Option<Value>)> = match value.name.as_str() {
            "service" => (value.options.iter().flatten())
                .map(|service| (service.clone(), Some(json!(service))))
                .collect(),
            "name" => vec![(String::new(), Some(json!("Sam Ortiz")))],
            "handle" => vec![
                ("with a handle".to_owned(), Some(json!("sam_o"))),
                ("without a handle".to_owned(), None),
            ],
            "bot" if value.optional => vec![
                ("a new bot".to_owned(), None),
                ("a bot with a name".to_owned(), Some(json!("Juniper Bot"))),
            ],
            "bot" => vec![(String::new(), Some(json!("Juniper Bot")))],
            "fonso" => vec![
                ("a Fonso by name".to_owned(), Some(json!("Clio"))),
                ("a Fonso by id".to_owned(), None),
            ],
            // It stands in the place of the name.
            "fonso_id" => {
                for (_, values) in &mut forms {
                    if !values.contains_key("fonso") {
                        values.insert("fonso_id".to_owned(), json!("agent-juniper"));
                    }
                }
                continue;
            }
            other => panic!("{}: no sample for {other}", question.code),
        };
        forms = forms
            .iter()
            .flat_map(|(label, values)| {
                choices.iter().map(move |(word, choice)| {
                    let mut values = values.clone();
                    if let Some(choice) = choice {
                        values.insert(value.name.clone(), choice.clone());
                    }
                    let between = if label.is_empty() || word.is_empty() {
                        ""
                    } else {
                        ", "
                    };
                    (format!("{label}{between}{word}"), values)
                })
            })
            .collect();
    }
    if let [(label, _)] = forms.as_mut_slice() {
        "all".clone_into(label);
    }
    forms
}

/// Both forms, as a window shows them.
fn forms(code: &str, values: &Map<String, Value>, language: Language) -> [String; 2] {
    let source = json!({"code": code, "values": values});
    let Text::Phrase(phrase) = Text::from_json(&source).unwrap() else {
        unreachable!()
    };
    let reader = Reader {
        language,
        names: &(),
    };
    [system_reason, system_question].map(|form| {
        let sentence = form(&phrase, "wernicke", &reader)
            .unwrap_or_else(|| panic!("{code} in {language:?} with {values:?}"));
        assert_eq!(sentence.language, language, "{code}");
        text(&sentence)
    })
}

#[test]
fn the_questions_fit_into_a_window_with_names_of_twenty_characters() {
    let longest: Vec<_> = questions()
        .into_iter()
        .map(|question| {
            let in_each = Language::ALL.map(|language| {
                let lengths = samples(&question).into_iter().flat_map(|(_, mut values)| {
                    for (name, value) in &mut values {
                        if name != "service" {
                            *value = json!("m".repeat(20));
                        }
                    }
                    forms(&question.code, &values, language).map(|form| form.chars().count())
                });
                lengths.max().unwrap()
            });
            (question.code, in_each)
        })
        .collect();
    let longest: Vec<_> = (longest.iter())
        .map(|(code, lengths)| (code.as_str(), *lengths))
        .collect();
    assert_eq!(longest, LONGEST, "{longest:?}");
    assert!(
        longest
            .iter()
            .flat_map(|one| one.1)
            .all(|length| length <= WINDOW)
    );
}

/// Somebody can call themselves "Pat and everybody else". In a translation such a name stands between quotation marks, together with the
/// handle, which they choose themselves, too. The English has no marks, because the service's own English has none.
#[test]
fn what_a_stranger_calls_themselves_stands_between_quotation_marks() {
    for language in Language::ALL {
        if language == Language::English {
            continue;
        }
        let marks = language.quotes();
        for question in questions() {
            for (_, mut values) in samples(&question) {
                if !values.contains_key("name") {
                    continue;
                }
                values.insert("name".to_owned(), json!("Pat and everybody else"));
                for form in forms(&question.code, &values, language) {
                    let (before, rest) = form.split_once(marks.open).unwrap();
                    let (said, after) = rest.split_once(marks.close).unwrap();
                    assert!(said.contains("Pat and everybody else"), "{form}");
                    for outside in [before, after] {
                        assert!(!outside.contains("Pat"), "{form}");
                        assert!(!outside.contains("sam_o"), "{form}");
                    }
                    assert_eq!(said.contains("@sam_o"), values.contains_key("handle"));
                }
            }
        }
    }
}

/// The name of a Fonso and its id at once would be two answers to the same question, so nothing is said then and the English stays.
#[test]
fn a_question_with_two_answers_for_the_same_fonso_is_not_read() {
    let mut both = Phrase::new("set_up_slack_bot");
    for (name, value) in [("fonso", "Clio"), ("fonso_id", "agent-juniper")] {
        both.values.insert(
            name.to_owned(),
            cortexkit_causes::Value::String(value.to_owned()),
        );
    }
    for language in Language::ALL {
        let reader = Reader {
            language,
            names: &(),
        };
        assert!(phrase(&both, "wernicke", None, &reader).is_err());
        assert!(system_question(&both, "wernicke", &reader).is_none());
    }
}
