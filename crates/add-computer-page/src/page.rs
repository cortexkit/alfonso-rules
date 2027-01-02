//! What stands on the page, as facts and keys. The sentences are in [`words`](crate::words).

use approval_words::CheckBy;
use sentences::Millis;

use crate::{Device, NotTaken, Place, System, TheirName};

/// The page. The app draws it from the top to the bottom: a card with the title, `strong` and `texts`, then the field, the heading with the
/// rows, `below`, the `note`, and the two buttons.
///
/// **From the question to “Done” nothing moves.** The rows are the same ones in the same order, and both buttons stay in their places. What
/// changes is what the card and `below` say, so an app lets neither get smaller as long as the rows are the same, and a button keeps its
/// size when its words change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The kind of device, for “this phone”.
    pub device: Device,
    /// Its system, for the name of the lock of its screen.
    pub system: System,
    /// How the system checks the person, for the words of a button that opens the check.
    pub check: CheckBy,
    /// What the new computer calls itself, once it has said it.
    pub name: Option<TheirName>,
    /// The color of the card.
    pub ground: Ground,
    /// The title.
    pub title: Title,
    /// A sentence that stands out, before the others.
    pub strong: Option<Text>,
    /// The paragraphs in the card.
    pub texts: Vec<Text>,
    /// The scanner or the field for the digits.
    pub field: Option<Field>,
    /// The computers with which the new one works together, this device last. The heading stands above them, and only if there are any. A long
    /// list is scrolled and never shortened.
    pub rows: Vec<Row>,
    /// The paragraphs below the rows.
    pub below: Vec<Text>,
    /// Why the last press led to nothing. It stands right above the buttons, in a place that is always kept free for it.
    pub note: Option<Text>,
    /// The first button.
    pub main: Option<Button>,
    /// The button below it, or beside it on a computer.
    pub second: Option<Button>,
}

/// The color of the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// The usual one.
    Usual,
    /// That of a warning.
    Warning,
}

/// Where the code comes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// The picture of the camera. It runs only while this stands on the page. Hand in what it reads with
    /// [`Event::Scanned`](crate::Event::Scanned).
    Scanner,
    /// The field for the twelve digits. It's empty when it appears, and after each code that wasn't good. See [`typed`](crate::typed()).
    Digits,
}

/// The title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Title {
    /// “Add a computer”.
    AddAComputer,
    /// The question.
    Add,
    /// The question for one that's in the account already.
    Connect,
    /// After the yes.
    Adding,
    /// The same for one that's in the account already.
    Connecting,
    /// The service has the approval.
    Added,
    /// One that was in the account already can connect now.
    CanConnect,
    /// It's being taken back.
    Removing,
    /// It was taken back.
    Removed,
    /// The person wanted to take it back, and the check was stopped or wasn't possible. Nothing is under way, and “Remove” works again.
    Remove,
    /// On the card of another device: a computer was added.
    WasAdded,
}

/// One paragraph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Text {
    /// Point the camera at the code.
    PointCamera,
    /// The camera is forbidden.
    CameraForbidden,
    /// Type the digits.
    TypeDigits,
    /// The look-up and the exchange are under way.
    Looking,
    /// Add it only if it's yours. It's in the same network.
    SameNetwork,
    /// It isn't in the same network.
    OtherNetwork,
    /// Where the service sees it, and when not to add it.
    SeenAt(Place),
    /// When not to add it.
    OnlyYourself,
    /// Everything that the yes gives.
    Gives,
    /// It also connects with computers that are added later, and nobody is asked on it about each of them. That belongs to the yes, so it stands on every
    /// page on which the yes is given.
    LaterOnes,
    /// Instead of the rows and [`Text::Gives`]: it's the first computer of this device.
    First,
    /// The same from another network.
    FirstLater {
        /// It can be removed until the ten minutes are over.
        can_remove: bool,
    },
    /// Instead of the rows and [`Text::Gives`]: this device can use it, and none of its paired computers gets connected.
    OnlyThisDevice,
    /// The same from another network.
    OnlyThisDeviceLater {
        /// It can be removed until the ten minutes are over.
        can_remove: bool,
    },
    /// These paired computers can't take the yes from this device, so they aren't connected with the new one.
    NotConnectedWith(Vec<Named>),
    /// This one didn't take the new computer, and why.
    NotTaken(Named, NotTaken),
    /// It replaces an earlier entry, which this device calls by this name.
    Replaces(TheirName),
    /// Another computer on this page has the same name. Its row has a mark then.
    SameName,
    /// The others let it in after ten minutes.
    LetInLater {
        /// It can be removed until then. One that was in the account already can't be taken back here.
        can_remove: bool,
    },
    /// Everything is stored, and this device still has to reach the service.
    AlmostDone,
    /// Somebody has to press “Continue” on the new computer. After that it works with the others.
    PressContinue,
    /// Somebody has to press “Continue” on the new computer.
    PressContinueOnly,
    /// From when it works with the others.
    WorksFrom {
        /// The moment.
        at: Millis,
        /// It can be removed until then.
        can_remove: bool,
        /// There are other computers with which it works. Otherwise it's only this device that can use it.
        others: bool,
    },
    /// On the card of another device: it's in the account, and on which device that was allowed.
    InAccount(Option<TheirName>),
    /// Nothing happened on the person's computers.
    NothingHappened,
    /// The program behind the app has ended the approval without adding the computer.
    NotAdded,
    /// The person wanted to take it back, and nothing has left this device yet. They can try again.
    NotRemovedYet,
    /// The person wanted to take it back, and it may have arrived without an answer. They can try again.
    MaybeRemoved,
    /// Why it didn't work, or what isn't known.
    Failed(Failure),
    /// The old code is used up: only a new one can start another addition.
    UseNewCode,
    /// When to try again.
    TryAgain(Option<Millis>),
    /// Or do it in the same network.
    OrSameNetwork,
}

