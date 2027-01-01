//! What the app says: what it runs on, and everything that happens.

use std::fmt;

use approval_words::CheckBy;
use sentences::Millis;

use crate::{Secret, page::ButtonKey};

/// A moment on a clock of the device in milliseconds. It also counts while the device sleeps, and nobody can set it. Only differences
/// count, so it can begin anywhere, and anew after a restart.
pub type Steady = u64;

/// The kind of device on which the page stands. It decides between “this phone”, “this tablet” and “this computer”.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// A phone.
    Phone,
    /// A tablet.
    Tablet,
    /// A computer.
    Computer,
}

/// Whose device it is. It decides what the lock of its screen is called there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    /// iPhone and iPad: a passcode.
    Apple,
    /// Android: a screen lock.
    Android,
    /// A computer of any kind: a password.
    Computer,
}

/// What the app runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct On {
    /// The kind of device.
    pub device: Device,
    /// Its system.
    pub system: System,
    /// How the system checks the person.
    pub check: CheckBy,
    /// Whether it has a camera that can read a code. Without one the page begins with the digits.
    pub camera: bool,
}

/// A name that somebody else wrote. Its `Debug` shows nothing of it, so everything from this crate can be logged.
#[derive(Clone, PartialEq, Eq)]
pub struct TheirName(String);

impl TheirName {
    /// The name exactly as it came. To show it, take the sentences of [`words`](crate::words).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<T: Into<String>> From<T> for TheirName {
    fn from(name: T) -> Self {
        Self(name.into())
    }
}

impl fmt::Debug for TheirName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TheirName({} bytes)", self.0.len())
    }
}

/// Where the account's service sees the new computer. It's a guess by its network's address.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The city, as the service names it.
    pub city: Option<TheirName>,
    /// The country's name in the person's language. The service sends a code such as `DE`, and the app looks up its name: a phone or a tablet
    /// asks its system, and an app on a computer asks the crate `country-names`. If there's no name for the code, this is `None`.
    pub country: Option<TheirName>,
}

/// What the service says about the two networks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Network {
    /// Both devices are in the same one.
    Same,
    /// Everything else.
    Other(Place),
}

impl Network {
    /// From the service's `network`: its `kind`, or `None` if it's missing. Only exactly `same` is the same network.
    pub fn read(kind: Option<&str>, place: Place) -> Self {
        match kind {
            Some("same") => Self::Same,
            _ => Self::Other(place),
        }
    }
}

/// A computer with which this device is paired. Never one that only the account's list names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// By what the app knows it again: the key that is bound at this pairing. It's in every `Debug`, and its beginning tells two computers
    /// of the same name apart, so there's no name in it.
    pub key: String,
    /// What the app calls it.
    pub name: TheirName,
    /// Whether it's connected now.
    pub on_now: bool,
    /// Whether it's an earlier entry of the new computer itself: both have the same machine id. The app knows that id once the exchange is
    /// over, so it gives the list once more right before [`Event::Exchanged`]. Otherwise the question begins with a wrong list.
    pub same_machine: bool,
    /// Whether it can take the person's yes from this device: it knows this device's approval key, and lets it change something. One that
    /// can't is named apart from the others and gets no connection.
    pub takes_yes: bool,
    /// Whether it asks somebody there before it takes the new computer, as far as the app knows that before the yes. Its row says so from the
    /// start of the question, and it's still one of the computers that get the new one. If `takes_yes` is `false`, this changes nothing.
    /// Only the app on a computer can know it, from its own data. A phone or a tablet doesn't, and gives `false`.
    pub asks_there: bool,
}

