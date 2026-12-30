use sentences::{Filling, Of, outside_up_to};

use crate::{By, Language, Line, Sentence, words::catalog as w};

pub(crate) trait FillSentence {
    fn fill(self) -> Filling;
}

impl FillSentence for Sentence {
    fn fill(self) -> Filling {
        Filling::words(self)
    }
}

pub(crate) fn alone(lang: Language, value: &Filling) -> Sentence {
    Sentence {
        language: lang,
        pieces: value.pieces().to_vec(),
    }
}

pub(crate) fn beside(
    lang: Language,
    parts: impl IntoIterator<Item = Sentence>,
) -> Option<Sentence> {
    parts
        .into_iter()
        .reduce(|left, right| w::beside(lang, left.fill(), right.fill()))
}

/// The whole of a text from outside, however long it is.
pub(crate) fn own(text: &str) -> Option<Line> {
    outside_up_to(text, usize::MAX).map(Line::Own)
}

pub(crate) fn own_or(text: Option<&str>, neutral: impl FnOnce() -> Sentence) -> Line {
    text.and_then(own).unwrap_or_else(|| Line::Ours(neutral()))
}

/// Nobody knows its name. Each sentence with a computer has a form of its own for it.
pub(crate) fn computer(name: &str, mark: Option<&str>, id: Option<&str>) -> Filling {
    Filling::name_with_mark(name, mark.unwrap_or_default(), Of::Computer, id)
        .unwrap_or_else(|| Filling::unnamed("", ""))
}

/// A name that stands in for one that can't be shown. It can't be mistaken for a word.
fn dots() -> Filling {
    Filling::name("…", Of::Other, None).unwrap_or_else(|| Filling::unnamed("…", "…"))
}

pub(crate) fn version(text: &str) -> Filling {
    Filling::name(text, Of::Address, None).unwrap_or_else(dots)
}

/// Something with a space can be a sentence, and a letter of another alphabet can look like something else.
fn is_plain(text: &str) -> bool {
    text.bytes().any(|b| b.is_ascii_alphanumeric())
        && (text.bytes()).all(|b| b.is_ascii_alphanumeric() || b"._:/@~#-".contains(&b))
}

/// An id, an address or a path that a package brings along. A plain one stands in the sentence as it is, and any other one between
/// quotation marks, so that no package can write a sentence of the app with it.
pub(crate) fn exact(lang: Language, text: &str) -> Filling {
    is_plain(text)
        .then(|| Filling::name(text, Of::Address, None))
        .flatten()
        .unwrap_or_else(|| w::quoted(lang, marked(lang, text)).fill())
}

/// Whether [`exact`] shows all of it, letter for letter.
pub(crate) fn is_whole(text: &str) -> bool {
    outside_up_to(
        text,
        if is_plain(text) {
            4096
        } else {
            sentences::LONGEST
        },
    )
    .as_deref()
        == Some(text)
}

/// Words from outside for a sentence that has the marks already.
pub(crate) fn marked(lang: Language, text: &str) -> Filling {
    Filling::quote(lang, text, None).unwrap_or_else(dots)
}

/// A part of CortexKit by its id, or by the name that the computer has given it. An id is never a name.
pub(crate) fn service(lang: Language, id: &str, name: Option<&str>) -> Option<Filling> {
    // Computers call this one by two ids.
    let id = if id == "automations" { "basal" } else { id };
    let known = cause_words::known_name(Of::Module, id, lang);
    let name = known.as_deref().or(name.filter(|name| *name != id))?;
    Filling::name(name, Of::Module, Some(id))
}

/// What something waits for. All those without a name are one word at its end.
pub(crate) fn services<'a>(
    lang: Language,
    modules: impl IntoIterator<Item = (&'a str, Option<&'a str>)>,
) -> Option<Filling> {
    let mut names: Vec<Filling> = Vec::new();
    let mut has_others = false;
    for (id, name) in modules {
        match service(lang, id, name) {
            Some(name) if !names.contains(&name) => names.push(name),
            Some(_) => {}
            None => has_others = true,
        }
    }
    if has_others {
        names.push(w::cat_another_service(lang).fill());
    }
    Filling::named_list(lang, names, 0)
}

pub(crate) fn cortexkit(lang: Language) -> By {
    let name = Filling::name("CortexKit", Of::Module, None).unwrap_or_else(dots);
    By {
        name: Line::Ours(alone(lang, &name)),
        certified: Some(w::cat_certified(lang)),
    }
}
