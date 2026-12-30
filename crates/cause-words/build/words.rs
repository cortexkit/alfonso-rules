//! Finds the words of all parts of CortexKit and what belongs to them. The checks that every file with words has to pass are in
//! `sentences-build`.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use sentences::{Kind, Of, Wanted};
use sentences_build::{
    Built, Derived, Folder, Listed, Name, Phrase, Place, Problem, Schema, Sources,
};
use serde_json::Value;

use cortexkit_causes::{CauseList, Group, ThingOf};

use super::{
    listed::{COMPANY, COMPUTER, Note, PAGE, PROVIDER, Step, known_group, wants},
    lists,
};

/// The folder's name in the keys of the general sentences. No module can be called that.
const GENERAL: &str = "@general";
/// The same for the names of the parts of CortexKit.
const PART: &str = "@part";

pub struct Words {
    pub table: Built,
    /// The names that are the same in all languages, one in each line: what it is, its id and its name, with tabs between.
    pub names: String,
    /// The list of each module, unchanged.
    pub lists: Vec<String>,
}

pub fn build(root: &Path, terms: PathBuf, with_example: bool) -> Result<Words, Vec<Problem>> {
    let mut problems = Vec::new();
    let names = Names::read(&root.join("names.json"), &mut problems);
    let mut sources = Sources {
        terms: vec![terms],
        folders: vec![general(&root.join("general"))],
        names: names.parts,
    };
    let mut lists = Vec::new();
    for path in folders(root) {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if name == "general" || name == "example" && !with_example {
            continue;
        }
        if !sources
            .names
            .iter()
            .any(|part| part.key == format!("{PART}/{name}"))
            && name != "example"
        {
            problems.push(problem(
                &root.join("names.json"),
                0,
                format!("the module `{name}` has no name"),
            ));
        }
        if let Some((folder, list)) = module(&path, &name, &mut problems) {
            if path.join("terms").is_dir() {
                sources.terms.push(path.join("terms"));
            }
            sources.folders.push(folder);
            lists.push(list);
        }
    }
    match sentences_build::build(&sources) {
        Ok(table) if problems.is_empty() => Ok(Words {
            table,
            names: names.same,
            lists,
        }),
        Ok(_) => Err(problems),
        Err(more) => {
            problems.extend(more);
            problems.sort();
            Err(problems)
        }
    }
}

/// The words of one module, by its list, and that list.
pub fn module(path: &Path, name: &str, problems: &mut Vec<Problem>) -> Option<(Folder, String)> {
    let file = path.join("causes.json");
    let text = read(&file, problems)?;
    let list = match CauseList::parse(&text) {
        Ok(list) => list,
        Err(error) => {
            let line = lists::line_of_error(&text, &error);
            problems.push(problem(&file, line, error.to_string()));
            return None;
        }
    };
    if list.owner != name {
        problems.push(problem(
            &file,
            1,
            format!("this is the list of `{}`", list.owner),
        ));
    }
    let steps = steps(&path.join("steps.json"), &list, problems);
    let no_retry = no_retry(&path.join("no_retry.json"), &list, problems);
    let listed = list.causes.iter().map(|cause| Listed {
        id: cause.code.clone(),
        values: wants(&cause.values),
        note: Note {
            group: known_group(cause.group.as_str()),
            step: steps.get(&cause.code).copied(),
            is_retired: cause.retired,
            never_again: no_retry.contains(&cause.code),
            is_phrase: false,
            system_reason: false,
        }
        .to_number(),
        is_retired: cause.retired,
        at: Place {
            file: file.clone(),
            line: lists::line_of(&text, &cause.code),
        },
    });
    let phrases = list.phrases.iter().map(|phrase| Phrase {
        derived: [(COMPANY, Some(PROVIDER)), (COMPUTER, None)]
            .into_iter()
            .filter(|(name, _)| !phrase.values.iter().any(|value| value.name == *name))
            .map(|(name, by)| Derived {
                name: name.to_owned(),
                by: by.map(str::to_owned),
            })
            .collect(),
        listed: Listed {
            id: phrase.code.clone(),
            values: wants(&phrase.values),
            note: Note {
                group: Group::OTHER,
                step: None,
                is_retired: phrase.retired,
                never_again: false,
                is_phrase: true,
                system_reason: phrase.r#as.as_str() == "system_reason",
            }
            .to_number(),
            is_retired: phrase.retired,
            at: Place {
                file: file.clone(),
                line: lists::line_of(&text, &phrase.code),
            },
        },
        usage: phrase.r#as.as_str().to_owned(),
        step: steps.contains_key(&phrase.code).then(|| Place {
            file: path.join("steps.json"),
            line: step_line(&path.join("steps.json"), &phrase.code),
        }),
    });
    let folder = Folder {
        path: path.to_owned(),
        name: name.to_owned(),
        schema: Schema::WithPhrases {
            causes: listed.collect(),
            phrases: phrases.collect(),
        },
    };
    Some((folder, text))
}

fn steps(file: &Path, list: &CauseList, problems: &mut Vec<Problem>) -> BTreeMap<String, Step> {
    let codes: BTreeSet<&str> = list
        .causes
        .iter()
        .map(|cause| cause.code.as_str())
        .chain(list.phrases.iter().map(|phrase| phrase.code.as_str()))
        .collect();
    let mut steps = BTreeMap::new();
    let Some((text, json)) = json(file, problems) else {
        return steps;
    };
    for (code, word) in json.as_object().into_iter().flatten() {
        let line = line_of(&text, code);
        if !codes.contains(code.as_str()) {
            problems.push(problem(file, line, format!("the list has no `{code}`")));
        }
        match Step::ALL
            .iter()
            .find(|step| Some(step.word()) == word.as_str())
        {
            Some(step) => {
                steps.insert(code.clone(), *step);
            }
            None => problems.push(problem(file, line, format!("there is no step {word}"))),
        }
    }
    steps
}