/// A new computer that is known already, with everything that its question says. An [`Adding`](crate::Adding) can begin with it, without a
/// code: [`Adding::question`](crate::Adding::question).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// Its request.
    pub request: String,
    /// How long the request still lives.
    pub ends_in_ms: u64,
    /// What it calls itself.
    pub name: TheirName,
    /// Whether it's in an account.
    pub member: Member,
    /// What the service says about the networks. `None` if it says nothing, and then it's another network. Give [`Network::Same`] only if
    /// nobody has ever said anything else about this request: another network once is another network for good.
    pub network: Option<Network>,
    /// What [`Event::Paired`] says: all computers with which this device is paired now, itself not among them.
    pub computers: Vec<Computer>,
}

/// Which of the account's devices the new computer is already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Member {
    /// None: it isn't in any account.
    New,
    /// It's in this account, and connected with nothing.
    Here,
    /// It's in another account.
    Elsewhere,
}

/// Who needs the update when the new computer speaks another version of the exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooOld {
    /// This app.
    Here,
    /// The new computer.
    There,
}

/// How it stands between the new computer and one of the others after the yes. It comes from that computer's answer or from the service, and
/// only a real connection counts as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// The connection stands. Never say this because a statement is on its way or was taken (`granted`).
    ///
    /// **Only a connection that began after the yes counts.** With “Connect with your other computers” a computer can be paired with the new
    /// one already, and that earlier connection may still stand. This crate can't tell the two apart. It takes this as the sign that somebody
    /// has pressed “Continue” on the new computer, and then it doesn't ask for that press any more. For an earlier connection say
    /// [`Link::Waiting`].
    Connected,
    /// The two know each other since the yes, and that computer can't be reached at the moment. It counts as the same sign as
    /// [`Link::Connected`].
    ConnectedWhenOn,
    /// Nothing that a person has to know: it has taken the yes (`granted`), or it waits for the new computer to be in the account (`waiting`
    /// with `account`).
    Waiting,
    /// It lets the new computer in later (`waiting` with `time`).
    LetsInAt(Millis),
    /// It asks somebody there first (`waiting` with `person`).
    AsksThere,
    /// It didn't take it (`refused`).
    NotTaken(NotTaken),
    /// It's too old for it.
    NeedsUpdate,
}

/// Why a computer didn't take the new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// Somebody has removed the new computer there (`removed`).
    RemovedThere,
    /// It's paired with this machine already (`machine_already_paired`).
    PairedAlready,
    /// It heard of it too late (`expired`).
    TooLate,
    /// Another reason (`ended`, `changed`), or one that this version doesn't know.
    Other,
}

impl Link {
    /// From what a computer or the service says: `granted`, `waiting` or `refused`, with the word that comes with it. `at` is the moment of
    /// `waiting` with `time`. `None` for a state that this version doesn't know; then the row stays as it is.
    pub fn read(state: &str, why: Option<&str>, at: Option<Millis>) -> Option<Self> {
        Some(match (state, why) {
            ("waiting", Some("person")) => Self::AsksThere,
            ("waiting", Some("time")) => at.map_or(Self::Waiting, Self::LetsInAt),
            ("granted" | "waiting", _) => Self::Waiting,
            ("refused", why) => Self::NotTaken(match why {
                Some("removed") => NotTaken::RemovedThere,
                Some("machine_already_paired") => NotTaken::PairedAlready,
                Some("expired") => NotTaken::TooLate,
                _ => NotTaken::Other,
            }),
            _ => return None,
        })
    }
}

