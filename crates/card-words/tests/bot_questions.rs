//! The questions of "Verify it's you" that Chat Bots asks: the English that it sends stands beside the words in every language, or nothing does.

use std::collections::BTreeSet;

use card_words::{
    Paragraph, Reader, Where, on_computer, question_beside, read_beside, system_question,
};
use cortexkit_causes::Text;
use sentences::{EnglishZone, Language, english};
use serde_json::{Value, json};

#[path = "whole_cards/mod.rs"]
mod whole_cards;

const ASKS: &str = "wernicke";

const SERVICES: [(&str, &str); 3] = [
    ("telegram", "Telegram"),
    ("discord", "Discord"),
    ("slack", "Slack"),
];

/// What the service asks, and its words.
fn recorded() -> Vec<(String, Value)> {
    let all: Value =
        serde_json::from_str(include_str!("../fixtures/bot-questions-v1/questions.json")).unwrap();
    let all: Vec<_> = (all["samples"].as_array().unwrap().iter())
        .map(|one| {
            let question = &one["confirm"];
            (
                question["summary"].as_str().unwrap().to_owned(),
                question["words"].clone(),
            )
        })
        .collect();
    assert_eq!(all.len(), 7);
    all
}

/// As a phone shows it beside the text that came. It names no computer, so it's the same for a computer that asks itself.
fn beside(filed: &str, words: &Value, language: Language) -> Option<String> {
    let reader = Reader {
        language,
        names: &(),
    };
    let on = on_computer("Studio", Some("c1"), language);
    let paragraphs = read_beside(filed, words, ASKS, &on, &reader)?;
    let lines = paragraphs
        .iter()
        .flat_map(|Paragraph { lines }| lines.iter());
    Some(
        lines
            .map(|line| english(line, EnglishZone::without_clock()))
            .collect(),
    )
}

/// The whole question, for a window in which it stands alone.
fn alone(words: &Value, language: Language) -> String {
    let Text::Phrase(phrase) = Text::from_json(words).unwrap() else {
        unreachable!()
    };
    let reader = Reader {
        language,
        names: &(),
    };
    let sentence = system_question(&phrase, ASKS, &reader).unwrap();
    assert_eq!(sentence.language, language);
    english(&sentence, EnglishZone::without_clock())
}

/// Every name and id that the words have. The service isn't one.
fn names(words: &Value) -> Vec<&str> {
    (words["values"].as_object().into_iter().flatten())
        .filter(|(name, _)| *name != "service")
        .map(|(_, value)| value.as_str().unwrap())
        .collect()
}

/// Reads one question in every language: with all its names, in the right chat and no other, and translated wherever it isn't English.
fn is_said_everywhere(filed: &str, words: &Value) {
    let chat = SERVICES
        .iter()
        .find(|(word, _)| words["values"]["service"] == *word);
    let mut all = BTreeSet::new();
    for language in Language::ALL {
        let line = beside(filed, words, language)
            .unwrap_or_else(|| panic!("{filed} isn’t read in {language:?}"));
        let question = alone(words, language);
        let reader = Reader {
            language,
            names: &(),
        };
        let on = on_computer("Studio", Some("c1"), language);
        let on_a_phone = question_beside(filed, words, ASKS, &on, &reader).unwrap();
        let on_a_phone: Vec<_> = (on_a_phone.iter())
            .flat_map(|Paragraph { lines }| lines)
            .map(|line| english(line, EnglishZone::without_clock()))
            .collect();
        assert_eq!(on_a_phone, std::slice::from_ref(&question));
        for form in [&line, &question] {
            for name in names(words) {
                assert!(form.contains(name), "{form} has no {name}");
            }
            if let Some((_, chat)) = chat {
                for (_, one) in SERVICES {
                    assert_eq!(form.contains(one), one == *chat, "{form}");
                }
            }
        }
        assert!(question.ends_with(['?', '？']), "{question}");
        if language == Language::English {
            // The question is the sentence that came, as a whole one.
            let (first, rest) = line.split_at(1);
            assert_eq!(question, format!("{}{rest}?", first.to_uppercase()));
        }
        all.insert(line);
    }
    assert_eq!(all.len(), Language::ALL.len(), "{filed}");
}

