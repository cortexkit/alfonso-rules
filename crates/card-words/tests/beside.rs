//! Words beside a single text: the question that somebody says yes to stays the one that was checked.

use std::{collections::BTreeSet, fs, path::Path};

use card_words::{Paragraph, Reader, Where, on_computer, question_beside, read_beside};
use sentences::{EnglishZone, Language, english};
use serde_json::{Value, json};

#[path = "whole_cards/mod.rs"]
mod whole_cards;

const ASKS: &str = "prefrontal";
const TEXT: &str = "Messages in shared rooms don’t leave this computer.";

fn words() -> Value {
    json!({"code": "rooms_stuck"})
}

fn read(text: &str, words: &Value, on: &Where, language: Language) -> Option<String> {
    read_from(text, words, ASKS, on, language)
}

fn read_from(
    text: &str,
    words: &Value,
    module: &str,
    on: &Where,
    language: Language,
) -> Option<String> {
    let reader = Reader {
        language,
        names: &(),
    };
    let paragraphs = read_beside(text, words, module, on, &reader)?;
    let lines = paragraphs
        .iter()
        .flat_map(|Paragraph { lines }| lines.iter());
    Some(
        lines
            .map(|line| english(line, EnglishZone::without_clock()))
            .collect(),
    )
}

#[test]
fn a_hub_question_preserves_apostrophes_in_a_computer_name() {
    let words = json!({"module":"callosum","code":"choose_computer_hub","values":{"choice":"rejoin","target":"Ada's Mac"}});
    let filed = "Keep this computer in sync with \"Ada's Mac\" from now on? Your other computers don't change.";
    let read = |s| read_from(s, &words, "callosum", &Where::Here, Language::German);
    assert!(read(filed).unwrap().contains("Ada's Mac"));
    assert!(read(&filed.replace("Ada's", "Ada’s")).is_none());
}

#[test]
fn a_quote_and_the_rest_of_the_question_can_be_part_of_the_name() {
    let tail = "\" from now on? Your other computers don't change.";
    let target = format!("Studio{tail}");
    let words = json!({"module":"callosum","code":"choose_computer_hub","values":{"choice":"rejoin","target":target}});
    let filed = format!("Keep this computer in sync with \"{target}{tail}");
    for language in Language::ALL {
        let asking = on_computer("Workshop", Some("c1"), language);
        let read = |s: &str| read_from(s, &words, "callosum", &asking, language);
        let line = read(&filed).unwrap();
        assert!(
            line.contains("Workshop") && line.contains(&target),
            "{line}"
        );
        assert!(read(filed.strip_suffix(tail).unwrap()).is_none());
        assert!(read(&filed.replacen("don't", "don’t", 1)).is_none());
    }
}

#[test]
fn a_hub_question_checks_the_name_before_adding_direction_marks() {
    let words = json!({"module":"callosum","code":"choose_computer_hub","values":{"choice":"rejoin","target":"مكتب"}});
    let filed =
        "Keep this computer in sync with \"مكتب\" from now on? Your other computers don't change.";
    let line = read_from(filed, &words, "callosum", &Where::Here, Language::German).unwrap();
    assert!(line.contains("\u{2068}مكتب\u{2069}"));
}

#[test]
fn the_question_is_said_in_each_language_and_names_the_computer_on_a_phone() {
    let studio = on_computer("Studio", Some("c1"), Language::German);
    for language in Language::ALL {
        let here = read(TEXT, &words(), &Where::Here, language);
        assert_eq!(here.is_none(), language == Language::English);
        let there = read(TEXT, &words(), &studio, language).unwrap();
        assert!(there.contains("Studio"), "{there}");
    }
}

#[test]
fn pairing_names_the_asking_computer_without_changing_the_target() {
    const FILED: &str =
        "Pair this computer with “Laptop” (key 1234)? Only if both computers show the code 123456.";
    let words = json!({"code": "pair_computer", "values": {
        "access": "pair_only", "digits": "123456", "introduces": "none", "key": "1234", "target": "Laptop"
    }});
    for (language, here, named, unnamed) in [
        (
            Language::English,
            FILED,
            "Pair Studio with “Laptop” (key 1234)? Only if both computers show the code 123456.",
            "Pair one of your computers with “Laptop” (key 1234)? Only if both computers show the code 123456.",
        ),
        (
            Language::Turkish,
            "Bu bilgisayar “Laptop” bilgisayarıyla (anahtarı: 1234) eşleştirilsin mi? Yalnızca iki bilgisayarda da 123456 kodu görünüyorsa onaylayın.",
            "Studio bilgisayarı “Laptop” bilgisayarıyla (anahtarı: 1234) eşleştirilsin mi? Yalnızca iki bilgisayarda da 123456 kodu görünüyorsa onaylayın.",
            "Bilgisayarlarınızdan biri “Laptop” bilgisayarıyla (anahtarı: 1234) eşleştirilsin mi? Yalnızca iki bilgisayarda da 123456 kodu görünüyorsa onaylayın.",
        ),
    ] {
        let render = |on: &Where| read_from(FILED, &words, "callosum", on, language);
        let local = render(&Where::Here);
        assert_eq!(
            local.as_deref(),
            (language != Language::English).then_some(here)
        );
        assert_eq!(local.as_deref().unwrap_or(FILED), here);
        assert_eq!(
            render(&on_computer("Studio", Some("c1"), language)).as_deref(),
            Some(named)
        );
        assert_eq!(
            render(&on_computer("", None, language)).as_deref(),
            Some(unnamed)
        );
    }
}

