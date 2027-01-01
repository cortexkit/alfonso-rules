//! What Chat Bots says about the bots on Slack, Discord and Telegram, and about the people who write to them: the answer of `chat_bots.list`.

use sentences::Millis;
use serde_json::Value;

use crate::{Link, Private, Service, private::Name, read};

/// Everything that Chat Bots says at once.
///
/// It's for all Fonsos of a computer. What belongs to one of them is picked out by its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    pub(crate) who_can_ask: WhoCanAsk,
    pub(crate) offers: Vec<Offered>,
    pub(crate) bots: Vec<Bot>,
    pub(crate) people: Vec<Person>,
    /// What was left out because it can't be read, each with as much as could be read of it.
    pub(crate) unread: Vec<Unread>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WhoCanAsk {
    /// The owner, and whoever is allowed.
    Allowed,
    /// Only the owner, whoever is allowed.
    Owner,
    /// A newer word.
    Unknown,
}

/// A service on which a Fonso of this computer can have a bot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Offered {
    pub(crate) service: Service,
    /// Only Slack has one.
    pub(crate) workspace: Option<Workspace>,
    /// “This is me” is done. It counts for all Fonsos.
    pub(crate) owner_confirmed: bool,
    /// What the owner writes there counts as their request.
    pub(crate) owner_requests: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Workspace {
    pub(crate) state: WorkspaceState,
    pub(crate) name: Option<Name>,
    /// The page on which the person makes the app, with everything filled in.
    pub(crate) create: Option<Link>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorkspaceState {
    NotConnected,
    Connected,
    TokenRefused,
    VaultUnavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Bot {
    pub(crate) id: String,
    pub(crate) service: Service,
    pub(crate) agent: String,
    pub(crate) handle: Option<Name>,
    pub(crate) state: State,
    /// The entry in the vault that has its token.
    pub(crate) credential: Option<Private>,
    pub(crate) open: Option<Link>,
    pub(crate) workspace: Option<Name>,
    pub(crate) servers: Option<u64>,
}

/// How a bot is, read from the service's `reason`. Its `state` only repeats what follows from that, but for one: with `service_unreachable`, a bot
/// that is `connecting` tries again by itself, and one that is `stopped` doesn't.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum State {
    Connected,
    Starting,
    Reconnecting,
    ServiceUnreachable,
    VaultUnavailable,
    ConnectedElsewhere,
    NotInAServer,
    ApprovalInSlack,
    MessageContentOff,
    CreateUnknown,
    TokenRefused,
    TokenMissing,
    FonsoGone,
    /// Somebody has deleted its app in Slack.
    AppDeleted,
    /// It isn't running any more, and nobody says that it tries again.
    Stopped,
    /// It came back with a backup, and the computer from before may still be using it. Only the person starts it.
    SwitchedOff,
    /// A state or a reason that this version doesn't know.
    Unknown,
}

/// What a state asks of the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Needs {
    Nothing,
    /// A step is missing.
    Step,
    /// The bot stopped.
    Help,
}

impl State {
    pub(crate) const fn needs(self) -> Needs {
        match self {
            Self::Connected
            | Self::Starting
            | Self::Reconnecting
            | Self::ServiceUnreachable
            | Self::VaultUnavailable
            | Self::ConnectedElsewhere
            | Self::Unknown => Needs::Nothing,
            Self::NotInAServer | Self::ApprovalInSlack | Self::MessageContentOff => Needs::Step,
            Self::CreateUnknown
            | Self::TokenRefused
            | Self::TokenMissing
            | Self::FonsoGone
            | Self::AppDeleted
            | Self::Stopped
            | Self::SwitchedOff => Needs::Help,
        }
    }

    fn read(state: &str, reason: Option<&str>) -> Self {
        if !matches!(state, "connected" | "connecting" | "needs_you" | "stopped") {
            return Self::Unknown;
        }
        match reason {
            None if state == "connected" => Self::Connected,
            Some("starting") => Self::Starting,
            Some("reconnecting") => Self::Reconnecting,
            Some("service_unreachable") if state == "stopped" => Self::Stopped,
            Some("service_unreachable") => Self::ServiceUnreachable,
            Some("vault_unavailable") => Self::VaultUnavailable,
            Some("connected_elsewhere") => Self::ConnectedElsewhere,
            Some("not_in_a_server") => Self::NotInAServer,
            Some("approval_in_slack") => Self::ApprovalInSlack,
            Some("message_content_off") => Self::MessageContentOff,
            Some("create_unknown") => Self::CreateUnknown,
            Some("token_refused") => Self::TokenRefused,
            Some("token_missing") => Self::TokenMissing,
            Some("fonso_gone") => Self::FonsoGone,
            Some("app_deleted") => Self::AppDeleted,
            Some("switched_off") => Self::SwitchedOff,
            _ => Self::Unknown,
        }
    }
}

