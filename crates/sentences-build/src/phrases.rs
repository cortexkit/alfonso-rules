//! Every form of a phrase must show the facts on which a decision depends.

use fluent_syntax::ast::Message;
use sentences::Kind;

use crate::{
    Derived, Listed, Phrase, Problem,
    compile::{Branch, Compiled, Node},
    files::File,
};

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
    (listed, derived): (&Listed, &[Derived]),
    compiled: &Compiled,
    english: Option<&Compiled>,
    problems: &mut Vec<Problem>,
) {
    for (part, actual, source) in [
        (
            "",
            Some(compiled.says.as_slice()),
            english.map(|one| one.says.as_slice()),
        ),
        (
            ".short",
            compiled.short.as_deref(),
            english.and_then(|one| one.short.as_deref()),
        ),
    ] {
        let Some(actual) = actual else { continue };
        let at = if part == ".short" {
            message
                .attributes
                .iter()
                .find(|one| one.id.name == "short")
                .map_or(message.id.name, |one| one.id.name)
        } else {
            message.id.name
        };
        let mut report = |says: String| {
            problems.push(Problem {
                at: file.place(at),
                says: format!("{}{}: {says}", listed.id, part),
            })
        };
        for (index, want) in listed.values.iter().enumerate() {
            let kind = &want.kind;
            if derived.iter().any(|one| one.name == want.name) {
                // Without this, a translation could say "this computer" about another one.
                if *kind == Kind::Place
                    && source.is_some_and(|source| selects(source, index))
                    && !selects(actual, index)
                {
                    report(format!("choose by `${}`, as English does", want.name));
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
                        "`${}` must show the same time form as English (moment, `DAY` or `LEFT`)",
                        want.name
                    ));
                }
            }
        }
    }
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
