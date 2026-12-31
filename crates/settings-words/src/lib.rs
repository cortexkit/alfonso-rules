//! What the settings of CortexKit are called, in the person's language: titles, choices, the groups of a page, and what a safety level means for a
//! setting.
//!
//! Every part of CortexKit publishes these texts in English, and an app gets them from the computer. A computer can be older or newer than the app,
//! and a part may say something else after an update. So each function here takes the English that came, and answers only if it's letter for letter
//! a published one. For anything else it's `None`, and **then the app shows the English**: a translation of what the setting meant before would be
//! worse. In English the answer is the text itself.
//!
//! When a part gives a setting another name, both are published for a while: computers get their updates on different days. Then each of the two has
//! its own translation, and it doesn't matter which one comes.
//!
//! Many settings can be set again below a name that the person chooses, such as an app, a provider or a project. These have a `*` in the path
//! where that name stands. An app gets the path from [`path_at`] and then asks as for any other setting.
//!
//! ```
//! use sentences::{Language, text};
//!
//! let path = "confirm_module_control";
//! let said = settings_words::title(Language::German, "daemon", path, "Ask before restarting or stopping modules");
//! assert_eq!(text(&said.unwrap()), "Vor Neustart oder Stopp von Modulen fragen");
//! assert_eq!(settings_words::title(Language::German, "daemon", path, "Ask before stopping modules"), None);
//!
//! // The same setting, as an older and as a newer version of the part call it.
//! for (english, german) in [("Memory profile", "Speicherprofil"), ("RAM use", "RAM-Nutzung")] {
//!     let said = settings_words::title(Language::German, "aft", "memory", english);
//!     assert_eq!(text(&said.unwrap()), german);
//! }
//! ```

// A panic in this crate would end the whole app on a phone. What doesn't fit gives `None` instead.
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

use sentences::{Language, Piece, Sentence};

mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

/// A published English text, and where its sentence stands in the table.
struct Published {
    part: &'static str,
    path: &'static str,
    english: &'static str,
    place: usize,
}

/// What a setting is called.
///
/// `part` is the id of the part, such as `aft`, and `path` is where the setting stands, with dots, as the part publishes it: `search.enabled`. For the
/// path of a change in a plan, take [`path_at`] first.
pub fn title(language: Language, part: &str, path: &str, english: &str) -> Option<Sentence> {
    say(words::TITLES, language, part, path, english)
}

/// The label of one of a setting's choices, such as "Ask me first". A value that a person wrote, such as a number or a folder, has no label: a
/// setting without choices never gets an answer here.
pub fn choice(language: Language, part: &str, path: &str, english: &str) -> Option<Sentence> {
    say(words::CHOICES, language, part, path, english)
}

/// The heading above some settings on the page of a part.
pub fn group(language: Language, part: &str, english: &str) -> Option<Sentence> {
    say(words::GROUPS, language, part, "", english)
}

/// The sentence beside a safety level that says what the level means for a setting.
pub fn safety(language: Language, part: &str, path: &str, english: &str) -> Option<Sentence> {
    say(words::SAFETY, language, part, path, english)
}

/// What a setting does, in a few sentences. **No description has a translation yet,** so this is always `None`. As soon as one stands in the word
/// files, as `.description` below its title, it comes from here.
pub fn description(language: Language, part: &str, path: &str, english: &str) -> Option<Sentence> {
    say(words::DESCRIPTIONS, language, part, path, english)
}

/// The published path of the setting that a plan means by a JSON pointer: `search.enabled` for `/search/enabled`.
///
/// A published path can have a `*` for a name that the person chose, and `[]` for an entry of a list. If several fit, it's the one that says the most
/// names itself. `None` if no published setting with a title or a choice stands there.
///
/// An entry that the person named, such as one program in the list `sandbox.programs`, often has no title: its name says what it is. If it has
/// choices, its path comes from here all the same, so that [`choice`] can say them.
pub fn path_at(part: &str, pointer: &str) -> Option<&'static str> {
    let names: Vec<String> = pointer
        .strip_prefix('/')?
        .split('/')
        // In this order, as RFC 6901 says: "~01" is "~1" and not "/".
        .map(|name| name.replace("~1", "/").replace("~0", "~"))
        .collect();
    of_part(words::TITLES, part)
        .chain(of_part(words::CHOICES, part))
        .filter_map(|one| Some((chosen_names(one.path, &names)?, one.path)))
        .min()
        .map(|(_, path)| path)
}

/// How many of these names the path leaves open, or `None` if it's the path of another setting.
fn chosen_names(path: &str, names: &[String]) -> Option<usize> {
    if path.split('.').count() != names.len() {
        return None;
    }
    let mut chosen = 0;
    for (own, name) in path.split('.').zip(names) {
        let is_number = !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit());
        match own {
            "*" => chosen += 1,
            "[]" if is_number => chosen += 1,
            _ if own == name => {}
            _ => return None,
        }
    }
    Some(chosen)
}

fn of_part(all: &'static [Published], part: &str) -> impl Iterator<Item = &'static Published> {
    let start = all.partition_point(|one| one.part < part);
    let its = all.get(start..).unwrap_or_default().iter();
    its.take_while(move |one| one.part == part)
}

fn say(
    all: &'static [Published],
    language: Language,
    part: &str,
    path: &str,
    english: &str,
) -> Option<Sentence> {
    let at = all
        .binary_search_by(|one| (one.part, one.path, one.english).cmp(&(part, path, english)))
        .ok()?;
    if language == Language::English {
        // The files have typographic marks where most parts publish plain ones. In English it stays as it came.
        return Some(Sentence {
            language,
            pieces: vec![Piece::Words(english.to_owned())],
        });
    }
    let entry = words::TABLE.entry(all.get(at)?.place)?;
    // Without this language's own words the table would give the English ones, which the caller has.
    let own = entry.has(language).then(|| entry.message(language))??;
    Some(own.say(&[])?.says)
}