/// Why the service refused something, or the computer on which the page stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// There's no such request, or not any more (`add_not_found`).
    NoRequest,
    /// The account is full (`enroll_limit`, `key_limit`).
    Full,
    /// The account is being deleted (`account_deletion_pending`).
    Deleting,
    /// This device can't approve anything for the account yet (`device_approval_required`). An app registers its key and asks again before
    /// it says this.
    NoKey,
    /// Too many requests (`rate_limited`, `challenge_limit`).
    TooOften {
        /// When it works again.
        until: Option<Millis>,
    },
    /// The service can't do it at the moment (`approval_unavailable`, `add_busy`).
    Busy,
    /// The service doesn't see the two in the same network (`network_differs`). Before the yes, the question becomes that of another network.
    NetworkDiffers,
    /// The new computer is in another account (`enrolled_elsewhere`).
    Elsewhere,
    /// It's in this account already (`enroll_conflict`).
    Here,
    /// It needs a new key first (`key_retired`).
    KeyRetired,
    /// Three from other networks within 24 hours (`add_limit`).
    ThreeFar {
        /// When it works again.
        until: Option<Millis>,
    },
    /// What the service had prepared for the signature is over (`challenge_expired`).
    ChallengeOver,
    /// This device isn't signed in (`auth_failed`).
    SignedOut,
    /// The account doesn't have this way of adding a computer (`not_found`).
    SwitchedOff,
    /// The service found a mistake in the request (`add_conflict`, `signature_invalid`, `bad_request`, `companion_not_allowed`).
    Mistake,
    /// The code is that of the computer on which the person has entered it (`this_computer`). That computer says so itself, as the answer to
    /// [`Do::LookUp`](crate::Do::LookUp) or to [`Do::Exchange`](crate::Do::Exchange), and after
    /// [`Adding::question`](crate::Adding::question) to [`Do::Prepare`](crate::Do::Prepare). Nobody has tried to guess anything, so it isn't
    /// one of the codes for [`tries::wait_until`](crate::tries::wait_until).
    ThisComputer,
    /// A name that this version doesn't know.
    Unknown,
}

impl Refusal {
    /// The refusal for the `error` of a reply. `until` is the moment that follows from its `retry_after_s`.
    pub fn named(error: &str, until: Option<Millis>) -> Self {
        match error {
            "add_not_found" => Self::NoRequest,
            "enroll_limit" | "key_limit" => Self::Full,
            "account_deletion_pending" => Self::Deleting,
            "device_approval_required" => Self::NoKey,
            "rate_limited" | "challenge_limit" => Self::TooOften { until },
            "approval_unavailable" | "add_busy" => Self::Busy,
            "network_differs" => Self::NetworkDiffers,
            "enrolled_elsewhere" => Self::Elsewhere,
            "enroll_conflict" => Self::Here,
            "key_retired" => Self::KeyRetired,
            "add_limit" => Self::ThreeFar { until },
            "challenge_expired" => Self::ChallengeOver,
            "auth_failed" => Self::SignedOut,
            "not_found" => Self::SwitchedOff,
            "add_conflict" | "signature_invalid" | "bad_request" | "companion_not_allowed" => {
                Self::Mistake
            }
            "this_computer" => Self::ThisComputer,
            _ => Self::Unknown,
        }
    }
}

/// What came of [`Do::LookUp`](crate::Do::LookUp).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The request belongs to this device now.
    Taken {
        /// Its id.
        request: String,
        /// How long it still lives, by the service's own times.
        ends_in_ms: u64,
    },
    /// The new computer speaks another version.
    TooOld(TooOld),
    /// This device has had too many codes that didn't match, by its own count.
    TooManyWrong {
        /// When it works again.
        until: Option<Millis>,
    },
    /// The service said no.
    Refused(Refusal),
    /// No answer came.
    NoAnswer,
}

/// What came of [`Do::Exchange`](crate::Do::Exchange).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Exchanged {
    /// The code was right, and the new computer has said who it is.
    Met {
        /// What it calls itself.
        name: TheirName,
        /// Whether it's in an account.
        member: Member,
        /// What the service says about the networks. `None` if it says nothing, and then it's another network.
        network: Option<Network>,
    },
    /// The code was wrong, or the new computer ended the request (`ended`, `declined`).
    NoMatch,
    /// The new computer speaks another version.
    TooOld(TooOld),
    /// This device has had too many codes that didn't match, by its own count.
    TooManyWrong {
        /// When it works again.
        until: Option<Millis>,
    },
    /// The service said no.
    Refused(Refusal),
    /// The new computer didn't answer in time.
    NoAnswer,
}

