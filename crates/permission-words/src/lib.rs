//! App-written words for permissions, answer history, and folder approvals.
//!
//! Draw each sentence's pieces in order. The app supplies the displayed time for each
//! [`sentences::Piece::Time`]. Keep the computer's own texts separate: the original
//! rows carry both the filed text and any reading of it from `card_words::filed`.
//!
//! Where a computer has said why something is so, the words have [`Reason`]s beside them. The
//! app puts those into words with `cause-words`. The words here are the same without them.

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

pub mod folders;
pub mod history;
pub mod permissions;

mod names;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use std::sync::Arc;

use phone_permissions::ComputerName;

pub use approval_words::{App, CheckBy, Device};
/// The reason that a computer gives beside a refusal, unread. `cause-words` puts it into words.
pub use phone_permissions::Why;
pub use sentences::{Language, Millis, Sentence};

/// A selected card text and, only when it is marked `AsWritten`, the filed text to draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// App-written paragraphs, or the instruction to set the filed text apart.
    pub text: card_words::Text,
    /// The filed text for `AsWritten`, without a guessed speaking language.
    pub as_written: Option<String>,
}

impl Reading {
    fn own(text: &str) -> Self {
        Self {
            text: card_words::Text::AsWritten,
            as_written: Some(text.to_owned()),
        }
    }

    /// A computer's own words. Where they're only the names of actions, they get the person's language, if all of them are known.
    fn of_a_row(lang: Language, words: &str, names_actions: bool) -> Self {
        names::actions(lang, words, names_actions).map_or_else(|| Self::own(words), Self::app)
    }

    fn filed(paragraphs: Option<&card_words::filed::Paragraphs>, text: &str) -> Self {
        match paragraphs {
            Some(paragraphs) => Self {
                text: card_words::Text::Ours(
                    paragraphs
                        .iter()
                        .map(|one| card_words::Paragraph {
                            lines: one.lines.clone(),
                        })
                        .collect(),
                ),
                as_written: None,
            },
            None => Self::own(text),
        }
    }

    fn app(sentence: Sentence) -> Self {
        Self {
            text: card_words::Text::Ours(vec![card_words::Paragraph {
                lines: vec![sentence],
            }]),
            as_written: None,
        }
    }

    fn plain(&self) -> String {
        match &self.text {
            card_words::Text::AsWritten => self.as_written.clone().unwrap_or_default(),
            card_words::Text::Ours(paragraphs) => paragraphs
                .iter()
                .flat_map(|one| &one.lines)
                .map(sentences::text)
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}

/// A reason that belongs beside some words, and whose it is. The words themselves are the same without it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    /// The reason, for `cause-words`.
    pub why: Why,
    /// The computer that gave it.
    pub computer: Arc<ComputerName>,
    /// The id of the module that it's about. `None` if it's about the whole answer of the computer.
    pub module: Option<Arc<str>>,
}

impl Reason {
    /// The reason as a list, which is empty when there's none.
    fn list(
        why: Option<&Why>,
        computer: &Arc<ComputerName>,
        module: Option<&Arc<str>>,
    ) -> Vec<Self> {
        why.map(|why| Self {
            why: why.clone(),
            computer: computer.clone(),
            module: module.cloned(),
        })
        .into_iter()
        .collect()
    }
}

/// A heading with an optional second line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// What stands first.
    pub title: Sentence,
    /// What stands underneath it.
    pub text: Option<Sentence>,
    /// Why it's so, by the word of the computers. There can be several, because one heading can name several computers.
    pub reasons: Vec<Reason>,
}

impl Heading {
    fn new(title: Sentence, text: impl Into<Option<Sentence>>) -> Self {
        Self {
            title,
            text: text.into(),
            reasons: Vec::new(),
        }
    }

    fn because(self, reasons: Vec<Reason>) -> Self {
        Self { reasons, ..self }
    }
}

/// A line that changes at a time given by the rules, not at a change of time format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timed {
    /// The words now.
    pub words: Sentence,
    /// When to ask for these words again. `None` if the words don't change on their own.
    pub changes_at: Option<Millis>,
}

impl From<Sentence> for Timed {
    fn from(words: Sentence) -> Self {
        Self {
            words,
            changes_at: None,
        }
    }
}

impl From<Device> for words::Device {
    fn from(device: Device) -> Self {
        match device {
            Device::AndroidPhone => Self::AndroidPhone,
            Device::IPhone => Self::Iphone,
            Device::IPad => Self::Ipad,
            Device::Computer => Self::Computer,
        }
    }
}

impl From<CheckBy> for words::CheckBy {
    fn from(check: CheckBy) -> Self {
        match check {
            CheckBy::Icon => Self::Icon,
            CheckBy::Fingerprint => Self::Fingerprint,
            CheckBy::Face => Self::Face,
            CheckBy::ScreenLock => Self::ScreenLock,
            CheckBy::FaceId => Self::FaceId,
            CheckBy::TouchId => Self::TouchId,
            CheckBy::WindowsHello => Self::WindowsHello,
            CheckBy::Password => Self::Password,
            CheckBy::ThenVerify => Self::ThenVerify,
        }
    }
}