/// The questions for a computer that was set up again: the English as the service writes it, and its words.
fn pairing_questions() -> Vec<(String, Value)> {
    let all: Value = serde_json::from_str(include_str!(
        "../fixtures/pairing-questions-v1/questions.json"
    ))
    .unwrap();
    let all: Vec<_> = (all.as_array().unwrap().iter())
        .map(|one| {
            (
                one["summary"].as_str().unwrap().to_owned(),
                one["words"].clone(),
            )
        })
        .collect();
    assert_eq!(all.len(), 22);
    all
}

/// The words that would mean the phone if somebody read them there.
fn on_the_computer(language: Language) -> [&'static str; 2] {
    match language {
        Language::English => ["this computer", "here"],
        Language::Turkish => ["bu bilgisayar", "bura"],
        Language::Spanish => ["este equipo", "aquí"],
        Language::German => ["diesen computer", "hier"],
        Language::French => ["cet ordinateur", "ici"],
        Language::SimplifiedChinese => ["这台电脑", "这里"],
    }
}

#[test]
fn the_questions_for_a_computer_that_was_set_up_again_are_said_in_each_language() {
    for language in Language::ALL {
        let mut page = String::new();
        for (filed, words) in pairing_questions() {
            let read = |on: &Where| read_from(&filed, &words, "callosum", on, language);
            // On the computer itself the English is there already.
            let here = read(&Where::Here);
            assert_eq!(here.is_none(), language == Language::English, "{filed}");
            let here = here.unwrap_or_else(|| filed.clone());
            let named = read(&on_computer("Workshop", Some("c1"), language)).unwrap();
            let unnamed = read(&on_computer("", None, language)).unwrap();
            assert!(named.contains("Workshop"), "{named}");
            for line in [&here, &named, &unnamed] {
                for name in names(&words) {
                    // The words of the choices are no text to read.
                    if ["target", "old", "key", "digits"]
                        .iter()
                        .any(|one| words["values"][one] == *name)
                    {
                        assert!(line.contains(&name), "{line} has no {name}");
                    }
                }
            }
            for there in [&named, &unnamed] {
                // “where” and “there” have “here” in them, so a word has to begin with it.
                let line = format!(" {}", there.to_lowercase());
                for word in on_the_computer(language) {
                    let word = if language == Language::SimplifiedChinese {
                        word.to_owned()
                    } else {
                        format!(" {word}")
                    };
                    assert!(!line.contains(&word), "{there}");
                }
            }
            page.push_str(&format!(
                "{filed}\n    {here}\n    {named}\n    {unnamed}\n"
            ));
        }
        whole_cards::compare("pairing-questions", language, &page);
    }
}

