//! One review, as a computer has made it and as the page shows it.
//!
//! **Everything that the computer says is on the page, or stands in [`NOT_ON_THE_PAGE`] with the reason.** A test changes each
//! member of every recorded review and looks whether the page changes with it. So a new part can't be read here and then be
//! forgotten on the page.

use std::collections::BTreeMap;

use phone_approval::Paragraph;
use phone_approval::phone_signed::Promise;
use serde_json::value::RawValue;

use crate::changelog::{self, Changelog, content_without_notes};
use crate::choices::{self, Choices};
use crate::flow::{Changed, Flow};
use crate::plugin::{Mark, Need, Plugin, PluginRow};
use crate::reading::{Flaw, Notes, Reader, Wrong, each_once};
use crate::used::UsedBy;

/// The members that the computer sends and that no page shows, with the reason. A star stands for any place in a list.
///
/// All of them are read, and none of them may be strange either.
pub const NOT_ON_THE_PAGE: &[(&str, &str)] = &[
    (
        "state",
        "the only word that it can be says that this is a review",
    ),
    (
        "change",
        "it has to be what the person tapped, and that is on the page",
    ),
    (
        "sections[*].facts[*].flow.update.access.wider",
        "it has to fit to `growth`, and that is on the page",
    ),
    (
        "needs[*].connect_ref",
        "a name for the computer's own use, the same in every row",
    ),
    (
        "sources",
        "it has to be the same as the sources of the flows, and those are on the page",
    ),
    (
        "sections[*].facts[*].flow.source.source_ref",
        "a name for the computer's own use, with which the page asks for the source",
    ),
    (
        "packages[*].bundled_skills[*].path",
        "it's made of the skill's name, and that is on the page",
    ),
    (
        "picks.sections[*].grant",
        "it only says that ticks here can allow something for good. What that is comes from the answer for the ticks, and that is on the page",
    ),
    (
        "sections[*].facts[*].choices",
        "it has to be empty: what can be chosen stands in `picks`",
    ),
    (
        "update.package",
        "it has to be the package that the review is about",
    ),
    (
        "update.used_by[*].user.kind",
        "the only word that it can be says that it's a Fonso",
    ),
    (
        "update.used_by[*].owner",
        "it has to be the module that runs the package, and that follows from the package's kind",
    ),
    (
        "update.truncated",
        "it has to fit to the length of the list and to `used_by_total`, and that is on the page",
    ),
];

/// Words that an author wrote. **Draw them as plain text, never as Markdown and never as links.**
///
/// A character that nobody can see stands there as its code, such as `\u202e`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prose {
    /// They stand one below the other.
    pub paragraphs: Vec<Paragraph>,
}

/// What a computer has found out about an installation, an update or an approval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    /// Its number at the computer that made it. Together with the digest it's what a yes names.
    pub id: String,
    /// The computer's digest of everything in it.
    pub digest: String,
    /// The package that all of it is about.
    pub subject: Subject,
    /// It belongs to something that a Fonso has proposed or the person is hiring, and only that page can say yes to it.
    pub proposal: Option<Proposal>,
    /// Whether every package could be checked.
    pub is_complete: bool,
    /// The packages that couldn't, with the reason. "At most five" is up to the screen.
    pub not_checked: Vec<NotChecked>,
    /// Every package that belongs to it, in the computer's order. The subject is among them.
    pub packages: Vec<Package>,
    /// What each module says about its packages.
    pub sections: Vec<Section>,
    /// The sign-ins that the packages need, each once.
    pub sign_ins: Vec<SignIn>,
    /// What there is to choose. What is chosen is on the page, not here.
    pub choices: Vec<Choices>,
    /// For an update: the files, and who uses the packages now.
    pub update: Option<Update>,
    /// Everything that takes the yes away because of what stands in the review.
    pub flaws: Vec<Flaw>,
    /// What the ticks in some of the lists can allow for good, by the key of the list.
    pub(crate) promises: BTreeMap<String, Promise>,
    /// What the computer says that it would do.
    pub(crate) change: Change,
    pub(crate) expires_at_ms: Option<i64>,
    /// The SHA-256 of the whole review in its canonical form, without the publishers' notes.
    pub(crate) content: String,
}

