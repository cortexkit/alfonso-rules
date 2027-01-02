//! Buttons, and the questions that some of them ask first.

use crate::{Change, Fonso, Link, Private, Service, Tokens, chats::Person};

/// A button. [`words::button`](crate::words::button) has its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// What a press does.
    pub does: Does,
    /// How it looks.
    pub look: Look,
    pub(crate) label: Label,
}

impl Button {
    pub(crate) const fn new(label: Label, look: Look, does: Does) -> Self {
        Self { does, look, label }
    }

    /// Whether the check “Verify it’s you” follows a press. The app draws its own sign for it on the button.
    #[must_use]
    pub fn asks_check(&self) -> bool {
        match &self.does {
            Does::Send(change) => change.asks_check() || change.asks_afterwards(),
            // Saving asks for nothing. The change that follows does.
            Does::Save(_) => true,
            Does::Ask(_)
            | Does::Open(_)
            | Does::Connect(_)
            | Does::ShowRequest(_)
            | Does::SetUpGitHub(_) => false,
        }
    }
}

/// How a button looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The one that the page is about.
    Main,
    /// As every other button.
    Plain,
    /// In the color of a no.
    Danger,
}

/// What a press does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Does {
    /// Send this change once. Then hand its answer to [`Change::answered`], or call [`Change::lost`] if none came.
    Send(Change),
    /// Ask this first.
    Ask(Box<Question>),
    /// Open this page in the person's browser, or in the service's own app.
    Open(Link),
    /// Go to [`setup`](crate::setup()) for this service.
    Connect(Service),
    /// Save what stands in the fields in the vault, and go on with [`Tokens::connect`].
    Save(Tokens),
    /// Show the approval card with this id.
    ShowRequest(String),
    /// Go to the setup of the bot on GitHub. Only the computer on which the Fonso lives has it.
    SetUpGitHub(GitHubStep),
}

/// Where the setup on GitHub begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitHubStep {
    /// At its beginning.
    Begin,
    /// Where it was left.
    Continue,
    /// At the page on which the repositories are chosen.
    Repositories,
}

/// A question before something goes. [`words::question`](crate::words::question) has its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// Yes. The other button only closes the question.
    pub yes: Button,
    pub(crate) fonso: Fonso,
    pub(crate) service: Service,
    pub(crate) about: About,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum About {
    /// The bot goes.
    RemoveBot,
    /// The bot goes, and Slack may have made an app that stays there.
    RemoveUnclearBot,
    /// A bot goes that is switched off since a restore. The computer from before may still be using it.
    RemoveRestoredBot,
    /// A setup that was begun goes.
    StopSetup,
    /// The owner isn't who the service thinks.
    NotMe,
    /// Somebody gets every Fonso that has a bot there, now and later.
    AllowAll(Who),
    /// Somebody who has all of them loses this one.
    RemoveOfAll(Who),
    /// The bot gets another Fonso.
    GiveTo(Private),
}

/// Somebody, as the page shows them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Who {
    pub(crate) name: Option<Private>,
    pub(crate) handle: Option<Private>,
    /// The handle stands first, because the person has never confirmed this name.
    pub(crate) is_stranger: bool,
}

impl Who {
    pub(crate) fn of(person: &Person) -> Self {
        Self {
            name: person.name.shown().map(Private::from),
            handle: person
                .handle
                .as_ref()
                .and_then(|handle| handle.shown())
                .map(Private::from),
            is_stranger: matches!(
                person.role,
                crate::chats::Role::Waiting | crate::chats::Role::Ignored
            ),
        }
    }
}

/// The text of a button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Label {
    Connect,
    ConnectNow,
    OpenGitHub,
    OpenService(Service),
    OpenBotFather,
    ChooseServer,
    GoOnInSlack,
    ShowRequest,
    Continue,
    ChooseRepositories,
    SwitchOn,
    ThisIsMe,
    AskNotMe,
    NotMe,
    AllowFor(Private),
    AllowForAll(Service),
    Ignore,
    Remove,
    AskRemovePerson,
    AskRemoveBot,
    AskStopSetup,
    StopSetup,
    GiveTo(Private),
}
