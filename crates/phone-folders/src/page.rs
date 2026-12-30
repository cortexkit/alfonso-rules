//! What the page and its sheet show: values, always whole. The sentences are the screen's.

use std::{fmt, sync::Arc};

use phone_approval::{Part, PathStep};
use phone_merge::ComputerKey;

/// The page "Projects and workspaces" of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The computer.
    pub computer: ComputerKey,
    /// The folders of its workspaces, in the order of the computer. A workspace without a folder has no row.
    pub workspaces: Vec<Row>,
    /// The folders of its projects. One with several folders has a row for each.
    pub projects: Vec<Row>,
    /// The computer has said that there are none. Without a list this is `false`, too: an empty page isn't an answer.
    pub nothing: bool,
    /// The list is being read.
    pub is_reading: bool,
    /// Why the page can't be trusted to be the newest, if so. Rows that are there are from the last list.
    pub trouble: Option<Trouble>,
    /// The reason for this list refusal, not for individual approvals.
    pub causes: Option<crate::Causes>,
    /// So many entries of the list can't be shown at all.
    pub unreadable: u32,
    /// What the person has approved and what has no row any more that could say how it stands: the folder was changed or removed.
    pub tapped: Vec<Tapped>,
    /// The person has tapped a row that had just become another one, so there is no sheet. "The folder changed. Check it again."
    pub was_changed: bool,
    /// The question before an approval.
    pub sheet: Option<Sheet>,
}

/// Why there is no new list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// There's no session with the computer. The list is read by itself as soon as there is one.
    Away,
    /// The computer is too old for this page.
    NotOffered,
    /// It hasn't answered in time.
    NoAnswer,
    /// It has refused to say it.
    Refused,
    /// Its answer isn't a list of folders.
    Unreadable,
}

/// Whose folder it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// The folder of a workspace.
    Workspace,
    /// A folder of a project.
    Project,
}

/// What a row is known by: the folder together with the number of its registration. So a folder that was replaced, moved or
/// registered anew has another key, and a tap that was meant for the old one finds nothing.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowKey(pub(crate) Arc<str>);

impl RowKey {
    /// The key as a text. What it's made of means nothing.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for RowKey {
    fn from(text: &str) -> Self {
        Self(text.into())
    }
}

/// Without the path in it.
impl fmt::Debug for RowKey {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "RowKey({} bytes)", self.0.len())
    }
}

/// One folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// For [`Event::Press`](crate::Event::Press).
    pub key: RowKey,
    /// The name of its workspace or project. Empty if it has none, and then the path stands alone.
    pub name: Arc<[Part]>,
    /// The whole path.
    pub path: Arc<[PathStep]>,
    /// How it stands.
    pub state: State,
    /// What became of the last tap on it.
    pub why: Option<Why>,
    /// The computer's explanation for this attempt only.
    pub causes: Option<crate::Causes>,
}

/// How a folder stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// "Approved". The computer's own list says so, and nothing else ever leads here.
    Approved,
    /// "Approve…"
    ToApprove,
    /// The person has approved it, and the computer hasn't answered: it asks for the person on this phone.
    Waiting,
    /// The computer has answered, and its list is being read for how the folder stands.
    Reading,
    /// It isn't approved, and nothing can be tapped now.
    NotNow(NotNow),
    /// "Can't verify this folder." The computer doesn't know the folder for certain any more, its path can't be told from another
    /// one by reading it, or its entry isn't clear.
    CannotVerify,
}

/// Why an approval can't be given now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotNow {
    /// There's no session with the computer.
    Away,
    /// The computer is too old for it.
    NotOffered,
    /// Nobody knows what became of the last approval, and the list couldn't be read since.
    NotRead,
}

/// What became of an approval that isn't in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// "The folder changed. Check it again."
    Changed,
    /// The person has declined the check on this phone, or its time ran out.
    Declined,
    /// The computer couldn't ask for the check, for example because another one is open.
    NoCheck,
    /// The computer has refused it for another reason.
    Refused,
    /// Surely nothing has reached the computer.
    NotSent,
    /// Nobody knows whether it has arrived. The list doesn't say that the folder is approved.
    NotConfirmed,
}

/// A folder that was approved on this page and that the list doesn't have any more as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tapped {
    /// Whose folder it was.
    pub kind: Kind,
    /// As in [`Row::name`].
    pub name: Arc<[Part]>,
    /// The path, as it was on the sheet.
    pub path: Arc<[PathStep]>,
    /// How far it is.
    pub state: TappedState,
    /// The reason belongs to the folder on the confirmation sheet, not a new one at this path.
    pub causes: Option<crate::Causes>,
}

/// How far an approval is whose folder isn't in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TappedState {
    /// The computer hasn't answered.
    Waiting,
    /// The computer has answered, or nobody knows, and the list hasn't been read since.
    Reading,
    /// It has ended.
    Ended(Why),
}

/// Which sheet a yes is for. A sheet whose words change becomes another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SheetId(pub u64);

/// The question before an approval. The screen puts the name of the computer beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// For [`Event::Approve`](crate::Event::Approve).
    pub id: SheetId,
    /// Whose folder it is.
    pub kind: Kind,
    /// As in [`Row::name`].
    pub name: Arc<[Part]>,
    /// The whole path.
    pub path: Arc<[PathStep]>,
    /// Whether it can be approved.
    pub state: SheetState,
}

/// Whether the folder on the sheet can be approved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetState {
    /// The list is being read once more, because only what was read after the tap can be approved. "Checking…"
    Reading,
    /// It can.
    Ready,
    /// That reading has brought nothing. It can be approved as soon as a later one has the folder.
    NotRead,
    /// There's no session with the computer. It can be approved again as soon as there is one.
    Away,
    /// The computer doesn't offer it any more.
    NotOffered,
    /// "The folder changed. Check it again." This sheet can only be closed.
    Changed,
    /// "Can't verify this folder." This sheet can only be closed.
    CannotVerify,
}