/// What a review is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    /// The sort of the package.
    pub kind: PackageKind,
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// The title that its publisher has given it. **It's only a label:** another package can have the same one, so the name
    /// always stands beside it.
    pub title: Option<String>,
    /// The publisher's own words about it.
    pub summary: Prose,
}

/// Where a review comes from that isn't the person's own tap in the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    /// The id of the Fonso that has asked for it.
    pub asked_by: Option<String>,
    /// The id of the Fonso that would be hired with it.
    pub hires: Option<String>,
}

/// A package that couldn't be checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotChecked {
    /// Its name.
    pub package: String,
    /// Its version.
    pub version: String,
    /// The module that has kept it from being checked. `None` if none has.
    pub module: Option<String>,
    /// The computer's code for the reason. New ones can come, and then "couldn't be checked" is enough.
    pub code: String,
}

/// The sort of a package.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PackageKind {
    /// A skill.
    Skill,
    /// A persona.
    Persona,
    /// An ability.
    Ability,
    /// A flow.
    Flow,
    /// A plugin.
    Plugin,
    /// A memory pack.
    MemoryPack,
    /// One that this version doesn't know. There's never a yes to it.
    Other(String),
}

impl PackageKind {
    /// Reads the word that the catalog has for it.
    pub fn from_word(word: &str) -> Self {
        Self::known(word).unwrap_or_else(|| Self::Other(word.to_owned()))
    }

    fn known(word: &str) -> Option<Self> {
        Some(match word {
            "skill" => Self::Skill,
            "persona" => Self::Persona,
            "ability" => Self::Ability,
            "flow" => Self::Flow,
            "plugin" => Self::Plugin,
            "memory-profile" => Self::MemoryPack,
            _ => return None,
        })
    }

    /// The word that the catalog has for it.
    pub fn word(&self) -> &str {
        match self {
            Self::Skill => "skill",
            Self::Persona => "persona",
            Self::Ability => "ability",
            Self::Flow => "flow",
            Self::Plugin => "plugin",
            Self::MemoryPack => "memory-profile",
            Self::Other(word) => word,
        }
    }

    /// The module that runs such packages and says what they do.
    pub(crate) fn module(&self) -> Option<&'static str> {
        Some(match self {
            Self::Skill | Self::Persona => "prefrontal",
            Self::Ability => "cerebellum",
            Self::Flow => FLOWS,
            Self::Plugin => PLUGINS,
            Self::MemoryPack => "magic-context",
            Self::Other(_) => return None,
        })
    }
}

/// Automations.
pub(crate) const FLOWS: &str = "basal";
/// Service Connections.
pub(crate) const PLUGINS: &str = "plexus";

/// One package of a review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// Its name. It's unique in the review, and two packages with the same title still have different ones.
    pub name: String,
    /// The version that would be there afterwards. For a skill from GitHub it's the commit.
    pub version: String,
    /// Its sort.
    pub kind: PackageKind,
    /// What would happen to it.
    pub status: Status,
    /// Who has published it.
    pub from: From,
    /// The packages that bring it along.
    pub parents: Vec<String>,
    /// The publisher's own words about it.
    pub summary: Prose,
    /// The skills that a plugin has within it.
    pub skills: Vec<String>,
    /// The computer doesn't run it before somebody has approved it there.
    pub needs_approval_here: bool,
    /// What its publisher says is new. `None` if the computer has sent nothing about it that can be shown.
    pub changelog: Option<Changelog>,
}

