//! What a press sends, and what came of it.

use std::{fmt, time::Duration};

use sentences::Millis;
use serde_json::{Value, json};

use crate::{
    Device, Fonso, Link, PersonKey, Private, Service,
    button::Who,
    chats::{Bot, Kind, List, Person, Reach, Role, State, WorkspaceState},
    label, read,
};

/// The id of Chat Bots in a computer's catalog.
const CHAT_BOTS: &str = "wernicke";
/// The id of the Credential Vault.
const VAULT: &str = "claustrum";

/// Something that a press changes.
///
/// 1. Send [`Change::request`] **once**.
/// 2. Hand what came back to [`Change::answered`]. If nothing came, read the list on a fresh connection and hand it to [`Change::lost`].
/// 3. Do what [`After`] says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    what: What,
    service: Service,
    fonso: Fonso,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum What {
    /// A bot with a token of its own. `before` are the Fonso's bots from before the press.
    Connect {
        saved: Saved,
        before: Vec<String>,
    },
    /// Slack, once for the whole workspace.
    ConnectWorkspace {
        saved: Saved,
    },
    /// The Fonso's own bot in a workspace that's connected.
    ConnectOwn {
        before: Vec<String>,
    },
    GiveTo {
        bot: String,
        agent: String,
    },
    RemoveBot {
        bot: String,
        /// The entry in the vault that nobody needs afterwards, as the list had it.
        credential: Option<Private>,
        /// The bot is switched off since a restore. The computers of an account share its saved token, and the old one may still need it, so the
        /// entry is never deleted, also if the answer has its id.
        keeps_token: bool,
        /// A phone is asked before it deletes the entry, and a computer isn't.
        then_asks: bool,
    },
    /// Starts a bot that is switched off since a restore.
    SwitchOn {
        bot: String,
    },
    LinkMe {
        bot: String,
    },
    Allow {
        person: String,
        all: bool,
        name: Private,
        handle: Option<Private>,
    },
    Ignore {
        person: String,
    },
    RemovePerson {
        person: String,
        who: Who,
        /// Only from this Fonso. Otherwise from all, which is for the owner.
        only_here: bool,
    },
    TakeBack(Saved),
}

/// What to send.
#[derive(Clone, PartialEq, Eq)]
pub struct Request {
    /// The id of the part of CortexKit that gets it, on the computer on which the Fonso lives. For the vault it's the one in which the token
    /// was saved.
    pub part: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The whole body as JSON: `{"method": …, "params": {…}}`, the same form on this computer and on the way to another one.
    pub body: String,
    /// How long the app waits for an answer at least. The person needs time for a check.
    pub wait: Duration,
}

/// Without the body: it can have somebody's name in it.
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Request")
            .field("part", &self.part)
            .field("operation", &self.operation)
            .finish_non_exhaustive()
    }
}

/// What came of a change, and what the app does now. [`words::after`](crate::words::after) has its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct After {
    /// What to do about the list.
    pub then: Then,
    /// What the button sends when somebody presses it once more. **Never send it without a press.** `None` if the page has the right buttons.
    pub again: Option<Change>,
    /// Send this now, without a press and without a check: it takes a token that nobody can use out of the vault.
    pub take_back: Option<Change>,
    /// Delete this entry in the vault now. If that fails, show [`words::token_left`](crate::words::token_left).
    pub delete: Option<Private>,
    /// The code of “This is me”.
    pub code: Option<Code>,
    /// The row of this person is the place for the text. Otherwise it's the page.
    pub beside: Option<PersonKey>,
    pub(crate) says: Vec<Told>,
    pub(crate) change: Change,
}

/// What an app does about the list after an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    /// Nothing.
    Nothing,
    /// Read it and draw the page anew.
    Read,
    /// Nobody knows what came of the change. Read it on a fresh connection and hand it to [`Change::lost`].
    ReadAndAsk,
}

/// A sentence after a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Told {
    NotSent,
    NoAnswer,
    StartedGoesOn,
    ErasePending,
    TokenStays,
    TokenMayStay,
    OnlyPaired,
    NotVerified,
    BadRequest,
    Gone,
    FonsoUnknown,
    ConnectedAlready,
    TokenRefused,
    WorkspaceRefused,
    TokenMissing,
    VaultSilent,
    ServiceUnreachable,
    OneFonsoPerApp,
    NoWorkspace,
    PersonChanged,
    BotIsOff,
    OwnerIsForAll,
    StoreDamaged,
    Unknown,
}