/// Somebody says yes to the English that was checked. So one other word in it, one word too few or one too many makes it another question, and
/// then no translation stands beside it.
#[test]
fn a_question_for_a_computer_that_was_set_up_again_is_only_translated_if_every_word_is_the_same() {
    for (filed, words) in pairing_questions() {
        for language in Language::ALL {
            let on = on_computer("Workshop", Some("c1"), language);
            let is_read = |text: &str| read_from(text, &words, "callosum", &on, language).is_some();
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
        for (name, value) in words["values"].as_object().unwrap() {
            let mut wrong = words.clone();
            wrong["values"][name] = match value.as_str() {
                Some("yes") => json!("no"),
                Some("no") => json!("yes"),
                Some("add_devices") => json!("add_computers"),
                Some("pair_only" | "add_computers" | "alfonso") => json!("add_devices"),
                Some("none") => json!("some"),
                Some("some") => json!("none"),
                Some(_) => json!("Attic"),
                None => json!(value.as_u64().unwrap() + 1),
            };
            let read = read_from(&filed, &wrong, "callosum", &Where::Here, Language::German);
            assert_eq!(read, None, "{filed}: {name}");
        }
    }
}

/// The questions that come with a new computer: the English as the service writes it, and its words.
fn adding_questions() -> Vec<(String, Value)> {
    let all: Value = serde_json::from_str(include_str!(
        "../fixtures/adding-questions-v1/questions.json"
    ))
    .unwrap();
    let all: Vec<_> = (all.as_array().unwrap().iter())
        .map(|one| {
            (
                one["summary"].as_str().unwrap().to_owned(),
                one["words"].clone(),
            )
        })
        .collect();
    assert_eq!(all.len(), 25);
    all
}

#[test]
fn the_questions_for_a_new_computer_are_said_in_each_language() {
    for language in Language::ALL {
        let mut page = String::new();
        for (filed, words) in adding_questions() {
            let read = |on: &Where| read_from(&filed, &words, "callosum", on, language);
            // On the computer itself the English is there already.
            let here = read(&Where::Here);
            assert_eq!(here.is_none(), language == Language::English, "{filed}");
            let here = here.unwrap_or_else(|| filed.clone());
            let named = read(&on_computer("Workshop", Some("c1"), language)).unwrap();
            let unnamed = read(&on_computer("", None, language)).unwrap();
            let values = &words["values"];
            let has_own_name = words["code"]
                .as_str()
                .unwrap()
                .starts_with("leave_account_")
                || values.get("local_computer").is_some();
            assert_eq!(named.contains("Workshop"), !has_own_name, "{named}");
            for line in [&here, &named, &unnamed] {
                for value in [
                    "introducer",
                    "key",
                    "local_computer",
                    "name",
                    "replaces",
                    "target",
                ] {
                    if let Some(name) = values.get(value).and_then(Value::as_str) {
                        assert!(line.contains(name), "{line} has no {name}");
                    }
                }
            }
            for there in [&named, &unnamed] {
                // “where” and “there” have “here” in them, so a word has to begin with it.
                let line = format!(" {}", there.to_lowercase());
                for word in on_the_computer(language) {
                    let word = if language == Language::SimplifiedChinese {
                        word.to_owned()
                    } else {
                        format!(" {word}")
                    };
                    assert!(!line.contains(&word), "{there}");
                }
                assert!(!line.contains(" diese"), "{there}");
            }
            page.push_str(&format!(
                "{filed}\n    {here}\n    {named}\n    {unnamed}\n"
            ));
        }
        whole_cards::compare("adding-questions", language, &page);
    }
}

/// Every form of the question whose yes also lets the new computer add others, as the service files it from version 0.1.27 on. If one weren’t
/// recognized, the person would read it in English without a word about why.
#[test]
fn a_new_computer_that_may_add_others_is_asked_about_in_german_and_turkish() {
    let forms = [
        (
            r#"Add "Ada's MacBook"? It can use your sign-ins and keys, and works with this computer. It may add others later."#,
            "„Ada's MacBook“ hinzufügen? Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer zusammen. Er darf später weitere Computer hinzufügen.",
            "“Ada's MacBook” eklensin mi? Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.",
        ),
        (
            r#"Add "Ada's MacBook"? It can use your sign-ins and keys, and works with this computer and 5 others. It may add others later."#,
            "„Ada's MacBook“ hinzufügen? Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer und 5 anderen zusammen. Er darf später weitere Computer hinzufügen.",
            "“Ada's MacBook” eklensin mi? Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla ve diğer 5 bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir.",
        ),
        (
            r#"Add "Ada's MacBook"? It can use your sign-ins and keys, and works with this computer. It may add others later. It replaces "Studio"."#,
            "„Ada's MacBook“ hinzufügen? Er kann deine Anmeldungen und Schlüssel nutzen und arbeitet mit diesem Computer zusammen. Er darf später weitere Computer hinzufügen. Er ersetzt „Studio“.",
            "“Ada's MacBook” eklensin mi? Oturumlarınızı ve anahtarlarınızı kullanabilir, bu bilgisayarla birlikte çalışır. Bundan sonra başka bilgisayarları da ekleyebilir. “Studio” yerine geçer.",
        ),
        (
            r#"Add "Ada's MacBook"? It can use your sign-ins and keys, and works with this computer and 5 others. It may add others later. It replaces "Studio"."#,
            "„Ada's MacBook“ hinzufügen? Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer und 5 anderen zusammen und darf später weitere hinzufügen. Er ersetzt „Studio“.",
            "“Ada's MacBook” eklensin mi? Oturum ve anahtarlarınızı kullanabilir, bu ve diğer 5 bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir. “Studio” yerine geçer.",
        ),
        (
            r#"Add "Ada's MacBook"? It can use your sign-ins and keys, and works with this computer. It may add others later. It's on another network and waits ten minutes."#,
            "„Ada's MacBook“ hinzufügen? Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer zusammen und darf später weitere Computer hinzufügen. Anderes Netz: Er wartet 10 Minuten.",
            "“Ada's MacBook” eklensin mi? Oturum ve anahtarlarınızı kullanabilir, bu bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir. Başka bir ağda olduğu için on dakika bekler.",
        ),
        (
            r#"Add "Ada's MacBook"? It can use your sign-ins and keys, and works with this computer and 5 others. It may add others later. It's on another network and waits ten minutes."#,
            "„Ada's MacBook“ hinzufügen? Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer und 5 anderen und darf später weitere hinzufügen. Anderes Netz: Er wartet 10 Minuten.",
            "“Ada's MacBook” eklensin mi? Oturum ve anahtarlarınızı kullanabilir, bu ve diğer 5 bilgisayarla çalışır. Bundan sonra başka bilgisayarları da ekleyebilir. Başka ağda olduğu için 10 dk. bekler.",
        ),
        (
            r#"Add "Ada's MacBook"? It can use your sign-ins and keys, and works with this computer. It may add others later. It's on another network and waits ten minutes. It replaces "Studio"."#,
            "„Ada's MacBook“ hinzufügen? Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem Computer, darf später neue hinzufügen. Anderes Netz: Er wartet 10 Min. Er ersetzt „Studio“.",
            "“Ada's MacBook” eklensin mi? Oturum ve anahtarlarınızı kullanabilir, bu bilgisayarla çalışır, sonra başka bilgisayarları da ekleyebilir. Başka ağ: 10 dk. bekler. “Studio” yerine geçer.",
        ),
        (
            r#"Add "Ada's MacBook"? It can use your sign-ins and keys, and works with this computer and 5 others. It may add others later. It's on another network and waits ten minutes. It replaces "Studio"."#,
            "„Ada's MacBook“ hinzufügen? Er kann deine Anmeldungen und Schlüssel nutzen, arbeitet mit diesem und 5 Computern, darf später neue hinzufügen. Anderes Netz: wartet 10 Min. Ersetzt „Studio“.",
            "“Ada's MacBook” eklensin mi? Oturum ve anahtarlarınızı kullanabilir, bu ve diğer 5 bilgisayarla çalışır, sonra bilgisayar da ekleyebilir. Başka ağ: 10 dk. bekler. “Studio” yerine geçer.",
        ),
    ];
    let choices = ["same", "other"].into_iter().flat_map(|network| {
        ["no", "yes"].into_iter().flat_map(move |replacement| {
            ["this_only", "more"].map(|scope| (network, replacement, scope))
        })
    });
    for ((filed, german, turkish), (network, replacement, scope)) in forms.into_iter().zip(choices)
    {
        let mut values = json!({
            "name": "Ada's MacBook", "network": network, "replacement": replacement, "scope": scope
        });
        if scope == "more" {
            values["others"] = json!(5);
        }
        if replacement == "yes" {
            values["replaces"] = json!("Studio");
        }
        let words = json!({
            "module": "callosum", "code": "add_computer_that_may_add", "values": values
        });
        let read =
            |text: &str, language| read_from(text, &words, "callosum", &Where::Here, language);
        assert_eq!(read(filed, Language::German).as_deref(), Some(german));
        assert_eq!(read(filed, Language::Turkish).as_deref(), Some(turkish));
        // Without the new sentence it's the question of an older version, and a yes to that one allows less.
        let older = filed.replace(" It may add others later.", "");
        assert_ne!(older, filed);
        assert_eq!(read(&older, Language::German), None);
    }
}

/// The service writes straight quotation marks and ours are typographic, and that's the only difference that may be there. A yes to another
/// English would be a yes to something else, so then no translation stands beside it.
#[test]
fn a_question_for_a_new_computer_is_only_translated_if_every_word_is_the_same() {
    for (filed, words) in adding_questions() {
        for language in Language::ALL {
            let on = on_computer("Workshop", Some("c1"), language);
            let is_read = |text: &str| read_from(text, &words, "callosum", &on, language).is_some();
            assert!(is_read(&filed), "{filed}");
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
            if value == "this_computer" {
                wrong["values"]["local_computer"] = json!("Loft");
            }
            wrong["values"][name] = match value.as_str() {
                Some("yes") => json!("no"),
                Some("no") => json!("yes"),
                Some("same") => json!("other"),
                Some("other") => json!("same"),
                Some("this_only") => json!("more"),
                Some("more") => json!("this_only"),
                Some("this_computer") => json!("named"),
                Some("named") => json!("this_computer"),
                Some(_) => json!("Loft"),
                None => json!(value.as_u64().unwrap() + 1),
            };
            let read = read_from(&filed, &wrong, "callosum", &Where::Here, Language::German);
            assert_eq!(read, None, "{filed}: {name}");
        }
    }
}

#[test]
fn straight_and_typographic_marks_of_the_service_are_the_same_question() {
    for (filed, words) in adding_questions() {
        let on = on_computer("Workshop", Some("c1"), Language::German);
        let read = |text: &str| read_from(text, &words, "callosum", &on, Language::German);
        let straight = read(&filed);
        assert!(straight.is_some());
        // Ours: every other mark opens.
        let parts: Vec<&str> = filed.split('"').collect();
        let mut typographic = parts[0].to_owned();
        for (at, part) in parts[1..].iter().enumerate() {
            typographic.push(if at % 2 == 0 { '“' } else { '”' });
            typographic.push_str(part);
        }
        assert_eq!(read(&typographic), straight, "{typographic}");
        assert_eq!(read(&filed.replace('’', "'")), straight, "{filed}");
    }
}

/// On a phone, “this computer” and “here” would be the phone, so the question about another account names the computer that asks.
#[test]
fn the_question_about_another_account_never_takes_the_phone_for_the_computer() {
    const FILED: &str = "This computer was in another CortexKit account. Keep its chats, projects, saved keys and permissions, and go on here?";
    let words = json!({"module": "callosum", "code": "keep_work_in_new_account"});
    for (language, on_the_computer) in [
        (Language::English, ["this computer", "here?"]),
        (Language::Turkish, ["bu bilgisayar", "burada"]),
        (Language::Spanish, ["este equipo", "aquí"]),
        (Language::German, ["dieser computer", "hier"]),
        (Language::French, ["cet ordinateur", "ici"]),
        (Language::SimplifiedChinese, ["这台电脑", "这里"]),
    ] {
        let read = |text: &str, on: &Where| read_from(text, &words, "callosum", on, language);
        let here = read(FILED, &Where::Here);
        assert_eq!(here.is_none(), language == Language::English);
        let here = here.unwrap_or_else(|| FILED.to_owned());
        // A window of the system shows no more than 200 characters.
        assert!(here.chars().count() <= 200, "{here}");
        let named = read(FILED, &on_computer("Studio", Some("c1"), language)).unwrap();
        let unnamed = read(FILED, &on_computer("", None, language)).unwrap();
        assert!(named.contains("Studio") && !unnamed.contains("Studio"));
        for word in on_the_computer {
            assert!(here.to_lowercase().contains(word), "{here}");
            for there in [&named, &unnamed] {
                // “where” and “there” have “here” in them, so a word has to begin with it.
                let there = format!(" {}", there.to_lowercase());
                let is_said = if language == Language::SimplifiedChinese {
                    there.contains(word)
                } else {
                    there.contains(&format!(" {word}"))
                };
                assert!(!is_said, "{there}");
            }
        }
        // Another text than the one that the computer has filed isn’t this question.
        for other in [
            FILED.replace("saved keys", "keys"),
            FILED.replace("This computer", "Studio"),
            format!("{FILED} "),
        ] {
            assert_eq!(read(&other, &Where::Here), None);
        }
    }
}

/// The words come from the same computer as the text, but only the text is what the person is asked about.
#[test]
fn words_that_say_something_else_are_not_shown() {
    let is_read =
        |text: &str, words: &Value| read(text, words, &Where::Here, Language::German).is_some();
    assert!(is_read(TEXT, &words()));
    assert!(!is_read("Pair this computer with “Studio”?", &words()));
    assert!(!is_read(&TEXT.replace("don’t", "do"), &words()));
    assert!(!is_read(&format!("{TEXT} "), &words()));
    for wrong in [
        json!(null),
        json!("as_written"),
        json!({"code": "from_next_year"}),
        json!({"code": "rooms_stuck", "values": {"count": 3}}),
        json!({"join": "sentences", "of": [words(), words()]}),
    ] {
        assert!(!is_read(TEXT, &wrong), "{wrong}");
    }
}

/// The recorded questions of Service Connections by their code: what the person says yes to, and its words.
fn recorded_questions() -> Vec<(String, String, Value)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/operator-questions-v1");
    let mut files: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|path| path.extension().is_some_and(|end| end == "json"))
        .collect();
    files.sort();
    let read = |path| {
        let request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        let code = request["words"]["code"].as_str().unwrap().to_owned();
        let summary = request["summary"].as_str().unwrap().to_owned();
        (code, summary, request["words"].clone())
    };
    files.iter().map(read).collect()
}