/// What would happen to a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// It would be installed.
    Added,
    /// It's there already and stays as it is.
    Present,
    /// It would take the place of another version.
    Updated {
        /// The version that is there now.
        from: String,
    },
    /// It goes, because nothing needs it any more. That matters as much as what comes.
    Removed,
    /// Something that this version doesn't know.
    Other(String),
}

/// Who has published a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    /// A publisher of a registry.
    Publisher {
        /// The publisher's own part of the name, such as `@cortexkit`.
        scope: String,
        /// The fingerprint of the key that has signed it. Two registries can each have a publisher of the same name, and this is
        /// what tells them apart.
        fingerprint: String,
        /// The registry has certified it as CortexKit's own. **Only this makes the mark, and never the name.**
        is_certified: bool,
    },
    /// A place on GitHub. Nobody has certified it.
    GitHub {
        /// The SHA-256 of what is there.
        content: String,
    },
}

/// What one module says about its packages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// The module's id.
    pub module: String,
    /// The heading.
    pub label: String,
    /// What it says.
    pub content: Content,
}

/// What a section says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Content {
    /// One text for all of its packages.
    Text {
        /// The text.
        text: Prose,
        /// The packages, by name and version.
        packages: Vec<(String, String)>,
    },
    /// Flows, each with what it may do.
    Flows {
        /// In the computer's order.
        flows: Vec<Flow>,
    },
    /// Plugins, each with its service and what it may do there.
    Plugins {
        /// In the computer's order.
        plugins: Vec<Plugin>,
    },
}

impl Content {
    fn packages(&self) -> Vec<(&str, &str)> {
        match self {
            Self::Text { packages, .. } => (packages.iter())
                .map(|(name, version)| (name.as_str(), version.as_str()))
                .collect(),
            Self::Flows { flows } => (flows.iter())
                .map(|flow| (flow.package.as_str(), flow.version.as_str()))
                .collect(),
            Self::Plugins { plugins } => (plugins.iter())
                .map(|plugin| (plugin.package.as_str(), plugin.version.as_str()))
                .collect(),
        }
    }
}

/// A sign-in that some of the packages need. A missing one doesn't stop the installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignIn {
    /// With whom. The person can have several accounts there, and nothing in a review says which.
    pub need: Need,
    /// The computer's own name for the sign-ins of this review. It goes back exactly as it came when the person adds a key right here, and it
    /// means nothing to them, so no page shows it. A review has only one. `None` when it names two or an empty one: nobody could say which of
    /// them the key would be saved for, so an app offers no form for it.
    pub reference: Option<String>,
    /// The packages that need it.
    pub needed_by: Vec<NeededBy>,
}

/// A package that needs a sign-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeededBy {
    /// Its name.
    pub package: String,
    /// Its version.
    pub version: String,
    /// The module that would use the sign-in.
    pub module: String,
}

/// What an update would change in the files, and whom it's about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    /// The packages that would be updated.
    pub files: Vec<Files>,
    /// Who uses them now. `None` if the computer doesn't say it.
    pub used_by: Option<UsedBy>,
    /// "No additional access." The computer has compared every package that changes, and none of them can do more than before. When this is
    /// `false`, the page says nothing about it: something may be new, or nobody has looked.
    pub adds_no_access: bool,
}

/// The files of one package before and after.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The package.
    pub package: String,
    /// What is there now.
    pub before: Archive,
    /// What would be there.
    pub after: Archive,
    /// The computer can compare the two. It can't for a skill from GitHub, because it only has the digest of the old one.
    pub can_be_compared: bool,
}

/// The files of one version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archive {
    /// The version. For a skill from GitHub it's the commit.
    pub version: String,
    /// The SHA-256 of all files.
    pub digest: String,
}

/// What the computer says that it would do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Change {
    Add {
        name: String,
        /// A proposal can leave it open.
        version: Option<String>,
    },
    Update {
        name: String,
        version: String,
        /// For a skill from GitHub.
        content: Option<String>,
    },
    ApproveHere {
        name: String,
        version: String,
    },
    /// Something that the phone never asks for: removing, several at once, or a new kind.
    #[default]
    SomethingElse,
}

