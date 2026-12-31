//! Reads the words of an app from Fluent files, checks them, and writes them as Rust.
//!
//! Only a `build.rs` needs this crate, so nothing of it is in an app. What the files may contain is in `docs/words.md` in this
//! repository. A folder has one file for each language, `en.ftl`, `tr.ftl` and so on, and there are two kinds of folders:
//!
//! - [`Schema::Listed`]: a list says which sentences there are and which values each one gets. The app finds a sentence by its key.
//! - [`Schema::FromEnglish`]: the English file says it all, and each sentence becomes a Rust function with typed arguments. A
//!   sentence that is gone, or one that needs another value now, doesn't compile.
//!
//! All folders share the terms: words such as the names of CortexKit's parts, once for each language. [`shared_terms`] are those
//! of this repository, and a crate can add a folder of its own.
//!
//! ```no_run
//! // build.rs
//! use sentences_build::{Folder, Schema, Sources, build, shared_terms};
//!
//! let sources = Sources {
//!     terms: vec![shared_terms()],
//!     folders: vec![Folder { path: "words/quotas".into(), name: "quotas".into(), schema: Schema::FromEnglish }],
//!     names: Vec::new(),
//! };
//! match build(&sources) {
//!     Ok(built) => std::fs::write("somewhere/words.rs", built.source()).unwrap(),
//!     Err(problems) => {
//!         for problem in problems {
//!             eprintln!("{problem}");
//!         }
//!         std::process::exit(1);
//!     }
//! }
//! ```

mod choices;
mod compile;
mod files;
mod functions;
mod infer;
mod marks;
mod phrases;
mod terms;
mod write;

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::{Path, PathBuf},
};

use sentences::{Language, Table, Wanted};

use compile::{Compiled, compile};
use files::File;
use terms::Terms;

/// Everything that goes into one table.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    /// Folders with terms. They're read as one, so no term stands in two of them.
    pub terms: Vec<PathBuf>,
    /// Folders with sentences.
    pub folders: Vec<Folder>,
    /// Terms that the app also finds by a key, such as the name of a part of CortexKit by its id.
    pub names: Vec<Name>,
}

/// A folder with one file for each language.
#[derive(Clone, Debug)]
pub struct Folder {
    /// Where it is.
    pub path: PathBuf,
    /// The first half of its keys: "name/id". For [`Schema::FromEnglish`] it's also the name of the Rust module.
    pub name: String,
    /// Where the types of its values come from.
    pub schema: Schema,
}

/// Where the sentences of a folder and the types of their values come from.
#[derive(Clone, Debug)]
pub enum Schema {
    /// From this list.
    Listed(Vec<Listed>),
    /// From this list, too. Each sentence is the name of something and can have a `.description`, a longer text about it. The table has
    /// that under a key of its own, "name/id.description", because a language can lack it and still say the name.
    Described(Vec<Listed>),
    /// Causes and phrases in the same folder and table, with stricter checks for phrases.
    WithPhrases {
        /// The causes.
        causes: Vec<Listed>,
        /// The phrases.
        phrases: Vec<Phrase>,
    },
    /// From the English file.
    FromEnglish,
}

/// A listed text that never stands beside a recovery step.
#[derive(Clone, Debug)]
pub struct Phrase {
    /// Its entry in the list of texts.
    pub listed: Listed,
    /// Where it stands, such as `title` or `button`.
    pub usage: String,
    /// Where a step was supplied, if any. A step is only allowed on a cause.
    pub step: Option<Place>,
    /// Which of its values nobody sends with it, because the app knows them or finds them by another value.
    pub derived: Vec<Derived>,
}

impl Phrase {
    /// Whether the operating system shows it in a window of its own. Only such a phrase has `.alone`.
    pub(crate) fn is_system_reason(&self) -> bool {
        self.usage == "system_reason"
    }
}

/// A value of a phrase that isn't sent with it. A phrase can leave it out.
#[derive(Clone, Debug)]
pub struct Derived {
    /// Its name.
    pub name: String,
    /// The value that it's found by. A sentence that shows the found one says the other one, too.
    pub by: Option<String>,
}

/// One sentence that has to be there.
#[derive(Clone, Debug)]
pub struct Listed {
    /// Its id in the files.
    pub id: String,
    /// The values that it gets.
    pub values: Vec<Wanted<String>>,
    /// A number that the crate finds again in [`sentences::Entry::note`].
    pub note: u32,
    /// Whether it may be missing in English, too, because nobody sends it any more.
    pub is_retired: bool,
    /// Where the list has it, for the messages.
    pub at: Place,
}

/// A term with a key.
#[derive(Clone, Debug)]
pub struct Name {
    /// The whole key.
    pub key: String,
    /// The term, without its hyphen.
    pub term: String,
    /// Where that is said, for the messages.
    pub at: Place,
}

/// A line of a file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    /// The file.
    pub file: PathBuf,
    /// The line, from 1. It's 0 for the file as a whole.
    pub line: usize,
}

/// Something that stops a build.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    /// Where.
    pub at: Place,
    /// What, and what to write instead.
    pub says: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:", self.at.file.display())?;
        if self.at.line > 0 {
            write!(f, "{}:", self.at.line)?;
        }
        write!(f, " {}", self.says)
    }
}

