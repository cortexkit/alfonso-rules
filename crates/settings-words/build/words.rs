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

/// The two files with the published texts.
#[derive(Clone, Copy)]
pub struct Texts<'a> {
    pub newest: &'a Path,
    /// What older versions of the parts still send, where the newest one says something else.
    pub older: &'a Path,
}

/// The table and the published texts, as Rust.
pub fn build(words: &Path, texts: Texts, terms: PathBuf) -> Result<String, Vec<Problem>> {
    let whole = |file: &Path, says: String| Problem {
        at: Place {
            file: file.to_owned(),
            line: 0,
        },
        says,
    };
    let open = |file: &Path| {
        fs::read_to_string(file).map_err(|error| vec![whole(file, error.to_string())])
    };
    let newest = open(texts.newest)?;
    let older = open(texts.older)?;
    let mut published =
        published::read(&newest).map_err(|error| vec![whole(texts.newest, error)])?;
    published
        .extend(published::read_older(&older).map_err(|error| vec![whole(texts.older, error)])?);
    let place_of = |one: &Text| {
        let (file, json) = if one.is_older {
            (texts.older, &older)
        } else {
            (texts.newest, &newest)
        };
        Place {
            file: file.to_owned(),
            line: line_of(json, one),
        }
    };
    let speakers = published::speakers(&published);
    // Texts without a sentence of their own, and the ones that say it for them.
    let repeats: BTreeMap<(&str, &str), (&Text, &Text)> = published
        .iter()
        .zip(&speakers)
        .filter_map(|(one, speaker)| Some((one, published.get(*speaker)?)))
        .filter(|(one, speaker)| one.id != speaker.id)
        .map(|(one, speaker)| ((&*one.part, &*one.id), (one, speaker)))
        .collect();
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
        let mut said = BTreeMap::new();
        for one in its {
            let mut wrong = |says| {
                problems.push(Problem {
                    at: place_of(one),
                    says,
                });
            };
            if !ids.insert(&one.id) {
                wrong(format!(
                    "two texts of `{part}` would be called `{}`",
                    one.id
                ));
            }
            // An app looks for a choice by its English. With the same words for two choices it could say the wrong one.
            let before = said.insert((one.kind, &one.path, &one.english), one.is_older);
            match before {
                None => {}
                // The newest texts come first, so this one is older and says what the newest one says.
                Some(false) if one.is_older => wrong(format!(
                    "“{}” in `{}` is the newest text of `{part}`, so it’s no older one. Remove it here, and its sentence from the word files",
                    one.english, one.path
                )),
                Some(_) => wrong(format!(
                    "`{part}` has “{}” twice in `{}`",
                    one.english, one.path
                )),
            }
        }
    }

    problems.extend(
        parts
            .keys()
            .flat_map(|part| unneeded(&words.join(part), part, &repeats)),
    );

    let folders = parts.iter().map(|(part, its)| {
        let listed = its.iter().map(|one| Listed {
            id: one.id.clone(),
            values: Vec::new(),
            note: 0,
            // Such a sentence has to be missing, and `unneeded` says so better than the general check could.
            is_retired: repeats.contains_key(&(*part, &*one.id)),
            at: place_of(one),
        });
        Folder {
            path: words.join(part),
            name: (*part).to_owned(),
            schema: Schema::Described(listed.collect()),
        }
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
    for (one, speaker) in published.iter().zip(&speakers) {
        let speaker = published.get(*speaker).unwrap_or(one);
        let key = format!("{}/{}", one.part, speaker.id);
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
                // Two settings with one title can still be described differently. Then the description is only for the one that has the sentence.
                if speaker.id != one.id {
                    continue;
                }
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

/// The sentences in the files of this part that somebody wrote although another one says the same. If only one of the two was corrected later,
/// the same setting would have two names.
fn unneeded(
    folder: &Path,
    part: &str,
    repeats: &BTreeMap<(&str, &str), (&Text, &Text)>,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    for language in Language::ALL {
        let file = folder.join(format!("{}.ftl", language.tag()));
        // A file that can't be read is a problem that `sentences-build` names.
        let lines = fs::read_to_string(&file).unwrap_or_default();
        for (line, words) in lines.lines().enumerate() {
            let id = words.split('=').next().unwrap_or_default().trim_end();
            let Some((one, speaker)) = repeats.get(&(part, id)) else {
                continue;
            };
            problems.push(Problem {
                at: Place {
                    file: file.clone(),
                    line: line + 1,
                },
                says: format!(
                    "`{id}` isn’t needed: `{}` only repeats `{}` with the same English, so both have the sentence `{}`. Remove this one",
                    one.path, speaker.path, speaker.id
                ),
            });
        }
    }
    problems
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
