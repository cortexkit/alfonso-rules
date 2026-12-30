//! What Service Connections says about a plugin: its service, the sign-in that it asks for, and what an update would change.

use std::collections::BTreeSet;

use serde_json::value::RawValue;

use crate::flow::Changed;
use crate::reading::{Notes, Reader, Wrong, each_once};
use crate::review::{Prose, read_whose};

/// A plugin that belongs to a review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plugin {
    /// Its package.
    pub package: String,
    /// The package's version.
    pub version: String,
    /// The service that it reaches. `None` if it reaches none.
    pub service: Option<Service>,
    /// What it may do at the person's account there. **Asking for it doesn't give it:** the person does that when they sign in.
    /// For an update, each says whether it's new, goes or stays.
    pub scopes: Vec<ScopeRow>,
    /// The sign-in that it needs.
    pub needs: Vec<Need>,
    /// What the person has to know first.
    pub warnings: Vec<Prose>,
    /// What an update would change.
    pub update: Option<PluginUpdate>,
}

/// A service that a plugin reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Service {
    /// Its name.
    pub name: String,
    /// Its address.
    pub address: String,
    /// Where its actions come from.
    pub tools: Tools,
    /// What it asks for at the person's account. [`Plugin::scopes`] has the same with what an update does to each.
    pub scopes: Vec<Scope>,
}

/// Where the actions of a service come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tools {
    /// They were reviewed. So many of them only read, and so many change something.
    Reviewed {
        /// How many only read.
        reads: u64,
        /// How many change something.
        writes: u64,
    },
    /// The server itself says what there is, and it can say something else tomorrow.
    FromTheServer,
    /// Something that this version doesn't know.
    Other(String),
}

/// One thing that a plugin may do at an account.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Scope {
    /// The service's own word for it.
    pub scope: String,
    /// What it means, in words. Two scopes can have the same words, so the page shows the scope beside them.
    pub label: Option<String>,
}

/// A scope on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeRow {
    /// The scope.
    pub scope: Scope,
    /// What an update does to it. `None` if this is no update.
    pub mark: Option<Mark>,
}

/// What an update does to a scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The plugin asks for it from now on.
    New,
    /// The plugin doesn't ask for it any more.
    Removed,
    /// It stays.
    Kept,
}

/// A sign-in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Need {
    /// With whom, such as `google-workspace`. `mcp` means the server at the address below.
    pub provider: String,
    /// The exact address. Two that differ in one letter are two sign-ins.
    pub address: Option<String>,
}

/// What an update of a plugin would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginUpdate {
    /// The version that is there now.
    pub from: String,
    /// The Fonsos that may use the plugin now still may afterwards. If not, all of them lose it.
    pub keeps_access: bool,
    /// Everything that would be another thing.
    pub rows: Vec<PluginRow>,
}

/// One thing that an update of a plugin would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginRow {
    /// It reaches a service from now on.
    ServiceAdded(Service),
    /// It doesn't reach this service any more.
    ServiceRemoved(Service),
    /// The service has another address.
    Address {
        /// The one now.
        before: String,
        /// The new one.
        after: String,
    },
    /// The actions come from somewhere else.
    Tools {
        /// The computer's word for where they come from now.
        before: String,
        /// And for where they would come from.
        after: String,
    },
    /// The sign-in is another one. If both sides are the same, only the way of signing in has changed.
    SignIn {
        /// The one now.
        before: Option<Need>,
        /// The new one.
        after: Option<Need>,
    },
    /// An action of the plugin.
    Action {
        /// Its name.
        name: String,
        /// What happens to it.
        change: Changed,
        /// How it is now.
        before: Option<Action>,
        /// How it would be.
        after: Option<Action>,
        /// What else is another thing and can't be seen from the two sides: the computer's words.
        also: Vec<String>,
    },
}

/// How an action of a plugin is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    /// What it does to things.
    pub risk: Risk,
    /// A Fonso has to ask before it.
    pub asks_first: bool,
    /// The sorts of what it's done to, such as `email`. For a word that the screen doesn't know there is a general one.
    pub targets: Vec<String>,
    /// The words for it.
    pub title: Option<String>,
    /// It sends email. Then a rule for senders and recipients holds in place of `asks_first`.
    pub sends_email: bool,
    /// It can't be used in this version.
    pub is_unavailable: bool,
    /// It could give away keys, so it's blocked.
    pub returns_credentials: bool,
    /// The plugin sets or limits some of what goes into it.
    pub has_limited_inputs: bool,
}

