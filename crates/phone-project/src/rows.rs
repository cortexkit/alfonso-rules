//! What the screen gets. There are only names, numbers and codes here; the screens have the sentences.

use std::sync::Arc;

use phone_merge::FonsoId;

/// One thing on the page. Each is read by itself, so one that can't be read costs the others nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fact<T> {
    /// Nothing has come yet.
    Reading,
    /// The computer's last word.
    Is {
        /// What it has said.
        value: T,
    },
    /// The last reading has brought nothing.
    CantRead {
        /// What the computer had said before. It may be another thing by now.
        last: Option<T>,
    },
}

/// The folders of a project on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folders {
    /// The paths, as the computer orders them.
    pub paths: Vec<Arc<str>>,
    /// The project was made without folders. Otherwise an empty list means that this computer has none of its folders.
    pub never_has_any: bool,
}

/// A Fonso that works in the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// Its id.
    pub id: FonsoId,
    /// Its name.
    pub name: Arc<str>,
    /// It leads the project. The page has those first.
    pub leads: bool,
}

/// The kind of a project. The computers call it a domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    /// What it is.
    pub id: Arc<str>,
    /// Its title. Without one the id stands on the screen.
    pub title: Option<Arc<str>>,
    /// What it's about.
    pub summary: Option<Arc<str>>,
}

/// One version of a memory pack.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PackId {
    /// The package's name, for example `@cortexkit/memory-swe`.
    pub name: Arc<str>,
    /// The version.
    pub version: Arc<str>,
}

/// A memory pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pack {
    /// What it is.
    pub id: PackId,
    /// Its title in the installed version. Without one the name stands on the screen.
    pub title: Option<Arc<str>>,
    /// Who has published it, if it isn't `@cortexkit`. It belongs beside a title, because anybody can call a package anything.
    pub publisher: Option<Arc<str>>,
    /// Whether the registry has certified exactly this version as CortexKit's own.
    pub mark: Mark,
}

/// What this computer knows about the publisher of a pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// It's certified as CortexKit's own.
    Certified,
    /// It isn't.
    NotCertified,
    /// This version isn't in the list of installed packages, or that list isn't there.
    NotKnown,
}

/// Which memory pack looks after the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackNow {
    /// The person has chosen it for this project.
    Chosen {
        /// The pack.
        pack: Pack,
        /// How it stands on the computer.
        status: PackStatus,
    },
    /// Nobody has chosen one, so the project follows the default. What that is has to be asked by itself.
    Default(Fact<DefaultPack>),
}

/// How a chosen pack stands on the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackStatus {
    /// It works.
    Ready,
    /// The registry has withdrawn this version, or blocked it.
    Blocked,
    /// It isn't on this computer.
    NotHere,
    /// The computer doesn't say it.
    NotKnown,
}

/// What the default is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefaultPack {
    /// This pack.
    Pack {
        /// The pack.
        pack: Pack,
        /// Why this one.
        from: Origin,
    },
    /// No pack fits, or several do. The project saves no new memories.
    Nothing,
}

/// Where a pack comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    /// The person has chosen it for this project.
    Chosen,
    /// It's the default of the project's kind.
    KindDefault,
    /// It's the built-in one.
    BuiltIn,
}

/// What a person can wish for. It names the thing itself and never its title.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Wish {
    /// Another kind, or `None` for no kind.
    Kind(Option<Arc<str>>),
    /// This pack.
    Pack(PackId),
    /// No pack of its own: the default.
    DefaultPack,
}

/// What a wish is about, with what the screen shows of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    /// A kind, or `None` for no kind.
    Kind(Option<Kind>),
    /// A pack.
    Pack(Pack),
    /// The default.
    DefaultPack,
}

impl Subject {
    /// For [`Project::choose`](crate::Project::choose).
    pub fn wish(&self) -> Wish {
        match self {
            Self::Kind(kind) => Wish::Kind(kind.as_ref().map(|kind| kind.id.clone())),
            Self::Pack(pack) => Wish::Pack(pack.id.clone()),
            Self::DefaultPack => Wish::DefaultPack,
        }
    }
}

/// One line of the list to choose from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// What it is.
    pub subject: Subject,
    /// It's how the project stands now. A tap on it does nothing.
    pub is_current: bool,
}

