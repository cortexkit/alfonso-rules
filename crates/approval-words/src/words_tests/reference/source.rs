//! Read source order and branch labels. Only the compiled table supplies the rendered messages.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};

use fluent_syntax::{ast::*, parser};
use sentences::{Language, Plural};

pub(super) fn parse(text: &str) -> Resource<&str> {
    parser::parse(text).expect("the build already checked each Fluent file")
}

pub(super) fn patterns<'a, 's>(
    message: &'a Message<&'s str>,
) -> impl Iterator<Item = &'a Pattern<&'s str>> {
    message
        .value
        .iter()
        .chain(message.attributes.iter().map(|one| &one.value))
}

#[derive(Default)]
pub(super) struct Hints<'s> {
    pub(super) unnamed: BTreeSet<&'s str>,
    exact: BTreeMap<&'s str, BTreeSet<u64>>,
    many: BTreeSet<&'s str>,
}

impl<'s> Hints<'s> {
    pub(super) fn read(&mut self, pattern: &Pattern<&'s str>) {
        for element in &pattern.elements {
            if let PatternElement::Placeable {
                expression: Expression::Select { selector, variants },
            } = element
            {
                let name = variable(selector);
                for variant in variants {
                    match variant.key {
                        VariantKey::NumberLiteral { value } => {
                            self.exact
                                .entry(name)
                                .or_default()
                                .insert(value.parse().unwrap());
                        }
                        VariantKey::Identifier { name: "unnamed" } => {
                            self.unnamed.insert(name);
                        }
                        VariantKey::Identifier { name: "many" } => {
                            self.many.insert(name);
                        }
                        _ => {}
                    }
                    self.read(&variant.value);
                }
            }
        }
    }

    pub(super) fn counts(&self, variable: &str, language: Language) -> Vec<u64> {
        let mut counts = BTreeSet::from([0, 1, 2, 5]);
        if let Some(exact) = self.exact.get(variable) {
            counts.extend(exact);
            // A new exact branch can consume all the usual plural examples. Keep one example of a general plural, too.
            if !counts
                .iter()
                .any(|count| !exact.contains(count) && language.plural(*count) == Plural::Other)
            {
                counts.insert(
                    (3..)
                        .find(|count| {
                            !exact.contains(count) && language.plural(*count) == Plural::Other
                        })
                        .unwrap(),
                );
            }
        }
        if self.many.contains(variable) {
            // Languages with [many] here use it for whole millions. Leave an exact branch its own example.
            let exact = self.exact.get(variable);
            counts.insert(
                (1..)
                    .map(|millions| millions * 1_000_000)
                    .find(|count| exact.is_none_or(|exact| !exact.contains(count)))
                    .unwrap(),
            );
        }
        counts.into_iter().collect()
    }
}

#[derive(Clone, Copy)]
pub(super) enum Pick<'a> {
    Present,
    Unnamed,
    Here,
    Missing,
    Count(u64),
    Word(&'a str),
}

/// A term and the branch of that term used by a rendered message. A plain term uses the empty branch name.
pub(super) type TermUse = (String, String);

#[derive(Default)]
pub(super) struct Used<'s> {
    pub(super) values: BTreeSet<&'s str>,
    pub(super) terms: BTreeSet<TermUse>,
}