/// What an action does to things.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Risk {
    /// It only reads.
    Read,
    /// It changes something.
    Write,
    /// It can destroy something.
    Destructive,
    /// Something that this version doesn't know.
    Other(String),
}

/// The words for what else can have changed in an action.
const ALSO: [&str; 6] = [
    "destinations",
    "inputs",
    "other",
    "preview",
    "risk_source",
    "wording",
];

impl Plugin {
    pub(crate) fn read(raw: &RawValue, place: String, notes: &Notes) -> Option<Self> {
        let known = [
            "package",
            "version",
            "connector",
            "needs",
            "warnings",
            "update",
            "choices",
        ];
        let mut fact = Reader::of(raw, place, &known, notes)?;
        let (package, version) = read_whose(&mut fact)?;
        if !fact.list("choices", |_, _| Some(())).is_empty() {
            fact.wrong("choices", Wrong::NotKnown { word: None });
        }
        // Only a null says that there's no service. One that is missing or can't be read must not look like that.
        let has_service = !fact.is_null("connector");
        let service = match has_service {
            true => (fact.inner("connector", Service::MEMBERS)).and_then(Service::read),
            false => None,
        };
        let needs = fact.list("needs", |raw, place| {
            Need::read(&mut Reader::of(
                raw,
                place,
                &["provider", "resource"],
                notes,
            )?)
        });
        let warnings = fact.proses("warnings");
        let read = match fact.is_null("update") {
            true => None,
            false => read_update(&mut fact, service.as_ref()),
        };
        let current = service.as_ref().map_or(&[][..], |service| &service.scopes);
        let scopes = match &read {
            None => {
                let rows = current.iter().cloned();
                rows.map(|scope| ScopeRow { scope, mark: None }).collect()
            }
            Some(read) => {
                let row = |mark| {
                    move |scope: &Scope| ScopeRow {
                        scope: scope.clone(),
                        mark: Some(mark),
                    }
                };
                let kept = current.iter().filter(|scope| !read.added.contains(scope));
                (read.added.iter().map(row(Mark::New)))
                    .chain(read.removed.iter().map(row(Mark::Removed)))
                    .chain(kept.map(row(Mark::Kept)))
                    .collect()
            }
        };
        let plugin = Self {
            package,
            version,
            service,
            scopes,
            needs,
            warnings,
            update: read.map(|read| read.update),
        };
        plugin.check(&fact, has_service);
        Some(plugin)
    }

    /// Looks whether the parts of it fit together.
    fn check(&self, fact: &Reader<'_, '_>, has_service: bool) {
        if !has_service {
            if !self.needs.is_empty() {
                fact.contradicts("needs");
            }
        } else if let Some(service) = &self.service {
            let is_its =
                |need: &Need| (need.address.as_ref()).is_none_or(|at| *at == service.address);
            if self.needs.len() > 1
                || !self.needs.iter().all(is_its)
                || !service.scopes.is_empty() && self.needs.is_empty()
            {
                fact.contradicts("needs");
            }
        }
        for row in self.update.iter().flat_map(|update| &update.rows) {
            let fits = match row {
                PluginRow::SignIn { after: None, .. } => self.needs.is_empty(),
                PluginRow::SignIn {
                    after: Some(after), ..
                } => self.needs == std::slice::from_ref(after),
                PluginRow::ServiceAdded(added) => self.service.as_ref() == Some(added),
                PluginRow::ServiceRemoved(_) => !has_service,
                PluginRow::Address { after, .. } => {
                    (self.service.as_ref()).is_some_and(|service| service.address == *after)
                }
                PluginRow::Tools { after, .. } => {
                    (self.service.as_ref()).is_some_and(|service| service.tools.word() == after)
                }
                PluginRow::Action { .. } => true,
            };
            if !fits {
                fact.contradicts("update");
            }
        }
    }
}