/// What a change means for the memories that are there. All of them stay stored in any case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meaning {
    /// The project keeps the pack that was chosen for it. Only its kind changes.
    PackStays {
        /// That pack.
        pack: Pack,
        /// How it stands. A change of the kind doesn't repair a pack that is blocked or missing.
        status: PackStatus,
    },
    /// This pack looks after the project from then on.
    Uses {
        /// The pack.
        pack: Pack,
        /// Why this one.
        from: Origin,
        /// The memories in categories that it doesn't have. The nightly upkeep will skip them.
        outside: Outside,
    },
    /// **The project will stop saving new memories,** because no pack takes over.
    StopsSaving {
        /// So many memories are there that the nightly upkeep will skip.
        memories: u64,
    },
    /// The computer can't say whether the project will go on saving.
    NotKnown,
}

/// How many memories fall outside of a pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outside {
    /// None.
    None,
    /// So many, and at least one.
    Memories(u64),
    /// The computer can't count them now.
    CantRead,
}

/// Which question a yes is for. A question that says something else is another one. A screen only gives it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuestionId(pub u64);

/// The question before a change. Its words never change while it's there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// For [`Project::confirm`](crate::Project::confirm).
    pub id: QuestionId,
    /// What the person has chosen.
    pub subject: Subject,
    /// What it means.
    pub meaning: Meaning,
}

/// How far a change is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// The computer is being asked what the change means.
    Checking(Subject),
    /// The person can say yes.
    Ask(Question),
    /// The computer didn't say what it means, so there's no yes. "Check again" is [`Project::choose`](crate::Project::choose) with the
    /// same wish.
    CantCheck(Subject),
    /// The computer can't name a pack that would take over, so there's no yes to the default.
    NoReplacement,
    /// The person has said yes. The computer checks who is there, and that can take minutes.
    Sending(Question),
    /// Nobody knows whether it was saved. "Check status" is [`Project::check_status`](crate::Project::check_status).
    NotKnown {
        /// What the person has said yes to.
        question: Question,
        /// The computer is being asked.
        is_looking: bool,
    },
    /// It's over.
    Ended {
        /// What the person had chosen.
        subject: Subject,
        /// How it has ended.
        ending: Ending,
    },
}

/// How a change has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// The computer has it now.
    Saved,
    /// Nothing was changed, because the person didn't verify that it's them.
    Declined,
    /// The project isn't as the person saw it any more, and the page shows how it is now. Nothing was changed, unless nobody knew the
    /// end before ([`Step::NotKnown`]): then the change can have been made, and somebody has changed it again.
    Changed,
    /// Nothing was changed, because the computer has refused.
    Refused {
        /// Why.
        why: Refusal,
        /// Its code, for the record. `None` if it isn't one that surely has no private text in it.
        code: Option<Arc<str>>,
    },
    /// Surely nothing has reached the computer.
    NotSent,
}

/// Why a computer has refused a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// The project isn't there any more.
    ProjectGone,
    /// The pack isn't installed on this computer any more.
    NotInstalled,
    /// This version of the pack was withdrawn or blocked.
    VersionBlocked,
    /// The package isn't a memory pack for projects.
    NotForProjects,
    /// This computer doesn't trust the publisher of the pack.
    PublisherNotTrusted,
    /// The computer couldn't ask who is there.
    CantVerify,
    /// The computer is asking somebody already.
    VerifyingAnother,
    /// This phone may not change projects there.
    NotAllowed,
    /// Another reason. The screens have a general sentence.
    Other,
}

/// The page at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// What the person calls the computer.
    pub computer: Arc<str>,
    /// The project's name. `None` until the computer has said one.
    pub name: Option<Arc<str>>,
    /// The computer says that it doesn't have this project any more.
    pub is_gone: bool,
    /// Its folders.
    pub folders: Fact<Folders>,
    /// Who works there, those that lead it first.
    pub members: Fact<Arc<[Member]>>,
    /// Its kind. `None` as its value if it has none.
    pub kind: Fact<Option<Kind>>,
    /// Its memory pack.
    pub pack: Fact<PackNow>,
    /// The kinds to choose from. `None` if there's nothing to choose, for example while something can't be read.
    pub kinds: Option<Vec<Choice>>,
    /// The packs to choose from, like [`kinds`](Self::kinds).
    pub packs: Option<Vec<Choice>>,
    /// A tap on a line of the two lists or on "Back to …" does something. While a yes is on its way it doesn't.
    pub may_choose: bool,
    /// This computer doesn't let the phone change any of it. It can be changed at the computer itself.
    pub only_at_the_computer: bool,
    /// "Back to …": what the last change from this page has replaced. A tap on it is [`Project::choose`](crate::Project::choose),
    /// so there's a new question first.
    pub back: Option<Subject>,
    /// The change that is under way, or how the last one has ended.
    pub step: Option<Step>,
}