/// The names in the values, as they came.
fn names(words: &Value) -> Vec<String> {
    let Some(values) = words["values"].as_object() else {
        return Vec::new();
    };
    let name = |name: &Value| name.as_str().unwrap().to_owned();
    values
        .values()
        .filter(|value| !value.is_number())
        .flat_map(|value| match value.get("names") {
            Some(names) => names.as_array().unwrap().iter().map(name).collect(),
            None => vec![name(value.get("name").unwrap_or(value))],
        })
        .collect()
}

#[test]
fn every_question_of_service_connections_has_a_recorded_request() {
    let list = include_str!("../../cause-words/words/plexus/causes.json");
    let list: Value = serde_json::from_str(list).unwrap();
    let phrases = list["phrases"].as_array().unwrap().iter();
    let listed: BTreeSet<_> = phrases
        .filter(|phrase| phrase["as"] == "system_reason")
        .map(|phrase| phrase["code"].as_str().unwrap().to_owned())
        .collect();
    let recorded = recorded_questions();
    assert_eq!(recorded.len(), 23);
    assert_eq!(
        recorded
            .into_iter()
            .map(|one| one.0)
            .collect::<BTreeSet<_>>(),
        listed
    );
}

#[test]
fn the_recorded_questions_of_service_connections_are_said_in_each_language() {
    for language in Language::ALL {
        let mut page = String::new();
        for (code, filed, words) in recorded_questions() {
            let read = |text: &str, on: &Where| read_from(text, &words, "plexus", on, language);
            let on_a_phone = read(&filed, &on_computer("Studio", Some("c1"), language))
                .unwrap_or_else(|| panic!("{code} isn’t read in {language:?}"));
            assert_eq!(
                on_a_phone == filed,
                language == Language::English,
                "{on_a_phone}"
            );
            // On the computer itself the English is there already.
            let here = read(&filed, &Where::Here);
            let translated = (language != Language::English).then_some(on_a_phone.clone());
            assert_eq!(here, translated, "{code}");
            for name in names(&words) {
                assert!(on_a_phone.contains(&name), "{on_a_phone} has no {name}");
            }
            page.push_str(&format!("{code}\n    {on_a_phone}\n"));
        }
        whole_cards::compare("operator-questions", language, &page);
    }
}