#[test]
fn every_question_of_the_list_is_recorded_once() {
    let list: Value =
        serde_json::from_str(include_str!("../../cause-words/words/wernicke/causes.json")).unwrap();
    let code = |one: &Value| one["code"].as_str().unwrap().to_owned();
    let listed: Vec<_> = list["phrases"]
        .as_array()
        .unwrap()
        .iter()
        .map(code)
        .collect();
    let recorded: Vec<_> = recorded().iter().map(|(_, words)| code(words)).collect();
    assert_eq!(recorded, listed);
}

#[test]
fn the_recorded_questions_of_chat_bots_are_said_in_each_language() {
    for (filed, words) in recorded() {
        is_said_everywhere(&filed, &words);
    }
    for language in Language::ALL {
        let mut page = String::new();
        for (filed, words) in recorded() {
            let line = beside(&filed, &words, language).unwrap();
            let question = alone(&words, language);
            page.push_str(&format!("{filed}\n    {line}\n    {question}\n"));
            // On the computer itself the English is there already, and everything else is the same as on a phone.
            let reader = Reader {
                language,
                names: &(),
            };
            let here = read_beside(&filed, &words, ASKS, &Where::Here, &reader);
            assert_eq!(here.is_none(), language == Language::English, "{filed}");
        }
        whole_cards::compare("bot-questions", language, &page);
    }
}

/// The service has more forms than were recorded: each chat, somebody with a handle or without one, a bot that has a name already, and a Fonso
/// by name or by id. The English is written here as the service builds it.
#[test]
fn the_forms_that_were_not_recorded_are_said_in_each_language_too() {
    let fonsos = [
        (json!({"fonso": "Clio"}), "Clio"),
        (
            json!({"fonso_id": "agent-juniper"}),
            "the Fonso with the ID \"agent-juniper\"",
        ),
    ];
    let people = [
        (json!({"name": "Sam Ortiz"}), "Sam Ortiz"),
        (
            json!({"name": "Sam Ortiz", "handle": "sam_o"}),
            "@sam_o (Sam Ortiz)",
        ),
    ];
    let mut read = 0;
    let mut ask = |filed: String, code: &str, values: &[&Value]| {
        let values: serde_json::Map<String, Value> = (values.iter())
            .flat_map(|part| part.as_object().unwrap().clone())
            .collect();
        is_said_everywhere(&filed, &json!({"code": code, "values": values}));
        read += 1;
    };
    for (word, chat) in SERVICES {
        let service = json!({"service": word});
        let bot = json!({"bot": "Juniper Bot"});
        for (who, person) in &people {
            ask(
                format!("let {person} on {chat} ask all Fonsos"),
                "allow_to_ask_all",
                &[&service, who],
            );
            for (which, fonso) in &fonsos {
                ask(
                    format!("let {person} on {chat} ask {fonso}"),
                    "allow_to_ask",
                    &[&service, who, which],
                );
            }
        }
        for (which, fonso) in &fonsos {
            ask(
                format!("connect a new {chat} bot to {fonso}"),
                "connect_bot",
                &[&service, which],
            );
            ask(
                format!("connect the {chat} bot \"Juniper Bot\" to {fonso}"),
                "connect_bot",
                &[&service, &bot, which],
            );
            ask(
                format!("link your account on {chat} to the bot \"Juniper Bot\" for {fonso}"),
                "make_chat_code",
                &[&service, &bot, which],
            );
            ask(
                format!("switch on the {chat} bot \"Juniper Bot\" for {fonso}"),
                "switch_on_bot",
                &[&service, &bot, which],
            );
        }
    }
    for (which, fonso) in &fonsos {
        ask(
            format!("set up the Slack bot for {fonso}"),
            "set_up_slack_bot",
            &[which],
        );
    }
    assert_eq!(read, 44);
}

