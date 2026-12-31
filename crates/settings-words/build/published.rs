//! Reads the published texts of the settings, and gives each one the id of its sentence in the word files.

use std::{
    collections::{BTreeMap, BTreeSet},
    iter,
};

use serde_json::Value;

/// What a text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Title,
    Choice,
    Group,
    Safety,
}

/// One published text that needs a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub part: String,
    pub kind: Kind,
    /// Where the setting stands, with dots. A group has none.
    pub path: String,
    pub english: String,
    /// What the setting does. Only a title has it.
    pub description: Option<String>,
    /// The id of its sentence in the files of the part. If it only repeats another setting, it has the sentence of that one: see [`speakers`].
    pub id: String,
    /// Whether only versions of the part that are still in use send it, and the newest one says something else.
    pub is_older: bool,
}

/// The texts that older versions of the parts still send. They stand beside the newest ones, so each id gets an ending: `---older`, and
/// `---older-2` for another older text in the same place.
pub fn read_older(json: &str) -> Result<Vec<Text>, String> {
    let mut texts = read(json)?;
    let mut counts = BTreeMap::new();
    for one in &mut texts {
        let count = counts
            .entry((one.part.clone(), one.id.clone()))
            .or_insert(0);
        *count += 1;
        one.id = match count {
            1 => format!("{}---older", one.id),
            _ => format!("{}---older-{count}", one.id),
        };
        one.is_older = true;
    }
    Ok(texts)
}

/// For each of these texts, the place of the text whose sentence it has. That's its own place, unless it only repeats another setting.
///
/// Many settings can be set again for one app, one provider or one project: `harnesses.*.search.enabled` is `search.enabled` for one app. When
/// both paths have the same English, both mean the same, and a second sentence could only differ by mistake. The same English at any other path
/// isn't enough: “Enabled” of a search and of a cache can need different words in another language.
pub fn speakers(texts: &[Text]) -> Vec<usize> {
    let places: BTreeMap<_, usize> = texts
        .iter()
        .enumerate()
        .map(|(place, one)| {
            let key = (&*one.part, one.kind, &*one.path, &*one.english);
            (key, place)
        })
        .collect();
    let repeated = |one: &Text| -> Option<usize> {
        behind_names(&one.path).find_map(|path| {
            let key = (&*one.part, one.kind, path, &*one.english);
            places.get(&key).copied()
        })
    };
    // What is repeated can itself repeat something. Each path is shorter than the one before, so this ends.
    let speaker = |place| iter::successors(Some(place), |at| repeated(texts.get(*at)?)).last();
    (0..texts.len())
        .map(|place| speaker(place).unwrap_or(place))
        .collect()
}

/// What stands in a path behind each name that a person chooses, the longest first: `b.*.c` and `c` for `a.*.b.*.c`.
fn behind_names(path: &str) -> impl Iterator<Item = &str> {
    fn behind(path: &str) -> Option<&str> {
        Some(path.split_once("*.")?.1)
    }
    iter::successors(behind(path), |rest| behind(rest))
}

/// All texts that need a sentence, in the order of the file.
pub fn read(json: &str) -> Result<Vec<Text>, String> {
    let all: Value = serde_json::from_str(json).map_err(|error| error.to_string())?;
    if all["schema"] != "cortexkit.settings-texts/v1" {
        return Err(format!(
            "another kind of file than this crate reads: {}",
            all["schema"]
        ));
    }
    let mut texts = Vec::new();
    for part in list(&all, "parts") {
        let name = string(part, "part").ok_or("a part without an id")?;
        for group in list(part, "groups") {
            let english = group.as_str().ok_or("a group that isn’t a text")?;
            texts.push(Text {
                part: name.clone(),
                kind: Kind::Group,
                path: String::new(),
                english: english.to_owned(),
                description: None,
                id: format!("group---{}", plain(&english.to_lowercase())),
                is_older: false,
            });
        }
        for setting in list(part, "settings") {
            let path = string(setting, "path").ok_or("a setting without a path")?;
            let mut add = |kind, english, description, id| {
                texts.push(Text {
                    part: name.clone(),
                    kind,
                    path: path.clone(),
                    english,
                    description,
                    id,
                    is_older: false,
                });
            };
            let id = id(&path);
            if let Some(title) = string(setting, "title") {
                add(
                    Kind::Title,
                    title,
                    string(setting, "description"),
                    id.clone(),
                );
            }
            for option in list(setting, "options") {
                let value = string(option, "value").ok_or("a choice without a value")?;
                let label = string(option, "label").ok_or("a choice without a label")?;
                let id = format!("{id}---choice-{}", plain(&value));
                add(Kind::Choice, label, None, id);
            }
            // Several levels often mean the same for a setting. They share one sentence, called by the first of them.
            let mut lines = BTreeSet::new();
            for safety in list(setting, "safety") {
                let level = string(safety, "level").ok_or("a safety line without a level")?;
                let line = string(safety, "line").ok_or("a safety level without a line")?;
                if lines.insert(line.clone()) {
                    let id = format!("{id}---safety-{}", plain(&level));
                    add(Kind::Safety, line, None, id);
                }
            }
        }
    }
    Ok(texts)
}

/// A path as an id. Fluent allows letters, digits, `-` and `_` there, and a letter comes first.
fn id(path: &str) -> String {
    let names: Vec<String> = path
        .split('.')
        .map(|name| match name {
            "[]" => "item".to_owned(),
            "*" => "any".to_owned(),
            _ => match name.strip_prefix('$') {
                Some(rest) => format!("dollar-{}", plain(rest)),
                None => plain(name),
            },
        })
        .collect();
    names.join("--")
}

fn plain(name: &str) -> String {
    if name.is_empty() {
        return "empty".to_owned();
    }
    let allowed = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_');
    name.chars()
        .map(|letter| if allowed(letter) { letter } else { '_' })
        .collect()
}

fn list<'a>(value: &'a Value, name: &str) -> &'a [Value] {
    value[name].as_array().map_or(&[], Vec::as_slice)
}

fn string(value: &Value, name: &str) -> Option<String> {
    value[name].as_str().map(str::to_owned)
}
