//! What stands behind a row: how the bot is, what can be done, and who can write to it.

use std::cmp::Reverse;

use sentences::Millis;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::{
    Button, Change, Device, Does, Fonso, GitHubStep, Link, Look, Question, Service, Source,
    Sources,
    button::{About, Label, Who},
    chats::{Bot, List, Needs, Person, Reach, Role, State, WhoCanAsk},
    github::{self, Refused},
    page::{Says, chat_says, github_says, open, owner_may_be_confirmed, set_up_github},
};

/// The page behind a bot on Slack, Discord or Telegram. [`words::bot`](crate::words::bot) has its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotPage {
    /// Where it is.
    pub service: Service,
    /// Opens the chat with the bot, or the page on which the next step is done.
    pub open: Option<Button>,
    /// Starts a bot that is switched off since a restore. Its sentence says what has to be sure before.
    pub switch_on: Option<Button>,
    /// “This is me”, as long as the service doesn't know the person.
    pub this_is_me: Option<Button>,
    /// The people, in their order: the person, those who wait, and the allowed ones.
    pub people: Vec<PersonRow>,
    /// The ones whom the person ignores. Only their number stands there, until somebody opens it.
    pub ignored: Vec<PersonRow>,
    /// Asks before the bot is removed.
    pub remove: Button,
    pub(crate) id: String,
    pub(crate) fonso: Fonso,
    pub(crate) says: Says,
    pub(crate) state: State,
    pub(crate) only_owner_asks: bool,
    pub(crate) hides_people: bool,
    pub(crate) nobody_yet: bool,
}

/// Somebody who can write to the Fonso, or would like to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonRow {
    /// By what an app keeps the row between two readings.
    pub key: PersonKey,
    /// In the row. Nobody can be allowed as long as no name can be seen. Slack sends it a moment after the message, so the next list can have it.
    pub buttons: Vec<Button>,
    /// Behind a menu, or a long press.
    pub more: Vec<Button>,
    pub(crate) who: Who,
    pub(crate) role: Role,
    pub(crate) is_for_all: bool,
    pub(crate) since: Option<Millis>,
    pub(crate) other_workspace: bool,
    /// What the owner writes there counts as their request.
    pub(crate) owner_requests: bool,
}

/// Which person a row is about.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersonKey(pub(crate) String);

/// The page behind a bot, by the id in its row. `None` if this Fonso has no such bot any more: then the app goes back.
#[must_use]
pub fn bot(fonso: &Fonso, list: &List, id: &str) -> Option<BotPage> {
    let bot = list.bot(id).filter(|bot| bot.agent == fonso.id)?;
    let service = bot.service;
    let is_known = bot.state != State::Unknown;
    let rows = if is_known {
        people(fonso, list, service)
    } else {
        Vec::new()
    };
    let (ignored, people): (Vec<_>, Vec<_>) =
        rows.into_iter().partition(|row| row.role == Role::Ignored);
    let is_connected = bot.state == State::Connected;
    let unconfirmed = is_connected && !owner_may_be_confirmed(list, service);
    let only_owner = list.who_can_ask == WhoCanAsk::Owner;
    let hides_people = list.hides_people(service);
    Some(BotPage {
        service,
        open: open_button(bot),
        switch_on: switch_on(fonso, bot),
        this_is_me: unconfirmed.then(|| this_is_me(fonso, bot)),
        nobody_yet: unconfirmed
            && !hides_people
            && (only_owner || !people.iter().any(|row| row.role == Role::Allowed)),
        people,
        ignored,
        remove: remove(fonso, bot),
        id: bot.id.clone(),
        fonso: fonso.clone(),
        says: chat_says(list, bot),
        state: bot.state,
        // Without a confirmed owner even the person can't ask.
        only_owner_asks: is_known && only_owner && !unconfirmed,
        hides_people: is_known && hides_people,
    })
}

impl BotPage {
    /// Asks before this bot gets another Fonso. `None` on Slack, where each Fonso has a bot of its own.
    #[must_use]
    pub fn give_to(&self, other: &Fonso) -> Option<Question> {
        if self.service == Service::Slack || other.id == self.fonso.id {
            return None;
        }
        let change = Change::give_to(&self.fonso, self.service, &self.id, &other.id);
        Some(Question {
            yes: Button::new(
                Label::GiveTo(other.name.clone()),
                Look::Main,
                Does::Send(change),
            ),
            fonso: self.fonso.clone(),
            service: self.service,
            about: About::GiveTo(other.name.clone()),
        })
    }
}

