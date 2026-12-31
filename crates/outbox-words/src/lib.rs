//! Words for a message or room post that hasn't arrived for sure.
//!
//! The outbox decides what can happen; this crate only gives those decisions words.
//! Draw the pieces of each sentence in order. The app supplies the displayed time
//! for each [`sentences::Piece::Time`], and opens its own page for a [`Help`].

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

mod causes;
mod names;
mod stopped;
mod waiting;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub use cause_words::Step;
use chat_outbox::{
    Awaits, Command, ComputerId, FonsoId, Offers, Room, State, To, Unsent, WaitsFor,
};
pub use sentences::{Language, Sentence, Where};

use words::{actions, waiting as w};

/// The device showing the words, not necessarily the computer that the message goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// An Android phone.
    AndroidPhone,
    /// An iPhone.
    IPhone,
    /// An iPad.
    IPad,
    /// A computer.
    Computer,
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

/// What the app calls things. An unknown name doesn't show its id.
pub trait Names {
    /// The displayed name of a Fonso.
    fn fonso(&self, id: &FonsoId) -> Option<String>;
    /// The displayed name of a computer.
    fn computer(&self, id: &ComputerId) -> Option<String>;
    /// The displayed name of a room.
    fn room(&self, room: &Room) -> Option<String>;
    /// The displayed name of a model, without its effort or speed.
    fn model(&self, provider: &str, model: &str) -> Option<String>;
    /// Whether this computer is the one displaying the words. A phone or iPad is never that computer.
    fn is_here(&self, _id: &ComputerId) -> bool {
        false
    }
}

impl Names for () {
    fn fonso(&self, _: &FonsoId) -> Option<String> {
        None
    }

    fn computer(&self, _: &ComputerId) -> Option<String> {
        None
    }

    fn room(&self, _: &Room) -> Option<String> {
        None
    }

    fn model(&self, _: &str, _: &str) -> Option<String> {
        None
    }
}

/// What the app knows when drawing a reason. None of it changes the outbox's decision.
pub struct Around<'a> {
    /// The language of the app.
    pub language: Language,
    /// The device showing the words.
    pub device: Device,
    /// The device itself has no network connection.
    pub is_offline: bool,
    /// The names the app can supply.
    pub names: &'a dyn Names,
    /// Where the Fonso lives, for a message addressed to a Fonso rather than a chat or a room.
    pub fonso_is_on: Option<&'a ComputerId>,
}

/// A place in the app that can help. The calling app knows the chat, Fonso or room that the reason is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Help {
    /// An existing destination, such as sign-ins, approvals or unlocking the vault.
    Step(Step),
    /// The list of models for the chat or Fonso.
    Models,
    /// Where to install the named program, by its id.
    InstallProgram(String),
    /// Where to switch on the named program, by its id.
    SwitchProgramOn(String),
    /// Choose a folder on the chat's computer, with the old path if the computer supplied one.
    ChooseFolder(Option<String>),
    /// Let the chat's computer save files in the project's folder.
    AllowProjectFiles,
}

/// What an outbox message says, above its available actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Says {
    /// The short line that can stand on its own.
    pub title: Sentence,
    /// More about what happened or what can change it.
    pub text: Option<Sentence>,
    /// Where the person can do something about it, if known.
    pub helps: Option<Help>,
    /// What the computer has said about a reason that these words don't know, or in somebody else's words. It's English, for whoever looks into
    /// it: show it small, below the code of a [`State::Stopped`], where it can be copied.
    pub details: Option<String>,
}

impl Says {
    fn new(title: Sentence, text: impl Into<Option<Sentence>>) -> Self {
        Self {
            title,
            text: text.into(),
            helps: None,
            details: None,
        }
    }

    fn with_help(mut self, help: impl Into<Option<Help>>) -> Self {
        self.helps = help.into();
        self
    }
}

struct Page<'a> {
    to: &'a To,
    around: &'a Around<'a>,
}

/// A message or a post of this device. `None` when its computer has it and there's nothing more to say, and while only its files are going out:
/// they show how far they are themselves, and with a large picture that takes long without anything being wrong.
pub fn message(state: &State, to: &To, around: &Around<'_>) -> Option<Says> {
    let page = Page { to, around };
    match state {
        State::OnItsWay => Some(Says::new(w::post_sending(around.language), None)),
        State::Waiting {
            what: WaitsFor::Files,
            ..
        } => None,
        State::Waiting {
            what,
            may_have_arrived,
            causes,
            ..
        } => Some(page.waiting(what, *may_have_arrived, causes.as_ref())),
        State::Taken { awaits } => awaits.as_ref().map(|awaits| page.held(awaits)),
        State::Stopped { why, causes, .. } => Some(page.stopped(why, causes.as_ref(), false)),
    }
}

/// A message of any device that its computer still holds, from the chat's own list.
///
/// Not for an entry that waits without naming anything ([`Shows::Waits`](chat_outbox::Shows::Waits) without `awaits`): there's nothing to say
/// about it then, as [`message`] says nothing about a message that was simply taken.
pub fn held(awaits: &Awaits, to: &To, around: &Around<'_>) -> Says {
    Page { to, around }.held(awaits)
}

/// A message of any device that has ended without reaching the Fonso, from the chat's own list.
pub fn unsent(unsent: &Unsent, to: &To, around: &Around<'_>) -> Says {
    Page { to, around }.stopped(&unsent.why(), unsent.causes.as_ref(), true)
}

/// The labels for the offered commands, in display order. This never adds a command.
pub fn buttons(offers: &Offers, language: Language) -> Vec<(Command, Sentence)> {
    [
        (
            offers.agree,
            Command::Agree,
            actions::offer_agree as fn(Language) -> Sentence,
        ),
        (offers.try_now, Command::TryNow, actions::try_now),
        (
            offers.send_again,
            Command::SendAgain,
            chat_words::list::resend_message,
        ),
        (offers.edit, Command::Edit, chat_words::list::edit_message),
        (
            offers.delete,
            Command::Delete,
            chat_words::list::delete_message,
        ),
    ]
    .into_iter()
    .filter(|(offered, _, _)| *offered)
    .map(|(_, command, label)| (command, label(language)))
    .collect()
}
