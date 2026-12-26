//! Reading the files, and finding the line of what is wrong in them.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use fluent_syntax::{
    ast::{Entry, Message, Term},
    parser::{ErrorKind, parse},
};
use sentences::Language;

use crate::{Place, Problem};

/// A file with words in one language.
pub(crate) struct File {
    path: PathBuf,
    pub(crate) language: Language,
    /// It stays in memory until the build ends, so that everything read from it can point into it.
    source: &'static str,
    pub(crate) messages: Vec<Message<&'static str>>,
    pub(crate) terms: Vec<Term<&'static str>>,
    /// Whether all of it could be read. If not, a sentence that seems to be missing may stand in the rest.
    pub(crate) is_whole: bool,
}

impl File {
    /// The place of a piece of this file's own text.
    pub(crate) fn place(&self, text: &str) -> Place {
        let start = (text.as_ptr() as usize).saturating_sub(self.source.as_ptr() as usize);
        self.place_at(start)
    }

    pub(crate) fn message(&self, id: &str) -> Option<&Message<&'static str>> {
        self.messages.iter().find(|message| message.id.name == id)
    }

    /// A message as it stands in the file, without its comment.
    pub(crate) fn written(&self, message: &Message<&'static str>) -> String {
        let start =
            (message.id.name.as_ptr() as usize).saturating_sub(self.source.as_ptr() as usize);
        let lines = self
            .source
            .get(start..)
            .unwrap_or_default()
            .lines()
            .enumerate();
        // What belongs to a message is indented, except for the end of a choice.
        let own = lines.take_while(|(at, line)| *at == 0 || line.starts_with([' ', '}']));
        let own: Vec<&str> = own.map(|(_, line)| line).collect();
        own.join("\n")
    }

    fn place_at(&self, start: usize) -> Place {
        let before = self.source.bytes().take(start);
        Place {
            file: self.path.clone(),
            line: 1 + before.filter(|byte| *byte == b'\n').count(),
        }
    }

    fn read(path: PathBuf, language: Language, problems: &mut Vec<Problem>) -> Option<Self> {
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) => {
                problems.push(Problem {
                    at: Place {
                        file: path,
                        line: 0,
                    },
                    says: format!("can’t be read: {error}"),
                });
                return None;
            }
        };
        let source: &'static str = Box::leak(source.into_boxed_str());
        let mut file = Self {
            path,
            language,
            source,
            messages: Vec::new(),
            terms: Vec::new(),
            is_whole: true,
        };
        let resource = match parse(source) {
            Ok(resource) => resource,
            Err((resource, errors)) => {
                file.is_whole = false;
                for error in errors {
                    problems.push(Problem {
                        at: file.place_at(error.pos.start),
                        says: match error.kind {
                            ErrorKind::MissingDefaultVariant => {
                                "a choice ends with `*[other]`, for everything that no other branch took"
                                    .to_owned()
                            }
                            kind => format!("this isn’t Fluent: {kind}"),
                        },
                    });
                }
                resource
            }
        };
        for entry in resource.body {
            match entry {
                Entry::Message(message) => file.messages.push(message),
                Entry::Term(term) => file.terms.push(term),
                _ => {}
            }
        }
        file.check_lines(problems);
        file.check_names(problems);
        Some(file)
    }

    fn check_lines(&self, problems: &mut Vec<Problem>) {
        for (at, line) in self.source.lines().enumerate() {
            // Fluent leaves such a space out without a word, although somebody may have wanted it.
            if line.ends_with([' ', '\t']) && !line.trim().is_empty() && !line.starts_with('#') {
                problems.push(Problem {
                    at: Place {
                        file: self.path.clone(),
                        line: at + 1,
                    },
                    says: "a space at the end of the line".to_owned(),
                });
            }
        }
    }

    fn check_names(&self, problems: &mut Vec<Problem>) {
        let messages = self.messages.iter().map(|message| (message.id.name, false));
        let terms = self.terms.iter().map(|term| (term.id.name, true));
        let mut seen = BTreeSet::new();
        for (name, is_term) in messages.chain(terms) {
            if !seen.insert((name, is_term)) {
                problems.push(Problem {
                    at: self.place(name),
                    says: format!("`{name}` is there twice"),
                });
            }
        }
    }
}

/// The files of a folder with sentences.
pub(crate) fn folder(path: &Path, problems: &mut Vec<Problem>) -> BTreeMap<Language, File> {
    let files = read(path, problems);
    for file in files.values() {
        for term in &file.terms {
            problems.push(Problem {
                at: file.place(term.id.name),
                says: format!(
                    "the term `-{}` belongs into the folder with the terms",
                    term.id.name
                ),
            });
        }
    }
    files
}

/// The files of a folder with terms.
pub(crate) fn terms(path: &Path, problems: &mut Vec<Problem>) -> BTreeMap<Language, File> {
    let files = read(path, problems);
    for file in files.values() {
        for message in &file.messages {
            problems.push(Problem {
                at: file.place(message.id.name),
                says: format!("`{0}` isn’t a term: that would be `-{0}`", message.id.name),
            });
        }
    }
    files
}

fn read(path: &Path, problems: &mut Vec<Problem>) -> BTreeMap<Language, File> {
    let mut names: Vec<PathBuf> = match fs::read_dir(path) {
        Ok(entries) => entries.flatten().map(|entry| entry.path()).collect(),
        Err(_) => Vec::new(),
    };
    names.retain(|name| name.extension().is_some_and(|ending| ending == "ftl"));
    names.sort();
    let mut files = BTreeMap::new();
    for name in names {
        let language = Language::ALL
            .into_iter()
            .find(|language| name.file_stem().is_some_and(|stem| stem == language.tag()));
        let Some(language) = language else {
            let tags = Language::ALL.map(Language::tag).join(", ");
            problems.push(Problem {
                at: Place {
                    file: name,
                    line: 0,
                },
                says: format!("no language is called that; there are {tags}"),
            });
            continue;
        };
        if let Some(file) = File::read(name, language, problems) {
            files.insert(language, file);
        }
    }
    files
}