/// One person in one role. Somebody can be there twice: allowed for one Fonso, and waiting for another one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Person {
    pub(crate) id: String,
    pub(crate) service: Service,
    pub(crate) name: Name,
    pub(crate) handle: Option<Name>,
    pub(crate) role: Role,
    pub(crate) reach: Reach,
    pub(crate) since: Option<Millis>,
    pub(crate) other_workspace: bool,
}

/// From the strongest to the weakest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Role {
    Owner,
    Allowed,
    Waiting,
    Ignored,
}

/// For which Fonsos an entry counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    /// For all, also for ones that get a bot later.
    All,
    These(Vec<String>),
}

impl Reach {
    pub(crate) fn has(&self, agent: &str) -> bool {
        match self {
            Self::All => true,
            Self::These(agents) => agents.iter().any(|one| one == agent),
        }
    }
}

/// Something that can't be read. Whatever isn't known of it can be anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unread {
    pub(crate) what: Kind,
    pub(crate) id: Option<String>,
    pub(crate) service: Option<Service>,
    pub(crate) agent: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Offer,
    Bot,
    Person,
}

impl Unread {
    pub(crate) fn may_be_on(&self, service: Service) -> bool {
        self.service.is_none_or(|one| one == service)
    }

    /// A bot that can be one of this Fonso.
    pub(crate) fn may_be_of(&self, agent: &str) -> bool {
        self.agent.as_ref().is_none_or(|one| one == agent)
    }

    fn may_have(&self, what: Kind, id: &str) -> bool {
        self.what == what && self.id.as_ref().is_none_or(|one| one == id)
    }
}

impl List {
    /// Reads the answer of `chat_bots.list`, alone or in its `result`.
    ///
    /// `None` if it can't be read as a whole, and for a refusal. **That never means that there is no bot**: hand it in as
    /// [`Source::Silent`](crate::Source::Silent). One bot or person that can't be read is left out, and the page says so.
    #[must_use]
    pub fn read(answer: &[u8]) -> Option<Self> {
        let value = read::object(answer)?;
        let who_can_ask = match value.get("who_can_ask")?.as_str()? {
            "allowed" => WhoCanAsk::Allowed,
            "owner" => WhoCanAsk::Owner,
            _ => WhoCanAsk::Unknown,
        };
        let mut unread = Vec::new();
        Some(Self {
            who_can_ask,
            offers: all(&value, "services", Kind::Offer, offered, &mut unread)?,
            bots: all(&value, "bots", Kind::Bot, bot, &mut unread)?,
            people: all(&value, "people", Kind::Person, person, &mut unread)?,
            unread,
        })
    }

    pub(crate) fn offer(&self, service: Service) -> Option<&Offered> {
        self.offers.iter().find(|one| one.service == service)
    }

    pub(crate) fn bot(&self, id: &str) -> Option<&Bot> {
        self.bots.iter().find(|one| one.id == id)
    }

    /// The bots of one Fonso on one service, in the service's order.
    pub(crate) fn bots_of<'a>(
        &'a self,
        agent: &'a str,
        service: Service,
    ) -> impl Iterator<Item = &'a Bot> {
        self.bots
            .iter()
            .filter(move |one| one.agent == agent && one.service == service)
    }

    /// Whether a bot that can't be read may be one of this Fonso on this service. Then nobody may connect another one.
    pub(crate) fn may_hide_a_bot(&self, agent: &str, service: Service) -> bool {
        self.unread
            .iter()
            .any(|one| one.what == Kind::Bot && one.may_be_on(service) && one.may_be_of(agent))
    }

    pub(crate) fn may_hide(&self, what: Kind, id: &str) -> bool {
        self.unread.iter().any(|one| one.may_have(what, id))
    }

    /// Whether somebody on this service can't be read.
    pub(crate) fn hides_people(&self, service: Service) -> bool {
        self.unread
            .iter()
            .any(|one| one.what == Kind::Person && one.may_be_on(service))
    }

    /// The entries that count for one Fonso on one service, each person once and in the strongest role.
    pub(crate) fn people_of(&self, agent: &str, service: Service) -> Vec<&Person> {
        let mut found: Vec<&Person> = Vec::new();
        let here = self
            .people
            .iter()
            .filter(|one| one.service == service && one.reach.has(agent));
        for one in here {
            match found.iter_mut().find(|other| other.id == one.id) {
                Some(other) if one.role < other.role => *other = one,
                Some(_) => {}
                None => found.push(one),
            }
        }
        found
    }
}