/// An entry that the vault has just saved. The token itself never comes here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    id: Private,
    incarnation: Option<String>,
}

impl Saved {
    /// The id that the vault has answered, and its `incarnation`. Without `key-take-back/v1` in the vault's `provides`, hand in no incarnation:
    /// then nothing can be taken back.
    #[must_use]
    pub fn new(id: &str, incarnation: Option<&str>) -> Self {
        Self {
            id: id.into(),
            incarnation: incarnation.map(str::to_owned),
        }
    }
}

/// What the vault's own form asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    /// The vault's id for this kind of entry.
    pub provider: &'static str,
    /// The names of its fields, in the order in which they stand there.
    pub fields: &'static [&'static str],
}

/// The entry in the vault that holds the tokens for a service.
#[must_use]
pub const fn tokens(service: Service) -> Form {
    match service {
        Service::Slack => Form {
            provider: "slack-bot",
            fields: &["user_token", "bot_token", "app_token"],
        },
        Service::Discord => Form {
            provider: "discord-bot",
            fields: &["bot_token"],
        },
        Service::Telegram => Form {
            provider: "telegram-bot",
            fields: &["bot_token"],
        },
    }
}

/// Tokens that are about to be pasted, and what they're for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tokens {
    service: Service,
    fonso: Fonso,
    /// The bots that the Fonso had there when the page was drawn. A new one shows that a connect has arrived.
    before: Vec<String>,
}

fn bots_before(fonso: &Fonso, list: &List, service: Service) -> Vec<String> {
    let all = list.bots_of(&fonso.id, service);
    all.map(|bot| bot.id.clone()).collect()
}

impl Tokens {
    pub(crate) fn of_bot(fonso: &Fonso, list: &List, service: Service) -> Self {
        Self {
            service,
            fonso: fonso.clone(),
            before: bots_before(fonso, list, service),
        }
    }

    pub(crate) fn of_workspace(fonso: &Fonso, list: &List) -> Self {
        Self::of_bot(fonso, list, Service::Slack)
    }

    /// What the vault's form asks for.
    #[must_use]
    pub const fn form(&self) -> Form {
        tokens(self.service)
    }

    /// The label under which they're saved. `taken` are the labels that the vault has for this provider.
    #[must_use]
    pub fn label(&self, taken: &[&str]) -> String {
        // Those for Slack are for a workspace and for all Fonsos in it, so none of them gives its name.
        let name = match self.service {
            Service::Slack => "",
            Service::Discord | Service::Telegram => self.fonso.name.as_str(),
        };
        label(self.service, name, taken)
    }

    /// What to send as soon as the vault has saved them.
    #[must_use]
    pub fn connect(&self, saved: Saved) -> Change {
        let before = self.before.clone();
        self.change(match self.service {
            Service::Slack => What::ConnectWorkspace { saved },
            Service::Discord | Service::Telegram => What::Connect { saved, before },
        })
    }

    /// When somebody leaves the page after saving and before the bot is connected: send this, so that the entry goes again.
    ///
    /// `None` if something uses the entry, and if nobody can say that nothing does. `list` is read after the last [`Change`] has ended.
    #[must_use]
    pub fn leave(&self, saved: &Saved, list: &List) -> Option<Change> {
        let is_used = list
            .bots
            .iter()
            .any(|bot| bot.credential.as_ref() == Some(&saved.id));
        let connect = self.connect(saved.clone());
        let may_be_used = list.unread.iter().any(|one| one.what != Kind::Person);
        if is_used || may_be_used || connect.stands_in(list) {
            return None;
        }
        Change::take_back(&self.fonso, self.service, saved)
    }

    fn change(&self, what: What) -> Change {
        Change {
            what,
            service: self.service,
            fonso: self.fonso.clone(),
        }
    }
}

/// The code of “This is me”. Its `Debug` doesn't say it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    pub(crate) code: Private,
    /// On Telegram: the chat with the bot, in which the person only presses Start. Open it. Without it the code is written by hand.
    pub open: Option<Link>,
    /// When it ends, on the app's steady clock.
    pub until: Millis,
}

