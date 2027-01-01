//! What stands on the page “Bot links”.

use crate::{
    Beside, Button, Device, Does, Fonso, GitHubStep, Link, Look, Place, Service, Source, Sources,
    button::Label,
    chats::{Bot, Kind, List, Needs, Offered, Role, State, WhoCanAsk, WorkspaceState},
    github::{self, Login},
    private::Name,
};

/// The page. [`words::page`](crate::words::page) has its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The bots that the Fonso has, in the order that never changes: GitHub, Slack, Discord, Telegram.
    pub rows: Vec<Row>,
    /// Where it can get one.
    pub not_linked: Vec<Offer>,
    /// The number beside “Bot links”: how many rows there are. `None` as long as something wasn't said that could add one.
    pub count: Option<usize>,
    /// How many people wait for a yes to write to this Fonso, each once on a service. The row that leads to this page says it, if nothing worse is
    /// the matter: [`PageWords::needs_you`](crate::words::PageWords::needs_you). Strangers can be among them, so it belongs nowhere else and is
    /// never a notice.
    pub waiting: u64,
    /// Something is being read for the first time.
    pub is_reading: bool,
    pub(crate) silent: Vec<Silent>,
    pub(crate) needs_newer: bool,
    pub(crate) fonso: Fonso,
}

/// A bot of the Fonso. The whole row opens the page behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What the row opens, and by what an app keeps it between two readings.
    pub key: RowKey,
    /// Where the bot is, for the picture.
    pub place: Place,
    /// Something is for the person to do. If the row has no words for it at its end, its sentence says it, and stands in the color of a warning.
    pub needs_person: bool,
    pub(crate) says: Says,
    pub(crate) attention: Option<Attention>,
}

/// Which bot a row is about.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RowKey {
    /// The one on GitHub: [`github_bot`](crate::github_bot()).
    GitHub,
    /// One of the chats, by its id: [`bot`](crate::bot()).
    Chat(String),
}

/// A place where the Fonso has no bot yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// Where, for the picture.
    pub place: Place,
    /// Connects one. Missing where that can't be done now or not from this device.
    pub connect: Option<Button>,
    pub(crate) says: Says,
    /// Below it: where else it can be done, or why not now.
    pub(crate) note: Option<Note>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Note {
    SetUpThere,
    VaultSilent,
}

/// Something that can't be read right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Silent {
    One(Place),
    AllChats,
}

/// At the end of a row, worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Attention {
    ShowItsYou,
    PeopleWait(u64),
    AnswerWaits,
}

/// The sentence of a bot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Says {
    WritesAs(Login, u64),
    WritesUnheard(Login),
    WaitsForAnswer,
    BeingSetUp,
    Unfinished,
    NowhereToWrite(Login),
    SwitchedOff,
    Moves,
    /// Under “Not linked yet”.
    CanHaveOne(Place),
    WritesAsYou,
    InWorkspace(Option<Name>),
    WhoCanWrite(Name, Writers),
    OnServers(u64),
    State(Service, State),
    /// On its row, where [`State::SwitchedOff`] has only a few words. The page behind it says the whole.
    OffSinceRestore(Service),
    /// There is a bot, in a state that this version doesn't know.
    NeedsNewer,
}

/// Who can write to a bot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Writers {
    /// Not everybody could be read.
    NotKnown,
    Nobody,
    OnlyYou,
    YouAnd(u64),
    Others(u64),
}