/// The button for the page that the service names, or for Slack's list of apps.
pub(crate) fn open_button(bot: &Bot) -> Option<Button> {
    let label = match bot.state {
        State::NotInAServer => Label::ChooseServer,
        State::ApprovalInSlack => Label::GoOnInSlack,
        State::Connected | State::MessageContentOff => Label::OpenService(bot.service),
        State::CreateUnknown => {
            let apps = Link::read("https://api.slack.com/apps");
            return open(Label::OpenService(Service::Slack), apps.as_ref());
        }
        _ => return None,
    };
    open(label, bot.open.as_ref())
}

pub(crate) fn this_is_me(fonso: &Fonso, bot: &Bot) -> Button {
    let change = Change::link_me(fonso, bot.service, &bot.id);
    Button::new(Label::ThisIsMe, Look::Main, Does::Send(change))
}

fn switch_on(fonso: &Fonso, bot: &Bot) -> Option<Button> {
    (bot.state == State::SwitchedOff).then(|| {
        let change = Change::switch_on(fonso, bot.service, &bot.id);
        Button::new(Label::SwitchOn, Look::Main, Does::Send(change))
    })
}

pub(crate) fn remove(fonso: &Fonso, bot: &Bot) -> Button {
    let (ask, yes, about) = match bot.state {
        State::CreateUnknown => (Label::AskRemoveBot, Label::Remove, About::RemoveUnclearBot),
        State::SwitchedOff => (Label::AskRemoveBot, Label::Remove, About::RemoveRestoredBot),
        state if state.needs() == Needs::Step => {
            (Label::AskStopSetup, Label::StopSetup, About::StopSetup)
        }
        _ => (Label::AskRemoveBot, Label::Remove, About::RemoveBot),
    };
    let change = Change::remove_bot(fonso, bot);
    asks(fonso, bot.service, ask, Look::Danger, yes, about, change)
}

fn asks(
    fonso: &Fonso,
    service: Service,
    ask: Label,
    look: Look,
    yes: Label,
    about: About,
    change: Change,
) -> Button {
    let yes_look = if matches!(about, About::AllowAll(_)) {
        Look::Main
    } else {
        Look::Danger
    };
    let question = Question {
        yes: Button::new(yes, yes_look, Does::Send(change)),
        fonso: fonso.clone(),
        service,
        about,
    };
    Button::new(ask, look, Does::Ask(Box::new(question)))
}

fn people(fonso: &Fonso, list: &List, service: Service) -> Vec<PersonRow> {
    let mut all = list.people_of(&fonso.id, service);
    all.sort_by_cached_key(|one| {
        // Who waits stands before the allowed ones, although the role is weaker.
        let place = match one.role {
            Role::Owner => 0,
            Role::Waiting => 1,
            Role::Allowed => 2,
            Role::Ignored => 3,
        };
        let newest_first = match one.role {
            Role::Waiting | Role::Ignored => one.since.map_or(Reverse(i64::MIN), Reverse),
            Role::Owner | Role::Allowed => Reverse(0),
        };
        let name = one.name.shown().map_or_else(String::new, sorted_by);
        (place, newest_first, name, one.id.clone())
    });
    let owner_requests = list
        .offer(service)
        .is_some_and(|offered| offered.owner_requests);
    all.into_iter()
        .map(|one| row(fonso, one, owner_requests))
        .collect()
}

/// “Émile” stands beside “Emil”, and “ada” beside “Ada”.
fn sorted_by(name: &str) -> String {
    name.nfkd()
        .filter(|ch| !is_combining_mark(*ch))
        .flat_map(char::to_lowercase)
        .collect()
}

pub(crate) fn owner(fonso: &Fonso, list: &List, service: Service) -> Option<PersonRow> {
    people(fonso, list, service)
        .into_iter()
        .find(|row| row.role == Role::Owner)
}