/// What came of [`Do::Prepare`](crate::Do::Prepare).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prepared {
    /// The person can be asked. An app that has no key for the account yet, and makes it under the person's check, says this at once: for it
    /// the service prepares everything inside of [`Do::Check`](crate::Do::Check).
    Ready,
    /// The service said no.
    Refused(Refusal),
    /// No answer came.
    NoAnswer,
}

/// What came of [`Do::Check`](crate::Do::Check).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    /// It's the person, and everything is signed and sealed that this decision needs. From here on no news about the network or about the
    /// paired computers brings the question back: it's this decision or none.
    Passed,
    /// The person stopped it, or the device couldn't check who it is.
    Cancelled,
    /// The service refused something at the last moment. It counts like a refusal of [`Do::Prepare`](crate::Do::Prepare).
    Refused(Refusal),
    /// The check needed the service, and that couldn't be reached. Nothing was sent, and the person can press again.
    NoAnswer,
    /// The device has no lock with which it could check the person. The person can set one up and press again.
    NoScreenLock,
}

/// What came of [`Do::Send`](crate::Do::Send), [`Do::HandOut`](crate::Do::HandOut) or [`Do::Decline`](crate::Do::Decline).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// It arrived.
    Arrived,
    /// The service said no.
    Refused(Refusal),
    /// No answer came.
    NoAnswer,
}

/// The new computer's receipt for the decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receipt {
    /// It has stored it.
    Stored,
    /// `account_not_accepted`.
    AccountNotAccepted,
    /// `storage`.
    Storage,
    /// `expired`, or a reason that this version doesn't know.
    Expired,
}

/// What came of [`Do::Approve`](crate::Do::Approve).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approved {
    /// The service has the approval (`waiting`, `ready` or `joined`).
    Added {
        /// From when the computer works with the others, as the service says it.
        works_at: Millis,
        /// How long that still is. `0` for a computer that isn't held back, and once the time is over.
        works_in_ms: u64,
    },
    /// Somebody has taken it back (`cancelled`).
    TakenBack,
    /// The computer never came for it (`expired`).
    Expired,
    /// The service said no.
    Refused(Refusal),
    /// The program behind the app on a computer has ended the addition and will not try again. It knows the computer wasn't added.
    /// An app that sends the approval itself must not use this for a refusal that leaves any doubt about whether the approval counted.
    Ended(Refusal),
    /// The request never left this device.
    NotSent,
    /// Nobody knows whether it arrived. An answer that can't be read is this, too.
    NoAnswer,
}

/// What came of [`Do::TakeBack`](crate::Do::TakeBack).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakenBack {
    /// It's taken back (`cancelled`).
    Done,
    /// The computer has joined already, so this way is over.
    Joined,
    /// The person stopped the check, and nothing was sent. Only the person's own no is this. If the system put the check away because the app
    /// went into the background, or couldn't show it at all, it's [`TakenBack::NotSent`].
    Stopped,
    /// The device has no lock with which it could check the person. Nothing was sent.
    NoScreenLock,
    /// Nothing was signed and nothing left the device, and it wasn't the person who stopped it: there was no network while the list was read,
    /// or the check couldn't be shown because the app is in the background. It's tried again.
    NotSent,
    /// The service said no.
    Refused(Refusal),
    /// It may have been sent, and no answer came. An answer that can't be read is this, too.
    NoAnswer,
}

/// How it stands with a computer that was added, from its row in the account's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It can still be taken back (`waiting`, `ready`).
    Waiting,
    /// It has joined the account (`joined`).
    Joined,
    /// It was taken back, or it never came (`cancelled`, `expired`).
    Gone,
    /// The list has no row for it. It only goes back seven days, so that doesn't say that the computer is gone.
    NotListed,
    /// The service said no.
    Refused(Refusal),
    /// No answer came.
    NoAnswer,
}

