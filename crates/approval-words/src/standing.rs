//! What the person has to know about this device before they answer: whether its approvals count on a computer.
//!
//! There are three places and no other: the page of [changed settings](settings), the sheet ["Verify it's you"](verify), and
//! [the computer's page](on_its_page). `approval-standing` decides what stands there. A computer without a name is "the computer".

use approval_standing::{AskAgain, AskFailed, Note};

use crate::{Device, Heading, parts::home_name, w};
use sentences::{Language, Sentence};

/// The note on a card of changed settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteWords {
    /// What stands above the buttons.
    pub note: Heading,
    /// The link to the computer's page, below the note, where this device can ask again.
    pub open_computer: Option<Sentence>,
}

/// The card on the computer's page after a no there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskAgainWords {
    /// That the computer takes no approvals from this device, and what "Ask again" does.
    pub note: Heading,
    /// The button.
    pub ask_again: Sentence,
    /// What became of the last tap, if it didn't end well. It stands with the button.
    pub failed: Option<Sentence>,
}

/// The note on a card of changed settings. [`page`](crate::page) has it already, as [`Shown::key_note`](crate::Shown::key_note).
pub fn settings(note: Note, computer: &str, device: Device, language: Language) -> NoteWords {
    let lang = crate::language(language);
    let home = || home_name(Some(computer), None);
    match note {
        Note::Waits => NoteWords {
            note: Heading::new(
                w::standing::settings_waits(lang, device.into(), home()),
                Some(w::standing::settings_waits_then(
                    lang,
                    device.into(),
                    home(),
                )),
            ),
            open_computer: None,
        },
        Note::NotListed => NoteWords {
            note: Heading::new(
                w::standing::settings_not_listed(lang, device.into(), home()),
                Some(w::standing::settings_not_listed_there(
                    lang,
                    device.into(),
                    home(),
                )),
            ),
            open_computer: Some(w::standing::settings_open_computer(
                lang,
                device.into(),
                home(),
            )),
        },
    }
}

/// The note on the sheet "Verify it's you", in the place of its yes.
pub fn verify(note: Note, computer: &str, device: Device, language: Language) -> Heading {
    let lang = crate::language(language);
    let home = || home_name(Some(computer), None);
    let why = match note {
        Note::Waits => w::standing::verify_waits,
        Note::NotListed => w::standing::verify_not_listed,
    };
    Heading::new(
        w::standing::verify_there(lang, home()),
        Some(why(lang, device.into(), home())),
    )
}

/// The card on the computer's page.
pub fn on_its_page(
    asks: &AskAgain,
    computer: &str,
    device: Device,
    language: Language,
) -> AskAgainWords {
    let lang = crate::language(language);
    let home = || home_name(Some(computer), None);
    AskAgainWords {
        note: Heading::new(
            w::standing::computer_not_listed(lang, device.into(), home()),
            Some(w::standing::computer_not_listed_then(
                lang,
                device.into(),
                home(),
            )),
        ),
        ask_again: w::standing::ask_again(lang),
        failed: asks.failed.map(|why| match why {
            AskFailed::Refused => w::standing::ask_again_refused(lang, home()),
            AskFailed::Unknown => w::standing::ask_again_unknown(lang),
        }),
    }
}
