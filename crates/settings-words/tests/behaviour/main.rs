//! The texts of all settings: every published one is there in every language, and nothing else gets a translation.

mod complete;
mod guard;
mod newer;
mod older;
mod pages;
mod refused;
mod shared;
mod turkish;

use sentences::{Language, Sentence, text};
use serde_json::Value;

const PUBLISHED: &str = include_str!("../../fixtures/settings-texts.json");
/// What older versions of the parts still send, where the newest one says something else.
const OLDER: &str = include_str!("../../fixtures/older-texts.json");

/// What an app asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Title,
    Choice,
    Group,
    Safety,
    Description,
}

/// A published text, read here without the code that the crate's build has for it.
#[derive(Clone, Debug)]
struct Text {
    part: String,
    kind: Kind,
    path: String,
    /// The value of a choice, or the safety level.
    of: String,
    english: String,
    is_older: bool,
}

impl Text {
    fn say(&self, language: Language, english: &str) -> Option<Sentence> {
        let (part, path) = (&self.part, &self.path);
        match self.kind {
            Kind::Title => settings_words::title(language, part, path, english),
            Kind::Choice => settings_words::choice(language, part, path, english),
            Kind::Group => settings_words::group(language, part, english),
            Kind::Safety => settings_words::safety(language, part, path, english),
            Kind::Description => settings_words::description(language, part, path, english),
        }
    }

    fn said(&self, language: Language) -> String {
        let said = self.say(language, &self.english);
        let said = said.unwrap_or_else(|| panic!("{language:?} has no words for {self:?}"));
        assert_eq!(said.language, language, "{self:?}");
        text(&said)
    }
}

fn published(json: &str) -> Vec<Text> {
    let all: Value = serde_json::from_str(json).unwrap();
    let mut texts = Vec::new();
    for part in all["parts"].as_array().unwrap() {
        let mut add = |kind, path: &Value, of: &Value, english: &Value| {
            if let Some(english) = english.as_str() {
                texts.push(Text {
                    part: part["part"].as_str().unwrap().to_owned(),
                    kind,
                    path: path.as_str().unwrap_or_default().to_owned(),
                    of: of.as_str().unwrap_or_default().to_owned(),
                    english: english.to_owned(),
                    is_older: false,
                });
            }
        };
        let none = Value::Null;
        for group in entries(&part["groups"]) {
            add(Kind::Group, &none, &none, group);
        }
        for setting in entries(&part["settings"]) {
            let path = &setting["path"];
            add(Kind::Title, path, &none, &setting["title"]);
            add(Kind::Description, path, &none, &setting["description"]);
            for one in entries(&setting["options"]) {
                add(Kind::Choice, path, &one["value"], &one["label"]);
            }
            for one in entries(&setting["safety"]) {
                add(Kind::Safety, path, &one["level"], &one["line"]);
            }
        }
    }
    texts
}

fn entries(list: &Value) -> &[Value] {
    list.as_array().map_or(&[], Vec::as_slice)
}

/// Everything that needs a sentence in every language, first the newest texts and then the older ones. Descriptions may follow later.
fn needed() -> Vec<Text> {
    let mut all = published(PUBLISHED);
    let older = published(OLDER).into_iter();
    all.extend(older.map(|one| Text {
        is_older: true,
        ..one
    }));
    all.retain(|one| one.kind != Kind::Description);
    all
}

/// The path of the setting that this text only repeats for a name that a person chose, if there is one. Then both have one sentence. This is
/// found here without the code that the crate's build has for it.
fn repeats(one: &Text, all: &[Text]) -> Option<String> {
    let mut rest = one.path.as_str();
    while let Some((_, behind)) = rest.split_once("*.") {
        rest = behind;
        let is_there = all.iter().any(|other| {
            (&other.part, other.kind, &*other.path, &other.english)
                == (&one.part, one.kind, rest, &one.english)
        });
        if is_there {
            return Some(rest.to_owned());
        }
    }
    None
}