impl Code {
    /// `now` is on the app's steady clock, because the time of day on the two computers can differ.
    fn read(value: &Value, now: Millis) -> Option<Self> {
        let code = read::text(value, "code")?;
        let is_plain = code.len() <= 64 && code.bytes().all(|byte| byte.is_ascii_graphic());
        let left = value.get("expires_in_ms")?.as_i64().filter(|ms| *ms > 0)?;
        is_plain.then(|| Self {
            code: code.into(),
            open: read::text(value, "open_url").and_then(Link::read),
            until: now.saturating_add(left),
        })
    }

    /// The code, to show it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.code
    }

    /// Whether it's still good. Afterwards it goes from the page, and only a press brings a new one.
    #[must_use]
    pub const fn is_good(&self, now: Millis) -> bool {
        now < self.until
    }
}

impl Change {
    fn of(fonso: &Fonso, service: Service, what: What) -> Self {
        Self {
            what,
            service,
            fonso: fonso.clone(),
        }
    }

    pub(crate) fn connect_own(fonso: &Fonso, list: &List) -> Self {
        let before = bots_before(fonso, list, Service::Slack);
        Self::of(fonso, Service::Slack, What::ConnectOwn { before })
    }

    pub(crate) fn give_to(fonso: &Fonso, service: Service, bot: &str, agent: &str) -> Self {
        let (bot, agent) = (bot.to_owned(), agent.to_owned());
        Self::of(fonso, service, What::GiveTo { bot, agent })
    }

    pub(crate) fn remove_bot(fonso: &Fonso, bot: &Bot) -> Self {
        let keeps_token = bot.state == State::SwitchedOff;
        // For Slack the computer deletes the tokens itself. An entry that stood there would be the one of the whole workspace.
        let credential = bot
            .credential
            .clone()
            .filter(|_| bot.service != Service::Slack && !keeps_token);
        let bot_id = bot.id.clone();
        let what = What::RemoveBot {
            bot: bot_id,
            then_asks: credential.is_some() && fonso.device == Device::Phone,
            credential,
            keeps_token,
        };
        Self::of(fonso, bot.service, what)
    }

    pub(crate) fn switch_on(fonso: &Fonso, service: Service, bot: &str) -> Self {
        let bot = bot.to_owned();
        Self::of(fonso, service, What::SwitchOn { bot })
    }

    pub(crate) fn link_me(fonso: &Fonso, service: Service, bot: &str) -> Self {
        let bot = bot.to_owned();
        Self::of(fonso, service, What::LinkMe { bot })
    }

    pub(crate) fn allow(fonso: &Fonso, person: &Person, all: bool) -> Self {
        let what = What::Allow {
            person: person.id.clone(),
            all,
            name: person.name.raw().into(),
            handle: person.handle.as_ref().map(|handle| handle.raw().into()),
        };
        Self::of(fonso, person.service, what)
    }

    pub(crate) fn ignore(fonso: &Fonso, person: &Person) -> Self {
        let id = person.id.clone();
        Self::of(fonso, person.service, What::Ignore { person: id })
    }

    pub(crate) fn remove_person(fonso: &Fonso, person: &Person, only_here: bool) -> Self {
        let what = What::RemovePerson {
            person: person.id.clone(),
            who: Who::of(person),
            only_here,
        };
        Self::of(fonso, person.service, what)
    }

    /// Takes a token out of the vault again that was saved a moment ago. `None` if this vault can't do that.
    fn take_back(fonso: &Fonso, service: Service, saved: &Saved) -> Option<Self> {
        saved.incarnation.as_ref()?;
        Some(Self::of(fonso, service, What::TakeBack(saved.clone())))
    }

    /// Whether the check “Verify it’s you” belongs to it: for everything that lets somebody in or starts a bot. Taking away never
    /// asks, but what follows it can: see [`asks_afterwards`](Self::asks_afterwards).
    #[must_use]
    pub const fn asks_check(&self) -> bool {
        matches!(
            self.what,
            What::Connect { .. }
                | What::ConnectWorkspace { .. }
                | What::ConnectOwn { .. }
                | What::SwitchOn { .. }
                | What::LinkMe { .. }
                | What::Allow { .. }
        )
    }

