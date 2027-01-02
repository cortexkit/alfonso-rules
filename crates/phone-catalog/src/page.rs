//! What comes out: finished rows and the few facts beside them. No sentences: they're the screen's.

use std::sync::Arc;

use phone_merge::{FonsoId, Millis};

use crate::{
    computers::{ComputerName, Computers},
    installed::{Trouble, UpdateCheck, UpdateHow},
    names::{Kind, OWN_SCOPE, PackageId},
    public::Memory,
    switch::Switch,
    walk::PublicTrouble,
};

/// What a package is called on the screen. **It's only a label:** its publisher has written it, and another package can have
/// the same.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Title {
    /// The title, or the exact name of the package if it has none.
    pub text: Arc<str>,
    /// The publisher's scope, which has to stand beside a title that isn't CortexKit's.
    pub scope: Option<Arc<str>>,
}

impl Title {
    /// A package whose name has no scope is always called by its name.
    pub(crate) fn of(id: &PackageId, title: Option<&Arc<str>>) -> Self {
        match (title, id.scope()) {
            (Some(title), Some(scope)) if **title != *id.name => Self {
                text: title.clone(),
                scope: (scope != OWN_SCOPE).then(|| scope.into()),
            },
            _ => Self {
                text: id.name.clone(),
                scope: None,
            },
        }
    }
}

/// Who has published a package.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Publisher {
    /// The scope with its `@`, or the repository of a skill from GitHub.
    pub name: Arc<str>,
    /// It's from a repository on GitHub and not from a registry.
    pub is_repository: bool,
    /// The registry has certified it as CortexKit's own. Only then the mark stands beside the name. The name alone never
    /// says it.
    pub is_certified: bool,
}

/// One package in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What it's known by. The exact name stands in it.
    pub id: PackageId,
    /// Its kind.
    pub kind: Kind,
    /// For grouping plugins only. A missing or unfamiliar category belongs under Other.
    pub category: Option<Arc<str>>,
    /// The public listing says the plugin learns its tools from its server.
    pub tools_from_server: bool,
    /// The SHA-256 of its picture, in small hexadecimal digits. Without one the kind has a sign.
    pub picture: Option<Arc<str>>,
    /// What it's called.
    pub title: Title,
    /// Who has published it, if that's known.
    pub publisher: Option<Publisher>,
    /// One line that its publisher has written about it.
    pub summary: Option<Arc<str>>,
    /// Whose memory a memory pack is for.
    pub role: Option<Arc<str>>,
    /// Where it's used.
    pub used: Used,
    /// The known name of the only Fonso using it, when the computers have said who all use it.
    pub sole_fonso_name: Option<Arc<str>>,
    /// For an uninstalled plugin, the number of reads reported by its public listing.
    pub reads: Option<i64>,
    /// For an uninstalled plugin, the number of changes reported by its public listing.
    pub changes: Option<i64>,
    /// A computer has a newer version for it.
    pub update: bool,
}

/// Where a package is used, on all computers together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Used {
    /// It isn't installed anywhere.
    NotInstalled,
    /// It's installed, and nobody uses it.
    ByNobody,
    /// A computer hasn't said it, so nobody can know.
    NotKnown,
    /// So many use it, each counted once.
    By {
        /// The Fonsos.
        fonsos: u32,
        /// The projects.
        projects: u32,
        /// The computers that use it for the person themselves.
        computers: Arc<[WhichComputer]>,
        /// These are surely all. If not, there may be more.
        is_all: bool,
    },
}

/// A computer that another one names by its id.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WhichComputer {
    /// Its id.
    pub machine: Arc<str>,
    /// `None` if it isn't paired with this phone, or if that isn't certain.
    pub paired: Option<Arc<ComputerName>>,
}

impl std::hash::Hash for ComputerName {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

impl WhichComputer {
    pub(crate) fn of(machine: &Arc<str>, computers: &Computers) -> Self {
        Self {
            machine: machine.clone(),
            paired: computers.by_machine(machine),
        }
    }
}

/// The list as it is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    /// The packages that fit the search and the filter: those of the registry in its order, then those that only computers
    /// know, by their names. Each stands there once.
    pub rows: Vec<Arc<Row>>,
    /// Where the row is now that was at the top of the screen, see [`View::top`](crate::View::top).
    pub top: Option<usize>,
    /// How the public list stands.
    pub public: Public,
    /// The computers that have said nothing, or not lately.
    pub notes: Vec<Note>,
    /// The switch for automatic updates. `None` without a paired computer.
    pub switch: Option<Switch>,
    /// There is surely nothing: everything was read a moment ago, and as a whole.
    pub is_surely_empty: bool,
    /// Only a complete, unsearched Plugins page can give totals. The controls on the
    /// screen may already have changed while the rows of an earlier search are arriving.
    pub can_count_plugins: bool,
}