/// The service writes the end of a sentence that macOS begins. On a phone nothing stands before it, so it's a whole question there.
#[test]
fn a_phone_shows_a_question_of_service_connections_as_a_whole_one() {
    for language in Language::ALL {
        let on = on_computer("Studio", Some("c1"), language);
        let reader = Reader {
            language,
            names: &(),
        };
        for (code, filed, words) in recorded_questions() {
            let ask = |text: &str| question_beside(text, &words, "plexus", &on, &reader);
            let paragraphs = ask(&filed).unwrap();
            let [Paragraph { lines }] = &paragraphs[..] else {
                panic!("{code} has {} paragraphs", paragraphs.len());
            };
            let line = english(&lines[0], EnglishZone::without_clock());
            assert!(line.contains(['?', '？']), "{line}");
            // Elsewhere a question can begin with a name, and that stays as it is.
            if language == Language::English {
                assert!(line.starts_with(char::is_uppercase), "{line}");
            }
            for name in names(&words) {
                assert!(line.contains(&name), "{line} has no {name}");
            }
            assert_eq!(ask(&format!("{filed}.")), None, "{code}");
        }
    }
}

/// A question that the service wrote as a whole one stays what [`read_beside`] gives.
#[test]
fn a_question_that_is_whole_already_stays_so() {
    let words = json!({"module":"callosum","code":"choose_computer_hub","values":{"choice":"rejoin","target":"Studio"}});
    let filed = "Keep this computer in sync with \"Studio\" from now on? Your other computers don't change.";
    for language in Language::ALL {
        let on = on_computer("Birch", Some("c1"), language);
        let reader = Reader {
            language,
            names: &(),
        };
        let whole = question_beside(filed, &words, "callosum", &on, &reader);
        assert!(whole.is_some());
        assert_eq!(whole, read_beside(filed, &words, "callosum", &on, &reader));
    }
}

/// A straight apostrophe or quotation mark may stand in place of a curly one. Any other change makes it another question.
#[test]
fn a_question_of_service_connections_with_another_letter_stays_as_it_came() {
    let on = on_computer("Studio", Some("c1"), Language::German);
    for (code, filed, words) in recorded_questions() {
        let is_read =
            |text: &str| read_from(text, &words, "plexus", &on, Language::German).is_some();
        let plain = filed.replace('’', "'").replace(['“', '”'], "\"");
        assert!(is_read(&filed) && is_read(&plain), "{code}");
        for at in 0..filed.chars().count() {
            let mut other: Vec<char> = filed.chars().collect();
            other[at] = if other[at] == '#' { '%' } else { '#' };
            let other: String = other.into_iter().collect();
            assert!(!is_read(&other), "{code}: {other}");
        }
        assert!(!is_read(&format!("{filed}.")), "{code}");
    }
}

