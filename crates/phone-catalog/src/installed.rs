//! What one computer says about its packages, read once.

use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

use phone_merge::Millis;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    json::{Member, Members, Unexpected},
    limits,
    names::{NameAndVersion, PackageId, Version},
    public::{Memory, memory, package, title},
    words::is_hex,
};

/// Everything that one computer has.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Installed {
    pub packages: BTreeMap<PackageId, Held>,
    /// Rows of which not even the package can be read. Each can be any.
    pub nameless: u32,
    /// `None` if the computer doesn't say how it stands, or not so that it can be read. It never means "off".
    pub setting: Option<Setting>,
    /// Why the computer couldn't make what it has chosen ready.
    pub blocked: Option<Blocked>,
    /// The last look for updates.
    pub check: Option<UpdateCheck>,
    /// The computer hasn't heard everything from the main computer yet, so somebody else can use a package by now.
    pub uses_behind: bool,
}

/// One package on one computer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Held {
    pub versions: Vec<Arc<HeldVersion>>,
    /// There are rows of it that can't be read, or that contradict each other.
    pub is_broken: bool,
}

/// One version of a package on one computer. Two can be there at once: the one that is chosen, and an older one that is still
/// in use until the chosen one is ready.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct HeldVersion {
    pub version: Arc<str>,
    /// The title of this version. The public list has that of the latest one.
    pub title: Option<Arc<str>>,
    /// Whether it's the chosen one. `None` if the computer doesn't say so.
    pub pinned: Option<bool>,
    /// Somebody has chosen the package itself, and it isn't only there because another one needs it.
    pub selected: bool,
    pub here: Here,
    pub approval: Approval,
    pub update: Update,
    pub updated_itself: Option<UpdatedItself>,
    /// The services that haven't taken it yet, by their ids.
    pub waits_for: Arc<[Arc<str>]>,
    /// The packages that need it. `None` while the computer doesn't know that.
    pub required_by: Option<Arc<[Arc<str>]>>,
    /// What the computer calls the publisher.
    pub publisher: Option<Arc<str>>,
    /// The registry has certified exactly this version as CortexKit's own.
    pub certified: bool,
    pub uses: Uses,
    pub memory: Option<Memory>,
    pub source: Source,
}

/// How far a version is on the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Here {
    Active,
    Waiting,
    Skipped,
    /// The computer doesn't know it, says nothing, or uses a word of a later version.
    Unknown,
}

/// Whether the person has to approve a version on the computer first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Approval {
    NotNeeded,
    Needed,
    /// It says something else about an approval.
    Unclear,
}

/// Who uses a version, by their ids. Each is `None` if the computer doesn't say it so that it can be read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Uses {
    pub fonsos: Option<Arc<[Arc<str>]>>,
    pub projects: Option<Arc<[Arc<str>]>>,
    pub machines: Option<Arc<[Arc<str>]>>,
}

/// Where a package comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Source {
    Registry,
    GitHub {
        repository: Arc<str>,
        /// The name of the skill in it.
        skill: Option<Arc<str>>,
        /// The SHA-256 of what is installed.
        digest: Option<Arc<str>>,
    },
    /// It names a source that this version of the app doesn't know.
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Update {
    /// The computer names none. Only a complete check makes that a "there is none".
    None,
    Offered {
        version: Arc<str>,
        how: UpdateHow,
        /// It has to be approved on this computer first.
        needs_approval: bool,
    },
    /// It names one, and not so that it can be read or believed.
    Unclear,
}

/// Whether an update can come by itself. It says nothing about whether the switch is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UpdateHow {
    /// It can.
    ByItself,
    /// It waits for a person, or for this moment.
    ByHand(Reason),
    /// The computer hasn't looked at it yet.
    NotSaid,
}

/// Why an update doesn't come by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Reason {
    /// It's another major version.
    Major,
    /// It was published a moment ago, and can come by itself after this one. `None` if the computer doesn't name it.
    TooNew {
        /// When it can come.
        at: Option<Millis>,
    },
    /// Its publisher has to be approved.
    Publisher,
    /// It wants more access.
    Access,
    /// The person has to choose something.
    Choices,
    /// It needs another connection.
    Connection,
    /// It takes another package away.
    Removes,
    /// It was tried already.
    Tried,
    /// The review of it isn't complete.
    ReviewIncomplete,
    /// Something that this version of the app doesn't know. A person has to look at it.
    Other,
}