const REVIEW: [&str; 16] = [
    "state",
    "complete",
    "review_id",
    "review_digest",
    "expires_at_ms",
    "change",
    "subject",
    "packages",
    "sections",
    "sources",
    "picks",
    "needs",
    "update",
    "requested_by",
    "agent_id",
    "incomplete",
];

/// One row of `sources` or the source of a flow, for comparing the two.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SourceRow {
    pub package: String,
    pub version: String,
    pub reference: String,
    pub language: String,
    pub digest: String,
    pub bytes: u64,
}

impl Review {
    /// Reads a review. `None` if it's something else, or if what a yes would have to name can't be read.
    pub(crate) fn read(raw: &RawValue) -> Option<Self> {
        let notes = Notes::default();
        let mut review = Reader::of(raw, String::new(), &REVIEW, &notes)?;
        if review.need::<String>("state")? != "review" {
            return None;
        }
        let id = review.need::<String>("review_id")?;
        let digest = review.digest("review_digest")?;
        let subject = read_subject(&mut review)?;
        let change = read_change(&mut review);
        let is_complete = review.need::<bool>("complete").unwrap_or_default();
        let not_checked = review.maybe_list("incomplete", |raw, place| {
            read_not_checked(raw, place, &notes)
        });
        if is_complete && not_checked.is_some() {
            review.contradicts("incomplete");
        }
        let mut size_of_notes = 0;
        let mut packages = review.list("packages", |raw, place| {
            read_package(raw, place, &notes, &mut size_of_notes)
        });
        changelog::keep_only_what_fits(&mut packages, size_of_notes);
        let sections = review.list("sections", |raw, place| read_section(raw, place, &notes));
        let sources = review.list("sources", |raw, place| read_source(raw, place, &notes));
        let needs = review.maybe_list("needs", |raw, place| read_need(raw, place, &notes));
        let (choices, promises) = match review.has("picks") {
            true => choices::read(&mut review),
            false => Default::default(),
        };
        let has_choices = review.has("picks");
        let proposal = read_proposal(&mut review);
        let update = match review.has("update") {
            true => read_update(&mut review, &subject.name, &packages),
            false => None,
        };
        let is_updated = |package: &Package| matches!(package.status, Status::Updated { .. });
        if !review.has("update")
            && (matches!(change, Change::Update { .. }) || packages.iter().any(is_updated))
        {
            // The files and those who use it are missing, and nothing else would say so.
            review.wrong("update", Wrong::NotReadable);
        }
        let review = Self {
            expires_at_ms: review.need("expires_at_ms"),
            id,
            digest,
            subject,
            proposal,
            is_complete,
            not_checked: not_checked.unwrap_or_default(),
            packages,
            sections,
            sign_ins: sign_ins(needs.as_deref().unwrap_or_default()),
            choices,
            promises,
            update,
            flaws: Vec::new(),
            change,
            content: if size_of_notes == 0 {
                crate::digests::content_of(raw)?
            } else {
                content_without_notes(raw)?
            },
        };
        crate::fits::check(&review, &sources, needs.as_deref(), has_choices, &notes);
        let mut review = Self {
            flaws: notes.into_flaws(),
            ..review
        };
        let adds_no_access = review.surely_adds_no_access();
        if let Some(update) = &mut review.update {
            update.adds_no_access = adds_no_access;
        }
        Some(review)
    }

    /// Only what a computer has compared counts here. A new package, one of a sort that nobody compares, and a review with something strange
    /// in it say nothing for sure.
    fn surely_adds_no_access(&self) -> bool {
        let is_compared = |package: &Package| match &package.status {
            Status::Present | Status::Removed => true,
            Status::Updated { .. } => {
                let mut flows = self.flows();
                let mut plugins = self.plugins();
                flows
                    .find(|flow| flow.package == package.name)
                    .is_some_and(flow_adds_nothing)
                    || plugins
                        .find(|plugin| plugin.package == package.name)
                        .is_some_and(plugin_adds_nothing)
            }
            Status::Added | Status::Other(_) => false,
        };
        self.is_complete
            && self.flaws.is_empty()
            && self.choices.is_empty()
            && self.packages.iter().all(is_compared)
    }

