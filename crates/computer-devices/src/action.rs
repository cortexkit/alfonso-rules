use serde_json::Value;

use crate::{Offer, Page, PairedPeer, Peer, PublicKey, Ticket};

/// A control key copied from the current view, never an index or a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActionKey(pub(crate) Ticket);

/// The immutable facts attached to an action and its eventual outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Save a name on this computer.
    Rename,
    /// Unpair this precise device generation from the computer.
    Unpair {
        /// Target of the confirmation and request.
        target: PairedPeer,
        /// Whether the current offer asks for an interactive signature.
        check: bool,
    },
    /// Ask the computer to pair two of its computer peers.
    Introduce {
        /// First computer as offered by the service.
        left: PairedPeer,
        /// Second computer as offered by the service.
        right: PairedPeer,
    },
}

/// Why an action is not available, without service text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// No active connection.
    Offline,
    /// The SDK has no production phone proof.
    NoPhoneProof,
    /// The authenticated peers or pairing do not agree with the page.
    Identity,
    /// There is no current, usable reading.
    NoReading,
    /// A known page does not have this service operation on the current session.
    MissingOperation,
    /// The service did not positively offer the action.
    Offer(Offer),
    /// This action requires a known interactive approval key.
    NoApprovalKey,
    /// Another action is in progress.
    Busy,
    /// An unsigned request for this generation has already required approval.
    RefreshNeedsCheck,
    /// An issued action for these identities has no known result on this session.
    Unsettled,
}

/// One action control associated with a row or with the computer itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    /// What the action applies to; use the identities, not list indices.
    pub action: Action,
    /// The key to return on a press, or the reason this control cannot be pressed.
    pub key: Result<ActionKey, Blocked>,
}

/// Whether the optional Devices section currently has a usable page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageStatus {
    /// No current usable page, and no known absence of read support.
    Waiting(Blocked),
    /// An authenticated production session does not expose the read operation.
    Unsupported,
    /// The displayed reading may offer actions.
    Current,
}

/// Facts for the caller to render. Names are data, never ready-made UI text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View<'a> {
    /// There is an outstanding snapshot request. A subscription to device updates is not a pending read.
    pub reading: bool,
    /// Whether this is a current reading. An old reading is read-only.
    pub status: PageStatus,
    /// Last accepted reading, including during reconnect. Hide the section on
    /// `Unsupported`; an absent page has no controls.
    pub page: Option<&'a Page>,
    /// Action controls, with no control for unpairing this phone.
    pub controls: Vec<Control>,
}

/// Typed result of a mutation or a local intent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The service explicitly confirmed completion.
    Confirmed,
    /// The user declined the confirmation or cancelled interactive signing.
    Cancelled,
    /// The SDK or machine can prove the mutation was never issued.
    NotSent(NotSent),
    /// The service explicitly refused the call.
    Refused(Refusal),
    /// It is not known whether an issued call took effect.
    Unknown,
}

/// A local or SDK reason a mutation did not go out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotSent {
    /// The offer or its binding changed before issue.
    Superseded,
    /// The new name is not allowed by the service rules.
    InvalidName,
    /// No trustworthy current time or the signature window elapsed.
    Clock,
    /// The approval was not signed by the current interactive key.
    Signature,
    /// The SDK could not finish interactive signing.
    SigningFailed,
    /// The SDK positively established the call did not go out.
    Transport,
    /// An earlier issue of the same action still has no known result.
    Unsettled,
}

/// A known service refusal, derived from the status code alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The request requires an approval.
    ApprovalRequired,
    /// The supplied approval was not valid for the request.
    InvalidApproval,
    /// The operation cannot run now.
    Unavailable,
    /// The service did not expose the operation.
    NotExposed,
    /// The service rejected the request format.
    BadRequest,
    /// The recorded pairing no longer matches.
    PairingChanged,
}

/// Terminal SDK result from the interactive approval key operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignReply {
    /// DER P-256 signature over the exact request bytes.
    Signature(Vec<u8>),
    /// The person cancelled the SDK prompt.
    Cancelled,
    /// The SDK was unable to sign.
    Failed,
}

/// Terminal reply associated with an issued mutation ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MutationReply<'a> {
    /// JSON reply body. The recorded positive reply is exactly an empty object.
    Reply(&'a str),
    /// The service error code, not its message.
    ErrorCode(&'a str),
    /// The SDK established that no request went out.
    NotSent,
    /// A lost reply or an SDK result with no proof either way.
    Unknown,
}

/// A Callosum operation used by this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Read a snapshot.
    Read,
    /// Watch snapshots on this page.
    Watch,
    /// Save this computer's account name.
    Rename,
    /// Unpair a device generation.
    Unpair,
    /// Ask the computer to pair two computer peers.
    Introduce,
}

impl Method {
    /// The exact wire method, including its module.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "callosum.computer_page_read",
            Self::Watch => "callosum.computer_page_watch",
            Self::Rename => "callosum.phone_rename",
            Self::Unpair => "callosum.phone_unpair",
            Self::Introduce => "callosum.phone_introduce",
        }
    }
}

/// A request. Tickets correlate effects and results locally; the transport assigns its own effect IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// Return this when reporting the result.
    pub ticket: Ticket,
    /// Exact service operation.
    pub method: Method,
    /// Exact service JSON parameters, excluding the transport effect ID.
    pub params: Value,
}

/// Work for the caller and typed results for the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Issue a page read on the named session.
    Read(Call),
    /// Open a watch only while this page is open.
    Watch(Call),
    /// Stop the watch; any subsequent notices with this ticket are stale.
    StopWatch(Ticket),
    /// Ask for explicit confirmation of the displayed unpairing.
    Confirm {
        /// Return with the person's choice.
        ticket: Ticket,
        /// The computer the device is being unpaired from.
        computer: Peer,
        /// The exact action the person is confirming.
        action: Action,
    },
    /// Dismiss a confirmation whose binding is no longer current.
    CancelConfirm(Ticket),
    /// Ask the SDK for one signature with the key that prompts the person, not a silent signing key.
    Sign {
        /// Validate with `may_sign` before asking and return with the result.
        ticket: Ticket,
        /// The exact registered key to ask the SDK to use.
        key: PublicKey,
        /// The canonical statement to sign, not an already hashed digest.
        statement: Vec<u8>,
    },
    /// Abandon a superseded interactive sign request.
    CancelSign(Ticket),
    /// A queued mutation. Only a successful `dispatch` releases it for issue.
    Mutation(Call),
    /// What is known about the original action, not the current contents of the page.
    Outcome {
        /// The original intent (also the mutation ticket, if queued).
        ticket: Ticket,
        /// The computer as it appeared when the person acted.
        computer: Peer,
        /// The original action and any original target identities.
        action: Action,
        /// The validated proposed name for a rename; not a new local name.
        name: Option<String>,
        /// What is known about the result.
        outcome: Outcome,
    },
}