/// A version that has come by itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct UpdatedItself {
    pub at: Millis,
    /// The id of the computer that has done it.
    pub machine: Arc<str>,
}

/// Why a computer can't make what it has chosen ready. It tries again by itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Blocked {
    pub why: Trouble,
    /// The service that is in the way.
    pub module: Option<Arc<str>>,
    /// The package that it's about. `None` if the computer doesn't name one, as older ones never do.
    pub package: Option<NameAndVersion>,
}

/// What is in the way of a package on a computer.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trouble {
    /// A service that uses the package didn't answer.
    ServiceSilent,
    /// A service has refused the packages.
    ServiceRefused,
    /// A service has answered with something that the computer can't use.
    ServiceUnclear,
    /// The registry didn't answer in time.
    RegistrySilent,
    /// The computer hasn't approved the publisher yet.
    PublisherNotApproved,
    /// Other packages were chosen meanwhile, and the next try is about those.
    ChosenAnew,
    /// A code that this version of the app doesn't know.
    Other(Arc<str>),
}

/// The last look for updates.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCheck {
    /// When it was, by the clock of the computer.
    pub at: Millis,
    /// Every package was looked at. Only then a package without an update has none.
    pub complete: bool,
    /// The registries that couldn't be asked.
    pub failed: Arc<[FailedCheck]>,
}

/// A registry that couldn't be asked for updates.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailedCheck {
    /// Why.
    pub why: CheckTrouble,
    /// The registry's address or the publisher's scope that has none.
    pub whom: Option<Arc<str>>,
}

/// Why a registry couldn't be asked for updates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CheckTrouble {
    /// It didn't answer.
    Unreachable,
    /// What it sent isn't signed rightly.
    Invalid,
    /// It has more versions than the computer looks through.
    TooMany,
    /// There's no registry for this publisher.
    NoRegistry,
    /// A word that this version of the app doesn't know.
    Other,
}

/// How the switch for automatic updates stands, as one computer says it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Setting {
    pub on: bool,
    /// The number of its last change. It rises with each, but only within one group of computers.
    pub position: i64,
    /// When it was changed, and the id of the computer where. `None` if it never was.
    pub changed: Option<(Millis, Arc<str>)>,
    /// The group of computers that share it. `None` if the computer stands for itself.
    pub fleet: Option<Arc<str>>,
}

/// The length of the ids of computers and of their groups.
const MACHINE: usize = 32;

fn machine(of: &Members<'_>, name: &str) -> Option<Arc<str>> {
    of.exact(name).filter(|id| is_hex(id, MACHINE))
}

/// Reads an answer to `catalog.installed`.
///
/// What can't be read costs as little as possible: a broken row makes its package unclear, and one that doesn't even name its
/// package makes them all so, because it can be any.
pub(crate) fn read_installed(body: &[u8]) -> Result<Installed, Unexpected> {
    let members = Members::of_answer(body, limits::ANSWER)?;
    let rows = (members.list("packages"))
        .ok_or_else(|| Unexpected::new("the list `packages` is missing or not a list"))?;
    let check = members.object("updates").and_then(|of| check(&of));
    let mut installed = Installed {
        setting: members.object("auto_updates").and_then(|of| setting(&of)),
        blocked: None,
        nameless: u32::try_from(rows.len().saturating_sub(limits::ROWS)).unwrap_or(u32::MAX),
        packages: BTreeMap::new(),
        check,
        uses_behind: members.is_true("uses_behind"),
    };
    let is_checked = installed.check.is_some();
    let mut seen: HashSet<(PackageId, Arc<str>)> = HashSet::new();
    for raw in rows.into_iter().take(limits::ROWS) {
        let row = Members::of(raw);
        let Some((row, id)) = row.and_then(|row| {
            let id = package(&row)?;
            Some((row, id))
        }) else {
            installed.nameless = installed.nameless.saturating_add(1);
            continue;
        };
        let held = installed.packages.entry(id.clone()).or_default();
        let Some(version) = version(&row, &id, is_checked) else {
            held.is_broken = true;
            continue;
        };
        if seen.insert((id, version.version.clone())) {
            held.versions.push(Arc::new(version));
        } else {
            // Two rows about the same version. Nobody can say which of them holds.
            held.versions.retain(|one| one.version != version.version);
            held.is_broken = true;
        }
    }
    installed.blocked = (members.object("pending_error")).map(|of| blocked(&of, &installed));
    Ok(installed)
}

