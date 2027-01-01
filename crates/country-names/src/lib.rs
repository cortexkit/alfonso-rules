//! The names of countries in the six languages of the apps.
//!
//! A service that guesses where a computer is says it with two letters, such as `DE`. Phones ask their system for the country's name. On
//! Windows and Linux there's nothing to ask, so an app on a computer takes it from here.
//!
//! ```
//! use sentences::Language;
//!
//! assert_eq!(country_names::name("DE", Language::English), Some("Germany"));
//! assert_eq!(country_names::name("de", Language::French), Some("Allemagne"));
//! assert_eq!(country_names::name("ZZ", Language::English), None);
//! ```
//!
//! The names are the plain ones of Unicode's CLDR, unchanged. The `README.md` of this crate says which version, and how to take a newer one.

#![forbid(unsafe_code)]
// A panic in this crate would end the whole app.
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

use sentences::Language;

mod names;
#[cfg(test)]
mod tests;

/// The country's name in this language. `code` is an officially assigned two-letter code of ISO 3166-1, or `XK` for Kosovo, in capitals or
/// small letters. `None` for everything else: then an app says nothing about the country.
pub fn name(code: &str, language: Language) -> Option<&'static str> {
    let &[first, second] = code.as_bytes() else {
        return None;
    };
    let code = [first.to_ascii_uppercase(), second.to_ascii_uppercase()];
    let names = names(language);
    let at = names
        .binary_search_by(|(other, _)| other.as_bytes().cmp(&code))
        .ok()?;
    names.get(at).map(|(_, name)| *name)
}

/// The codes and names of one language, sorted by the codes.
fn names(language: Language) -> &'static [(&'static str, &'static str)] {
    match language {
        Language::English => names::en::NAMES,
        Language::Turkish => names::tr::NAMES,
        Language::Spanish => names::es::NAMES,
        Language::German => names::de::NAMES,
        Language::French => names::fr::NAMES,
        Language::SimplifiedChinese => names::zh_hans::NAMES,
    }
}