impl<'s> Used<'s> {
    /// Walks the selected source branch to label the reference line and identify terms it already shows.
    /// Does not assemble wording: the production table does that even when the source has another representation.
    pub(super) fn read(
        &mut self,
        pattern: &Pattern<&'s str>,
        language: Language,
        picks: &BTreeMap<&str, Pick<'_>>,
    ) {
        for element in &pattern.elements {
            let PatternElement::Placeable { expression } = element else {
                continue;
            };
            match expression {
                Expression::Select { selector, variants } => {
                    let name = variable(selector);
                    self.values.insert(name);
                    let branch = selected(variants, picks[name], language);
                    self.read(&branch.value, language, picks);
                }
                Expression::Inline(InlineExpression::VariableReference { id }) => {
                    self.values.insert(id.name);
                }
                Expression::Inline(InlineExpression::FunctionReference { id, arguments }) => {
                    let name = variable(&arguments.positional[0]);
                    self.values.insert(name);
                    if id.name == "WORDS"
                        && let InlineExpression::TermReference { id, .. } = &arguments.positional[1]
                        && let Pick::Word(word) = picks[name]
                    {
                        self.terms.insert((id.name.to_owned(), word.to_owned()));
                    }
                }
                Expression::Inline(InlineExpression::TermReference { id, arguments, .. }) => {
                    let form = arguments
                        .as_ref()
                        .and_then(|arguments| arguments.named.first())
                        .and_then(|arg| match arg.value {
                            InlineExpression::StringLiteral { value } => Some(value),
                            _ => None,
                        })
                        .unwrap_or_default();
                    self.terms.insert((id.name.to_owned(), form.to_owned()));
                }
                Expression::Inline(_) => {}
            }
        }
    }
}

fn variable<'s>(selector: &InlineExpression<&'s str>) -> &'s str {
    match selector {
        InlineExpression::VariableReference { id } => id.name,
        InlineExpression::FunctionReference { arguments, .. } => variable(&arguments.positional[0]),
        _ => panic!("expected a variable, got {selector:?}"),
    }
}

fn selected<'a, 's>(
    variants: &'a [Variant<&'s str>],
    pick: Pick<'_>,
    language: Language,
) -> &'a Variant<&'s str> {
    variants
        .iter()
        .filter_map(|variant| {
            let priority = match (&variant.key, pick) {
                (VariantKey::NumberLiteral { value }, Pick::Count(count))
                    if value.parse() == Ok(count) =>
                {
                    0
                }
                (VariantKey::Identifier { name }, Pick::Word(word)) if *name == word => 0,
                (VariantKey::Identifier { name: "unnamed" }, Pick::Unnamed)
                | (VariantKey::Identifier { name: "here" }, Pick::Here)
                | (VariantKey::Identifier { name: "missing" }, Pick::Missing) => 0,
                (VariantKey::Identifier { name: "one" }, Pick::Count(count))
                    if language.plural(count) == Plural::One =>
                {
                    1
                }
                (VariantKey::Identifier { name: "many" }, Pick::Count(count))
                    if language.plural(count) == Plural::Many =>
                {
                    1
                }
                _ if variant.default => 2,
                _ => return None,
            };
            Some((priority, variant))
        })
        .min_by_key(|(priority, _)| *priority)
        .unwrap()
        .1
}

pub(super) fn unused_terms<'a>(
    out: &mut String,
    entries: impl Iterator<Item = Entry<&'a str>>,
    seen: &BTreeSet<TermUse>,
) {
    let mut wrote_heading = false;
    let mut line = |term: &str, variant: &str, body: &Pattern<&str>| {
        if seen.contains(&(term.to_owned(), variant.to_owned())) {
            return;
        }
        if !wrote_heading {
            out.push_str("\nTerms not reached by a message\n");
            wrote_heading = true;
        }
        let words = body
            .elements
            .iter()
            .filter_map(|element| match element {
                PatternElement::TextElement { value } => Some(*value),
                _ => None,
            })
            .collect::<String>();
        if variant.is_empty() {
            writeln!(out, "  -{term} → {words}").unwrap();
        } else {
            writeln!(out, "  -{term}[{variant}] → {words}").unwrap();
        }
    };
    for item in entries {
        let Entry::Term(term) = item else { continue };
        match term.value.elements.as_slice() {
            [
                PatternElement::Placeable {
                    expression: Expression::Select { variants, .. },
                },
            ] => {
                for branch in variants {
                    let VariantKey::Identifier { name } = branch.key else {
                        continue;
                    };
                    if branch.default && seen.contains(&(term.id.name.to_owned(), String::new())) {
                        continue;
                    }
                    line(term.id.name, name, &branch.value);
                }
            }
            _ => line(term.id.name, "", &term.value),
        }
    }
}