    /// Whether the check comes with the next step, which the same press leads to: on a phone, [`After::delete`] asks. The question for that
    /// belongs to the vault and not to this change, so an app doesn't wait for one while this change is out.
    #[must_use]
    pub const fn asks_afterwards(&self) -> bool {
        matches!(
            self.what,
            What::RemoveBot {
                then_asks: true,
                ..
            }
        )
    }

    /// What to send.
    #[must_use]
    pub fn request(&self) -> Request {
        let agent = self.fonso.id.as_str();
        let service = self.service.id();
        let (operation, body) = match &self.what {
            What::Connect { saved, .. } => (
                "chat_bots.connect",
                json!({"service": service, "agent_id": agent, "credential": saved.id.as_str()}),
            ),
            What::ConnectWorkspace { saved } => (
                "chat_bots.connect",
                json!({"service": service, "credential": saved.id.as_str()}),
            ),
            What::ConnectOwn { .. } => (
                "chat_bots.connect",
                json!({"service": service, "agent_id": agent}),
            ),
            What::GiveTo { bot, agent } => (
                "chat_bots.set_agent",
                json!({"bot_id": bot, "agent_id": agent}),
            ),
            What::RemoveBot { bot, .. } => ("chat_bots.remove", json!({"bot_id": bot})),
            What::SwitchOn { bot } => ("chat_bots.switch_on", json!({"bot_id": bot})),
            What::LinkMe { bot } => ("chat_people.link_me", json!({"bot_id": bot})),
            What::Allow {
                person,
                all,
                name,
                handle,
            } => {
                let mut shown = json!({"name": name.as_str()});
                if let (Some(handle), Some(shown)) = (handle, shown.as_object_mut()) {
                    shown.insert("handle".to_owned(), handle.as_str().into());
                }
                let body = if *all {
                    json!({"person_id": person, "all": true, "shown": shown})
                } else {
                    json!({"person_id": person, "agent_id": agent, "shown": shown})
                };
                ("chat_people.allow", body)
            }
            What::Ignore { person } => ("chat_people.ignore", json!({"person_id": person})),
            What::RemovePerson {
                person,
                only_here: true,
                ..
            } => (
                "chat_people.remove",
                json!({"person_id": person, "agent_id": agent}),
            ),
            What::RemovePerson { person, .. } => {
                ("chat_people.remove", json!({"person_id": person}))
            }
            What::TakeBack(saved) => (
                "key.take_back",
                json!({"id": saved.id.as_str(), "incarnation": saved.incarnation}),
            ),
        };
        let is_vault = matches!(self.what, What::TakeBack(_));
        Request {
            part: if is_vault { VAULT } else { CHAT_BOTS },
            operation,
            // Connected Devices reads the operation from `method`, so a call in any other form never reaches another computer.
            body: json!({"method": operation, "params": body}).to_string(),
            wait: Duration::from_secs(if self.asks_check() { 300 } else { 60 }),
        }
    }

    /// Whether the list shows that this has happened. In doubt it says no: then the page shows how it is, and the button is there again.
    #[must_use]
    pub fn stands_in(&self, list: &List) -> bool {
        let agent = self.fonso.id.as_str();
        let roles = |person: &str| -> Vec<(Role, bool)> {
            let all = list.people.iter().filter(|one| one.id == person);
            all.map(|one| (one.role, one.reach.has(agent))).collect()
        };
        match &self.what {
            What::Connect { saved, before } => list
                .bots_of(agent, self.service)
                .any(|bot| bot.credential.as_ref() == Some(&saved.id) || !before.contains(&bot.id)),
            What::ConnectOwn { before } => list
                .bots_of(agent, self.service)
                .any(|bot| !before.contains(&bot.id)),
            What::ConnectWorkspace { .. } => list
                .offer(self.service)
                .and_then(|offered| offered.workspace.as_ref())
                .is_some_and(|one| one.state == WorkspaceState::Connected),
            What::GiveTo { bot, agent } => list.bot(bot).is_some_and(|bot| bot.agent == *agent),
            What::RemoveBot { bot, .. } => {
                list.bot(bot).is_none() && !list.may_hide(Kind::Bot, bot)
            }
            // In a state that this version doesn't know it may be off all the same.
            What::SwitchOn { bot } => list
                .bot(bot)
                .is_some_and(|bot| !matches!(bot.state, State::SwitchedOff | State::Unknown)),
            What::LinkMe { .. } => list
                .offer(self.service)
                .is_some_and(|offered| offered.owner_confirmed),
            What::Allow {
                person, all: true, ..
            } => list.people.iter().any(|one| {
                one.id == *person && one.role == Role::Allowed && one.reach == Reach::All
            }),
            What::Allow { person, .. } => roles(person).contains(&(Role::Allowed, true)),
            What::Ignore { person } => {
                let roles = roles(person);
                roles.iter().any(|(role, _)| *role == Role::Ignored)
                    && !roles.iter().any(|(role, _)| *role == Role::Waiting)
                    && !list.may_hide(Kind::Person, person)
            }
            What::RemovePerson {
                person, only_here, ..
            } => {
                let is_in = roles(person).iter().any(|(role, here)| {
                    matches!(role, Role::Owner | Role::Allowed) && (*here || !only_here)
                });
                let is_owner_still = !only_here
                    && list
                        .offer(self.service)
                        .is_none_or(|offered| offered.owner_confirmed);
                !is_in && !is_owner_still && !list.may_hide(Kind::Person, person)
            }
            // Chat Bots knows nothing about the vault.
            What::TakeBack(_) => false,
        }
    }

