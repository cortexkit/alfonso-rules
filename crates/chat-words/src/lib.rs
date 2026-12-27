//! The app's own words for a chat. Word files are compiled at build time.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

mod known {
    include!(concat!(env!("OUT_DIR"), "/served.rs"));
}

pub use known::{KnownSummary, SummaryKind};

pub use sentences::{Filling, Language, Of, Sentence, text};
pub use words::{
    ChatKind, Held, HoldForm, Level, ModelGoneForm, Module, Month, SizeUnit, Spelling, Stretches,
    Weekday, Width, facts, list, rows, served, steps, times,
};

/// Whether the whole chat can be shown in this language, without falling back to English.
pub fn has(language: Language) -> bool {
    // The build requires complete translations across all chat folders.
    words::TABLE
        .entry(0)
        .is_some_and(|entry| entry.has(language))
}

/// A name or an address inside a sentence. A value with nothing visible fills no space.
pub fn name(text: &str, of: Of) -> Filling {
    Filling::name(text, of, None).unwrap_or_else(|| Filling::unnamed("", ""))
}

/// A number with a fraction, written with a point, in the language's own form: "3.2", "3,2".
pub fn decimal(language: Language, number: impl std::fmt::Display) -> Filling {
    digits(
        number
            .to_string()
            .replace('.', language.decimal_mark().encode_utf8(&mut [0; 4])),
    )
}

/// An already formatted number, such as a zero-padded minute.
pub fn digits(number: impl std::fmt::Display) -> Filling {
    name(&number.to_string(), Of::Other)
}

#[cfg(test)]
#[path = "../tests/unit/pages.rs"]
mod pages;