impl Service {
    const MEMBERS: &'static [&'static str] = &["name", "url", "tools", "reads", "writes", "scopes"];

    fn read(mut row: Reader<'_, '_>) -> Option<Self> {
        let tools = row.word(
            "tools",
            |word| {
                Some(match word {
                    "reviewed" => Tools::Reviewed {
                        reads: 0,
                        writes: 0,
                    },
                    "from_server" => Tools::FromTheServer,
                    _ => return None,
                })
            },
            Tools::Other,
        )?;
        let tools = match tools {
            Tools::Reviewed { .. } => Tools::Reviewed {
                reads: row.need("reads")?,
                writes: row.need("writes")?,
            },
            tools => {
                if row.has("reads") || row.has("writes") {
                    row.contradicts("tools");
                }
                tools
            }
        };
        let scopes = match row.has("scopes") {
            true => Scope::list(&mut row, "scopes"),
            false => Vec::new(),
        };
        if scopes.is_empty() && row.has("scopes") {
            row.contradicts("scopes");
        }
        Some(Self {
            name: row.exact("name")?,
            address: row.exact("url")?,
            tools,
            scopes,
        })
    }
}

impl Tools {
    /// The computer's word for it.
    fn word(&self) -> &str {
        match self {
            Self::Reviewed { .. } => "reviewed",
            Self::FromTheServer => "from_server",
            Self::Other(word) => word,
        }
    }
}

impl Scope {
    fn list(row: &mut Reader<'_, '_>, name: &str) -> Vec<Self> {
        let notes = row.notes;
        let all = row.list(name, |raw, place| {
            let mut row = Reader::of(raw, place, &["scope", "label"], notes)?;
            Some(Self {
                scope: row.plain("scope")?,
                label: match row.is_null("label") {
                    true => None,
                    false => row.label("label"),
                },
            })
        });
        each_once(all.iter().map(|one| &one.scope), &row.place(name), notes);
        all
    }
}

impl Need {
    pub(crate) fn read(row: &mut Reader<'_, '_>) -> Option<Self> {
        let need = Self {
            provider: row.plain("provider")?,
            address: row.maybe_exact("resource"),
        };
        if (need.provider == "mcp") != need.address.is_some() {
            row.contradicts("resource");
        }
        Some(need)
    }
}

/// An update, and which scopes are new or go.
struct ReadUpdate {
    update: PluginUpdate,
    added: Vec<Scope>,
    removed: Vec<Scope>,
}

fn read_update(fact: &mut Reader<'_, '_>, service: Option<&Service>) -> Option<ReadUpdate> {
    let known = [
        "from_version",
        "keeps_access",
        "rows",
        "added_scopes",
        "removed_scopes",
    ];
    let mut update = fact.inner("update", &known)?;
    let notes = update.notes;
    let keeps_access: bool = update.need("keeps_access")?;
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    let has_scopes = update.has("added_scopes") || update.has("removed_scopes");
    if has_scopes {
        added = Scope::list(&mut update, "added_scopes");
        removed = Scope::list(&mut update, "removed_scopes");
        let current = service.map_or(&[][..], |service| &service.scopes);
        let still_there = |gone: &Scope| current.iter().any(|scope| scope.scope == gone.scope);
        if added.is_empty() && removed.is_empty()
            || !added.iter().all(|scope| current.contains(scope))
            || removed.iter().any(still_there)
        {
            update.contradicts("added_scopes");
        }
    }
    let rows = update.list("rows", |raw, place| PluginRow::read(raw, place, notes));
    let labels: BTreeSet<&str> = rows.iter().map(PluginRow::label).collect();
    if labels.len() != rows.len() {
        update.contradicts("rows");
    }
    // Whoever keeps their access loses at most some actions. Everything else needs the person's permission again, and then the
    // two can't both be right.
    let only_goes = |row: &PluginRow| {
        matches!(
            row,
            PluginRow::Action {
                change: Changed::Removed,
                ..
            }
        )
    };
    let is_sound = match keeps_access {
        true => rows.iter().all(only_goes) && added.is_empty(),
        // And nobody loses anything without a reason.
        false => !rows.is_empty() || has_scopes,
    };
    if !is_sound {
        update.contradicts("keeps_access");
    }
    Some(ReadUpdate {
        update: PluginUpdate {
            from: update.plain("from_version")?,
            keeps_access,
            rows,
        },
        added,
        removed,
    })
}

impl PluginRow {
    /// The computer's word for what the row is about. An action has its own name.
    fn label(&self) -> &str {
        match self {
            Self::ServiceAdded(_) | Self::ServiceRemoved(_) => "connector",
            Self::Address { .. } => "url",
            Self::Tools { .. } => "tools",
            Self::SignIn { .. } => "sign_in",
            Self::Action { name, .. } => name,
        }
    }