/// How the public list stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Public {
    /// It's being read now.
    pub is_reading: bool,
    /// Why the last reading of it broke off. What stands there is from before, as of [`read_at`](Self::read_at).
    pub trouble: Option<PublicTrouble>,
    /// The time of day at which it was read as a whole the last time.
    pub read_at: Option<Millis>,
    /// Packages are missing, because some couldn't be read or the end was never reached.
    pub is_partial: bool,
}

/// What the person has to know about the list beside its rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// This computer is asked at the moment.
    Checking {
        /// The computer.
        computer: Arc<ComputerName>,
        /// The time of day of its last answer, which stands in the rows. `None` if there's none.
        since: Option<Millis>,
    },
    /// This computer doesn't answer.
    Silent {
        /// The computer.
        computer: Arc<ComputerName>,
        /// As above.
        since: Option<Millis>,
    },
    /// This computer doesn't tell this phone what is installed.
    Refused {
        /// The computer.
        computer: Arc<ComputerName>,
        /// As above.
        since: Option<Millis>,
    },
    /// Some of what this computer says can't be read.
    Unreadable {
        /// The computer.
        computer: Arc<ComputerName>,
        /// How many packages or rows.
        count: u32,
    },
}

/// A service on a computer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Module {
    /// Its id.
    pub id: Arc<str>,
    /// Its name, if the computer has named it. An id is never a name.
    pub name: Option<Arc<str>>,
}

/// The page of one package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// The same facts as in the list.
    pub row: Arc<Row>,
    /// Neither CortexKit nor anybody it knows: this scope has published the package and written what it says about itself.
    pub outside: Option<Arc<str>>,
    /// What the registry says about the latest version. `None` for a package that only computers know.
    pub published: Option<Published>,
    /// How the public list stands.
    pub public: Public,
    /// Each paired computer, in the order of pairing.
    pub computers: Vec<OnComputer>,
    /// Who uses it on any computer, each once.
    pub users: Users,
    /// The one button of the page.
    pub button: Button,
}

/// What the registry says about the latest version of a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Published {
    /// The version.
    pub version: Arc<str>,
    /// When it was published.
    pub at: Option<Millis>,
    /// The systems that it runs on, as far as that's said.
    pub platforms: Arc<[Platform]>,
    /// How many of its actions only read. `None` if that isn't said.
    pub reads: Option<i64>,
    /// How many of them change something.
    pub changes: Option<i64>,
    /// Its actions are known only when it's connected.
    pub actions_come_later: bool,
    /// The part of an ability that says what it's about, such as `calendar`.
    pub namespace: Option<Arc<str>>,
    /// What a memory pack is for.
    pub memory: Option<Memory>,
    /// It has come from the registry since the person has opened the catalog. If not, it's from before.
    pub is_new: bool,
}

/// A system that a computer runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    /// macOS.
    MacOs,
    /// Windows.
    Windows,
    /// Linux.
    Linux,
    /// One that this version of the app doesn't know.
    Other,
}

/// A package on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnComputer {
    /// The computer.
    pub computer: Arc<ComputerName>,
    /// How it stands there.
    pub state: State,
    /// Whether what is said below is how it is now.
    pub seen: Seen,
    /// The version that is chosen.
    pub chosen: Chosen,
    /// Each version that the computer has. Two can be there at once: an older one is in use until the chosen one is ready.
    pub versions: Vec<OneVersion>,
    /// Why the computer couldn't make a chosen version ready. It tries again by itself.
    pub trouble: Option<Blocker>,
    /// The version that can be approved there, from this phone.
    pub approve: Option<Arc<str>>,
    /// The last look for updates there.
    pub check: Option<UpdateCheck>,
}

/// How a package stands on a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Ready to use.
    Ready {
        /// It isn't chosen any more, and goes when nothing needs it.
        is_going: bool,
    },
    /// It has to be approved on this computer.
    NeedsApproval,
    /// Not ready yet.
    NotReady {
        /// The services that haven't taken it. Empty if the computer names none.
        waits_for: Arc<[Module]>,
    },
    /// It can't run on this computer.
    NotAvailable,
    /// The computer itself says that it doesn't have it.
    NotInstalled,
    /// The computer hasn't said it.
    Unknown,
    /// The computer doesn't answer.
    Offline,
}

/// Whether what a computer has said is how it is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seen {
    /// It is.
    Now,
    /// It's from this time of day.
    Earlier {
        /// When it was.
        at: Millis,
    },
    /// There is none.
    Never,
}

