//! Joins the published texts with the word files. Which marks, spaces and terms a sentence may have is checked by `sentences-build`.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

use sentences::{Language, Table, text};
use sentences_build::{Folder, Listed, Place, Problem, Schema, Sources};

use super::published::{self, Kind, Text};

/// The table and the published texts, as Rust.
pub fn build(words: &Path, texts: &Path, terms: PathBuf) -> Result<String, Vec<Problem>> {
    let whole = |file: &Path, says: String| Problem {
        at: Place {
            file: file.to_owned(),
            line: 0,
        },
        says,
    };
    let json = fs::read_to_string(texts).map_err(|error| vec![whole(texts, error.to_string())])?;
    let published = published::read(&json).map_err(|error| vec![whole(texts, error)])?;
    let mut parts: BTreeMap<&str, Vec<&Text>> = BTreeMap::new();
    for one in &published {
        parts.entry(&one.part).or_default().push(one);
    }

    let mut problems = Vec::new();
    for folder in fs::read_dir(words).into_iter().flatten().flatten() {
        let name = folder.file_name().to_string_lossy().into_owned();
        if folder.path().is_dir() && !parts.contains_key(name.as_str()) {
            problems.push(whole(
                &folder.path(),
                format!("no text of a part `{name}` is published"),
            ));
        }
    }
    for (part, its) in &parts {
        let mut ids = BTreeSet::new();
        let mut said = BTreeSet::new();
        for one in its {
            if !ids.insert(&one.id) {
                let says = format!("two texts of `{part}` would be called `{}`", one.id);
                problems.push(whole(texts, says));
            }
            // An app looks for a choice by its English. With the same words for two choices it could say the wrong one.
            if !said.insert((one.kind, &one.path, &one.english)) {
                let says = format!("`{part}` has “{}” twice in `{}`", one.english, one.path);
                problems.push(whole(texts, says));
            }
        }
    }

    let folders = parts.iter().map(|(part, its)| Folder {
        path: words.join(part),
        name: (*part).to_owned(),
        schema: Schema::Described(its.iter().map(|one| listed(one, texts, &json)).collect()),
    });
    let sources = Sources {
        terms: vec![terms],
        folders: folders.collect(),
        names: Vec::new(),
    };
    let built = match sentences_build::build(&sources) {
        Ok(built) if problems.is_empty() => built,
        Ok(_) => return Err(problems),
        Err(more) => return Err([problems, more].concat()),
    };

    let table = built.table();
    let places: BTreeMap<&str, usize> = table
        .entries()
        .enumerate()
        .map(|(place, entry)| (entry.key(), place))
        .collect();
    let mut rows: BTreeMap<&str, Vec<Row>> = BTreeMap::new();
    for one in &published {
        let key = format!("{}/{}", one.part, one.id);
        let list = match one.kind {
            Kind::Title => "TITLES",
            Kind::Choice => "CHOICES",
            Kind::Group => "GROUPS",
            Kind::Safety => "SAFETY",
        };
        for (list, key, english) in [
            (list, key.clone(), Some(&one.english)),
            (
                "DESCRIPTIONS",
                format!("{key}.description"),
                one.description.as_ref(),
            ),
        ] {
            let (Some(english), Some(place)) = (english, places.get(key.as_str())) else {
                continue;
            };
            let written = english_of(&table, &key);
            if with_plain_marks(&written) != with_plain_marks(english) {
                problems.push(whole(
                    &words.join(&one.part).join("en.ftl"),
                    format!("`{}` says “{written}”, and “{english}” is published. Read the translations again, too", one.id),
                ));
            }
            rows.entry(list)
                .or_default()
                .push((&one.part, &one.path, english, *place));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut source = built.source();
    for name in ["TITLES", "CHOICES", "GROUPS", "SAFETY", "DESCRIPTIONS"] {
        write_rows(&mut source, name, rows.remove(name).unwrap_or_default());
    }
    Ok(source)
}

/// A part, a path, the published English, and the place of its sentence in the table.
type Row<'a> = (&'a str, &'a str, &'a str, usize);

fn write_rows(source: &mut String, name: &str, mut rows: Vec<Row>) {
    // The app looks for a row by halves.
    rows.sort_unstable();
    let _ = writeln!(source, "pub static {name}: &[crate::Published] = &[");
    for (part, path, english, place) in rows {
        let _ = writeln!(
            source,
            "crate::Published {{ part: {part:?}, path: {path:?}, english: {english:?}, place: {place} }},"
        );
    }
    source.push_str("];\n");
}

fn listed(text: &Text, file: &Path, json: &str) -> Listed {
    Listed {
        id: text.id.clone(),
        values: Vec::new(),
        note: 0,
        is_retired: false,
        at: Place {
            file: file.to_owned(),
            line: line_of(json, text),
        },
    }
}

/// The line of the file on which this setting begins to be described, or 0 if it's written in another way than usual.
fn line_of(json: &str, text: &Text) -> usize {
    let find = |from: usize, words: String| {
        let rest = json.get(from..)?;
        rest.find(&words).map(|at| from + at)
    };
    let at = find(0, format!("\"part\": {:?}", text.part))
        .and_then(|part| find(part, format!("\"path\": {:?}", text.path)).or(Some(part)));
    at.map_or(0, |at| {
        1 + json.bytes().take(at).filter(|byte| *byte == b'\n').count()
    })
}

fn english_of(table: &Table<'_>, key: &str) -> String {
    let said = table
        .find(key)
        .and_then(|entry| entry.message(Language::English)?.say(&[]));
    said.map(|said| text(&said.says)).unwrap_or_default()
}

/// The word files have typographic marks where most parts publish plain ones. That's no other sentence.
fn with_plain_marks(text: &str) -> String {
    text.replace(['’', '‘'], "'").replace(['“', '”'], "\"")
}