    /// The package with this name.
    pub fn package(&self, name: &str) -> Option<&Package> {
        self.packages.iter().find(|package| package.name == name)
    }

    /// Every flow, with its section.
    pub fn flows(&self) -> impl Iterator<Item = &Flow> {
        self.sections
            .iter()
            .flat_map(|section| match &section.content {
                Content::Flows { flows } => flows.as_slice(),
                _ => &[],
            })
    }

    /// Every plugin.
    pub fn plugins(&self) -> impl Iterator<Item = &Plugin> {
        self.sections
            .iter()
            .flat_map(|section| match &section.content {
                Content::Plugins { plugins } => plugins.as_slice(),
                _ => &[],
            })
    }

    /// The packages of a section, by name and version.
    pub(crate) fn covered(&self) -> impl Iterator<Item = (usize, &str, &str)> {
        (self.sections.iter().enumerate()).flat_map(|(at, section)| {
            let packages = section.content.packages().into_iter();
            packages.map(move |(name, version)| (at, name, version))
        })
    }
}

fn flow_adds_nothing(flow: &Flow) -> bool {
    let update = flow.update.as_ref();
    update.is_some_and(|update| {
        let access = update.access.as_ref();
        access.is_some_and(|access| access.more.is_empty() && !access.erases_values)
            && (update.rows.iter()).all(|row| row.change == Changed::Removed)
    })
}

fn plugin_adds_nothing(plugin: &Plugin) -> bool {
    let is_less = |row: &PluginRow| match row {
        PluginRow::ServiceRemoved(_) => true,
        PluginRow::Action { change, .. } => *change == Changed::Removed,
        _ => false,
    };
    let update = plugin.update.as_ref();
    update.is_some_and(|update| update.keeps_access && update.rows.iter().all(is_less))
        && (plugin.scopes.iter()).all(|row| matches!(row.mark, Some(Mark::Kept | Mark::Removed)))
}

fn read_subject(review: &mut Reader<'_, '_>) -> Option<Subject> {
    let mut subject = review.inner("subject", &["kind", "name", "version", "title", "summary"])?;
    Some(Subject {
        kind: subject.word("kind", PackageKind::known, PackageKind::Other)?,
        name: subject.plain("name")?,
        version: subject.plain("version")?,
        title: subject.maybe_label("title"),
        summary: subject.prose("summary").unwrap_or_default(),
    })
}

fn read_change(review: &mut Reader<'_, '_>) -> Change {
    let kinds = ["add", "update", "approve_here", "remove"];
    let Some(mut change) = review.inner("change", &kinds) else {
        return Change::default();
    };
    let there: Vec<&str> = kinds.into_iter().filter(|kind| change.has(kind)).collect();
    let [kind] = there[..] else {
        if there.len() > 1 {
            review.contradicts("change");
        }
        return Change::default();
    };
    // Removing a package names no version, and several updates at once are a list.
    let is_list = |change: &mut Reader<'_, '_>| {
        (change.raw(kind)).is_some_and(|raw| raw.get().starts_with('['))
    };
    if kind == "remove" || is_list(&mut change) {
        return Change::SomethingElse;
    }
    let Some(mut what) = change.inner(kind, &["name", "version", "commit", "content_sha256"])
    else {
        return Change::default();
    };
    let name = what.plain("name");
    // A skill from GitHub has a commit instead of a version. Until now, it's only updated by itself.
    let is_from_github = what.has("commit") || what.has("content_sha256");
    if is_from_github {
        if what.has("version") || kind != "update" {
            what.contradicts("commit");
        }
        return match (name, what.plain("commit"), what.digest("content_sha256")) {
            (Some(name), Some(version), Some(content)) if kind == "update" => Change::Update {
                name,
                version,
                content: Some(content),
            },
            _ => Change::SomethingElse,
        };
    }
    // Only a proposal can leave the version open.
    let is_open = kind == "add" && what.is_null("version");
    let version = match is_open {
        true => None,
        false => what.plain("version"),
    };
    match (kind, name, version) {
        ("add", Some(name), version) => Change::Add { name, version },
        ("update", Some(name), Some(version)) => Change::Update {
            name,
            version,
            content: None,
        },
        ("approve_here", Some(name), Some(version)) => Change::ApproveHere { name, version },
        _ => Change::SomethingElse,
    }
}