/// A finished table.
#[derive(Clone, Debug)]
pub struct Built {
    text: String,
    index: Vec<u32>,
    code: Vec<u32>,
    functions: String,
}

impl Built {
    /// The table, for a test that doesn't want to compile anything.
    pub fn table(&self) -> Table<'_> {
        Table::new(&self.text, &self.index, &self.code)
    }

    /// The table as a Rust file: `TABLE`, and a module with functions for each folder of [`Schema::FromEnglish`].
    pub fn source(&self) -> String {
        let numbers = |numbers: &[u32]| {
            let numbers: Vec<String> = numbers.iter().map(u32::to_string).collect();
            numbers.join(",")
        };
        format!(
            "/// All words, in all languages.\n\
             pub static TABLE: ::sentences::Table<'static> = ::sentences::Table::new(\n{:?},\n&[{}],\n&[{}]);\n{}",
            self.text,
            numbers(&self.index),
            numbers(&self.code),
            self.functions,
        )
    }
}

/// The folder with the terms that all apps share.
pub fn shared_terms() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("words/terms")
}

/// Reads and checks everything. If something is wrong, all of it comes back at once, in the order of the files.
///
/// # Errors
///
/// Everything that `docs/words.md` says stops a build.
pub fn build(sources: &Sources) -> Result<Built, Vec<Problem>> {
    let mut problems = Vec::new();
    let terms = Terms::read(&sources.terms, &mut problems);
    let mut entries = BTreeMap::new();
    let mut functions = Vec::new();
    let choices = choices::read(&sources.folders, &mut problems);
    let translated = Language::ALL
        .into_iter()
        .filter(|language| {
            *language != Language::English
                && sources.folders.iter().any(|folder| {
                    matches!(folder.schema, Schema::FromEnglish)
                        && folder
                            .path
                            .join(format!("{}.ftl", language.tag()))
                            .is_file()
                })
        })
        .collect::<Vec<_>>();
    for folder in &sources.folders {
        let strict = matches!(folder.schema, Schema::FromEnglish)
            .then_some((&choices, translated.as_slice()));
        read_folder(
            folder,
            &terms,
            strict,
            &mut entries,
            &mut functions,
            &mut problems,
        );
    }
    for name in &sources.names {
        let mut messages = BTreeMap::new();
        for language in Language::ALL {
            if let Ok(words) = terms.text(language, &name.term, &[]) {
                messages.insert(language, Compiled::words(words));
            }
        }
        if !messages.contains_key(&Language::English) {
            problems.push(Problem {
                at: name.at.clone(),
                says: format!("there is no English term `-{}`", name.term),
            });
        }
        let entry = Entry {
            note: 0,
            values: Vec::new(),
            command: None,
            link: None,
            messages,
        };
        entries.insert(name.key.clone(), entry);
    }
    if !problems.is_empty() {
        problems.sort();
        problems.dedup();
        return Err(problems);
    }
    let places: BTreeMap<&str, usize> = entries
        .keys()
        .enumerate()
        .map(|(place, key)| (key.as_str(), place))
        .collect();
    let functions = functions::write(&functions, &choices, &places);
    let (text, index, code) = write::table(&entries);
    Ok(Built {
        text,
        index,
        code,
        functions,
    })
}

/// What the table has for one key.
struct Entry {
    note: u32,
    values: Vec<Wanted<String>>,
    command: Option<String>,
    link: Option<String>,
    /// Only whole ones: a language that lacks one part of a message isn't here.
    messages: BTreeMap<Language, Compiled>,
}