    /// What came of it, when the call was answered. **The body of a call that was refused goes to [`Change::refused_body`],** because one without a
    /// code looks like an answer here. A refusal that stands inside of an answer, as the vault sends it, is found.
    ///
    /// `now` is on the app's steady clock, for the end of a code.
    #[must_use]
    pub fn answered(&self, answer: &[u8], now: Millis) -> After {
        if let Some(code) = read::refusal(answer) {
            return self.refused(&code);
        }
        let Some(value) = read::object(answer) else {
            return self.after(Then::ReadAndAsk, vec![]);
        };
        let mut after = self.after(Then::Read, vec![]);
        match &self.what {
            What::LinkMe { .. } => match Code::read(&value, now) {
                Some(code) => after.code = Some(code),
                None => after.then = Then::ReadAndAsk,
            },
            What::RemoveBot {
                keeps_token: false, ..
            } => {
                after.delete = read::text(&value, "credential").map(Private::from);
            }
            What::RemovePerson { .. } => {
                if value.get("erase_pending").and_then(Value::as_bool) == Some(true) {
                    after.says.push(Told::ErasePending);
                    after.beside = self.person();
                }
                after.says.push(Told::StartedGoesOn);
            }
            What::TakeBack(_) => after.then = Then::Nothing,
            _ => {}
        }
        after
    }

    /// What came of it when no answer came, by the list as it is now. Nothing is sent again by itself.
    ///
    /// For a [`After::take_back`] any list will do, because it says nothing about the vault.
    #[must_use]
    pub fn lost(&self, list: &List) -> After {
        if matches!(self.what, What::TakeBack(_)) {
            return self.after(Then::Nothing, vec![Told::TokenMayStay]);
        }
        if !self.stands_in(list) {
            let mut after = self.after(Then::Nothing, vec![Told::NoAnswer]);
            after.again = Some(self.clone());
            return after;
        }
        let mut after = self.after(Then::Nothing, vec![]);
        match &self.what {
            // The answer would have named it.
            What::RemoveBot { credential, .. } => after.delete.clone_from(credential),
            What::RemovePerson { .. } => after.says.push(Told::StartedGoesOn),
            _ => {}
        }
        after
    }

    /// What came of it when the call surely never left this device. Nothing has changed, and the same press can be made again at once.
    ///
    /// Call this only when that's certain. A call that may have arrived is [`Change::lost`].
    ///
    /// Nobody has pressed an [`After::take_back`], so an app can send that one again by itself as long as it never left, and hands it in here when
    /// it gives up.
    #[must_use]
    pub fn not_sent(&self) -> After {
        if matches!(self.what, What::TakeBack(_)) {
            return self.after(Then::Nothing, vec![Told::TokenStays]);
        }
        let mut after = self.after(Then::Nothing, vec![Told::NotSent]);
        after.again = Some(self.clone());
        after
    }

    /// What came of it when the call was refused, with the body that came with that. It's never taken for done, whatever it holds.
    #[must_use]
    pub fn refused_body(&self, body: &[u8]) -> After {
        self.refused(&read::refusal_code(body))
    }

