//! What the app says: on what it runs, which computers there are, and everything that happens.

use std::fmt;

pub use approval_standing::Standing;
pub use approval_words::Device;
use sentences::Millis;

use crate::{
    Private,
    facts::{Field, Fonso, Source},
    page::{AddressKey, BoxesKey, ButtonKey},
    wire::{self, Operation, SourceCall},
};

/// A moment on a clock of the device in milliseconds. It also counts while the device sleeps, and nobody can set it. Only differences count, so
/// it can begin anywhere, and anew after a restart.
pub type Steady = u64;

/// The two clocks at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Now {
    /// For every pause.
    pub steady: Steady,
    /// The time of day, in milliseconds since 1970. For the words, and for the end of a review.
    pub wall: Millis,
}

/// What the app runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct On {
    /// It decides between “this phone”, “this iPhone” and “this iPad”.
    pub device: Device,
}

/// A part of CortexKit as a computer's catalog has it for this device.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Part {
    /// Its id, for example `entorhinal`.
    pub id: String,
    /// What this device may ask it for.
    pub operations: Vec<String>,
    /// What it says that it can do, for example `mail-delivery/v1`.
    pub features: Vec<String>,
}

/// A computer with which this device is paired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// The id by which the services name it: the `computer_id` of their answers. An app that knows its computers by something else has to
    /// translate it, otherwise no address finds its computer.
    pub key: String,
    /// What the app calls it.
    pub name: Private,
    /// Whether it answers now.
    pub answers: bool,
    /// Its catalog. For one that doesn't answer, the last one that was read, or nothing.
    pub parts: Vec<Part>,
    /// Whether the app can open Sign-ins & keys for it now. Without that, no button leads there.
    pub signs_in: bool,
}

impl Computer {
    fn part(&self, id: &str) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(move |part| part.id == id)
    }

    pub(crate) fn offers(&self, operation: Operation) -> bool {
        self.part(operation.part)
            .any(|part| part.operations.iter().any(|one| one == operation.name))
    }

    fn declares(&self, part: &str, feature: &str) -> bool {
        self.part(part)
            .any(|part| part.features.iter().any(|one| one == feature))
    }

    /// Whether this source gives its addresses to Fonsos here. An older Gmail has the operation and not the word for it.
    pub(crate) fn gives(&self, source: Source) -> bool {
        self.offers(SourceCall::Addresses.of(source.provider()))
            && (source == Source::AppleMail || self.declares("plexus", "gmail-addresses/v1"))
    }

    /// Whether everything for the Mail page is there. Without Automations or Agent Coordination somebody could assign an address, and no Fonso
    /// would ever hear of its mail.
    pub(crate) fn serves(&self) -> bool {
        self.answers
            && [
                wire::ASSIGNMENTS_READ,
                wire::ASSIGNMENTS_WATCH,
                wire::PREPARE,
                wire::COMMIT,
                wire::RESULT,
            ]
            .into_iter()
            .all(|operation| self.offers(operation))
            && self.declares("basal", "mail-delivery/v1")
            && self.declares("prefrontal", "mail-notices/v1")
            && (self.gives(Source::Gmail) || self.gives(Source::AppleMail))
    }
}

/// An order ended without an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lost {
    /// It's certain that it never left this device.
    NotSent,
    /// It may have arrived.
    MayHaveArrived,
}

/// What a watch says. Both carry the number of their [`Do::Watch`](crate::Do::Watch).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watched {
    /// Something is new. Say it once as soon as the watch stands, too, because something can have changed until then.
    New(u64),
    /// The watch has ended, for whatever reason. The crate asks for a new one.
    Ended(u64),
}

