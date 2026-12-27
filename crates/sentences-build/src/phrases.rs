//! Every form of a phrase must show the facts on which a decision depends.

use fluent_syntax::ast::Message;
use sentences::Kind;

use crate::{
    Derived, Listed, Phrase, Problem,
    compile::{Branch, Compiled, Node},
    files::File,
};

/// How many characters of fixed text a phrase for a window of the system may have. Such a window has little room, and nobody may cut
/// a text that says what a yes allows. The rest is for the values.
const LONGEST_FOR_THE_SYSTEM: usize = 120;

pub(crate) fn listed(phrase: &Phrase, problems: &mut Vec<Problem>) {
    if !matches!(
        phrase.usage.as_str(),
        "title" | "label" | "value" | "button" | "sentence" | "system_reason"
    ) {
        problems.push(Problem { at: phrase.listed.at.clone(), says: format!("a phrase has no use `{}`; use `title`, `label`, `value`, `button`, `sentence` or `system_reason`", phrase.usage) });
    }
    if let Some(at) = &phrase.step {
        problems.push(Problem {
            at: at.clone(),
            says: format!("the phrase `{}` has no step", phrase.listed.id),
        });
    }
}

pub(crate) fn check(
    file: &File,
    message: &Message<&'static str>,
    phrase: &Phrase,
    compiled: &Compiled,
    english: Option<&Compiled>,
    problems: &mut Vec<Problem>,
) {
    let (listed, derived) = (&phrase.listed, phrase.derived.as_slice());
    if phrase.is_system_reason() && compiled.alone.is_none() {
        problems.push(Problem {
            at: file.place(message.id.name),
            says: format!(
                "{}: a phrase with `as: \"system_reason\"` needs `.alone`, a short question that stands without a sentence around it",
                listed.id
            ),
        });
    }
    // The form that stands alone is compared with the one in front of it, which is compared with English.
    for (part, actual, (source, source_is)) in [
        (
            "",
            Some(compiled.says.as_slice()),
            (english.map(|one| one.says.as_slice()), "English"),
        ),
        (
            ".short",
            compiled.short.as_deref(),
            (english.and_then(|one| one.short.as_deref()), "English"),
        ),
        (
            ".alone",
            compiled.alone.as_deref(),
            (Some(compiled.says.as_slice()), "the form before `.alone`"),
        ),
    ] {
        let Some(actual) = actual else { continue };
        let name = part.trim_start_matches('.');
        let at = message
            .attributes
            .iter()
            .find(|one| one.id.name == name)
            .map_or(message.id.name, |one| one.id.name);
        let mut report = |says: String| {
            problems.push(Problem {
                at: file.place(at),
                says: format!("{}{}: {says}", listed.id, part),
            })
        };
        if phrase.is_system_reason() && part != ".short" {
            let length = longest(actual);
            if length > LONGEST_FOR_THE_SYSTEM {
                report(format!(
                    "without its values it has {length} characters, and a window of the system has room for {LONGEST_FOR_THE_SYSTEM}"
                ));
            }
        }
        for (index, want) in listed.values.iter().enumerate() {
            let kind = &want.kind;
            // A value that has to be there is looked for below. One that can be left out must not be left out of only one form, or the
            // same facts could be read in one system's window and not in another's.
            let is_derived = derived.iter().any(|one| one.name == want.name);
            if part == ".alone"
                && (want.is_optional && !is_derived || *kind == Kind::Place)
                && has(actual, listed, derived, index)
                    != has(&compiled.says, listed, derived, index)
            {
                report(format!(
                    "both forms must use the same values, and only one of them has `${}`",
                    want.name
                ));
                continue;
            }
            if is_derived {
                // Without this, a translation could say "this computer" about another one.
                if *kind == Kind::Place
                    && source.is_some_and(|source| selects(source, index))
                    && !selects(actual, index)
                {
                    report(format!("choose by `${}`, as {source_is} does", want.name));
                }
                continue;
            }
            let mut use_of = usage(actual, index, kind);
            for found in derived
                .iter()
                .filter(|one| one.by.as_ref() == Some(&want.name))
            {
                if let Some(at) = listed.values.iter().position(|one| one.name == found.name) {
                    use_of.every |= usage(actual, at, kind).every;
                }
            }
            if !want.is_optional && use_of.every == 0 {
                if *kind == Kind::Count && selects(actual, index) {
                    report(format!(
                        "show `${}` in every form except one for an exact number",
                        want.name
                    ));
                } else {
                    report(format!("every form of a phrase must use `${}`", want.name));
                }
            }
            if *kind == Kind::Time {
                if use_of.some != use_of.every {
                    report(format!(
                        "show the same form of `${}` wherever the time is present",
                        want.name
                    ));
                }
                if let Some(source) = source
                    && usage(source, index, kind).some != use_of.some
                {
                    report(format!(
                        "`${}` must show the same time form as {source_is} (moment, `DAY` or `LEFT`)",
                        want.name
                    ));
                }
            }
        }
    }
}