/// The setting, whole or not at all: one that contradicts itself says nothing about how the switch stands.
pub(crate) fn setting(of: &Members<'_>) -> Option<Setting> {
    let (on, position) = (of.flag("on")?, of.count("log_position")?);
    let changed = if position == 0 {
        // Nobody has ever touched it, so it's off, and there's no change to name.
        if on || of.has("changed_at_ms") || of.has("changed_on") {
            return None;
        }
        None
    } else {
        Some((of.count("changed_at_ms")?, machine(of, "changed_on")?))
    };
    let fleet = match of.get("fleet") {
        Member::Absent => None,
        _ => Some(machine(of, "fleet")?),
    };
    Some(Setting {
        on,
        position,
        changed,
        fleet,
    })
}

fn blocked(of: &Members<'_>, installed: &Installed) -> Blocked {
    let code = of.exact("code");
    let why = match code.as_deref() {
        Some("consumer_unavailable") => Trouble::ServiceSilent,
        Some("consumer_refused") => Trouble::ServiceRefused,
        Some("consumer_contract_violation") => Trouble::ServiceUnclear,
        Some("registry_timeout") => Trouble::RegistrySilent,
        Some("publisher_trust_required") => Trouble::PublisherNotApproved,
        Some("plan_stale") => Trouble::ChosenAnew,
        _ => Trouble::Other(code.unwrap_or_default()),
    };
    let package = (of.text("package")).and_then(|text| NameAndVersion::read(&text));
    Blocked {
        why,
        module: of.exact("module_id"),
        // Any sentence with an `@` has two halves. Only what a registry can have is surely a package, or what stands in a row of
        // the same answer, such as a skill from GitHub, whose version is a commit.
        package: package.filter(|its| its.is_from_a_registry() || installed.has(its)),
    }
}

/// `None` unless it says both when it was and whether it was whole. Then what stands in the rows about updates can't be
/// believed either.
fn check(of: &Members<'_>) -> Option<UpdateCheck> {
    let failed = |raw: &RawValue| {
        let of = Members::of(raw);
        let word = of.as_ref().and_then(|of| of.text("reason"));
        FailedCheck {
            why: match word.as_deref() {
                Some("unreachable") => CheckTrouble::Unreachable,
                Some("invalid") => CheckTrouble::Invalid,
                Some("bounded") => CheckTrouble::TooMany,
                Some("not_mapped") => CheckTrouble::NoRegistry,
                _ => CheckTrouble::Other,
            },
            whom: of.and_then(|of| of.exact("registry").or_else(|| of.exact("scope"))),
        }
    };
    let list = of.list("failed").unwrap_or_default();
    Some(UpdateCheck {
        at: of.count("checked_at_ms")?,
        complete: of.flag("complete")?,
        failed: (list.into_iter().take(limits::FAILED_CHECKS))
            .map(failed)
            .collect(),
    })
}

fn version(row: &Members<'_>, id: &PackageId, is_checked: bool) -> Option<HeldVersion> {
    let version = row.exact("version")?;
    let publisher = row.object("publisher");
    let uses = row.object("used_by").map(|of| Uses {
        fonsos: of.names("agents"),
        projects: of.names("projects"),
        machines: of.names("computer"),
    });
    let source = match row.get("source") {
        Member::Absent => Source::Registry,
        _ => match (row.text("source").as_deref(), row.exact("repository")) {
            (Some("github"), Some(repository)) => Source::GitHub {
                repository,
                skill: row.exact("skill"),
                digest: row.exact("content_sha256"),
            },
            _ => Source::Other,
        },
    };
    Some(HeldVersion {
        title: title(row),
        pinned: row.flag("pinned"),
        selected: row.is_true("selected"),
        here: match row.text("here").as_deref() {
            Some("active") => Here::Active,
            Some("waiting") => Here::Waiting,
            Some("skipped") => Here::Skipped,
            _ => Here::Unknown,
        },
        approval: approval(row),
        update: match row.get("update") {
            Member::Absent => Update::None,
            _ => (row.object("update").filter(|_| is_checked))
                .and_then(|of| update(&of, &version))
                .unwrap_or(Update::Unclear),
        },
        updated_itself: (row.object("updated_automatically"))
            .filter(|of| of.exact("version").as_deref() == Some(&*version))
            .and_then(|of| {
                Some(UpdatedItself {
                    at: of.count("at_ms")?,
                    machine: machine(&of, "computer")?,
                })
            }),
        waits_for: row.names("waiting_for").unwrap_or_default(),
        required_by: row.names("required_by"),
        publisher: publisher.as_ref().and_then(|of| of.exact("scope")),
        certified: publisher.is_some_and(|of| of.is_true("first_party")),
        uses: uses.unwrap_or_default(),
        memory: (row.object("memory_profile"))
            .filter(|_| &*id.kind == "memory-profile")
            .map(|of| memory(&of)),
        source,
        version,
    })
}