/// Something has happened.
#[derive(Clone, PartialEq, Eq)]
pub enum Event {
    /// The person's computers, all of them, each time that one of them comes, goes or offers something else.
    Computers(Vec<Computer>),
    /// The computer on which the Fonso works, by its key. `None` if the app doesn't know it: then no address can be taken.
    Home(Option<String>),
    /// What the person's Fonsos are called, this one among them.
    Named {
        /// All of them.
        agents: Vec<Fonso>,
    },
    /// What `callosum.approval_key_standing` says on a computer. The app reads it from the one that [`Mail::asks`](crate::Mail::asks) names.
    Standing {
        /// The computer's key.
        computer: String,
        /// Whether a yes of this device counts there.
        standing: Standing,
    },
    /// What was stored last, or `None`. Once, at the start.
    Kept(Option<String>),
    /// The person opens Mail.
    Opened,
    /// The person goes back by one page.
    Back,
    /// The app has closed Mail as a whole.
    Closed,
    /// The moment of [`Mail::wakes_at`](crate::Mail::wakes_at) is there.
    Woke,
    /// This device has a connection again, or comes back to the front after a while. Everything is read anew.
    Online,
    /// The answer to an order.
    Answer {
        /// Its number.
        number: u64,
        /// The body, also of a refusal: `{"result":…}` or `{"error":…}`. An app whose connection hands out refusals apart from answers puts them
        /// together again.
        answer: Result<Vec<u8>, Lost>,
    },
    /// A watch has something to say.
    Changed(Watched),
    /// A button was pressed.
    Pressed(ButtonKey),
    /// An address in the list to pick from was pressed.
    Picked(AddressKey),
    /// The search field has this text now.
    Searched(String),
    /// A finger is on the list to pick from, or has left it. Until it has, no row moves.
    Touching(bool),
    /// A field of the rule was added.
    AddRule(Field),
    /// A field of the rule was taken away.
    RemoveRule(Field),
    /// The field for senders has this text now. What the field shows is what the page says afterwards.
    TypedFrom(String),
    /// The person has left the field for senders, or pressed Enter in it.
    EndedFrom,
    /// A sender was taken away.
    RemoveFrom(String),
    /// The field for the subject has this text now.
    TypedSubject(String),
    /// The end of these boxes was in sight.
    SawEnd(BoxesKey),
}

impl fmt::Debug for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let length = |f: &mut fmt::Formatter<'_>, name: &str, text: &str| {
            write!(f, "{name}({} bytes)", text.len())
        };
        match self {
            Self::Computers(all) => f.debug_tuple("Computers").field(all).finish(),
            Self::Home(home) => f.debug_tuple("Home").field(home).finish(),
            Self::Named { agents } => write!(f, "Named({})", agents.len()),
            Self::Standing { computer, standing } => f
                .debug_struct("Standing")
                .field("computer", computer)
                .field("standing", standing)
                .finish(),
            Self::Kept(text) => length(f, "Kept", text.as_deref().unwrap_or_default()),
            Self::Opened => f.write_str("Opened"),
            Self::Back => f.write_str("Back"),
            Self::Closed => f.write_str("Closed"),
            Self::Woke => f.write_str("Woke"),
            Self::Online => f.write_str("Online"),
            Self::Answer { number, answer } => match answer {
                Ok(body) => write!(f, "Answer({number}, {} bytes)", body.len()),
                Err(lost) => write!(f, "Answer({number}, {lost:?})"),
            },
            Self::Changed(watched) => f.debug_tuple("Changed").field(watched).finish(),
            Self::Pressed(key) => f.debug_tuple("Pressed").field(key).finish(),
            Self::Picked(key) => f.debug_tuple("Picked").field(key).finish(),
            Self::Searched(text) => length(f, "Searched", text),
            Self::Touching(touches) => f.debug_tuple("Touching").field(touches).finish(),
            Self::AddRule(field) => f.debug_tuple("AddRule").field(field).finish(),
            Self::RemoveRule(field) => f.debug_tuple("RemoveRule").field(field).finish(),
            Self::TypedFrom(text) => length(f, "TypedFrom", text),
            Self::EndedFrom => f.write_str("EndedFrom"),
            Self::RemoveFrom(text) => length(f, "RemoveFrom", text),
            Self::TypedSubject(text) => length(f, "TypedSubject", text),
            Self::SawEnd(key) => f.debug_tuple("SawEnd").field(key).finish(),
        }
    }
}