/// Which version is chosen.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Chosen {
    /// This one.
    Version {
        /// Its name.
        version: Arc<str>,
    },
    /// None.
    Nothing,
    /// The computer doesn't say it, or it contradicts itself.
    Unknown,
}

/// What is in the way of a package on a computer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Blocker {
    /// What it is.
    pub what: Trouble,
    /// The service that it's about, if the computer names one.
    pub module: Option<Module>,
    /// The package that it's about, if the computer names one. The trouble is of the whole computer, so this can be another one
    /// than that of the page.
    pub package: Option<WhichPackage>,
}

/// A package that a computer names without its kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WhichPackage {
    /// Its exact name.
    pub name: Arc<str>,
    /// What the rows call it, or its name if no row has it.
    pub title: Title,
    /// Its version. Only there when more than one version of it stands on the page.
    pub version: Option<Arc<str>>,
}

/// One version of a package on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneVersion {
    /// The version. For a skill from GitHub it's the commit.
    pub version: Arc<str>,
    /// What this version is called, where that's something else than on the top of the page.
    pub title: Option<Title>,
    /// Who has published it.
    pub publisher: Option<Publisher>,
    /// How it stands.
    pub state: State,
    /// Whether it's the chosen one. `None` if the computer doesn't say so.
    pub is_chosen: Option<bool>,
    /// Somebody has chosen the package itself. `Some(false)` if it's only there because others need it, and `None` while the
    /// computer doesn't know that.
    pub is_wanted_itself: Option<bool>,
    /// The packages that need it, as far as the computer names any.
    pub needed_by: Option<Arc<[Arc<str>]>>,
    /// Whether there's a newer one.
    pub update: Newer,
    /// It has come by itself.
    pub came_by_itself: Option<ByItself>,
    /// Who uses it.
    pub users: Users,
    /// What a memory pack is for, by this version.
    pub memory: Option<Memory>,
    /// Where a skill from GitHub comes from.
    pub github: Option<GitHub>,
}

/// Where a skill from GitHub comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GitHub {
    /// The repository.
    pub repository: Arc<str>,
    /// The skill's name in it.
    pub skill: Option<Arc<str>>,
    /// The SHA-256 of what is installed.
    pub digest: Option<Arc<str>>,
}

/// Whether there's a newer version.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Newer {
    /// This one.
    Available {
        /// The version.
        version: Arc<str>,
        /// Whether it comes by itself, and why not.
        how: UpdateHow,
        /// It has to be approved on this computer first.
        needs_approval: bool,
    },
    /// There's none, by a complete look of the computer.
    None,
    /// Nobody can say it.
    Unknown,
}

/// A version that has come by itself.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ByItself {
    /// When, by the clock of the computer that has done it.
    pub at: Millis,
    /// That computer.
    pub on: WhichComputer,
}

/// Who uses something.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Users {
    /// The Fonsos, each a way to its page.
    pub fonsos: Vec<UsedByFonso>,
    /// The projects.
    pub projects: Vec<UsedInProject>,
    /// The computers that use it for the person themselves.
    pub computers: Vec<WhichComputer>,
    /// These are surely all. If not, there may be more.
    pub is_all: bool,
}

/// A Fonso that uses something.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UsedByFonso {
    /// Which one.
    pub id: FonsoId,
    /// Its name. `None` if nobody knows it. An id is never a name.
    pub name: Option<Arc<str>>,
}

/// A project that uses something.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UsedInProject {
    /// Which one.
    pub id: Arc<str>,
    /// As above.
    pub name: Option<Arc<str>>,
}

/// The one button of a package's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Button {
    /// Look at the review of an installation. Nothing is installed by that.
    Install {
        /// The computer that makes the review. The choice counts for all.
        computer: Arc<ComputerName>,
        /// The version.
        version: Arc<str>,
    },
    /// Look at the review of an update.
    Update {
        /// The computer that makes the review.
        computer: Arc<ComputerName>,
        /// The version that is chosen now.
        from: Arc<str>,
        /// The newer one.
        to: Arc<str>,
    },
    /// There is none.
    None(NoButton),
}

/// Why there's no button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoButton {
    /// It's installed, and there's nothing newer that is known.
    Installed,
    /// Something is still being asked: the registry, a computer, or what the computer can do.
    Checking,
    /// The public list doesn't have it.
    NotInTheCatalog,
    /// What the registry has said about it is from an earlier time.
    ListingIsOld,
    /// No computer answers.
    NoComputerAnswers,
    /// No computer is paired.
    NoComputer,
    /// The computers that answer don't let the phone do it.
    NotFromThePhone,
    /// What the computer says about it is incomplete or contradicts itself.
    Unclear,
    /// This version of the app doesn't know such a package, or its version can't be read.
    NotUnderstood,
}
