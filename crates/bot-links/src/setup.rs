//! How far a bot in a chat is set up, and what comes next.

use crate::{
    Button, Does, Fonso, Link, Look, PersonRow, Service, Tokens,
    behind::{open_button, owner, remove, this_is_me},
    button::Label,
    chats::{Bot, List, Needs, Offered, State, WorkspaceState},
    page::{open, owner_may_be_confirmed},
    private::Name,
};

/// The page that connects a bot. [`words::setup`](crate::words::setup) has its text.
///
/// The computer remembers everything from the saved token on, so a page that was closed goes on where it was. What comes before that isn't
/// remembered by anybody, and the page begins anew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setup {
    /// Where.
    pub service: Service,
    /// All steps. One that can't be done yet stands dimmed in its place.
    pub steps: Vec<Step>,
    /// Who the service thinks the person is, once “This is me” is done, with “Not me…” beside it. Below the last step.
    pub you: Option<PersonRow>,
    /// “Stop setting up…”, once there is something to stop.
    pub stop: Option<Button>,
    /// Nothing is left to do.
    pub is_done: bool,
    pub(crate) fonso: Fonso,
    pub(crate) trouble: Option<Trouble>,
}

/// Above the steps: why it can't go on by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    Bot(State),
    WorkspaceRefused,
    VaultSilent,
}

/// One step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// How it stands.
    pub standing: Standing,
    /// What can be done. For [`Does::Save`] the fields stand above it.
    pub button: Option<Button>,
    pub(crate) what: What,
}

/// How a step stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It has a check mark.
    Done,
    /// It can be done now. The first two are that at the same time, because nobody knows whether the bot was made already.
    Now,
    /// Another one comes first. It's dimmed.
    Later,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// The bot, or Slack's app for the workspace, is made on the service's own page.
    Make,
    /// Its tokens are pasted.
    Paste,
    /// Slack: the Fonso gets a bot of its own in this workspace.
    OwnBot(Option<Name>),
    /// The same, while Slack waits for somebody's yes.
    Approval(Option<Name>),
    /// Discord: a server.
    Server,
    /// The service learns who the person is.
    ShowMe,
}

/// How far a Fonso's bot on a service is. `None` if it can't have one there, or if nobody can say so right now.
///
/// If it has several there, this is about one that isn't finished.
#[must_use]
pub fn setup(fonso: &Fonso, list: &List, service: Service) -> Option<Setup> {
    let offered = list.offer(service);
    let bot = unfinished(fonso, list, service);
    if bot.is_none() && (offered.is_none() || list.may_hide_a_bot(&fonso.id, service)) {
        return None;
    }
    let mut steps = match service {
        Service::Slack => in_slack(fonso, list, offered, bot),
        Service::Discord | Service::Telegram => with_own_token(fonso, list, service, bot),
    };
    let knows_me = owner_may_be_confirmed(list, service);
    let connected = bot.filter(|bot| bot.state == State::Connected);
    steps.push(Step {
        standing: match connected {
            _ if knows_me => Standing::Done,
            Some(_) => Standing::Now,
            None => Standing::Later,
        },
        button: connected
            .filter(|_| !knows_me)
            .map(|bot| this_is_me(fonso, bot)),
        what: What::ShowMe,
    });
    // All steps can be done, and the bot stops afterwards: its token isn't taken any more, or a restore has switched it off.
    let is_connected = bot.is_some_and(|bot| bot.state == State::Connected);
    Some(Setup {
        service,
        is_done: is_connected && steps.iter().all(|step| step.standing == Standing::Done),
        steps,
        you: knows_me.then(|| owner(fonso, list, service)).flatten(),
        stop: bot
            .filter(|bot| bot.state != State::Connected)
            .map(|bot| remove(fonso, bot)),
        fonso: fonso.clone(),
        trouble: trouble(offered, bot),
    })
}

/// The bot that the page is about: one that misses a step, otherwise one that stopped or is on its way, and last one that's connected.
fn unfinished<'a>(fonso: &'a Fonso, list: &'a List, service: Service) -> Option<&'a Bot> {
    list.bots_of(&fonso.id, service)
        .min_by_key(|bot| match bot.state.needs() {
            Needs::Step => 0,
            Needs::Help => 1,
            Needs::Nothing if bot.state != State::Connected => 2,
            Needs::Nothing => 3,
        })
}