/// Somebody says yes to the English that was checked. So one other word in it, one word too few or one too many makes it another question, and
/// then no translation stands beside it.
#[test]
fn a_question_is_only_translated_if_every_word_is_the_same() {
    for (filed, words) in recorded() {
        for language in Language::ALL {
            let is_read = |text: &str| beside(text, &words, language).is_some();
            assert!(is_read(&filed));
            let all: Vec<&str> = filed.split(' ').collect();
            for at in 0..all.len() {
                let mut other = all.clone();
                other[at] = "never";
                assert!(!is_read(&other.join(" ")), "{other:?}");
                other.remove(at);
                assert!(!is_read(&other.join(" ")), "{other:?}");
                other.splice(at..at, [all[at], all[at]]);
                assert!(!is_read(&other.join(" ")), "{other:?}");
            }
        }
        // The other way round, the same English with words that say something else.
        let Some(values) = words["values"].as_object() else {
            continue;
        };
        for (name, value) in values {
            let mut wrong = words.clone();
            wrong["values"][name] = match value.as_str().unwrap() {
                "slack" => json!("telegram"),
                "telegram" | "discord" => json!("slack"),
                _ => json!("Cedar"),
            };
            let read = beside(&filed, &wrong, Language::German);
            assert_eq!(read, None, "{filed}: {name}");
        }
    }
}

/// The yes for one Fonso must never be read as the yes for all of them.
#[test]
fn one_fonso_and_all_fonsos_are_never_taken_for_each_other() {
    let one = json!({"code": "allow_to_ask", "values": {
        "service": "telegram", "name": "Pat Ellis", "fonso": "Clio"
    }});
    let all = json!({"code": "allow_to_ask_all", "values": {
        "service": "telegram", "name": "Pat Ellis"
    }});
    for language in Language::ALL {
        let read = |text: &str, words: &Value| beside(text, words, language);
        let for_one = read("let Pat Ellis on Telegram ask Clio", &one).unwrap();
        let for_all = read("let Pat Ellis on Telegram ask all Fonsos", &all).unwrap();
        assert!(for_one.contains("Clio") && !for_all.contains("Clio"));
        assert_eq!(read("let Pat Ellis on Telegram ask all Fonsos", &one), None);
        assert_eq!(read("let Pat Ellis on Telegram ask Clio", &all), None);
    }
}

#[test]
fn a_name_from_right_to_left_keeps_its_direction_to_itself() {
    let words = json!({"code": "allow_to_ask", "values": {
        "service": "slack", "name": "ليلى", "handle": "نور", "fonso": "سارة"
    }});
    for language in Language::ALL {
        let line = beside("let @نور (ليلى) on Slack ask سارة", &words, language).unwrap();
        for form in [line, alone(&words, language)] {
            for name in ["ليلى", "نور", "سارة"] {
                assert!(form.contains(&format!("\u{2068}{name}\u{2069}")), "{form}");
            }
        }
    }
}

/// The marks in a name are compared as they are: only those of the sentence around it may be straight or typographic.
#[test]
fn a_name_with_quotation_marks_and_an_apostrophe_is_read_as_it_is() {
    let name = r#"Sam "Sammy" O'Neil"#;
    let bot = r#"Sam's "Oak""#;
    let allow = json!({"code": "allow_to_ask", "values": {
        "service": "discord", "name": name, "handle": "sam.o", "fonso": "Clio"
    }});
    let switch = json!({"code": "switch_on_bot", "values": {
        "service": "discord", "bot": bot, "fonso": "Clio"
    }});
    let allow_filed = format!("let @sam.o ({name}) on Discord ask Clio");
    let switch_filed = format!("switch on the Discord bot \"{bot}\" for Clio");
    is_said_everywhere(&allow_filed, &allow);
    is_said_everywhere(&switch_filed, &switch);
    for language in Language::ALL {
        for (filed, words) in [(&allow_filed, &allow), (&switch_filed, &switch)] {
            assert_eq!(beside(&filed.replace('\'', "’"), words, language), None);
        }
        let typographic = format!("switch on the Discord bot “{bot}” for Clio");
        assert_eq!(
            beside(&typographic, &switch, language),
            beside(&switch_filed, &switch, language)
        );
    }
}
