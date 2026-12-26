//! What a permission says, as facts.

use cingulate_grant::rule_text;
pub use cingulate_grant::{Decision, Effect, ResourceKind, SubjectKind};

use crate::hidden::visible;

/// A permission that a guard, for example the vault, has prepared and that this phone would sign.
///
/// Everything here is taken from the bytes that are signed, except names. Those come from the served card and are never more
/// than a help: [`Named::needs_id`] says when a name isn't enough.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permission {
    /// The module that has made it and will enforce it, for example `claustrum`, the vault.
    pub issuer: String,
    /// What a yes does.
    pub decision: Decision,
    /// Who may do what with which thing. Never shortened.
    pub rows: Vec<Row>,
    /// Every computer that it counts on. Never shortened. On a card with a choice of how long this holds only for the
    /// choices that say so in [`Reach`](crate::Reach).
    pub computers: Vec<Computer>,
    /// The ids of earlier permissions that end with this one.
    pub replaces: Vec<String>,
    /// The signed frame around it: one, or one for each lasting choice of a card with a choice.
    pub records: Vec<Record>,
    /// What "once", "an hour from the signature" and "for a day" are about, on a card that offers them.
    pub request: Option<VaultRequest>,
}

/// The frame of a permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The permission's id.
    pub grant_id: String,
    /// The account's group of computers that it belongs to.
    pub fleet: String,
    /// When the guard has made it, in Unix milliseconds of its computer.
    pub issued_at_ms: i64,
    /// The last moment at which a computer still takes it in for the first time.
    pub deliver_until_ms: i64,
    /// When it ends by itself. `None`: when somebody revokes it.
    pub ends_at_ms: Option<i64>,
}

/// One line of a permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Who may.
    pub holder: Holder,
    /// With what.
    pub subject: Subject,
    /// The part of it that's meant, for example one repository. `None`: all of it.
    pub resource: Option<Resource>,
    /// What may be done, sets of actions first.
    pub abilities: Vec<Ability>,
    /// The row is about signing in with this login, not only filling the login in: the computer types the password into
    /// the sign-in form and presses the sign-in button, so the Fonso never sees the password.
    ///
    /// What a yes does comes from the permission's [`decision`](Permission::decision). Where a yes allows this action it
    /// also presses the sign-in button: show "Sign in with this login" instead of "Use this secret". On a card that forbids
    /// something, a yes forbids it and presses no button.
    pub signs_in: bool,
    /// The HTTP methods an automation may use with a key. Empty where it isn't about that.
    pub methods: Vec<String>,
}

/// Who may do something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holder {
    /// A Fonso.
    Fonso {
        /// Which one.
        name: Named,
        /// For a saved secret: whether its workers may, too. `None` for other things, and on a card with a choice of how
        /// long, because there each choice says it for itself.
        workers: Option<bool>,
    },
    /// Everybody in this folder.
    Project(Named),
    /// A package.
    Package(Named),
    /// Each computer of [`Permission::computers`], not only the one that asks.
    Computer,
    /// One version of one automation on one computer.
    Automation(Automation),
}

/// One version of an automation. Another version, another code or another computer isn't covered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Automation {
    /// Its id, which is also the name that is signed.
    pub flow_id: String,
    /// The id of this installation.
    pub install_id: String,
    /// The number of the version.
    pub version: i64,
    /// The digest of its code, 64 hex digits.
    pub code_hash: String,
    /// Where it runs. A permission always says it. `None` if only the vault's statements name the automation, because they
    /// have another sort of id for a computer: [`RunsOn::Member`](crate::RunsOn::Member) has that one.
    pub computer: Option<Computer>,
}

/// What is used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    /// A bot, a connection, a secret and so on.
    pub kind: SubjectKind,
    /// Which one. A secret's id is its name.
    pub name: Named,
    /// Where a secret or a saved key may go. `None` where the permission doesn't limit it.
    pub destination: Option<Destination>,
}

