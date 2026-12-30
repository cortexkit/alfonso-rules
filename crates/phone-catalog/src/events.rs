//! What goes in and what comes out.

use std::{fmt, sync::Arc};

use phone_merge::{ComputerKey, FonsoId, Millis};

use crate::{json::Unexpected, list::View, switch::SwitchId};

/// The time on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that never jumps and goes on while the phone sleeps; on Android that is `CLOCK_BOOTTIME`. All waits count
    /// on it. Where it starts doesn't matter.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It's only for what the person reads.
    pub real: Millis,
}

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
    /// Its own id, with which the computers speak about each other. `None` while the phone doesn't know it.
    pub machine: Option<Arc<str>>,
    /// The names of its services from its list of operations, as far as it's read.
    pub modules: Arc<[(Arc<str>, Arc<str>)]>,
}

/// What Fonsos and projects are called. The computers name them here only by their ids.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// The Fonsos.
    pub fonsos: Vec<(FonsoId, Arc<str>)>,
    /// The projects.
    pub projects: Vec<(Arc<str>, Arc<str>)>,
}

/// What a computer lets this phone do about packages, by its list of operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offers {
    /// It makes a review and installs what was approved: `catalog.review_prepare`, `catalog.review_get`,
    /// `catalog.review_status` and `catalog.review_apply_checked`, all four.
    pub review: bool,
    /// It changes the switch for automatic updates: `catalog.auto_updates_set`.
    pub switch: bool,
}

macro_rules! number {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub(crate) u64);
    };
}

number!(
    /// One request to the registry, from [`Order::Fetch`] to [`Event::Fetched`].
    FetchId
);
number!(
    /// One reading of a computer, from [`Order::Read`] to [`Event::Heard`].
    AskId
);
number!(
    /// One watch of a computer, from [`Order::OpenWatch`] to [`Event::WatchEnded`] or [`Order::CloseWatch`].
    WatchId
);
number!(
    /// One change of the switch, from [`Order::Switch`] to [`Event::SwitchEnded`].
    CallId
);

/// The body of an answer, as it came.
#[derive(Clone, PartialEq, Eq)]
pub struct Body(pub Vec<u8>);

/// Its length only.
impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Body({} bytes)", self.0.len())
    }
}

/// How a request to the registry has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fetched {
    /// With this status and this body. A redirect is an answer like every other and is never followed.
    Answer(u16, Body),
    /// There was no answer, or the connection wasn't safe.
    NoAnswer,
}

/// How a reading of a computer has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Came {
    /// With this answer.
    Answer(Body),
    /// The computer has refused it with this code.
    Refused(String),
    /// There was no answer.
    NoAnswer,
}

/// How a change of the switch has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SwitchEnd {
    /// The computer has answered.
    Answer(Body),
    /// It has refused with this code.
    Refused(String),
    /// Surely nothing has happened.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// Something that has happened.
///
/// An event about something that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The paired computers, in the order of pairing. One that is gone takes everything with it that it said. It comes before
    /// [`Catalog::restore`](crate::Catalog::restore), and whenever a computer, a name or a list of operations changes.
    Computers(Vec<Computer>),
    /// What the Fonsos and projects are called.
    Names(Names),
    /// There is a session with this computer, and it's a new one.
    SessionUp(ComputerKey),
    /// The session is gone, and with it every reading and every watch in it.
    SessionDown(ComputerKey),
    /// What the computer lets this phone do. It comes in each session, once its operations are known.
    Offers(ComputerKey, Offers),

    /// The person looks at the catalog: at its list or at a package. Also when the app comes back to the front with it.
    Opens,
    /// Nobody looks at the catalog any more: the person has left it, or the app has left the front. The search and the place
    /// in the list stay.
    Closes,
    /// The person wants everything to be read once more.
    TryAgain,
    /// The person searches, filters or has moved in the list.
    Looks(View),
    /// Something was installed or approved on this computer. Only a reading that begins now knows of it.
    MustRead(ComputerKey),

    /// A request has ended.
    Fetched(FetchId, Fetched),
    /// A reading has ended.
    Heard(AskId, Came),
    /// A watch has said something.
    Noticed(WatchId, Body),
    /// A watch is over, or it couldn't be opened.
    WatchEnded(WatchId),

    /// The person has tapped the switch for automatic updates, to turn it on or off.
    TapSwitch {
        /// The [`Switch::tap`](crate::Switch::tap) that was on the screen. Another one does nothing: the person has seen
        /// something else than what is true now.
        seen: SwitchId,
        /// Where the person wants it.
        on: bool,
    },
    /// A change of the switch has ended. After [`SwitchEnd::NotKnown`] it may come once more, when somebody has found out.
    SwitchEnded(CallId, SwitchEnd),

    /// Nothing but the time. To be sent when [`Catalog::wake_at`](crate::Catalog::wake_at) has come, after everything else
    /// that waits.
    Tick,
}

/// One call to a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    /// The service on the computer.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: &'static str,
}

pub(crate) const INSTALLED: Call = Call {
    service: crate::SERVICE,
    operation: "catalog.installed",
    params: "{}",
};

pub(crate) const INSTALLED_WATCH: Call = Call {
    service: crate::SERVICE,
    operation: "catalog.installed_watch",
    params: "{}",
};

/// What has to be written to the disk, see [`Catalog::to_keep`](crate::Catalog::to_keep).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kept {
    /// The public list.
    Public,
    /// What this computer has said.
    Computer(ComputerKey),
}

/// The change of the switch that goes to a computer, with `catalog.auto_updates_set`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchChange {
    /// Whether updates come by themselves from now on.
    pub on: bool,
    /// The number of the last change that the person has seen. The computer refuses if there was a later one.
    pub position: i64,
    /// The group of computers in which that number counts. `None` for a computer that stands for itself.
    pub fleet: Option<Arc<str>>,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Ask the registry, at [`HOST`](crate::HOST) over HTTPS and nowhere else. Answered with [`Event::Fetched`].
    ///
    /// The request carries nothing about the person, the phone or a computer: no cookie, no token, no name.
    Fetch {
        /// The number of the request.
        fetch: FetchId,
        /// The path with the query, finished. It's always `/v1/browse` with the same `limit` and at most a cursor.
        path: String,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },
    /// The answer to this request isn't needed any more.
    ForgetFetch(FetchId),
    /// Read what is installed on a computer. Answered with [`Event::Heard`].
    Read {
        /// The number of the reading.
        ask: AskId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },
    /// The answer to this reading isn't needed any more.
    ForgetRead(AskId),
    /// Watch what is installed on a computer.
    OpenWatch {
        /// The number of the watch.
        watch: WatchId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
    },
    /// Close this watch.
    CloseWatch(WatchId),
    /// Change the switch for automatic updates, once, and never again by itself. Before it does it, the computer asks the
    /// person on this phone to verify that it's them. Answered with [`Event::SwitchEnded`].
    Switch {
        /// The number of the change.
        call: CallId,
        /// The computer that has to do it.
        computer: ComputerKey,
        /// What to change.
        change: SwitchChange,
    },
    /// Write [`Catalog::to_keep`](crate::Catalog::to_keep) to the disk, some time soon.
    Keep(Kept),
    /// An answer couldn't be read. It's for the record, and it quotes nothing.
    Note(Option<ComputerKey>, Unexpected),
}