fn approval(of: &Members<'_>) -> Approval {
    match of.get("approval_here") {
        Member::Absent => Approval::NotNeeded,
        _ if of.text("approval_here").as_deref() == Some("needed") => Approval::Needed,
        _ => Approval::Unclear,
    }
}

/// `None` if it isn't surely a newer version than the one that is there.
fn update(of: &Members<'_>, installed: &str) -> Option<Update> {
    let version = of.exact("version")?;
    if !Version::read(&version)?.is_newer_than(&Version::read(installed)?) {
        return None;
    }
    let says_reason = !matches!(of.get("manual_reason"), Member::Absent);
    let says_after = !matches!(of.get("automatic_after_ms"), Member::Absent);
    let how = match (of.get("automatic"), says_reason) {
        (Member::Absent, false) => UpdateHow::NotSaid,
        // Only when nothing speaks against it.
        (_, false) if of.is_true("automatic") && !says_after => UpdateHow::ByItself,
        _ => UpdateHow::ByHand(match of.text("manual_reason").as_deref() {
            Some("major") => Reason::Major,
            Some("too_new") => Reason::TooNew {
                at: of.count("automatic_after_ms").filter(|after| *after > 0),
            },
            Some("publisher") => Reason::Publisher,
            Some("asks") => Reason::Access,
            Some("picks") => Reason::Choices,
            Some("needs") => Reason::Connection,
            Some("removes") => Reason::Removes,
            Some("tried") => Reason::Tried,
            Some("review_incomplete") => Reason::ReviewIncomplete,
            _ => Reason::Other,
        }),
    };
    Some(Update::Offered {
        version,
        how,
        needs_approval: approval(of) != Approval::NotNeeded,
    })
}

/// Which version of a package is the chosen one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pin<'a> {
    One(&'a Arc<HeldVersion>),
    /// None of them, as the computer itself says: it's being taken away.
    Nothing,
    /// The computer doesn't say it for each version, or names several.
    Unclear,
}

impl Held {
    pub(crate) fn pin(&self) -> Pin<'_> {
        if self.versions.is_empty() || self.versions.iter().any(|one| one.pinned.is_none()) {
            return Pin::Unclear;
        }
        let mut pinned = self.versions.iter().filter(|one| one.pinned == Some(true));
        match (pinned.next(), pinned.next()) {
            (Some(one), None) => Pin::One(one),
            (None, _) => Pin::Nothing,
            _ => Pin::Unclear,
        }
    }
}

impl Installed {
    /// Whether everything that the computer has said about this package could be read. Only then something that isn't there
    /// is surely missing.
    pub(crate) fn is_whole_about(&self, id: &PackageId) -> bool {
        self.nameless == 0 && !self.packages.get(id).is_some_and(|held| held.is_broken)
    }

    pub(crate) fn is_whole(&self) -> bool {
        self.nameless == 0 && !self.packages.values().any(|held| held.is_broken)
    }

    fn has(&self, one: &NameAndVersion) -> bool {
        (self.packages.iter())
            .filter(|(id, _)| id.name == one.name)
            .any(|(_, held)| held.versions.iter().any(|its| its.version == one.version))
    }

    /// How many rows and packages can't be read.
    pub(crate) fn unreadable(&self) -> u32 {
        let broken = self.packages.values().filter(|held| held.is_broken).count();
        self.nameless
            .saturating_add(u32::try_from(broken).unwrap_or(u32::MAX))
    }

    /// The packages about which these two say something else. `None` stands for all: whether everything could be read counts
    /// for each, and so does whether the computer knows everybody who uses them.
    pub(crate) fn differs_in(&self, other: &Self) -> Option<Vec<PackageId>> {
        if (self.nameless == 0) != (other.nameless == 0) || self.uses_behind != other.uses_behind {
            return None;
        }
        let changed = (self.packages.iter())
            .filter(|(id, held)| other.packages.get(id) != Some(held))
            .map(|(id, _)| id);
        let gone = (other.packages.keys()).filter(|id| !self.packages.contains_key(id));
        Some(changed.chain(gone).cloned().collect())
    }
}
