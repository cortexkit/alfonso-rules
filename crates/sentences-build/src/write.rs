//! Writes the numbers of the table, as `sentences::layout` says.

use std::collections::BTreeMap;

use sentences::{Kind, Language, Of, layout};

use crate::{
    Entry,
    compile::{Branch, Node},
};

/// The text, the places of the entries, and the numbers.
pub(crate) fn table(entries: &BTreeMap<String, Entry>) -> (String, Vec<u32>, Vec<u32>) {
    let mut writer = Writer::default();
    // Entries come sorted by their keys, and the app looks for a key by halves.
    let index = entries
        .iter()
        .map(|(key, entry)| writer.entry(key, entry))
        .collect();
    (writer.text, index, writer.code)
}

#[derive(Default)]
struct Writer {
    text: String,
    code: Vec<u32>,
    places: BTreeMap<String, u32>,
}

impl Writer {
    fn entry(&mut self, key: &str, entry: &Entry) -> u32 {
        let at = number(self.code.len());
        let start = self.words(key);
        let count = number(entry.values.len());
        self.code
            .extend([start, number(key.len()), entry.note, count]);
        for text in [&entry.command, &entry.link] {
            let text = text.as_deref().unwrap_or_default();
            let start = self.words(text);
            self.code.extend([start, number(text.len())]);
        }
        let languages = self.code.len();
        self.code.extend(Language::ALL.map(|_| 0));
        for value in &entry.values {
            let of = match &value.kind {
                Kind::Thing(of) => Of::ALL.iter().position(|one| one == of).unwrap_or_default(),
                _ => 0,
            };
            let optional = if value.is_optional {
                layout::OPTIONAL
            } else {
                0
            };
            let start = self.words(&value.name);
            self.code.push(start);
            self.code.push(
                number(value.name.len()) | value.kind.number() << 16 | number(of) << 24 | optional,
            );
            if let Kind::Choice(options) | Kind::Choices(options) = &value.kind {
                self.code.push(number(options.len()));
                for option in options {
                    let start = self.words(option);
                    self.code.extend([start, number(option.len())]);
                }
            }
        }
        for (column, language) in Language::ALL.iter().enumerate() {
            let Some(message) = entry.messages.get(language) else {
                continue;
            };
            self.code[languages + column] = number(self.code.len());
            for part in [
                Some(&message.says),
                message.short.as_ref(),
                message.help.as_ref(),
                message.alone.as_ref(),
            ] {
                let pattern = part.map(|nodes| self.pattern(nodes)).unwrap_or_default();
                self.code.push(number(pattern.len()));
                self.code.extend(pattern);
            }
        }
        at
    }

    fn pattern(&mut self, nodes: &[Node]) -> Vec<u32> {
        let mut out = Vec::new();
        for node in nodes {
            match node {
                Node::Words(words) => {
                    let start = self.words(words);
                    out.extend([layout::WORDS << layout::STEP | number(words.len()), start]);
                }
                Node::Choices(which, options) => {
                    out.extend([
                        layout::CHOICES << layout::STEP | number(*which),
                        number(options.len()),
                    ]);
                    for option in options {
                        out.extend([self.words(option), number(option.len())]);
                    }
                }
                Node::Value(which, form) => {
                    out.push(layout::VALUE << layout::STEP | form << layout::FORM | number(*which))
                }
                Node::Choose(which, branches) => {
                    out.push(
                        layout::CHOOSE << layout::STEP
                            | number(branches.len()) << layout::BRANCHES
                            | number(*which),
                    );
                    for (branch, nodes) in branches {
                        self.branch(branch, nodes, &mut out);
                    }
                }
            }
        }
        out
    }

    fn branch(&mut self, branch: &Branch, nodes: &[Node], out: &mut Vec<u32>) {
        let (kind, more) = match branch {
            Branch::Exact(count) => (layout::EXACT, vec![*count]),
            Branch::Plural("one") => (layout::ONE, Vec::new()),
            Branch::Plural(_) => (layout::MANY, Vec::new()),
            Branch::Word(word) => (layout::WORD, vec![self.words(word), number(word.len())]),
            Branch::Missing => (layout::MISSING, Vec::new()),
            Branch::Unnamed => (layout::UNNAMED, Vec::new()),
            Branch::Here => (layout::HERE, Vec::new()),
            Branch::Other => (layout::OTHER, Vec::new()),
        };
        let pattern = self.pattern(nodes);
        out.push(kind << layout::STEP | number(pattern.len()));
        out.extend(more);
        out.extend(pattern);
    }

    /// Where these words begin. The same words stand in the text once.
    fn words(&mut self, words: &str) -> u32 {
        if let Some(start) = self.places.get(words) {
            return *start;
        }
        let start = number(self.text.len());
        self.text.push_str(words);
        self.places.insert(words.to_owned(), start);
        start
    }
}

/// This crate runs only while something is built, where stopping is right.
fn number(size: usize) -> u32 {
    u32::try_from(size).expect("a table of words is smaller than four gigabytes")
}