fn read_not_checked(raw: &RawValue, place: String, notes: &Notes) -> Option<NotChecked> {
    let known = ["package", "version", "module_id", "code"];
    let mut row = Reader::of(raw, place, &known, notes)?;
    Some(NotChecked {
        package: row.plain("package")?,
        version: row.plain("version")?,
        module: row.maybe_label("module_id"),
        code: row.label("code")?,
    })
}

/// The list in the detail of a refusal has the same rows as the one in a review. What isn't clear there is left out, because the
/// refusal is what counts.
pub(crate) fn read_rows_not_checked(detail: &RawValue) -> Vec<NotChecked> {
    let notes = Notes::default();
    let Some(mut detail) = Reader::of(detail, String::new(), &["incomplete", "packages"], &notes)
    else {
        return Vec::new();
    };
    detail
        .maybe_list("incomplete", |raw, place| {
            read_not_checked(raw, place, &notes)
        })
        .unwrap_or_default()
}

fn read_package(
    raw: &RawValue,
    place: String,
    notes: &Notes,
    size_of_notes: &mut usize,
) -> Option<Package> {
    let known = [
        "name",
        "kind",
        "version",
        "status",
        "from_version",
        "publisher",
        "source",
        "content_sha256",
        "parents",
        "summary",
        "approval_here",
        "bundled_skills",
        "changelog",
    ];
    let mut package = Reader::of(raw, place, &known, notes)?;
    let kind = package.word("kind", PackageKind::known, PackageKind::Other)?;
    let from_version = (package.has("from_version"))
        .then(|| package.plain("from_version"))
        .flatten();
    let status = package.word(
        "status",
        |word| {
            Some(match word {
                "added" => Status::Added,
                "present" => Status::Present,
                "updated" => Status::Updated {
                    from: from_version.clone().unwrap_or_default(),
                },
                "removed" => Status::Removed,
                _ => return None,
            })
        },
        Status::Other,
    )?;
    let is_updated = matches!(status, Status::Updated { .. });
    let version = package.plain("version")?;
    if is_updated != from_version.is_some() || from_version.as_ref() == Some(&version) {
        package.contradicts("from_version");
    }
    let from = read_from(&mut package)?;
    let parents = package.exacts("parents");
    each_once(&parents, &package.place("parents"), notes);
    let needs_approval_here = package.has("approval_here")
        && package
            .word(
                "approval_here",
                |word| (word == "needed").then_some(()),
                drop,
            )
            .is_some();
    let skills = read_skills(&mut package, &kind);
    let changelog = changelog::read(&mut package, &from, &status, &version, size_of_notes);
    Some(Package {
        name: package.plain("name")?,
        version,
        kind,
        status,
        from,
        parents,
        summary: package.prose("summary").unwrap_or_default(),
        skills,
        needs_approval_here,
        changelog,
    })
}

