//! Restore review for one paired computer. The app supplies capabilities and returns numbered answers.

mod machine;
mod view;
mod wire;

pub use machine::Review;
pub use service_answers::Why as Causes;
pub use view::{Buttons, Card, Detail, Notice, Outcome, Page, Reminder, Reminders, Row, Status};

/// The operation for discovery, reminder pages and receipt reads.
pub const STATUS: &str = "flow.restore_status";
/// The change, subject to the same app check as ordinary Resume.
pub const RESUME: &str = "flow.restore_resume";

/// The restore operations offered by the current connection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offered {
    /// The connection allows queries for the review.
    pub status: bool,
    /// The connection offers the change; the app still applies its ordinary Resume check.
    pub resume: bool,
}

/// Identifies the review the person saw, including this particular presentation of its buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    run: String,
    review_id: String,
    presentation: u64,
}

impl Key {
    /// Restore run used to read the receipt.
    pub fn run(&self) -> &str {
        &self.run
    }

    /// Revision of the review within the run.
    pub fn review_id(&self) -> &str {
        &self.review_id
    }
}

/// The choice recorded for an entire restore review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Switch on the automations that can go on.
    SwitchBackOn,
    /// Leave everything off. This is also the choice sent by Done when the count is zero.
    KeepAllOff,
}

impl Choice {
    fn word(self) -> &'static str {
        match self {
            Self::SwitchBackOn => "switch_back_on",
            Self::KeepAllOff => "keep_all_off",
        }
    }
}

/// An operation for the app to dispatch, not an instruction to bypass the app's checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    /// Return this number with the answer, even when the operation was not sent.
    pub number: u64,
    /// The service operation name.
    pub operation: &'static str,
    /// The exact wire parameters, without the presentation number.
    pub params: serde_json::Value,
}

impl Order {
    /// Whether dispatch requires the app's ordinary Resume check.
    pub fn needs_resume_check(&self) -> bool {
        self.operation == RESUME
    }
}

/// How an operation ended. Pass the original JSON bytes, not a reserialized JSON object:
/// reserializing can lose duplicate members that would make an answer ambiguous.
#[derive(Debug)]
pub enum End {
    /// The operation returned a body, which still needs to be checked.
    Answer(Vec<u8>),
    /// The operation definitely never left the app.
    NotSent(Option<Causes>),
    /// The service refused the operation.
    Refused {
        /// The service's machine-readable code, not prose.
        code: String,
        /// Optional structured explanation to display.
        causes: Option<Causes>,
    },
    /// No answer arrived, but the operation may have reached the service.
    MayHaveRun,
}

/// Input from the app. A new connection invalidates answers from the previous connection.
#[derive(Debug)]
pub enum Event {
    /// A connection is ready and advertises its operations.
    Connected(Offered),
    /// The current connection closed.
    Disconnected,
    /// Open the overview, regardless of which rows the app has loaded.
    Open,
    /// Close the overview and its details.
    Close,
    /// Read current status. This does not resolve an outstanding choice.
    Refresh,
    /// Try a receipt read again after an uncertain recovery answer.
    Check,
    /// Open the app's list of rows that can go on, for the displayed review.
    OpenCanGoOn(Key),
    /// Open the reminders and read offset zero, for the displayed review.
    OpenReminders(Key),
    /// Read one more reminder page, for the displayed review.
    NextReminders(Key),
    /// The person pressed one of the choice buttons.
    Choose {
        /// The key that accompanied the button.
        key: Key,
        /// The choice requested by the person.
        choice: Choice,
    },
    /// Completion of one numbered operation.
    Answer {
        /// The number on the order that was dispatched.
        number: u64,
        /// Its transport or service result.
        end: End,
    },
}