fn read_folder(
    folder: &Folder,
    terms: &Terms,
    strict: Option<(&choices::Choices, &[Language])>,
    entries: &mut BTreeMap<String, Entry>,
    functions: &mut Vec<functions::Module>,
    problems: &mut Vec<Problem>,
) {
    let choices = strict.map(|(choices, _)| choices);
    let mut files = files::folder(&folder.path, problems);
    let Some(english) = files.remove(&Language::English) else {
        problems.push(Problem {
            at: Place {
                file: folder.path.join("en.ftl"),
                line: 0,
            },
            says: "can’t be read".to_owned(),
        });
        return;
    };
    let mut phrases = BTreeMap::new();
    let listed = match &folder.schema {
        Schema::Listed(listed) | Schema::Described(listed) => listed.clone(),
        Schema::WithPhrases {
            causes,
            phrases: definitions,
        } => {
            let mut listed = causes.clone();
            for phrase in definitions {
                phrases::listed(phrase, problems);
                phrases.insert(phrase.listed.id.clone(), phrase.clone());
                listed.push(phrase.listed.clone());
            }
            listed
        }
        Schema::FromEnglish => {
            let Some(choices) = choices else { return };
            let listed = infer::listed(&english, choices, problems);
            functions.push(functions::Module::new(folder, &english, &listed, problems));
            listed
        }
    };

    let can_describe = matches!(folder.schema, Schema::Described(_));
    let ids: BTreeSet<&str> = listed.iter().map(|one| one.id.as_str()).collect();
    for message in &english.messages {
        if !ids.contains(message.id.name) {
            problems.push(Problem {
                at: english.place(message.id.name),
                says: format!("the list has no `{}`", message.id.name),
            });
        }
    }
    let mut known = BTreeMap::new();
    for one in listed {
        let Some(message) = english.message(&one.id) else {
            if !one.is_retired && english.is_whole {
                problems.push(Problem {
                    at: one.at.clone(),
                    says: format!("`{}` has no English sentence", one.id),
                });
            }
            continue;
        };
        let phrase = phrases.get(&one.id);
        let compiled = compile(
            &english,
            message,
            &one.values,
            terms,
            problems,
            phrase,
            choices,
        );
        if !can_describe {
            no_description(&english, message, problems);
        }
        if let Some(phrase) = phrase {
            phrases::check(&english, message, phrase, &compiled, None, problems);
        }
        known.insert(one.id.clone(), (one, compiled));
    }

    let mut translated: BTreeMap<String, Vec<(Language, Compiled)>> = BTreeMap::new();
    for (language, file) in &files {
        for message in &file.messages {
            let Some((one, english)) = known.get(message.id.name) else {
                problems.push(Problem {
                    at: file.place(message.id.name),
                    says: format!("English has no `{}`", message.id.name),
                });
                continue;
            };
            let phrase = phrases.get(&one.id);
            let compiled = compile(file, message, &one.values, terms, problems, phrase, choices);
            if !can_describe {
                no_description(file, message, problems);
            }
            if let Some(phrase) = phrase {
                phrases::check(file, message, phrase, &compiled, Some(english), problems);
            }
            compare(
                file,
                message.id.name,
                &compiled,
                english,
                &one.values,
                problems,
            );
            if compiled.has_all_parts_of(english) {
                let id = message.id.name.to_owned();
                translated
                    .entry(id)
                    .or_default()
                    .push((*language, compiled));
            }
        }
    }
    if let Some((_, languages)) = strict {
        for language in languages {
            if files.get(language).is_some_and(|file| !file.is_whole) {
                continue;
            }
            let missing: Vec<_> = known
                .keys()
                .filter(|id| {
                    !translated
                        .get(*id)
                        .is_some_and(|forms| forms.iter().any(|(own, _)| own == language))
                })
                .map(String::as_str)
                .collect();
            if !missing.is_empty() {
                problems.push(Problem {
                    at: Place {
                        file: folder.path.join(format!("{}.ftl", language.tag())),
                        line: 1,
                    },
                    says: format!(
                        "a language needs every sentence, with all its parts; missing: {}",
                        missing.join(", ")
                    ),
                });
            }
        }
    }
    for (id, (one, mut english)) in known {
        let command = english.command.take();
        let link = english.link.take();
        let mut messages: BTreeMap<Language, Compiled> = translated
            .remove(&id)
            .unwrap_or_default()
            .into_iter()
            .collect();
        messages.insert(Language::English, english);
        let descriptions: BTreeMap<Language, Compiled> = messages
            .iter_mut()
            .filter_map(|(language, compiled)| {
                let says = compiled.description.take()?;
                let described = Compiled {
                    says,
                    ..Compiled::default()
                };
                Some((*language, described))
            })
            .collect();
        if descriptions.contains_key(&Language::English) {
            let entry = Entry {
                note: one.note,
                values: one.values.clone(),
                command: None,
                link: None,
                messages: descriptions,
            };
            entries.insert(format!("{}/{id}.description", folder.name), entry);
        }
        let entry = Entry {
            note: one.note,
            values: one.values,
            command,
            link,
            messages,
        };
        entries.insert(format!("{}/{id}", folder.name), entry);
    }
}

/// In a folder whose sentences aren't names, no app would ever show a description.
fn no_description(
    file: &File,
    message: &fluent_syntax::ast::Message<&'static str>,
    problems: &mut Vec<Problem>,
) {
    let mut names = message.attributes.iter().map(|one| one.id.name);
    if let Some(name) = names.find(|name| *name == "description") {
        problems.push(Problem {
            at: file.place(name),
            says: "only the name of a setting has `.description`".to_owned(),
        });
    }
}

/// A translation says what the English says: it can leave a value out, but it has nothing that English doesn't have.
fn compare(
    file: &File,
    id: &str,
    translation: &Compiled,
    english: &Compiled,
    values: &[Wanted<String>],
    problems: &mut Vec<Problem>,
) {
    let mut report = |at: &str, says: String| {
        problems.push(Problem {
            at: file.place(at),
            says,
        });
    };
    for (which, at) in &translation.uses {
        if !english.uses.contains_key(which)
            && let Some(value) = values.get(*which)
        {
            report(
                at,
                format!("the English sentence doesn’t have `${}`", value.name),
            );
        }
    }
    for (name, part, in_english) in [
        ("short", &translation.short, &english.short),
        ("help", &translation.help, &english.help),
        (
            "description",
            &translation.description,
            &english.description,
        ),
    ] {
        if part.is_some() && in_english.is_none() {
            report(id, format!("the English `{id}` has no `.{name}`"));
        }
    }
}