fn read_from(package: &mut Reader<'_, '_>) -> Option<From> {
    if package.has("source") {
        let _ = package.word("source", |word| (word == "github").then_some(()), drop);
        if package.has("publisher") {
            package.contradicts("publisher");
        }
        return Some(From::GitHub {
            content: package.digest("content_sha256")?,
        });
    }
    if package.has("content_sha256") {
        package.contradicts("content_sha256");
    }
    let mut publisher = package.inner("publisher", &["scope", "fingerprint", "first_party"])?;
    Some(From::Publisher {
        scope: publisher.plain("scope")?,
        fingerprint: publisher.plain("fingerprint")?,
        is_certified: publisher.maybe("first_party").unwrap_or_default(),
    })
}

/// The skills within a plugin. Each has a file of a fixed name, so its own name is enough for the page.
fn read_skills(package: &mut Reader<'_, '_>, kind: &PackageKind) -> Vec<String> {
    let notes = package.notes;
    let skills = package.maybe_list("bundled_skills", |raw, place| {
        let mut skill = Reader::of(raw, place, &["name", "path"], notes)?;
        let name = skill.plain("name")?;
        let is_name = (name.bytes())
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));
        if !is_name || name == "." || name == ".." {
            skill.wrong("name", Wrong::NotReadable);
        }
        if skill.need::<String>("path")? != format!("skills/{name}/SKILL.md") {
            skill.contradicts("path");
        }
        Some(name)
    });
    let Some(skills) = skills else {
        return Vec::new();
    };
    if skills.is_empty() || *kind != PackageKind::Plugin {
        package.contradicts("bundled_skills");
    }
    // On most computers, two names that differ only in capital letters are one file.
    let small = skills.iter().map(|name| name.to_ascii_lowercase());
    each_once(small, &package.place("bundled_skills"), notes);
    skills
}

/// Reads the name and the version of a package that a row is about.
pub(crate) fn read_whose(row: &mut Reader<'_, '_>) -> Option<(String, String)> {
    row.plain("package").zip(row.plain("version"))
}

fn read_section(raw: &RawValue, place: String, notes: &Notes) -> Option<Section> {
    let known = ["module_id", "label", "text", "packages", "facts"];
    let mut section = Reader::of(raw, place, &known, notes)?;
    let module = section.label("module_id")?;
    let label = section.label("label").unwrap_or_default();
    let has_facts = module == FLOWS || module == PLUGINS;
    let others: &[&str] = match has_facts {
        true => &["text", "packages"],
        false => &["facts"],
    };
    for name in others.iter().filter(|name| section.has(name)) {
        section.wrong(name, Wrong::NotKnown { word: None });
    }
    let content = if module == FLOWS {
        Content::Flows {
            flows: section.list("facts", |raw, place| Flow::read(raw, place, notes)),
        }
    } else if module == PLUGINS {
        Content::Plugins {
            plugins: section.list("facts", |raw, place| Plugin::read(raw, place, notes)),
        }
    } else {
        if !["prefrontal", "cerebellum", "magic-context"].contains(&module.as_str()) {
            let word = Some(module.clone());
            section.wrong("module_id", Wrong::NotKnown { word });
        }
        Content::Text {
            text: section.prose("text").unwrap_or_default(),
            packages: section.list("packages", |raw, place| {
                let mut row = Reader::of(raw, place, &["package", "version"], notes)?;
                read_whose(&mut row)
            }),
        }
    };
    Some(Section {
        module,
        label,
        content,
    })
}

fn read_source(raw: &RawValue, place: String, notes: &Notes) -> Option<SourceRow> {
    let known = [
        "package",
        "version",
        "bytes",
        "language",
        "sha256",
        "source_ref",
    ];
    let mut row = Reader::of(raw, place, &known, notes)?;
    let (package, version) = read_whose(&mut row)?;
    Some(SourceRow {
        package,
        version,
        reference: row.need("source_ref")?,
        language: row.label("language")?,
        digest: row.digest("sha256")?,
        bytes: row.need("bytes")?,
    })
}

/// One row of `needs`.
pub(crate) struct NeedRow {
    pub reference: String,
    pub need: Need,
    pub by: NeededBy,
}