    fn read(raw: &RawValue, place: String, notes: &Notes) -> Option<Self> {
        let known = ["change", "label", "before", "after", "also_changed"];
        let mut row = Reader::of(raw, place, &known, notes)?;
        let label = row.exact("label")?;
        let change = row.word("change", Changed::known, Changed::Other)?;
        let (has_before, has_after) = (row.has("before"), row.has("after"));
        let is_sound = match change {
            Changed::Added => !has_before && has_after,
            Changed::Removed => has_before && !has_after,
            Changed::Changed => has_before && has_after,
            Changed::Other(_) => true,
        };
        if !is_sound {
            row.contradicts("change");
        }
        let is_action = !["connector", "url", "tools", "sign_in"].contains(&label.as_str());
        if !is_action && row.has("also_changed") {
            row.wrong("also_changed", Wrong::NotKnown { word: None });
        }
        match label.as_str() {
            "connector" => {
                let is_added = match change {
                    Changed::Added => true,
                    Changed::Removed => false,
                    _ => {
                        row.contradicts("change");
                        return None;
                    }
                };
                let side = if is_added { "after" } else { "before" };
                let service = Service::read(row.inner(side, Service::MEMBERS)?)?;
                Some(match is_added {
                    true => Self::ServiceAdded(service),
                    false => Self::ServiceRemoved(service),
                })
            }
            "url" | "tools" => {
                if change != Changed::Changed {
                    row.contradicts("change");
                }
                let (before, after) = (row.exact("before")?, row.exact("after")?);
                Some(match label == "url" {
                    true => Self::Address { before, after },
                    false => Self::Tools { before, after },
                })
            }
            "sign_in" => {
                let mut side = |name: &str| {
                    let mut need = row
                        .has(name)
                        .then(|| row.inner(name, &["provider", "resource"]))??;
                    Need::read(&mut need)
                };
                Some(Self::SignIn {
                    before: side("before"),
                    after: side("after"),
                })
            }
            _ => Self::read_action(row, label, change),
        }
    }

    fn read_action(mut row: Reader<'_, '_>, name: String, change: Changed) -> Option<Self> {
        let mut side = |name: &str| {
            row.has(name)
                .then(|| Action::read(row.inner(name, Action::MEMBERS)?))
                .flatten()
        };
        let (before, after) = (side("before"), side("after"));
        let also = match row.has("also_changed") {
            true => row.exacts("also_changed"),
            false => Vec::new(),
        };
        for word in also.iter().filter(|word| !ALSO.contains(&word.as_str())) {
            let word = Some(word.clone());
            row.wrong("also_changed", Wrong::NotKnown { word });
        }
        each_once(&also, &row.place("also_changed"), row.notes);
        // Two sides that are the same say nothing, so then it has to stand here what is another thing.
        let says_nothing = change == Changed::Changed && before == after && also.is_empty();
        if says_nothing
            || row.has("also_changed") && (also.is_empty() || change != Changed::Changed)
        {
            row.contradicts("also_changed");
        }
        Some(Self::Action {
            name,
            change,
            before,
            after,
            also,
        })
    }
}

impl Action {
    const MEMBERS: &'static [&'static str] = &[
        "risk",
        "ask_first",
        "targets",
        "title",
        "email_send",
        "unavailable",
        "returns_credentials",
        "limited_inputs",
    ];

    fn read(mut row: Reader<'_, '_>) -> Option<Self> {
        let known = |word: &str| {
            Some(match word {
                "read" => Risk::Read,
                "write" => Risk::Write,
                "destructive" => Risk::Destructive,
                _ => return None,
            })
        };
        // The service leaves out what isn't so. A `false` there would be something new.
        let mut flag = |name: &str| {
            let is_set = row.maybe::<bool>(name);
            if is_set == Some(false) {
                row.wrong(name, Wrong::NotReadable);
            }
            is_set.unwrap_or_default()
        };
        let sends_email = flag("email_send");
        let is_unavailable = flag("unavailable");
        let returns_credentials = flag("returns_credentials");
        let has_limited_inputs = flag("limited_inputs");
        let action = Self {
            risk: row.word("risk", known, Risk::Other)?,
            asks_first: row.need("ask_first")?,
            targets: row.exacts("targets"),
            title: row.maybe_exact("title"),
            sends_email,
            is_unavailable,
            returns_credentials,
            has_limited_inputs,
        };
        // Sending email has a rule of its own. An action that also says something else about that is unclear.
        if sends_email
            && (!action.targets.is_empty()
                || action.risk == Risk::Read
                || !action.asks_first
                || is_unavailable)
        {
            row.contradicts("email_send");
        }
        Some(action)
    }
}
