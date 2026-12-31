//! App-written words for the Catalog, for installing and updating packages, and for a project's page.
//!
//! Draw each sentence's pieces in order. The app supplies the displayed time for each [`sentences::Piece::Time`] and the size for each
//! [`sentences::Piece::Size`].
//!
//! What a publisher or an author wrote never becomes part of a sentence as if the app had said it. It's a [`Line::Own`] or a [`Line::Prose`]
//! of its own, or it stands between quotation marks. A sentence says that something is CortexKit's own only when the registry has certified
//! it, and that something is there only when a computer has said so.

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

pub mod catalog;
pub mod install;
pub mod project;

mod names;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub use approval_words::{App, CheckBy, Device, PermissionWords, TicksWords};
/// What a publisher or an author wrote, with the codes of characters that nobody can see.
pub use phone_install::Prose;
pub use sentences::{Language, Millis, Sentence};

/// One line, and whose words it has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// The app's.
    Ours(Sentence),
    /// A name, an address or a short text that somebody else wrote. Draw it as it is, without a voice's language.
    Own(String),
    /// Paragraphs of an author. Draw them as plain text, with the marks that the rules have put into them.
    Prose(Prose),
}

/// A label with what stands beside or below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    /// What it's about.
    pub label: Sentence,
    /// One or more lines.
    pub values: Vec<Line>,
}

impl Fact {
    fn new(label: Sentence, values: impl IntoIterator<Item = Line>) -> Self {
        Self {
            label,
            values: values.into_iter().collect(),
        }
    }
}

/// Who has published something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct By {
    /// The publisher. "CortexKit" stands here only for what the registry has certified, and never because of a name.
    pub name: Line,
    /// What the seal beside it says to somebody who listens. Without it there's no seal.
    pub certified: Option<Sentence>,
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