/// What stands on the page of a Fonso.
#[must_use]
pub fn page(fonso: &Fonso, sources: &Sources<'_>) -> Page {
    let mut page = Page {
        rows: Vec::new(),
        not_linked: Vec::new(),
        count: None,
        waiting: 0,
        is_reading: false,
        silent: Vec::new(),
        needs_newer: false,
        fonso: fonso.clone(),
    };
    match sources.github {
        Source::NotOffered => {}
        Source::Reading => page.is_reading = true,
        Source::Silent => page.silent.push(Silent::One(Place::GitHub)),
        Source::Said(bot) => on_github(&mut page, bot, sources.beside),
    }
    match sources.chats {
        Source::NotOffered => {}
        Source::Reading => page.is_reading = true,
        Source::Silent => page.silent.push(Silent::AllChats),
        Source::Said(list) => {
            for service in Service::ALL {
                on_chat(&mut page, list, service);
            }
            page.needs_newer = list
                .unread
                .iter()
                // A bot of another Fonso stands on that one's page.
                .any(|one| one.what != Kind::Bot || one.may_be_of(&fonso.id));
        }
    }
    let knows_all = !page.is_reading && page.silent.is_empty() && !page.needs_newer;
    page.count = knows_all.then_some(page.rows.len());
    page
}

fn on_github(page: &mut Page, bot: &github::Bot, beside: Beside) {
    match github_says(bot, beside) {
        Some((says, needs_person)) => page.rows.push(Row {
            key: RowKey::GitHub,
            place: Place::GitHub,
            attention: (bot.waiting().is_some() && !needs_person).then_some(Attention::AnswerWaits),
            needs_person: needs_person || bot.waiting().is_some(),
            says,
        }),
        None if matches!(bot.state, github::State::None) => {
            let can_here = page.fonso.device == Device::ItsComputer;
            page.not_linked.push(Offer {
                place: Place::GitHub,
                connect: can_here.then(|| set_up_github(Label::Connect, GitHubStep::Begin)),
                says: if beside.writes_as_person {
                    Says::WritesAsYou
                } else {
                    Says::CanHaveOne(Place::GitHub)
                },
                note: (!can_here).then_some(Note::SetUpThere),
            });
        }
        // The Fonso lives on another computer than the one that was asked, and nobody has said how its bot is.
        None => page.silent.push(Silent::One(Place::GitHub)),
    }
}

/// The sentence of a bot on GitHub, and whether it's one that needs the person. `None` if there's no bot or nobody knows.
pub(crate) fn github_says(bot: &github::Bot, beside: Beside) -> Option<(Says, bool)> {
    use github::State;
    Some(match &bot.state {
        State::None | State::SettingUp if beside.setting_up => (Says::BeingSetUp, true),
        State::None | State::Elsewhere => return None,
        State::SettingUp => (Says::Unfinished, true),
        State::Waiting(_) => (Says::WaitsForAnswer, true),
        State::Ready { login, .. } if beside.unheard => (Says::WritesUnheard(login.clone()), false),
        State::Ready {
            login,
            repositories,
            ..
        } => (Says::WritesAs(login.clone(), *repositories), false),
        State::NoRepository(login) => (Says::NowhereToWrite(login.clone()), true),
        State::Disabled => (Says::SwitchedOff, false),
        State::Moving => (Says::Moves, false),
        State::Unknown => (Says::NeedsNewer, false),
    })
}

pub(crate) fn set_up_github(label: Label, step: GitHubStep) -> Button {
    Button::new(label, Look::Plain, Does::SetUpGitHub(step))
}

fn on_chat(page: &mut Page, list: &List, service: Service) {
    let fonso = page.fonso.clone();
    let rows = page.rows.len();
    page.rows
        .extend(list.bots_of(&fonso.id, service).map(|bot| {
            let attention = attention(list, bot);
            Row {
                key: RowKey::Chat(bot.id.clone()),
                place: Place::Chat(service),
                needs_person: bot.state.needs() != Needs::Nothing || attention.is_some(),
                says: match bot.state {
                    State::SwitchedOff => Says::OffSinceRestore(service),
                    _ => chat_says(list, bot),
                },
                attention,
            }
        }));
    if page.rows.len() > rows {
        let people = list.people_of(&fonso.id, service);
        let waiting = people.iter().filter(|one| one.role == Role::Waiting);
        page.waiting += waiting.count() as u64;
    }
    if page.rows.len() > rows || list.may_hide_a_bot(&fonso.id, service) {
        return;
    }
    let Some(offered) = list.offer(service) else {
        let hidden = |one: &crate::chats::Unread| one.what == Kind::Offer && one.may_be_on(service);
        if list.unread.iter().any(hidden) {
            page.silent.push(Silent::One(Place::Chat(service)));
        }
        return;
    };
    let is_silent = vault_is_silent(offered);
    page.not_linked.push(Offer {
        place: Place::Chat(service),
        connect: (!is_silent)
            .then(|| Button::new(Label::Connect, Look::Plain, Does::Connect(service))),
        says: Says::CanHaveOne(Place::Chat(service)),
        note: is_silent.then_some(Note::VaultSilent),
    });
}