fn step_line(file: &Path, code: &str) -> usize {
    fs::read_to_string(file).map_or(0, |text| line_of(&text, code))
}

/// The codes for which another try can't help. Most lists have none, and then the file isn't there.
fn no_retry(file: &Path, list: &CauseList, problems: &mut Vec<Problem>) -> BTreeSet<String> {
    let mut codes = BTreeSet::new();
    if !file.exists() {
        return codes;
    }
    let Some((text, json)) = json(file, problems) else {
        return codes;
    };
    for code in json.as_array().into_iter().flatten() {
        let code = code.as_str().unwrap_or_default();
        if !list.causes.iter().any(|cause| cause.code == code) {
            let at = text.find(code).unwrap_or_default();
            let line = 1 + text.bytes().take(at).filter(|byte| *byte == b'\n').count();
            problems.push(problem(file, line, format!("the list has no `{code}`")));
        }
        codes.insert(code.to_owned());
    }
    codes
}

/// The sentences for each group, and the few words that every module's sentences need.
fn general(path: &Path) -> Folder {
    let value = |name: &str, kind| Wanted {
        name: name.to_owned(),
        kind,
        is_optional: false,
    };
    let listed = |id: &str, values| Listed {
        id: id.to_owned(),
        values,
        note: 0,
        is_retired: false,
        at: Place {
            file: path.join("en.ftl"),
            line: 0,
        },
    };
    let module = || vec![value("module", Kind::Thing(Of::Module))];
    let mut all: Vec<Listed> = Group::KNOWN
        .iter()
        .map(|group| listed(group, module()))
        .collect();
    let names = vec![value("names", Kind::Names), value("count", Kind::Count)];
    all.push(listed("names_and_more", names));
    all.push(listed("command_title", vec![value(COMPUTER, Kind::Place)]));
    all.push(listed("next_try", vec![value("time", Kind::Time)]));
    all.push(listed(
        "answer_not_accepted",
        vec![value(COMPUTER, Kind::Place)],
    ));
    for reason in [
        "admin_left",
        "app_removed",
        "moved",
        "disconnected",
        "ended",
    ] {
        all.push(listed(
            &format!("github_{reason}"),
            vec![value("account", Kind::Thing(Of::Other))],
        ));
    }
    for id in [
        "doubt",
        "doubt_same_again",
        "link_title",
        "a_fonso",
        "a_fonso_first",
        "a_computer",
        "a_computer_first",
        "a_project",
        "a_project_first",
        "unnamed_device",
    ] {
        all.push(listed(id, Vec::new()));
    }
    Folder {
        path: path.to_owned(),
        name: GENERAL.to_owned(),
        schema: Schema::Listed(all),
    }
}

#[derive(Default)]
struct Names {
    parts: Vec<Name>,
    same: String,
}

impl Names {
    fn read(file: &Path, problems: &mut Vec<Problem>) -> Self {
        let mut names = Self::default();
        let Some((text, json)) = json(file, problems) else {
            return names;
        };
        for (kind, all) in json.as_object().into_iter().flatten() {
            for (id, name) in all.as_object().into_iter().flatten() {
                let line = line_of(&text, id);
                let name = name.as_str().unwrap_or_default();
                if kind == "module" {
                    names.parts.push(Name {
                        key: format!("{PART}/{id}"),
                        term: name.to_owned(),
                        at: Place {
                            file: file.to_owned(),
                            line,
                        },
                    });
                } else if kind == PAGE {
                    let is_plain = name.chars().all(|c| c.is_ascii_graphic());
                    if !is_plain || !name.starts_with("https://") {
                        let what =
                            format!("the page of `{id}` isn’t a plain address with `https://`");
                        problems.push(problem(file, line, what));
                    } else if json["provider"][id].is_null() {
                        let what = format!("`{id}` has a page and no name under `provider`");
                        problems.push(problem(file, line, what));
                    }
                    names.same.push_str(&format!("{kind}\t{id}\t{name}\n"));
                } else if !ThingOf::KNOWN.contains(&kind.as_str()) && kind != COMPANY
                    || name.is_empty()
                    || name.contains(['\t', '\n'])
                {
                    problems.push(problem(
                        file,
                        line,
                        format!("`{id}` isn’t a name of a `{kind}`"),
                    ));
                } else {
                    names.same.push_str(&format!("{kind}\t{id}\t{name}\n"));
                }
            }
        }
        names
    }
}

fn folders(root: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(root).into_iter().flatten().flatten();
    let mut folders: Vec<PathBuf> = entries
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    folders
}

fn json(file: &Path, problems: &mut Vec<Problem>) -> Option<(String, Value)> {
    let text = read(file, problems)?;
    match serde_json::from_str(&text) {
        Ok(json) => Some((text, json)),
        Err(error) => {
            problems.push(problem(
                file,
                error.line(),
                format!("this isn’t JSON: {error}"),
            ));
            None
        }
    }
}

fn read(file: &Path, problems: &mut Vec<Problem>) -> Option<String> {
    fs::read_to_string(file)
        .map_err(|error| problems.push(problem(file, 0, format!("can’t be read: {error}"))))
        .ok()
}

fn line_of(text: &str, member: &str) -> usize {
    let at = text.find(&format!("\"{member}\":")).unwrap_or_default();
    1 + text.bytes().take(at).filter(|byte| *byte == b'\n').count()
}

fn problem(file: &Path, line: usize, says: String) -> Problem {
    Problem {
        at: Place {
            file: file.to_owned(),
            line,
        },
        says,
    }
}