impl Standing {
    /// From the `state` of the row, or `None` if there's no row. A state that this version doesn't know counts as no row, because nobody can
    /// say what became of the computer.
    pub fn read(state: Option<&str>) -> Self {
        match state {
            Some("waiting" | "ready") => Self::Waiting,
            Some("joined") => Self::Joined,
            Some("cancelled" | "expired") => Self::Gone,
            _ => Self::NotListed,
        }
    }
}

/// Something that happened. A `number` is that of the order to which it's the answer; one that isn't awaited any more changes nothing. A
/// `request` is the id of the new computer's request; news about another one change nothing either.
#[derive(Debug)]
pub enum Event {
    /// The time of [`Adding::wakes_at`](crate::Adding::wakes_at) has come. It can come at any other time, too.
    ///
    /// **Only this lets a time run out.** An app that has slept hands in the answers that came meanwhile first, and then this.
    Woke,
    /// The device has a network again. What waits for its next try goes at once, and the pauses between the tries begin anew with the
    /// shortest. No time runs out by this, and an order whose answer is still awaited doesn't go twice.
    Online,
    /// The camera read something. Only an own camera counts: an address that opens the app never gets here.
    Scanned(Secret),
    /// The person pressed “Continue” with this text in the field.
    Typed(Secret),
    /// The person has forbidden the camera.
    CameraForbidden,
    /// The camera may be used again.
    CameraAllowed,
    /// The person pressed a button of the page.
    Pressed(ButtonKey),
    /// The page is gone without a button, for example because the person swiped it away. In a question that's a no.
    Closed,
    /// The answer to [`Do::LookUp`](crate::Do::LookUp).
    Found(u64, Found),
    /// The answer to [`Do::Exchange`](crate::Do::Exchange).
    Exchanged(u64, Exchanged),
    /// The service says something new about the networks. The number is that of [`Do::Exchange`](crate::Do::Exchange), so that nothing about an
    /// earlier computer counts. After [`Adding::question`](crate::Adding::question) there was no such order, and the number is `0`.
    Network(u64, Network),
    /// All computers with which this device is paired now, itself not among them. Give it once before the question and at each change.
    Paired(Vec<Computer>),
    /// The answer to [`Do::Prepare`](crate::Do::Prepare).
    Prepared(u64, Prepared),
    /// The answer to [`Do::Check`](crate::Do::Check).
    Checked(u64, Checked),
    /// Whether [`Do::Store`](crate::Do::Store) worked.
    Stored(u64, bool),
    /// The answer to [`Do::Send`](crate::Do::Send).
    Sent(u64, Sent),
    /// The answer to [`Do::AwaitReceipt`](crate::Do::AwaitReceipt).
    Receipt(u64, Receipt),
    /// The answer to [`Do::Approve`](crate::Do::Approve).
    Approved(u64, Approved),
    /// The answer to [`Do::HandOut`](crate::Do::HandOut).
    HandedOut(u64, Sent),
    /// The answer to [`Do::TakeBack`](crate::Do::TakeBack).
    TakenBack(u64, TakenBack),
    /// The answer to [`Do::Decline`](crate::Do::Decline).
    Declined(u64, Sent),
    /// The answer to [`Do::ReadAdds`](crate::Do::ReadAdds).
    Standing(u64, Standing),
    /// How it stands between the new computer and the others, all of them, by their keys. `None` is this device.
    Links {
        /// The new computer's request.
        request: String,
        /// What is known. A row that's missing here has nothing to say.
        links: Vec<(Option<String>, Link)>,
    },
    /// Somebody has pressed “Continue” on the new computer, after the person's yes here.
    Continued {
        /// Its request.
        request: String,
    },
    /// Another device took the approval back. The service has to have said so, also if it's the account's list.
    RemovedElsewhere {
        /// The request.
        request: String,
    },
}
