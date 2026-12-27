//! What the English file says about its own values, for folders without a list.

use std::collections::BTreeMap;

use fluent_syntax::ast::{
    Expression, InlineExpression, Message, Pattern, PatternElement, VariantKey,
};
use sentences::{Kind, Wanted};

use crate::{Listed, Problem, choices::Choices, files::File};

/// The plural words of all languages. A word that English doesn't have is refused later, with a better message.
const PLURALS: [&str; 5] = ["zero", "one", "two", "few", "many"];

#[derive(Default)]
struct Found {
    is_count: bool,
    is_time: bool,
    is_countdown: bool,
    options: Vec<String>,
    is_optional: bool,
    is_place: bool,
    first: &'static str,
}

pub(crate) fn listed(
    english: &File,
    choices: &Choices,
    problems: &mut Vec<Problem>,
) -> Vec<Listed> {
    english
        .messages
        .iter()
        .map(|message| Listed {
            id: message.id.name.to_owned(),
            values: values(english, message, choices, problems),
            note: 0,
            is_retired: false,
            at: english.place(message.id.name),
        })
        .collect()
}

fn values(
    file: &File,
    message: &Message<&'static str>,
    choices: &Choices,
    problems: &mut Vec<Problem>,
) -> Vec<Wanted<String>> {
    let mut found = BTreeMap::new();
    let attributes = message.attributes.iter().map(|attribute| &attribute.value);
    for pattern in message.value.iter().chain(attributes) {
        look(pattern, choices, &mut found);
    }
    found
        .into_iter()
        .map(|(name, mut found)| {
            let shared = choices.get(name);
            let ways = [
                found.is_count,
                found.is_time,
                found.is_countdown,
                found.is_place,
                shared.is_some() || !found.options.is_empty(),
            ];
            if ways.into_iter().filter(|way| *way).count() > 1 {
                problems.push(Problem {
                    at: file.place(found.first),
                    says: format!(
                        "`${name}` is two things: a number, a time, a computer or a word (a countdown is not a time)"
                    ),
                });
            }
            let kind = if let Some(options) = shared {
                Kind::Choice(options.clone())
            } else if found.is_count {
                Kind::Count
            } else if found.is_time {
                Kind::Time
            } else if found.is_countdown {
                Kind::Countdown
            } else if found.is_place {
                Kind::Place
            } else if found.options.is_empty() {
                Kind::Any
            } else {
                found.options.push("other".to_owned());
                Kind::Choice(found.options)
            };
            Wanted {
                name: name.to_owned(),
                kind,
                is_optional: found.is_optional,
            }
        })
        .collect()
}

fn look(
    pattern: &Pattern<&'static str>,
    choices: &Choices,
    all: &mut BTreeMap<&'static str, Found>,
) {
    for element in &pattern.elements {
        let PatternElement::Placeable { expression } = element else {
            continue;
        };
        match expression {
            Expression::Inline(expression) => {
                mention(expression, all);
            }
            Expression::Select { selector, variants } => {
                if let Some(found) = mention(selector, all) {
                    for variant in variants {
                        match variant.key {
                            VariantKey::NumberLiteral { .. } => found.is_count = true,
                            VariantKey::Identifier { name: "missing" } => found.is_optional = true,
                            VariantKey::Identifier { name: "here" } => found.is_place = true,
                            VariantKey::Identifier {
                                name: "other" | "unnamed",
                            } => {}
                            VariantKey::Identifier { name }
                                if PLURALS.contains(&name)
                                    && !choices.contains_key(found.first) =>
                            {
                                found.is_count = true;
                            }
                            VariantKey::Identifier { name } => {
                                if !found.options.iter().any(|option| option == name) {
                                    found.options.push(name.to_owned());
                                }
                            }
                        }
                    }
                }
                for variant in variants {
                    look(&variant.value, choices, all);
                }
            }
        }
    }
}

fn mention<'f>(
    expression: &InlineExpression<&'static str>,
    all: &'f mut BTreeMap<&'static str, Found>,
) -> Option<&'f mut Found> {
    let (name, function) = match expression {
        InlineExpression::VariableReference { id } => (id.name, ""),
        InlineExpression::FunctionReference { id, arguments } => {
            match arguments.positional.as_slice() {
                [InlineExpression::VariableReference { id: value }] => (value.name, id.name),
                [
                    InlineExpression::VariableReference { id: value },
                    InlineExpression::TermReference { .. },
                ] if id.name == "WORDS" => (value.name, id.name),
                _ => return None,
            }
        }
        _ => return None,
    };
    let found = all.entry(name).or_insert_with(|| Found {
        first: name,
        ..Found::default()
    });
    match function {
        "NUMBER" => found.is_count = true,
        "DAY" | "LEFT" => found.is_time = true,
        "COUNTDOWN" => found.is_countdown = true,
        _ => {}
    }
    Some(found)
}