fn read_need(raw: &RawValue, place: String, notes: &Notes) -> Option<NeedRow> {
    let known = [
        "connect_ref",
        "consumer",
        "package",
        "version",
        "provider",
        "resource",
    ];
    let mut row = Reader::of(raw, place, &known, notes)?;
    let (package, version) = read_whose(&mut row)?;
    Some(NeedRow {
        reference: row.need("connect_ref")?,
        by: NeededBy {
            package,
            version,
            module: row.label("consumer")?,
        },
        need: Need::read(&mut row)?,
    })
}

/// Several packages can need the same sign-in, and the person has to see it only once.
fn sign_ins(rows: &[NeedRow]) -> Vec<SignIn> {
    let mut all: Vec<SignIn> = Vec::new();
    let reference = (rows.first().map(|row| &row.reference))
        .filter(|one| !one.is_empty() && rows.iter().all(|row| row.reference == **one));
    for row in rows {
        match all.iter_mut().find(|one| one.need == row.need) {
            Some(one) => one.needed_by.push(row.by.clone()),
            None => all.push(SignIn {
                need: row.need.clone(),
                reference: reference.cloned(),
                needed_by: vec![row.by.clone()],
            }),
        }
    }
    all
}

fn read_proposal(review: &mut Reader<'_, '_>) -> Option<Proposal> {
    let hires = review.maybe_exact("agent_id");
    let is_asked = review.has("requested_by");
    let mut asked_by = None;
    if is_asked {
        asked_by =
            (review.inner("requested_by", &["agent_id"])).and_then(|mut by| by.exact("agent_id"));
    }
    (is_asked || review.has("agent_id")).then_some(Proposal { asked_by, hires })
}

fn read_update(review: &mut Reader<'_, '_>, subject: &str, packages: &[Package]) -> Option<Update> {
    let known = ["package", "rows", "truncated", "used_by", "used_by_total"];
    let mut update = review.inner("update", &known)?;
    let notes = update.notes;
    if update.plain("package").is_some_and(|name| name != subject) {
        update.contradicts("package");
    }
    let files = update.list("rows", |raw, place| {
        let mut row = Reader::of(raw, place, &["package", "from", "to"], notes)?;
        let package = row.plain("package")?;
        let its = packages.iter().find(|one| one.name == package);
        let content = its.and_then(|its| match &its.from {
            From::GitHub { content } => Some(content),
            From::Publisher { .. } => None,
        });
        // A skill from GitHub is no archive, but its content has a digest, too.
        let digest = match content {
            Some(_) => "content_sha256",
            None => "archive_sha256",
        };
        let archive = |row: &mut Reader<'_, '_>, name| {
            let mut archive = row.inner(name, &["version", digest])?;
            Some(Archive {
                version: archive.plain("version")?,
                digest: archive.digest(digest)?,
            })
        };
        let files = Files {
            before: archive(&mut row, "from")?,
            after: archive(&mut row, "to")?,
            can_be_compared: content.is_none(),
            package,
        };
        if content.is_some_and(|content| *content != files.after.digest) {
            row.contradicts("to");
        }
        let is_it = its.is_some_and(|package| {
            package.version == files.after.version
                && package.status
                    == Status::Updated {
                        from: files.before.version.clone(),
                    }
        });
        if !is_it {
            row.contradicts("package");
        }
        Some(files)
    });
    let names = files.iter().map(|files| &files.package);
    each_once(names, &update.place("rows"), notes);
    let is_updated = |package: &&Package| matches!(package.status, Status::Updated { .. });
    if packages.iter().filter(is_updated).count() != files.len() {
        update.contradicts("rows");
    }
    let (used_by, says_cut) = UsedBy::read(&mut update, packages);
    if says_cut && !used_by.as_ref().is_some_and(|used_by| used_by.is_cut) {
        update.contradicts("truncated");
    }
    Some(Update {
        files,
        used_by,
        // Only the whole review can say it.
        adds_no_access: false,
    })
}