/// Reads each entry by itself. An entry of a service that this version doesn't know is left out without a word; one that can't be read is kept in
/// `unread`.
fn all<T>(
    of: &Value,
    member: &str,
    what: Kind,
    read: fn(&Value, Service) -> Option<T>,
    unread: &mut Vec<Unread>,
) -> Option<Vec<T>> {
    let mut out = Vec::new();
    for one in of.get(member)?.as_array()? {
        let named = read::text(one, "service");
        let service = named.and_then(Service::read);
        if named.is_some() && service.is_none() {
            continue;
        }
        let id = match what {
            Kind::Offer => None,
            Kind::Bot => read::text(one, "bot_id"),
            Kind::Person => read::text(one, "person_id"),
        };
        match service.and_then(|service| read(one, service)) {
            Some(one) => out.push(one),
            None => unread.push(Unread {
                what,
                id: id.map(str::to_owned),
                service,
                agent: read::text(one, "agent_id").map(str::to_owned),
            }),
        }
    }
    Some(out)
}

fn offered(value: &Value, service: Service) -> Option<Offered> {
    let workspace = match (service, read::text(value, "connect")?) {
        (Service::Slack, "workspace") => Some(workspace(value)?),
        (Service::Discord | Service::Telegram, "per_bot") => None,
        _ => return None,
    };
    Some(Offered {
        service,
        workspace,
        owner_confirmed: value.get("owner_confirmed")?.as_bool()?,
        owner_requests: read::flag(value, "owner_requests")?,
    })
}

fn workspace(value: &Value) -> Option<Workspace> {
    let of = value.get("workspace")?;
    Some(Workspace {
        state: match read::text(of, "state")? {
            "not_connected" => WorkspaceState::NotConnected,
            "connected" => WorkspaceState::Connected,
            "token_refused" => WorkspaceState::TokenRefused,
            "vault_unavailable" => WorkspaceState::VaultUnavailable,
            _ => return None,
        },
        name: read::text(of, "name").map(Name::new),
        create: read::text(value, "create_app_url").and_then(Link::read),
    })
}

fn bot(value: &Value, service: Service) -> Option<Bot> {
    let place = value.get("where");
    Some(Bot {
        id: read::text(value, "bot_id")?.to_owned(),
        service,
        agent: read::text(value, "agent_id")?.to_owned(),
        handle: read::maybe(value, "handle")?.map(Name::new),
        state: State::read(value.get("state")?.as_str()?, read::maybe(value, "reason")?),
        credential: read::maybe(value, "credential")?.map(Private::from),
        open: read::text(value, "open_url").and_then(Link::read),
        workspace: place
            .and_then(|place| read::text(place, "workspace"))
            .map(Name::new),
        servers: place
            .and_then(|place| place.get("servers"))
            .and_then(Value::as_u64),
    })
}

fn person(value: &Value, service: Service) -> Option<Person> {
    let role = match read::text(value, "role")? {
        "owner" => Role::Owner,
        "allowed" => Role::Allowed,
        "waiting" => Role::Waiting,
        "ignored" => Role::Ignored,
        _ => return None,
    };
    let reach = if read::flag(value, "all")? || role == Role::Owner {
        // The owner is the same for all Fonsos.
        Reach::All
    } else {
        match value.get("fonsos") {
            Some(Value::Array(_)) => Reach::These(read::texts(value, "fonsos")?),
            // Ignoring somebody is for the whole service, so the entry names no Fonso.
            None | Some(Value::Null) if role == Role::Ignored => Reach::All,
            _ => return None,
        }
    };
    Some(Person {
        id: read::text(value, "person_id")?.to_owned(),
        service,
        // Slack sends the name a moment after the message, so it can be missing at first. An entry without a name, or with one of which nothing can
        // be seen, stays all the same: somebody who can write to a Fonso must never be missing from the page.
        name: Name::new(read::maybe(value, "name")?.unwrap_or_default()),
        handle: read::maybe(value, "handle")?.map(Name::new),
        role,
        reach,
        // Zero is no moment, only an empty member.
        since: value
            .get("since_ms")
            .and_then(Value::as_i64)
            .filter(|at| *at > 0),
        other_workspace: read::flag(value, "other_workspace")?,
    })
}