/// A computer in a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// Its name.
    pub name: TheirName,
    /// What tells it apart from another one of the same name.
    pub mark: Option<String>,
}

/// Why there's no question, or no new computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The code was wrong.
    NoMatch,
    /// Nobody has this code any more.
    CodeOver,
    /// The camera read something that isn't a code.
    NoCode,
    /// The camera read a code for something else.
    OtherUse,
    /// The code is that of this computer itself. It happens only on a computer, and the sentence says “this computer” on every device.
    ThisComputer,
    /// The new computer didn't answer.
    NoAnswer,
    /// Too many codes that didn't match.
    TooManyWrong,
    /// Too many requests.
    TooOften,
    /// This app is too old.
    UpdateHere,
    /// The new computer is too old.
    UpdateThere,
    /// The account is full.
    Full,
    /// The new computer is in another account. The page has its name if that is known.
    Elsewhere,
    /// It's in this account already.
    Here,
    /// It needs a new key first.
    KeyRetired,
    /// The account is being deleted.
    Deleting,
    /// Three from other networks within a day.
    ThreeFar,
    /// This device is signed out.
    SignedOut,
    /// This device can't approve anything yet.
    NoKey,
    /// The account can't do it this way.
    SwitchedOff,
    /// The service can't do it at the moment.
    Busy,
    /// The service couldn't be reached.
    NotReached,
    /// The service refused it, and no sentence says more.
    Refused,
    /// The new computer didn't accept the account.
    AccountNotAccepted,
    /// The new computer couldn't store it.
    Storage,
    /// This device couldn't store it.
    NotStoredHere,
    /// This device has no lock with which it could check the person.
    NoScreenLock,
    /// The time was over.
    TooLong,
    /// The receipt didn't come in time, and nothing was approved.
    NotConfirmed,
    /// The same for one that's in the account already.
    NotConfirmedConnect,
    /// Nobody could be asked for a day whether the approval has arrived.
    AddedUnknown,
    /// Nobody could be asked for a day whether the statements have arrived.
    ConnectedUnknown,
    /// Nobody could be asked for a day whether it's taken back.
    RemovedUnknown,
    /// The account's list doesn't have it any more, so nobody can say how it stands.
    NotListed,
    /// The person has to sign in before a computer can be taken back.
    SignInFirst,
    /// It can't be taken back at the moment.
    NotNow,
    /// It has joined already, so it's removed like every other computer.
    Joined,
}

/// By what a row is known again. It stays the same as long as the page lives.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RowKey {
    /// A computer, by the key that the app gave.
    Computer(String),
    /// The device on which the page stands.
    ThisDevice,
}

/// A computer with which the new one works together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// By what it's known again.
    pub key: RowKey,
    /// Its name. This device has none here.
    pub named: Option<Named>,
    /// What stands on the right.
    pub says: Option<Says>,
}

/// What stands on the right of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// It's on now.
    OnNow,
    /// The new computer works with it when it's on again.
    WhenOnAgain,
    /// The connection stands.
    Connected,
    /// The connection comes when it's on again.
    ConnectsWhenOn,
    /// It lets the new computer in at this moment.
    LetsInAt(Millis),
    /// It asks somebody there first. That can be known before the yes or only after it.
    AsksThere,
    /// It didn't take it. The reason stands below the rows, so that no row gets higher.
    NotTaken,
    /// It needs an update first.
    NeedsUpdate,
}

/// What a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Go from the scanner to the digits.
    TypeInstead,
    /// The same from the page about the camera.
    TypeCode,
    /// Open the device's settings.
    OpenSettings,
    /// Hand in the digits. The app does it itself, with [`Event::Typed`](crate::Event::Typed), and draws the button gray until
    /// [`typed`](crate::typed()) says that it can be pressed.
    Continue,
    /// Leave before there is a question.
    Cancel,
    /// Yes.
    Add,
    /// Yes, for one that's in the account already.
    Connect,
    /// The first press for one from another network.
    AddAnyway,
    /// The same for one that's in the account already.
    ConnectAnyway,
    /// The second press.
    PressAgainToAdd,
    /// The same for one that's in the account already.
    PressAgainToConnect,
    /// No.
    DontAdd,
    /// No, for one that's in the account already.
    NotNow,
    /// Leave. What was begun goes on.
    Close,
    /// Leave, everything is done.
    Done,
    /// Take the new computer back.
    Remove,
    /// Open the new computer's page.
    Open,
    /// Scan another code.
    ScanAgain,
    /// Type another code.
    TypeAgain,
    /// Go to the person's computers.
    OpenComputers,
    /// Sign in.
    SignIn,
    /// On the card of another device: that wasn't me, remove it.
    NotMe,
}

/// What to hand back when a button is pressed, with [`Event::Pressed`](crate::Event::Pressed). It belongs to the page on which the button stood:
/// a yes for a page that has changed meanwhile isn't one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonKey {
    pub(crate) page: u64,
    pub(crate) press: Press,
}

/// How a button looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The one to press.
    Strong,
    /// With an outline.
    Plain,
    /// In the color of a no.
    Red,
}

/// A button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button {
    /// What to hand back.
    pub key: ButtonKey,
    /// What it does.
    pub press: Press,
    /// How it looks.
    pub look: Look,
    /// Whether it can be pressed. When it can't, it's gray and stays where it is.
    pub works: bool,
    /// The check of the person follows on it at once. Only then the app draws the sign of the check on it.
    pub checks: bool,
}