fn trouble(offered: Option<&Offered>, bot: Option<&Bot>) -> Option<Trouble> {
    match bot.map(|bot| bot.state) {
        // These two stand in the step itself.
        Some(State::Connected | State::NotInAServer | State::ApprovalInSlack) => None,
        Some(state) => Some(Trouble::Bot(state)),
        None => match offered?.workspace.as_ref()?.state {
            WorkspaceState::TokenRefused => Some(Trouble::WorkspaceRefused),
            WorkspaceState::VaultUnavailable => Some(Trouble::VaultSilent),
            WorkspaceState::NotConnected | WorkspaceState::Connected => None,
        },
    }
}

fn paste(tokens: Tokens, standing: Standing) -> Step {
    Step {
        standing,
        button: (standing == Standing::Now)
            .then(|| Button::new(Label::ConnectNow, Look::Main, Does::Save(tokens))),
        what: What::Paste,
    }
}

fn with_own_token(fonso: &Fonso, list: &List, service: Service, bot: Option<&Bot>) -> Vec<Step> {
    let (label, page) = match service {
        Service::Telegram => (Label::OpenBotFather, "https://t.me/BotFather"),
        _ => (
            Label::OpenService(service),
            "https://discord.com/developers/applications",
        ),
    };
    let make = match bot {
        None => Step {
            standing: Standing::Now,
            button: open(label, Link::read(page).as_ref()),
            what: What::Make,
        },
        // The switch on the bot's own page is a part of making it, so this step isn't done after all.
        Some(bot) if bot.state == State::MessageContentOff => Step {
            standing: Standing::Now,
            button: open_button(bot),
            what: What::Make,
        },
        Some(_) => done(What::Make),
    };
    let standing = if bot.is_some() {
        Standing::Done
    } else {
        Standing::Now
    };
    let mut steps = vec![make, paste(Tokens::of_bot(fonso, list, service), standing)];
    if service == Service::Discord {
        steps.push(server(bot));
    }
    steps
}

fn server(bot: Option<&Bot>) -> Step {
    let standing = match bot {
        Some(bot) if bot.state == State::NotInAServer => Standing::Now,
        Some(bot) if bot.state == State::Connected || bot.servers.is_some_and(|all| all > 0) => {
            Standing::Done
        }
        _ => Standing::Later,
    };
    Step {
        standing,
        button: bot
            .filter(|_| standing == Standing::Now)
            .and_then(open_button),
        what: What::Server,
    }
}

const fn done(what: What) -> Step {
    Step {
        standing: Standing::Done,
        button: None,
        what,
    }
}

fn in_slack(fonso: &Fonso, list: &List, offered: Option<&Offered>, bot: Option<&Bot>) -> Vec<Step> {
    let workspace = offered.and_then(|offered| offered.workspace.as_ref());
    let state = workspace.map(|one| one.state);
    // The Fonsos' own bots go on without the workspace's tokens, so a bot that exists has these steps behind it.
    let asks_tokens = bot.is_none()
        && matches!(
            state,
            Some(WorkspaceState::NotConnected | WorkspaceState::TokenRefused)
        );
    let standing = match state {
        _ if asks_tokens => Standing::Now,
        // Whether these tokens are good can't be said without the vault, and there's nothing that the person can do.
        Some(WorkspaceState::VaultUnavailable) if bot.is_none() => Standing::Later,
        _ => Standing::Done,
    };
    let make = Step {
        standing,
        button: workspace
            .filter(|_| asks_tokens)
            .and_then(|one| open(Label::OpenService(Service::Slack), one.create.as_ref())),
        what: What::Make,
    };
    let paste = paste(Tokens::of_workspace(fonso, list), standing);
    let name = bot
        .and_then(|bot| bot.workspace.clone())
        .or_else(|| workspace.and_then(|one| one.name.clone()));
    let own = match bot {
        None if state == Some(WorkspaceState::Connected) => {
            let change = crate::Change::connect_own(fonso, list);
            Step {
                standing: Standing::Now,
                button: Some(Button::new(
                    Label::ConnectNow,
                    Look::Main,
                    Does::Send(change),
                )),
                what: What::OwnBot(name),
            }
        }
        None => Step {
            standing: Standing::Later,
            button: None,
            what: What::OwnBot(name),
        },
        Some(bot) if bot.state == State::ApprovalInSlack => Step {
            standing: Standing::Now,
            button: open_button(bot),
            what: What::Approval(name),
        },
        Some(bot) if bot.state == State::Connected => done(What::OwnBot(name)),
        // It's on its way or stopped, and the sentence above the steps says which.
        Some(_) => Step {
            standing: Standing::Later,
            button: None,
            what: What::OwnBot(name),
        },
    };
    vec![make, paste, own]
}
