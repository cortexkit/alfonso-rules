//! The words that all sentences share. They're put into the sentences while the table is made, so the app knows no terms.

use std::{collections::BTreeMap, path::PathBuf};

use fluent_syntax::ast::{
    Expression, InlineExpression, NamedArgument, Pattern, PatternElement, VariantKey,
};
use sentences::Language;

use crate::{Problem, compile::Node, files, files::File, marks};

pub(crate) struct Terms {
    known: BTreeMap<(Language, String), Vec<Part>>,
}

enum Part {
    Text(String),
    /// Forms of a word, such as its cases. The sentence names one, or gets the one with the star.
    Forms {
        by: String,
        usual: String,
        forms: BTreeMap<String, Vec<Part>>,
    },
}

impl Terms {
    pub(crate) fn words(
        &self,
        language: Language,
        id: &str,
        options: &[String],
    ) -> Result<Vec<String>, String> {
        let Some([Part::Forms { by, usual, forms }]) = self
            .known
            .get(&(language, id.to_owned()))
            .map(Vec::as_slice)
        else {
            return Err(format!(
                "`-{id}` in {}.ftl must have one choice by `$word`",
                language.tag()
            ));
        };
        if by != "word" || !options.contains(usual) {
            return Err(format!(
                "`-{id}` must choose by `$word` and mark one of its words with `*`"
            ));
        }
        if let Some(extra) = forms.keys().find(|word| !options.contains(word)) {
            return Err(format!(
                "`-{id}` has `[{extra}]`, which is not a word of this set"
            ));
        }
        options
            .iter()
            .map(|word| {
                let parts = forms
                    .get(word)
                    .ok_or_else(|| format!("`-{id}` needs `[{word}]`"))?;
                if parts.is_empty() || !parts.iter().all(|part| matches!(part, Part::Text(_))) {
                    return Err(format!(
                        "`[{word}]` of `-{id}` must be words without a choice"
                    ));
                }
                let mut out = String::new();
                choose(parts, id, &BTreeMap::new(), &mut Vec::new(), &mut out)?;
                Ok(out)
            })
            .collect()
    }

    pub(crate) fn read(folders: &[PathBuf], problems: &mut Vec<Problem>) -> Self {
        let mut known = BTreeMap::new();
        for folder in folders {
            for file in files::terms(folder, problems).values() {
                for term in &file.terms {
                    if let Some(attribute) = term.attributes.first() {
                        problems.push(Problem {
                            at: file.place(attribute.id.name),
                            says: "a term has forms and no attributes".to_owned(),
                        });
                    }
                    let parts = parts(file, term.id.name, &term.value, problems);
                    let key = (file.language, term.id.name.to_owned());
                    if known.insert(key, parts).is_some() {
                        problems.push(Problem {
                            at: file.place(term.id.name),
                            says: format!("another folder has the term `-{}`, too", term.id.name),
                        });
                    }
                }
            }
        }
        Self { known }
    }

    /// The words of a term, in the form that these arguments name. The error is the message for whoever wrote the reference.
    pub(crate) fn text(
        &self,
        language: Language,
        id: &str,
        arguments: &[NamedArgument<&'static str>],
    ) -> Result<String, String> {
        let parts = self
            .known
            .get(&(language, id.to_owned()))
            .ok_or_else(|| format!("there is no term `-{id}` in {}.ftl", language.tag()))?;
        let mut wanted = BTreeMap::new();
        for argument in arguments {
            let InlineExpression::StringLiteral { value } = argument.value else {
                return Err(format!(
                    "`{}` names a form, in quotation marks",
                    argument.name.name
                ));
            };
            wanted.insert(argument.name.name, value);
        }
        let mut used = Vec::new();
        let mut text = String::new();
        choose(parts, id, &wanted, &mut used, &mut text)?;
        match wanted.keys().find(|name| !used.contains(name)) {
            Some(name) => Err(format!("the term `-{id}` has no forms by `{name}`")),
            None => Ok(text),
        }
    }
}

fn choose<'w>(
    parts: &[Part],
    id: &str,
    wanted: &BTreeMap<&'w str, &str>,
    used: &mut Vec<&'w str>,
    out: &mut String,
) -> Result<(), String> {
    for part in parts {
        match part {
            Part::Text(text) => out.push_str(text),
            Part::Forms { by, usual, forms } => {
                let form = match wanted.get_key_value(by.as_str()) {
                    Some((name, form)) => {
                        used.push(name);
                        form
                    }
                    None => usual.as_str(),
                };
                let parts = forms
                    .get(form)
                    .ok_or_else(|| format!("the term `-{id}` has no form `{form}`"))?;
                choose(parts, id, wanted, used, out)?;
            }
        }
    }
    Ok(())
}

fn parts(
    file: &File,
    id: &'static str,
    pattern: &Pattern<&'static str>,
    problems: &mut Vec<Problem>,
) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut nodes = Vec::new();
    for element in &pattern.elements {
        match element {
            PatternElement::TextElement { value } => {
                parts.push(Part::Text((*value).to_owned()));
                nodes.push(Node::Words((*value).to_owned()));
            }
            PatternElement::Placeable {
                expression:
                    Expression::Select {
                        selector: InlineExpression::VariableReference { id: by },
                        variants,
                    },
            } => {
                let mut usual = String::new();
                let mut forms = BTreeMap::new();
                for variant in variants {
                    let (VariantKey::Identifier { name }
                    | VariantKey::NumberLiteral { value: name }) = &variant.key;
                    if variant.default {
                        usual = (*name).to_owned();
                    }
                    if forms
                        .insert(
                            (*name).to_owned(),
                            self::parts(file, id, &variant.value, problems),
                        )
                        .is_some()
                        && by.name == "word"
                    {
                        problems.push(Problem {
                            at: file.place(name),
                            says: format!("`[{name}]` is there twice"),
                        });
                    }
                }
                parts.push(Part::Forms {
                    by: by.name.to_owned(),
                    usual,
                    forms,
                });
                nodes.push(Node::Choose(0, Vec::new()));
            }
            PatternElement::Placeable { .. } => problems.push(Problem {
                at: file.place(id),
                says: format!("the term `-{id}` has only words and their forms"),
            }),
        }
    }
    for says in marks::check(file.language, &nodes, &[]) {
        problems.push(Problem {
            at: file.place(id),
            says,
        });
    }
    parts
}