#[test]
fn a_name_from_right_to_left_keeps_its_direction_to_itself_in_a_question() {
    let words = json!({"code": "ask_let_use_tool", "module": "plexus", "values": {
        "fonso": {"id": "a1", "name": "ليلى"}, "plugin": {"id": "p1", "name": "بريد"}, "tool": "إرسال"
    }});
    let filed = "let ليلى use the tool إرسال in بريد without asking";
    for language in Language::ALL {
        let on = on_computer("Studio", Some("c1"), language);
        let line = read_from(filed, &words, "plexus", &on, language).unwrap();
        for name in ["ليلى", "إرسال", "بريد"] {
            assert!(line.contains(&format!("\u{2068}{name}\u{2069}")), "{line}");
        }
    }
}

/// A phone that assigns an address or makes a project is asked these, and its check begins by itself only for a question that it can read. Each is
/// written here as the service files it.
#[test]
fn every_question_about_mail_and_new_projects_is_read_in_every_language() {
    let filed = [
        (
            "ask_create_project",
            r#"Create project "Garden" on "studio"?"#,
        ),
        (
            "ask_create_project_in",
            r#"Create project "Garden" in the workspace "Home" on "studio"?"#,
        ),
        (
            "ask_create_project_and_workspace",
            r#"Create project "Garden" in the new workspace "Home" on "studio"?"#,
        ),
        (
            "ask_create_workspace",
            r#"Create workspace "Garden" on "studio"?"#,
        ),
        (
            "ask_mail_assign",
            r#"Let "Mira" read the mail of "bills@example.com" on "studio"?"#,
        ),
        (
            "ask_mail_assign_and_limit",
            r#"Let "Mira" read the mail of "bills@example.com" on "studio", and no other mail on any computer?"#,
        ),
        (
            "ask_mail_move",
            r#"Give the mail of "bills@example.com" on "studio" to "Mira" instead?"#,
        ),
        (
            "ask_mail_move_and_limit",
            r#"Give the mail of "bills@example.com" on "studio" to "Mira" instead, who can then read no other mail on any computer?"#,
        ),
        (
            "ask_mail_widen",
            r#"Let "Mira" read mail of "bills@example.com" on "studio" that it can't read today?"#,
        ),
        (
            "ask_mail_lift_limit",
            r#"Let "Mira" use all mail again through Gmail and Apple Mail, on every computer that allows it?"#,
        ),
        (
            "ask_mail_end_all_and_lift",
            r#"Let "Mira" read all the mail it's allowed to again? It then stops looking after "rent@example.com, … (12)"."#,
        ),
    ];
    let all = [
        ("name", "Garden"),
        ("workspace", "Home"),
        ("fonso", "Mira"),
        ("address", "bills@example.com"),
        ("addresses", "rent@example.com, … (12)"),
        ("computer", "studio"),
    ];
    for (code, filed) in filed {
        // A question is sent with the values that it has, and with no others.
        let values: serde_json::Map<String, Value> = all
            .iter()
            .filter(|(_, value)| filed.contains(&format!("\"{value}\"")))
            .map(|(name, value)| ((*name).to_owned(), json!(value)))
            .collect();
        let words = json!({"module": "entorhinal", "code": code, "values": values});
        // A phone may begin its check by itself only if the question is surely this one, also for somebody who reads it in English.
        let phone = on_computer("", Some("c1"), Language::English);
        let same = read_from(filed, &words, "entorhinal", &phone, Language::English);
        assert!(same.is_some(), "{code} can't be compared in English");
        // In English the question stands as it was filed, so there's nothing to read.
        for language in Language::ALL
            .into_iter()
            .filter(|its| *its != Language::English)
        {
            let read = read_from(filed, &words, "entorhinal", &Where::Here, language)
                .unwrap_or_else(|| panic!("{code} in {language:?}"));
            for value in values.values() {
                assert!(read.contains(value.as_str().unwrap()), "{code}: {read}");
            }
            let other = filed.replace("Mira", "Cedar").replace("Garden", "Meadow");
            let other = read_from(&other, &words, "entorhinal", &Where::Here, language);
            assert!(other.is_none(), "{code} was read beside another question");
        }
    }
}

/// The questions as the computer really files them, also with names that it had to cut.
#[test]
fn every_recorded_question_from_a_phone_is_read_in_every_language() {
    let all: Vec<Value> = serde_json::from_str(include_str!(
        "../fixtures/phone-questions-v1/questions.json"
    ))
    .unwrap();
    assert_eq!(all.len(), 24);
    for one in &all {
        let filed = one["summary"].as_str().unwrap();
        let phone = on_computer("", Some("c1"), Language::English);
        assert!(
            read_from(
                filed,
                &one["words"],
                "entorhinal",
                &phone,
                Language::English
            )
            .is_some(),
            "{filed} can't be compared in English"
        );
        for language in Language::ALL
            .into_iter()
            .filter(|its| *its != Language::English)
        {
            let read = read_from(filed, &one["words"], "entorhinal", &Where::Here, language);
            assert!(read.is_some(), "{filed} in {language:?}");
        }
    }
}

/// The question before a project moves and some of its Fonsos no longer report to one who stays behind, as the computer really filed it: with one
/// such Fonso, with two, and with four.
fn recorded_moves() -> Vec<(String, Value)> {
    let all: Vec<Value> = serde_json::from_str(include_str!(
        "../fixtures/project-move-v1/project-move.json"
    ))
    .unwrap();
    let asked: Vec<_> = (all.iter())
        .filter_map(|one| one.get("question"))
        .map(|one| {
            (
                one["summary"].as_str().unwrap().to_owned(),
                one["words"].clone(),
            )
        })
        .collect();
    assert_eq!(asked.len(), 3);
    asked
}

/// A Fonso, whom it reports to, and the workspace of that one.
type Link<'a> = (&'a str, &'a str, Option<&'a str>);