/// Where a secret may go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    /// A key for a service.
    Key {
        /// Every place it may be sent to.
        rules: Vec<Rule>,
        /// Where in a request it stands, for example `authorization_bearer` or `header:X-Api-Key`.
        location: String,
    },
    /// A login for web pages.
    Login {
        /// Every page it may be sent to.
        origins: Vec<String>,
    },
    /// The password for `sudo`.
    Sudo {
        /// The accounts that a command may run as.
        users: Vec<String>,
        /// The computer it's for. It doesn't have to be one of [`Permission::computers`].
        computer: Computer,
    },
}

/// One place that a key may be sent to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The host, or an IP address. `*.x.test` means every host below `x.test` and has to stay as it is.
    pub host: String,
    /// The port. `None` means 443.
    pub port: Option<u16>,
    /// Only paths that start so. Empty: every path.
    pub path_prefix: String,
    /// All of it as the person has to see it: `<host>[:<port>]<path_prefix>`, with an IPv6 address in brackets, for example
    /// `[2001:db8::1]:8443/v1`. **The page shows this one, for every rule,** because the port is part of what is allowed.
    pub text: String,
}

impl Rule {
    /// The text is the one of `cingulate-grant`, the same in every app.
    pub(crate) fn new(host: &str, port: Option<u16>, path_prefix: &str) -> Self {
        Self {
            host: visible(host),
            port,
            path_prefix: visible(path_prefix),
            text: visible(&rule_text(host, port, path_prefix)),
        }
    }
}

/// The part of a thing that's meant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    /// What sort of part.
    pub kind: ResourceKind,
    /// Its exact id.
    pub key: String,
    /// The guard's words for it.
    pub label: String,
}

/// Something that may be done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ability {
    /// Whether it reads, changes or speaks for the person.
    pub effect: Effect,
    /// The guard's words for it.
    pub label: String,
    /// Its id.
    pub id: String,
    /// The digest of what exactly it means.
    pub digest: String,
    /// It stands for several actions at once.
    pub is_set: bool,
}

/// Something with an id and perhaps a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The signed id.
    pub id: String,
    /// For a Fonso this phone's own name, or else what the served card calls it. It isn't signed. `None` if nobody knows a name, if
    /// the id is its name, or if the name holds characters that can't be seen.
    pub name: Option<String>,
    /// Who says so: `this phone`, or a word that the computer chooses, for example `directory` or `guard`. Empty without a name.
    pub named_by: String,
    /// **The page has to show the id.** Names come from the computer that has sent the card, and somebody can have taken it over. So
    /// this is `false` only for a Fonso that this phone knows by itself under a name that no other has, and for the things that
    /// it can't know, such as a connection, as long as nothing else on this card looks the same.
    pub needs_id: bool,
}

/// A computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its signed id, 32 hex digits.
    pub machine_id: String,
    /// The first digits of it, as many as it takes to tell it from the others on this card.
    pub short_id: String,
    /// This phone's own name for it, or else the one of the served card. Neither is signed. `None` if nobody knows one.
    pub name: Option<String>,
    /// Who says so: `this phone`, or a word that the computer chooses, for example `paired`. Empty without a name.
    pub named_by: String,
    /// The page has to show the short id: this phone isn't paired with it, or there is no name, or another computer looks the same.
    pub needs_id: bool,
}

/// The vault's request behind "once", "an hour from the signature" and "for a day". All of it is signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultRequest {
    /// Its id.
    pub request_id: String,
    /// The vault that asks: `fed-computer:` and 32 digits. **This isn't a machine id,** and can't be compared with one.
    pub vault: String,
    /// Which saved version of the secret is meant.
    pub secret_version: String,
    /// The module that runs the Fonso's chat.
    pub chat_owner: String,
    /// The Fonso's chat.
    pub chat: String,
    /// Which life of that chat.
    pub chat_epoch: u64,
    /// What the vault would accept: `once`, `session`.
    pub durations: Vec<String>,
    /// When the request ends.
    pub ends_at_ms: i64,
}
