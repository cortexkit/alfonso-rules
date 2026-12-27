//! Fillings from card facts. The shared `sentences` crate cleans the words from outside.

use sentences::{Language, Of, Piece, Sentence};

use crate::w;

pub(crate) use sentences::Filling;

pub(crate) trait FillSentence {
    fn fill(self) -> Filling;
}

impl FillSentence for Sentence {
    fn fill(self) -> Filling {
        Filling::words(self)
    }
}

pub(crate) fn render(language: Language, make: fn(Language) -> Sentence) -> Sentence {
    make(language)
}

pub(crate) fn render1(
    language: Language,
    make: fn(Language, Filling) -> Sentence,
    value: Filling,
) -> Sentence {
    make(language, value)
}

pub(crate) fn name(text: Option<&str>, of: Of, id: Option<&str>) -> Option<Filling> {
    Filling::name(text?, of, id)
}

pub(crate) fn quoted(language: Language, text: Option<&str>) -> Option<Filling> {
    Filling::quote(language, text?, None)
}

pub(crate) fn marked(language: Language, text: Option<&str>) -> Filling {
    quoted(language, text).unwrap_or_else(|| quote_placeholder(language))
}

fn quote_placeholder(language: Language) -> Filling {
    // An ellipsis is just a mark for something missing. It is safe inside any language's quotation marks.
    Filling::words(Sentence {
        language,
        pieces: vec![Piece::Quote {
            text: "…".to_owned(),
            from: None,
        }],
    })
}

pub(crate) fn address(text: &str) -> Option<Filling> {
    (text.bytes().any(|b| b.is_ascii_alphanumeric())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:/-".contains(&b)))
    .then(|| Filling::name(text, Of::Address, None))
    .flatten()
}

pub(crate) fn plain_address_or_marked(language: Language, text: &str) -> Filling {
    address(text)
        .unwrap_or_else(|| w::approval::quoted(language, marked(language, Some(text))).fill())
}

pub(crate) fn number(value: usize) -> Filling {
    Filling::count(value as u64)
}

pub(crate) fn money(nanos: u64) -> Filling {
    Filling::money(nanos, "USD").unwrap_or_else(|| Filling::count(nanos))
}

pub(crate) fn unnamed() -> Filling {
    // The branch of the whole sentence supplies the words, not this filling.
    Filling::unnamed("", "")
}

pub(crate) fn home_name(text: Option<&str>, id: Option<&str>) -> Filling {
    name(text, Of::Computer, id).unwrap_or_else(unnamed)
}

/// Keep the kind apart from the names: the Fluent branch supplies words such as “one of …’s workers”.
pub(crate) struct Requester {
    pub(crate) kind: w::Asker,
    pub(crate) fonso: Filling,
    pub(crate) home: Filling,
    pub(crate) program: Filling,
}

impl Requester {
    pub(crate) fn new(kind: w::Asker, fonso: Option<Filling>) -> Self {
        Self {
            kind,
            fonso: fonso.unwrap_or_else(unnamed),
            home: unnamed(),
            program: unnamed(),
        }
    }
}
