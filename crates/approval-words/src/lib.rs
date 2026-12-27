//! The app's words for a page of approval, shared by every caller.
//!
//! [`page`] puts words to a [`phone_approval::Page`], and [`glance()`] to one line about a card in a list. [`check`] and [`sign`] supply
//! the title and line for a system prompt: [`check`] for checking the person, and [`sign`] for a signature. None of them changes what the person can do or what an
//! answer means. Use the original page for those decisions and for the card's own title, prompt, labels, and identifiers.
//! Keep those separate from the app's words.
//!
//! # What the caller does
//!
//! Take the [`Part`]s of each sentence in order. Don't add spaces or marks: the language table already includes them.
//! Use a name's [`Whose`] to draw the appropriate face or icon, if there is one. Render [`Moment`]s against the appropriate
//! clock and numbers in the app's locale. Draw [`Part::Money`] exactly as it is, because a request can cost less than a cent. [`text`] is for tests, not for rendering the page in an app.
//!
//! # The way through the crate
//!
//! `approval`, `media`, `signed` and `settings` follow the respective parts of the page, and `glance` has the line in a list. `parts` keeps outside words from reshaping a
//! sentence, and `en` lays out the app's words and their places.

// A panic in this crate would end the host app on a phone. Missing or extra fillings leave gaps or are dropped instead.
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
mod en;
mod glance;
mod media;
mod parts;
mod settings;
mod signed;

pub use approval::{
    CheckTitle, CheckWords, ComparisonWords, Details, FieldWords, Head, Heading, OptionWords,
    PermissionWords, ProgramWords, RowWords, SectionWords, SettledWords, Shown, TextWords,
    TicksWords, check, page,
};
pub use en::Key;
pub use glance::{GlanceWords, Headline, glance};
pub use media::{Covers, CrossedRow, LabelledWords, MediaWords, SpendsFor};
pub use parts::{Moment, Part, Sentence, Whose, text};
pub use phone_approval::SignWords;
pub use settings::{
    AuthorWords, ChangeWords, ChangedByWords, EntryWords, PolicyWords, RollbackWords, SettingValue,
    SettingsWords, StartWords, changed_by,
};
pub use signed::{
    DestinationWords, InstallRequestWords, InstallWords, PermissionRow, RequestWords,
    SignedPermission, SignedWords, VaultWords, sign,
};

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

/// Languages for the app's words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// English.
    #[default]
    English,
}

/// What the system uses to check the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckBy {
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