/// No new bot can be made in the workspace right now.
pub(crate) fn vault_is_silent(offered: &Offered) -> bool {
    offered
        .workspace
        .as_ref()
        .is_some_and(|one| one.state == WorkspaceState::VaultUnavailable)
}

/// The words at the end of a bot's row. Where the bot stopped or misses a step, its own sentence says so, and nothing else matters as much.
pub(crate) fn attention(list: &List, bot: &Bot) -> Option<Attention> {
    if bot.state.needs() != Needs::Nothing || bot.state == State::Unknown {
        return None;
    }
    if bot.state == State::Connected && !owner_may_be_confirmed(list, bot.service) {
        return Some(Attention::ShowItsYou);
    }
    let waiting = count(list, bot, Role::Waiting);
    (waiting > 0).then_some(Attention::PeopleWait(waiting))
}

/// `false` only if the service says that it doesn't know the person.
pub(crate) fn owner_may_be_confirmed(list: &List, service: Service) -> bool {
    list.offer(service)
        .is_none_or(|offered| offered.owner_confirmed)
}

fn count(list: &List, bot: &Bot, role: Role) -> u64 {
    let all = list.people_of(&bot.agent, bot.service);
    all.iter().filter(|one| one.role == role).count() as u64
}

/// The sentence of a bot in a chat.
pub(crate) fn chat_says(list: &List, bot: &Bot) -> Says {
    match bot.state {
        State::Connected => {}
        State::Unknown => return Says::NeedsNewer,
        state => return Says::State(bot.service, state),
    }
    match bot.service {
        Service::Slack => {
            let of_all = || {
                list.offer(Service::Slack)?
                    .workspace
                    .as_ref()?
                    .name
                    .as_ref()
            };
            Says::InWorkspace(bot.workspace.as_ref().or_else(of_all).cloned())
        }
        Service::Discord => match bot.servers {
            Some(servers @ 1..) => Says::OnServers(servers),
            _ => Says::State(bot.service, bot.state),
        },
        Service::Telegram => match &bot.handle {
            Some(handle) if handle.shown().is_some() => {
                Says::WhoCanWrite(handle.clone(), writers(list, bot))
            }
            _ => Says::State(bot.service, bot.state),
        },
    }
}

/// Never fewer people than there can be: if somebody can't be read, nobody is counted.
fn writers(list: &List, bot: &Bot) -> Writers {
    let Some(offered) = list.offer(bot.service) else {
        return Writers::NotKnown;
    };
    let allowed = match list.who_can_ask {
        WhoCanAsk::Unknown => return Writers::NotKnown,
        WhoCanAsk::Owner => 0,
        WhoCanAsk::Allowed if list.hides_people(bot.service) => return Writers::NotKnown,
        WhoCanAsk::Allowed => count(list, bot, Role::Allowed),
    };
    match (offered.owner_confirmed, allowed) {
        (true, 0) => Writers::OnlyYou,
        (true, others) => Writers::YouAnd(others),
        (false, 0) => Writers::Nobody,
        (false, others) => Writers::Others(others),
    }
}

/// A page that stands in this crate. Each of them passes the same check as one from a service.
pub(crate) fn open(label: Label, link: Option<&Link>) -> Option<Button> {
    Some(Button::new(label, Look::Plain, Does::Open(link?.clone())))
}