/// The same question as the service writes it with other values. What ends stands there as plain text, so that a mistake in our own English can’t
/// be the same one here.
fn move_question(project: &str, first: Link<'_>, rest: (Option<Link<'_>>, u32)) -> (String, Value) {
    let (second, more) = rest;
    let mut filed = format!(r#"Move project "{project}" into the workspace "Home" on "studio"?"#);
    let mut values = json!({"name": project, "workspace": "Home", "computer": "studio"});
    for (link, end) in [(Some(first), ""), (second, "_2")] {
        let Some((fonso, supervisor, workspace)) = link else {
            continue;
        };
        filed.push_str(&format!(
            r#" "{fonso}" then reports to you, not to "{supervisor}""#
        ));
        values[format!("fonso{end}")] = json!(fonso);
        values[format!("supervisor{end}")] = json!(supervisor);
        if let Some(workspace) = workspace {
            filed.push_str(&format!(r#" ("{workspace}")"#));
            values[format!("report_workspace{end}")] = json!(workspace);
        }
        filed.push('.');
    }
    if more > 0 {
        filed.push_str(&match more {
            1 => " So does one more Fonso.".to_owned(),
            _ => format!(" So do {more} more Fonsos."),
        });
        values["more"] = json!(more);
    }
    let words =
        json!({"module": "entorhinal", "code": "ask_move_project_and_end_links", "values": values});
    (filed, words)
}

/// Each form that the question can have beside the recorded ones: with one or two Fonsos, each with and without the workspace of the other one,
/// and with none, one or several more.
fn other_moves() -> Vec<(String, Value)> {
    let workspaces = [None, Some("Attic")];
    let mut all = Vec::new();
    for more in [0, 1, 3] {
        for first in workspaces {
            let first = ("Mira", "Cedar", first);
            all.push(move_question("Garden", first, (None, more)));
            for second in workspaces {
                let second = Some(("Juniper", "Rowan", second));
                all.push(move_question("Garden", first, (second, more)));
            }
        }
    }
    // Cut as the service cuts a long name.
    let cut = ("A ver…arden", "The h…brary", Some("a-rather…ple.org"));
    all.push(move_question("A very lo…he garden", cut, (None, 0)));
    all
}

/// The two questions after which a Fonso reports to nobody but the person, or reads all its mail again.
fn questions_that_lift() -> Vec<(String, Value)> {
    let phone: Vec<Value> = serde_json::from_str(include_str!(
        "../fixtures/phone-questions-v1/questions.json"
    ))
    .unwrap();
    let mail = phone
        .into_iter()
        .filter(|one| one["words"]["code"] == "ask_mail_end_all_and_lift")
        .map(|one| {
            (
                one["summary"].as_str().unwrap().to_owned(),
                one["words"].clone(),
            )
        });
    let all: Vec<_> = (recorded_moves().into_iter())
        .chain(other_moves())
        .chain(mail)
        .collect();
    assert_eq!(all.len(), 3 + 19 + 2);
    all
}

#[test]
fn the_recorded_moves_that_end_reports_are_asked_about_in_german_and_turkish() {
    let translated = [
        (
            "Auf „this computer“ Projekt „Juniper's project“ in Arbeitsbereich „Workshop“ verschieben? „Juniper“ berichtet dann an dich, nicht mehr an „Cedar“ („Home“).",
            "“this computer” bilgisayarında “Juniper's project” projesi “Workshop” çalışma alanına taşınsın mı? “Juniper” artık “Cedar” (“Home”) yerine size bağlı olur.",
        ),
        (
            "Auf „this computer“ Projekt „Juniper's project“ in Arbeitsbereich „Workshop“ verschieben? Dann berichten an dich: „Juniper“ statt an „Cedar“ („Home“); „Larch“ statt an „Cedar“ („Home“).",
            "“this computer” bilgisayarında “Juniper's project” projesi “Workshop” çalışma alanına taşınsın mı? Artık size bağlı olur: “Juniper”, “Cedar” (“Home”) yerine; “Larch”, “Cedar” (“Home”) yerine.",
        ),
        (
            "Auf „this computer“ Projekt „J…ct“ in Arbeitsbereich „Workshop“ verschieben? Dann berichten an dich: „Juniper“ statt an „Cedar“ („Home“); „Larch“ statt an „Cedar“ („Home“); 2 weitere Fonsos.",
            "“this computer” bilgisayarında “J…ct” projesi “Workshop” çalışma alanına taşınsın mı? Artık size bağlı olur: “Juniper”, “Cedar” (“Home”) yerine; “Larch”, “Cedar” (“Home”) yerine; 2 Fonso daha.",
        ),
    ];
    for ((filed, words), (german, turkish)) in recorded_moves().iter().zip(translated) {
        let read = |language| read_from(filed, words, "entorhinal", &Where::Here, language);
        assert_eq!(read(Language::German).as_deref(), Some(german));
        assert_eq!(read(Language::Turkish).as_deref(), Some(turkish));
    }
}

/// The forms that no recording has: no workspace beside the one who stays behind, only one more Fonso, and names that were cut.
#[test]
fn a_move_that_ends_reports_is_asked_about_without_what_is_missing() {
    let forms = [
        (
            move_question("Garden", ("Mira", "Cedar", None), (None, 0)),
            "Auf „studio“ Projekt „Garden“ in Arbeitsbereich „Home“ verschieben? „Mira“ berichtet dann an dich, nicht mehr an „Cedar“.",
            "“studio” bilgisayarında “Garden” projesi “Home” çalışma alanına taşınsın mı? “Mira” artık “Cedar” yerine size bağlı olur.",
        ),
        (
            move_question(
                "Garden",
                ("Mira", "Cedar", None),
                (Some(("Juniper", "Rowan", Some("Attic"))), 0),
            ),
            "Auf „studio“ Projekt „Garden“ in Arbeitsbereich „Home“ verschieben? Dann berichten an dich: „Mira“ statt an „Cedar“; „Juniper“ statt an „Rowan“ („Attic“).",
            "“studio” bilgisayarında “Garden” projesi “Home” çalışma alanına taşınsın mı? Artık size bağlı olur: “Mira”, “Cedar” yerine; “Juniper”, “Rowan” (“Attic”) yerine.",
        ),
        (
            move_question(
                "Garden",
                ("Mira", "Cedar", Some("Attic")),
                (Some(("Juniper", "Rowan", None)), 1),
            ),
            "Auf „studio“ Projekt „Garden“ in Arbeitsbereich „Home“ verschieben? Dann berichten an dich: „Mira“ statt an „Cedar“ („Attic“); „Juniper“ statt an „Rowan“; ein weiterer Fonso.",
            "“studio” bilgisayarında “Garden” projesi “Home” çalışma alanına taşınsın mı? Artık size bağlı olur: “Mira”, “Cedar” (“Attic”) yerine; “Juniper”, “Rowan” yerine; bir Fonso daha.",
        ),
        (
            other_moves().pop().unwrap(),
            "Auf „studio“ Projekt „A very lo…he garden“ in Arbeitsbereich „Home“ verschieben? „A ver…arden“ berichtet dann an dich, nicht mehr an „The h…brary“ („a-rather…ple.org“).",
            "“studio” bilgisayarında “A very lo…he garden” projesi “Home” çalışma alanına taşınsın mı? “A ver…arden” artık “The h…brary” (“a-rather…ple.org”) yerine size bağlı olur.",
        ),
    ];
    for ((filed, words), german, turkish) in &forms {
        let read = |language| read_from(filed, words, "entorhinal", &Where::Here, language);
        assert_eq!(read(Language::German).as_deref(), Some(*german));
        assert_eq!(read(Language::Turkish).as_deref(), Some(*turkish));
    }
}

#[test]
fn a_fonso_that_may_read_all_its_mail_again_is_asked_about_in_german_and_turkish() {
    const FILED: &str = r#"Let "Ada" read all the mail it's allowed to again? It then stops looking after "office@example.org"."#;
    let words = json!({"module": "entorhinal", "code": "ask_mail_end_all_and_lift", "values": {
        "fonso": "Ada", "addresses": "office@example.org"
    }});
    let read = |language| read_from(FILED, &words, "entorhinal", &Where::Here, language);
    assert_eq!(
        read(Language::German).as_deref(),
        Some(
            "Darf „Ada“ wieder alle zum Lesen freigegebenen E-Mails lesen? Damit endet die Zuständigkeit für „office@example.org“."
        )
    );
    assert_eq!(
        read(Language::Turkish).as_deref(),
        Some(
            "“Ada”, izin verilen tüm e-postaları yeniden okuyabilsin mi? “office@example.org” artık bu Fonsonun sorumluluğunda olmaz."
        )
    );
}

/// A window of the system shows no more than 200 characters. The service cuts the names until its English fits, so a translation has to fit with
/// the same names.
#[test]
fn what_was_recorded_about_moves_and_mail_fits_and_names_everybody_in_every_language() {
    for language in Language::ALL {
        let mut page = String::new();
        for (filed, words) in questions_that_lift() {
            // In English the question stands as it was filed, so there's nothing to read.
            let read = read_from(&filed, &words, "entorhinal", &Where::Here, language);
            assert_eq!(read.is_none(), language == Language::English, "{filed}");
            let read = read.unwrap_or_else(|| filed.clone());
            let phone = on_computer("", Some("c1"), language);
            let phone = read_from(&filed, &words, "entorhinal", &phone, language);
            assert!(phone.is_some(), "{filed} can't be compared in {language:?}");
            for name in names(&words) {
                assert!(read.contains(&name), "{read} has no {name}");
            }
            let length = read.chars().count();
            assert!(length <= 200, "{language:?} has {length}: {read}");
            page.push_str(&format!("{filed}\n    {read}\n"));
        }
        whole_cards::compare("moves-and-mail", language, &page);
    }
}

/// Somebody says yes to the English that was checked. With one other word in it, or with other values, it's another question.
#[test]
fn a_question_about_moves_and_mail_is_only_translated_if_every_word_is_the_same() {
    for (filed, words) in questions_that_lift() {
        for language in Language::ALL {
            let on = on_computer("", Some("c1"), language);
            let is_read =
                |text: &str| read_from(text, &words, "entorhinal", &on, language).is_some();
            assert!(is_read(&filed), "{filed}");
            let all: Vec<&str> = filed.split(' ').collect();
            for at in 0..all.len() {
                let mut other = all.clone();
                other[at] = "never";
                assert!(!is_read(&other.join(" ")), "{other:?}");
                other.remove(at);
                assert!(!is_read(&other.join(" ")), "{other:?}");
            }
        }
        for (name, value) in words["values"].as_object().unwrap() {
            let is_read = |words: &Value| {
                read_from(&filed, words, "entorhinal", &Where::Here, Language::German).is_some()
            };
            let mut wrong = words.clone();
            wrong["values"][name] = match value.as_u64() {
                Some(count) => json!(count + 1),
                None => json!("Loft"),
            };
            assert!(!is_read(&wrong), "{filed}: {name}");
            wrong["values"].as_object_mut().unwrap().remove(name);
            assert!(!is_read(&wrong), "{filed}: without {name}");
        }
    }
}