fn row(fonso: &Fonso, one: &Person, owner_requests: bool) -> PersonRow {
    let service = one.service;
    let who = Who::of(one);
    let allow = || {
        let change = Change::allow(fonso, one, false);
        Button::new(
            Label::AllowFor(fonso.name.clone()),
            Look::Main,
            Does::Send(change),
        )
    };
    let allow_all = || {
        let label = Label::AllowForAll(service);
        let change = Change::allow(fonso, one, true);
        let about = About::AllowAll(who.clone());
        asks(
            fonso,
            service,
            label.clone(),
            Look::Plain,
            label,
            about,
            change,
        )
    };
    let take_away = Change::remove_person(fonso, one, true);
    let (mut buttons, mut more) = match (one.role, &one.reach) {
        (Role::Owner, _) => {
            let change = Change::remove_person(fonso, one, false);
            let (ask, yes) = (Label::AskNotMe, Label::NotMe);
            (
                vec![asks(
                    fonso,
                    service,
                    ask,
                    Look::Plain,
                    yes,
                    About::NotMe,
                    change,
                )],
                vec![],
            )
        }
        (Role::Waiting, _) => {
            let ignore = Does::Send(Change::ignore(fonso, one));
            (
                vec![Button::new(Label::Ignore, Look::Plain, ignore), allow()],
                vec![allow_all()],
            )
        }
        (Role::Allowed, Reach::All) => {
            let about = About::RemoveOfAll(who.clone());
            let (ask, yes) = (Label::AskRemovePerson, Label::Remove);
            (
                vec![asks(
                    fonso,
                    service,
                    ask,
                    Look::Plain,
                    yes,
                    about,
                    take_away,
                )],
                vec![],
            )
        }
        (Role::Allowed, Reach::These(_)) => (
            vec![Button::new(
                Label::Remove,
                Look::Plain,
                Does::Send(take_away),
            )],
            vec![allow_all()],
        ),
        (Role::Ignored, _) => (vec![allow()], vec![allow_all()]),
    };
    // A yes is for the name that stands there, so there's none for somebody whose name is still missing or can't be seen.
    if one.name.shown().is_none() {
        for all in [&mut buttons, &mut more] {
            all.retain(|one| !matches!(one.label, Label::AllowFor(_) | Label::AllowForAll(_)));
        }
    }
    PersonRow {
        key: PersonKey(one.id.clone()),
        buttons,
        more,
        who,
        role: one.role,
        is_for_all: one.reach == Reach::All,
        since: one.since,
        other_workspace: one.other_workspace,
        owner_requests,
    }
}

/// The page behind the bot on GitHub. [`words::github`](crate::words::github) has its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitHubPage {
    /// What can be done from this device.
    pub buttons: Vec<Button>,
    pub(crate) says: Says,
    pub(crate) fonso: Fonso,
    pub(crate) note: Option<GitHubNote>,
    pub(crate) refused: Vec<Refused>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GitHubNote {
    /// The setup is only on the Fonso's computer.
    GoOnThere,
    ChooseThere,
    /// There's nothing to show yet.
    RequestComes,
}

/// The page behind the bot on GitHub. `None` if there's no bot, or nobody knows: then the app goes back.
#[must_use]
pub fn github_bot(fonso: &Fonso, sources: &Sources<'_>) -> Option<GitHubPage> {
    use github::State;
    let Source::Said(bot) = sources.github else {
        return None;
    };
    let (says, _) = github_says(bot, sources.beside)?;
    let can_here = fonso.device == Device::ItsComputer;
    let mut buttons = Vec::new();
    let mut note = None;
    match &bot.state {
        State::Ready { login, .. } => {
            buttons.extend(open(Label::OpenGitHub, login.page().as_ref()));
        }
        State::SettingUp | State::None if can_here => {
            buttons.push(set_up_github(Label::Continue, GitHubStep::Continue));
        }
        State::SettingUp | State::None => note = Some(GitHubNote::GoOnThere),
        State::NoRepository(_) if can_here => buttons.push(set_up_github(
            Label::ChooseRepositories,
            GitHubStep::Repositories,
        )),
        State::NoRepository(_) => note = Some(GitHubNote::ChooseThere),
        State::Waiting(_) | State::Disabled | State::Moving | State::Elsewhere | State::Unknown => {
        }
    }
    if let Some(waiting) = bot.waiting() {
        match &waiting.card {
            Some(card) => buttons.push(Button::new(
                Label::ShowRequest,
                Look::Main,
                Does::ShowRequest(card.clone()),
            )),
            None => note = Some(GitHubNote::RequestComes),
        }
    }
    Some(GitHubPage {
        buttons,
        says,
        fonso: fonso.clone(),
        note,
        refused: bot.refused.clone(),
    })
}

/// The bots that stay behind when a Fonso moves to another computer. The one on GitHub moves along.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StayBehind {
    pub(crate) bots: u64,
    pub(crate) services: Vec<Service>,
}

/// For the window in which a Fonso is moved. `None` if it has no bots in chats.
#[must_use]
pub fn stay_behind(fonso: &Fonso, list: &List) -> Option<StayBehind> {
    let on = |service| list.bots_of(&fonso.id, service).count() as u64;
    let services: Vec<Service> = Service::ALL
        .into_iter()
        .filter(|service| on(*service) > 0)
        .collect();
    let bots = services.iter().copied().map(on).sum();
    (bots > 0).then_some(StayBehind { bots, services })
}
