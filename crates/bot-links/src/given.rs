//! What the app hands in: the Fonso, the device, and what each service has said.

use crate::{Private, chats::List, github::Bot};

/// A place where a Fonso can have a bot, in the order in which they always stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// GitHub.
    GitHub,
    /// One of the chats.
    Chat(Service),
}

/// A service for chats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Service {
    /// Slack.
    Slack,
    /// Discord.
    Discord,
    /// Telegram.
    Telegram,
}

impl Service {
    /// All of them, in the order in which they always stand.
    pub const ALL: [Self; 3] = [Self::Slack, Self::Discord, Self::Telegram];

    /// Its name, the same in every language.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Slack => "Slack",
            Self::Discord => "Discord",
            Self::Telegram => "Telegram",
        }
    }

    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Slack => "slack",
            Self::Discord => "discord",
            Self::Telegram => "telegram",
        }
    }

    pub(crate) fn read(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.id() == id)
    }
}

/// The device that shows the page, seen from the Fonso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// The computer on which the Fonso lives. Only there a bot on GitHub can be set up.
    ItsComputer,
    /// Another computer.
    OtherComputer,
    /// A phone or a tablet.
    Phone,
}

/// A computer of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its id, which the pieces of a sentence carry.
    pub id: String,
    /// What the person calls it. Empty if the app doesn't know.
    pub name: Private,
}

/// The Fonso whose page it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id, the `agent_id` of the services.
    pub id: String,
    /// Its name.
    pub name: Private,
    /// The computer on which it lives. Both services are asked there.
    pub computer: Computer,
    /// The device that shows the page.
    pub device: Device,
}

/// What is known of a service's answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Source<'a, T> {
    /// The computer doesn't offer this at all. Then nothing stands there about it.
    NotOffered,
    /// It was asked for the first time and hasn't answered yet.
    Reading,
    /// It didn't answer, or its answer can't be read. That never means that there is no bot.
    Silent,
    /// What it said.
    Said(&'a T),
}

// Derived, both would ask that the answer itself can be copied. It's only a reference to one.
impl<T> Clone for Source<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Source<'_, T> {}

impl<'a, T> Source<'a, T> {
    /// What an answer is worth once it has come: `None` from a reader means that nobody knows.
    #[must_use]
    pub const fn from_read(read: Option<&'a T>) -> Self {
        match read {
            Some(said) => Self::Said(said),
            None => Self::Silent,
        }
    }
}

/// What only Alfonso on the Fonso's computer knows about its bot on GitHub. On every other device all of them are `false`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Beside {
    /// A key of the person is saved, and the Fonso writes with it.
    pub writes_as_person: bool,
    /// Notices about new comments don't arrive.
    pub unheard: bool,
    /// The setup runs right now, perhaps before the service has heard of it.
    pub setting_up: bool,
}

/// Everything that is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sources<'a> {
    /// The answer of `github.bot`.
    pub github: Source<'a, Bot>,
    /// The answer of `chat_bots.list`. It's [`Source::NotOffered`] unless the catalog has [`CHAT_BOTS_PAGE`](crate::CHAT_BOTS_PAGE) for that computer.
    pub chats: Source<'a, List>,
    /// What stands beside the bot on GitHub.
    pub beside: Beside,
}
