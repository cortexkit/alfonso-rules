//! The app's words for a page of approval, shared by every caller.
//!
//! [`page`] puts words to a [`phone_approval::Page`], and [`glance()`] to one line about a card in a list. [`check`] and [`sign`] supply
//! the title and line for a system prompt: [`check`] for checking the person, and [`sign`] for a signature. None of them changes what the person can do or what an
//! answer means. Use the original page for decisions and identifiers. The card's own displayed texts are separate from the app's words:
//! look them up at their paths in [`CardSays`], or show the English from the original page when no translation is given.
//!
//! # What the caller does
//!
//! Draw each [`sentences::Sentence`] in order without adding spaces or marks. Use the name's [`sentences::Of`] and id for
//! its face or icon. A [`sentences::Piece::Countdown`] uses the app's steady clock, not the clock that shows the time of day.
//! Keep every significant decimal digit of an amount because a request can cost less than a cent.
//!
//! # The way through the crate
//!
//! `approval`, `media`, `signed` and `settings` follow the respective parts of the page, and `glance` has the line in a list. [`standing`] says
//! whether approvals from this device count on a computer, on the three pages that show it. `parts` keeps outside words from reshaping a
//! sentence, and the Fluent files under `words` lay out the app's words and their places.

// A panic in this crate would end the host app on a phone. The build checks the words and their values before the app uses them.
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

mod approval;
mod card;
mod folders;
mod glance;
mod media;
pub mod outside;
mod parts;
mod said;
mod settings;
mod signed;
pub mod standing;
mod transfer;
#[cfg(test)]
mod words_tests;
mod w {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use sentences::Language;

pub use approval::{
    CheckTitle, CheckWords, ComparisonWords, Details, FieldWords, Head, Heading, OptionWords,
    PermissionWords, ProgramWords, RowWords, SectionWords, SettledWords, Shown, TextWords,
    TicksWords, check, page,
};
pub use card::CardSays;
pub use card_words::{Paragraph as CardParagraph, Text as CardWording};
pub use folders::{FolderPart, FolderWords};
pub use glance::{GlanceWords, Headline, glance};
pub use media::{Covers, CrossedRow, LabelledWords, MediaWords, SpendsFor};
pub use phone_approval::SignWords;
pub use said::LeftOut;
pub use settings::{
    AuthorWords, ChangeWords, ChangedByWords, EntryWords, PolicyWords, RollbackWords, SettingValue,
    SettingsCardWords, SettingsWords, StartWords, changed_by, settings_card,
};
pub use signed::{
    DestinationWords, InstallRequestWords, InstallWords, PermissionRow, RequestProgramWords,
    RequestWords, SignedPermission, SignedWords, VaultWords, sign,
};
pub use transfer::RecoveryTransferWords;

/// What the app knows that isn't a rule of the card.
pub struct App<'a> {
    /// The app's language.
    pub language: Language,
    /// How the system checks the person.
    pub check: CheckBy,
    /// The device the app runs on. Words such as “this phone” and “a screen lock” depend on it.
    pub device: Device,
    /// The app's own name for a computer, when the facts give an id that can be looked up.
    pub computer: &'a dyn Fn(&str) -> Option<String>,
    /// The app's own name for a Fonso, by its id. `None` if it has none. Then a neutral word stands there, and never the id. The
    /// same holds for the three below.
    pub fonso: &'a dyn Fn(&str) -> Option<String>,
    /// The name of a project, by its id.
    pub project: &'a dyn Fn(&str) -> Option<String>,
    /// The name of a workspace, by its id.
    pub workspace: &'a dyn Fn(&str) -> Option<String>,
    /// How the provider of a model is called, by its id.
    pub provider: &'a dyn Fn(&str) -> Option<String>,
    /// What the person calls a saved key or sign-in, by its id, such as “work” for `apikey:openrouter:work`. Only the vault's own
    /// list can say it: what stands in the id isn't always a word for people.
    pub saved: &'a dyn Fn(&str) -> Option<String>,
}

/// The kind of device the app runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// A phone running Android.
    AndroidPhone,
    /// An iPhone.
    IPhone,
    /// An iPad.
    IPad,
    /// A computer.
    Computer,
}

impl From<Device> for w::Device {
    fn from(device: Device) -> Self {
        match device {
            Device::AndroidPhone => Self::AndroidPhone,
            Device::IPhone => Self::Iphone,
            Device::IPad => Self::Ipad,
            Device::Computer => Self::Computer,
        }
    }
}

fn language(wanted: Language) -> Language {
    // The build requires every folder to have a language once any folder has it. Use the same language to clean quotes and join lists.
    if w::TABLE.entry(0).is_some_and(|entry| entry.has(wanted)) {
        wanted
    } else {
        Language::English
    }
}

/// What the system uses to check the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckBy {
    /// The app draws a sign of its check on the button, such as a fingerprint, so the words say only what the button does. For somebody who
    /// can't see it, the sign needs a description of its own.
    Icon,
    /// A fingerprint.
    Fingerprint,
    /// A face scan.
    Face,
    /// The device's screen lock.
    ScreenLock,
    /// Face ID.
    FaceId,
    /// Touch ID.
    TouchId,
    /// Windows Hello.
    WindowsHello,
    /// A password.
    Password,
    /// A computer that doesn't know beforehand which check will come.
    ThenVerify,
}