/// Whether a form shows this value anywhere, or chooses by it if it's a computer. A company counts as its provider.
fn has(nodes: &[Node], listed: &Listed, derived: &[Derived], index: usize) -> bool {
    let Some(want) = listed.values.get(index) else {
        return false;
    };
    if want.kind == Kind::Place {
        return selects(nodes, index);
    }
    let by = |name: &str| {
        (derived.iter()).any(|one| one.name == name && one.by.as_ref() == Some(&want.name))
    };
    listed
        .values
        .iter()
        .enumerate()
        .filter(|(at, one)| *at == index || by(&one.name))
        .any(|(at, one)| usage(nodes, at, &one.kind).some != 0)
}

/// How many characters of its own a text has at most, whichever branches are taken. A value counts nothing, because its length isn't
/// known here, and neither do the words of a set, which are as many as somebody sends.
fn longest(nodes: &[Node]) -> usize {
    nodes
        .iter()
        .map(|node| match node {
            Node::Words(words) => words.chars().count(),
            Node::Value(..) | Node::Choices(..) => 0,
            Node::Choose(_, branches) => branches
                .iter()
                .map(|(_, nodes)| longest(nodes))
                .max()
                .unwrap_or_default(),
        })
        .sum()
}

#[derive(Default)]
struct Used {
    every: u8,
    some: u8,
}

// For one value, joining consecutive pieces combines their facts. At a choice, its facts must
// hold whichever branch is taken. Ignore its own missing branch: there is no value there to show.
fn usage(nodes: &[Node], index: usize, kind: &Kind<String>) -> Used {
    let mut used = Used::default();
    for node in nodes {
        let one = match node {
            Node::Value(which, form) if *which == index => {
                let bit = 1 << form;
                Used {
                    every: bit,
                    some: bit,
                }
            }
            Node::Choices(which, _) if *which == index => Used { every: 1, some: 1 },
            Node::Choose(which, branches) => {
                let mut forms = branches.iter().filter_map(|(branch, nodes)| {
                    if *which == index && *branch == Branch::Missing {
                        return None;
                    }
                    if *which == index
                        && (matches!(
                            (kind, branch),
                            (Kind::Count, Branch::Exact(_)) | (Kind::Choice(_), Branch::Word(_))
                        ))
                    {
                        return Some(Used { every: 1, some: 1 });
                    }
                    Some(usage(nodes, index, kind))
                });
                forms
                    .next()
                    .map(|first| {
                        forms.fold(first, |a, b| Used {
                            every: a.every & b.every,
                            some: a.some | b.some,
                        })
                    })
                    .unwrap_or_default()
            }
            _ => Used::default(),
        };
        used.every |= one.every;
        used.some |= one.some;
    }
    used
}

fn selects(nodes: &[Node], index: usize) -> bool {
    nodes.iter().any(|node| match node {
        Node::Choose(which, branches) => {
            *which == index || branches.iter().any(|(_, nodes)| selects(nodes, index))
        }
        _ => false,
    })
}