    /// The same, when the app has the code itself. An empty one is a refusal, too.
    #[must_use]
    pub fn refused(&self, code: &str) -> After {
        if matches!(self.what, What::TakeBack(_)) {
            return self.after(Then::Nothing, vec![Told::TokenStays]);
        }
        let told = self.told(code);
        let removes = matches!(
            self.what,
            What::RemoveBot { .. } | What::RemovePerson { .. }
        );
        let mut after = match told {
            // Somebody else was faster, and it's as the person wanted it.
            Told::Gone if removes => {
                let goes_on = matches!(self.what, What::RemovePerson { .. });
                let says = goes_on.then_some(Told::StartedGoesOn);
                return self.after(Then::Read, says.into_iter().collect());
            }
            Told::NotVerified | Told::OnlyPaired => self.after(Then::Nothing, vec![told]),
            _ => self.after(Then::Read, vec![told]),
        };
        // The same press can work a moment later. Everything else has to change first, and then the page has other buttons.
        if matches!(
            told,
            Told::NotVerified
                | Told::OnlyPaired
                | Told::BadRequest
                | Told::VaultSilent
                | Told::ServiceUnreachable
                | Told::StoreDamaged
                | Told::Unknown
        ) {
            after.again = Some(self.clone());
        }
        if told == Told::PersonChanged {
            after.beside = self.person();
        }
        if let (Told::TokenRefused, Some(saved)) = (told, self.saved()) {
            after.take_back = Self::take_back(&self.fonso, self.service, saved);
            if after.take_back.is_none() {
                after.says.push(Told::TokenStays);
            }
        }
        after
    }

    fn told(&self, code: &str) -> Told {
        match code {
            "operator_only" => Told::OnlyPaired,
            "verify_refused" => Told::NotVerified,
            "bad_request" => Told::BadRequest,
            "not_found" => Told::Gone,
            "agent_unknown" => Told::FonsoUnknown,
            "already_connected" => Told::ConnectedAlready,
            // A Fonso's own bot on Slack is made with the workspace's tokens.
            "token_refused" if matches!(self.what, What::ConnectOwn { .. }) => {
                Told::WorkspaceRefused
            }
            "token_refused" => Told::TokenRefused,
            "token_missing" => Told::TokenMissing,
            "vault_unavailable" => Told::VaultSilent,
            "service_unreachable" => Told::ServiceUnreachable,
            "one_fonso_per_app" => Told::OneFonsoPerApp,
            "slack_not_connected" => Told::NoWorkspace,
            "person_changed" => Told::PersonChanged,
            "owner_is_for_all" => Told::OwnerIsForAll,
            "bot_switched_off" => Told::BotIsOff,
            "store_damaged" => Told::StoreDamaged,
            _ => Told::Unknown,
        }
    }

    const fn saved(&self) -> Option<&Saved> {
        match &self.what {
            What::Connect { saved, .. } | What::ConnectWorkspace { saved } => Some(saved),
            _ => None,
        }
    }

    fn person(&self) -> Option<PersonKey> {
        match &self.what {
            What::Allow { person, .. }
            | What::Ignore { person }
            | What::RemovePerson { person, .. } => Some(PersonKey(person.clone())),
            _ => None,
        }
    }

    fn after(&self, then: Then, says: Vec<Told>) -> After {
        After {
            then,
            again: None,
            take_back: None,
            delete: None,
            code: None,
            beside: None,
            says,
            change: self.clone(),
        }
    }

    pub(crate) const fn service(&self) -> Service {
        self.service
    }

    pub(crate) const fn fonso(&self) -> &Fonso {
        &self.fonso
    }

    /// Who was taken away, and whether only from this Fonso.
    pub(crate) const fn taken_away(&self) -> Option<(&Who, bool)> {
        match &self.what {
            What::RemovePerson { who, only_here, .. } => Some((who, *only_here)),
            _ => None,
        }
    }

    /// A token was pasted for it a moment ago.
    pub(crate) const fn pastes(&self) -> bool {
        self.saved().is_some()
    }

    /// Several tokens were pasted at once.
    pub(crate) const fn has_three_tokens(&self) -> bool {
        matches!(self.what, What::ConnectWorkspace { .. })
    }
}
