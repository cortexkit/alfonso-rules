//! Writes a Rust function for each sentence of a folder without a list.

use std::{collections::BTreeMap, fmt::Write as _};

use sentences::{Kind, Wanted};

use crate::{Folder, Listed, Problem, choices::Choices, files::File};

/// The words that Rust keeps for itself, and `language`, which every function takes first.
const TAKEN: [&str; 53] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "language", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv",
    "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield", "union",
];

/// The functions of one folder.
pub(crate) struct Module {
    name: String,
    functions: Vec<Function>,
}

struct Function {
    id: String,
    values: Vec<Wanted<String>>,
    /// Whether it has a short form or a help, so that the function gives them, too.
    has_parts: bool,
    english: String,
}

impl Module {
    pub(crate) fn new(
        folder: &Folder,
        english: &File,
        listed: &[Listed],
        problems: &mut Vec<Problem>,
    ) -> Self {
        let mut functions: Vec<Function> = Vec::new();
        for one in listed {
            let mut report = |says: String| {
                problems.push(Problem {
                    at: one.at.clone(),
                    says,
                });
            };
            for name in one.values.iter().map(|value| &value.name).chain([&one.id]) {
                if !can_be_rust(name) {
                    report(format!(
                        "`{name}` becomes a name in Rust: small letters, digits, `-` and `_`, and no word that Rust uses itself"
                    ));
                }
            }
            if functions
                .iter()
                .any(|before| snake(&before.id) == snake(&one.id))
            {
                report(format!(
                    "another sentence is called `{}` in Rust, too",
                    snake(&one.id)
                ));
            }
            let message = english.message(&one.id);
            functions.push(Function {
                id: one.id.clone(),
                values: one.values.clone(),
                has_parts: message.is_some_and(|message| !message.attributes.is_empty()),
                english: message
                    .map(|message| english.written(message))
                    .unwrap_or_default(),
            });
        }
        if !can_be_rust(&folder.name) {
            problems.push(Problem {
                at: english.place(""),
                says: format!(
                    "the folder `{}` can’t be the name of a module in Rust",
                    folder.name
                ),
            });
        }
        Self {
            name: folder.name.clone(),
            functions,
        }
    }
}

pub(crate) fn write(
    modules: &[Module],
    choices: &Choices,
    places: &BTreeMap<&str, usize>,
) -> String {
    let mut out = String::new();
    for (name, options) in choices {
        write_choice(
            &mut out,
            &camel(name),
            options,
            &format!("The words that a sentence can choose by for `{name}`."),
        );
    }
    for module in modules {
        // Writing into a String can't fail.
        let _ = write!(
            out,
            "/// The sentences of `{}`, each as a function. The arguments come in the order of the alphabet.\n\
             #[allow(clippy::redundant_closure, clippy::too_many_arguments)]\npub mod {} {{\n",
            module.name,
            snake(&module.name)
        );
        for function in &module.functions {
            let key = format!("{}/{}", module.name, function.id);
            if let Some(place) = places.get(key.as_str()) {
                write_function(&mut out, function, choices, *place);
            }
        }
        out.push_str("}\n");
    }
    out
}

fn write_function(out: &mut String, function: &Function, choices: &Choices, place: usize) {
    let name = snake(&function.id);
    let mut arguments = String::new();
    let mut fillings = String::new();
    // By the alphabet, and not as the English has them: turning a sentence around must not swap two names in the app.
    // The values come from a map, so they already are in this order.
    for value in &function.values {
        let argument = snake(&value.name);
        let (kind, constructor) = match &value.kind {
            Kind::Count => ("u64".to_owned(), "::sentences::Filling::count"),
            Kind::Time => (
                "::sentences::Millis".to_owned(),
                "::sentences::Filling::time",
            ),
            Kind::Countdown => (
                "::sentences::Millis".to_owned(),
                "::sentences::Filling::countdown",
            ),
            Kind::Place => (
                "::sentences::Where".to_owned(),
                "::sentences::Filling::place",
            ),
            Kind::Choice(_) if choices.contains_key(&value.name) => {
                (format!("super::{}", camel(&value.name)), "")
            }
            Kind::Choice(options) => {
                let kind = format!("{}{}", camel(&function.id), camel(&value.name));
                write_choice(
                    out,
                    &kind,
                    options,
                    &format!("What `{}` chooses by `{}`.", function.id, value.name),
                );
                (kind, "")
            }
            _ => ("::sentences::Filling".to_owned(), ""),
        };
        let filling = |given: &str| match &value.kind {
            Kind::Choice(_) => format!("::sentences::Filling::choice({given}.word())"),
            _ if constructor.is_empty() => given.to_owned(),
            _ => format!("{constructor}({given})"),
        };
        // Writing into a String can't fail.
        let _ = if value.is_optional {
            let filling = match filling("given") {
                same if same == "given" => argument.clone(),
                filling => format!("{argument}.map(|given| {filling})"),
            };
            let _ = write!(fillings, "{filling}, ");
            write!(arguments, ", {argument}: Option<{kind}>")
        } else {
            let _ = write!(fillings, "Some({}), ", filling(&argument));
            write!(arguments, ", {argument}: {kind}")
        };
    }
    let (gives, part) = if function.has_parts {
        ("Said", "")
    } else {
        ("Sentence", ".says")
    };
    let _ = write!(
        out,
        "#[doc = {:?}]\n#[must_use]\npub fn {name}(language: ::sentences::Language{arguments}) -> ::sentences::{gives} {{\n    \
         super::TABLE.say({place}, language, &[{}]){part}\n}}\n",
        format!("```text\n{}\n```", function.english),
        fillings.trim_end_matches(", "),
    );
}

fn write_choice(out: &mut String, kind: &str, options: &[String], doc: &str) {
    let _ = write!(
        out,
        "/// {doc}\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum {kind} {{\n"
    );
    for option in options {
        let _ = writeln!(out, "    /// `{option}`\n    {},", camel(option));
    }
    let _ = write!(
        out,
        "}}\nimpl {kind} {{\n    /// The word as it is written in the files.\n    #[must_use]\n    pub const fn word(self) -> &'static str {{\n        match self {{\n"
    );
    for option in options {
        let _ = writeln!(out, "            Self::{} => {option:?},", camel(option));
    }
    out.push_str("        }\n    }\n}\n");
}

pub(crate) fn can_be_rust(name: &str) -> bool {
    let mut letters = name.bytes();
    letters
        .next()
        .is_some_and(|letter| letter.is_ascii_lowercase())
        && letters.all(|letter| matches!(letter, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
        && !TAKEN.contains(&name)
}

fn snake(name: &str) -> String {
    name.replace('-', "_")
}

pub(crate) fn camel(name: &str) -> String {
    let words = name.split(['-', '_']);
    words
        .flat_map(|word| {
            let (first, rest) = word.split_at(word.len().min(1));
            [first.to_ascii_uppercase(), rest.to_owned()]
        })
        .collect()
}
