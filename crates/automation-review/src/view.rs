use crate::{Causes, Choice, Key};

/// Typed facts for the Automations overview and its restore details.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// What is known of the current review.
    pub status: Status,
    /// Information to show about a change or replacement of the review.
    pub notice: Option<Notice>,
}

/// Discovery distinguishes lack of information from a definite empty status.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// No current status has been read.
    #[default]
    NeverAsked,
    /// The connection does not offer status, or a status read could not be used.
    Unavailable,
    /// A valid answer explicitly had no current review.
    Empty,
    /// A review was read. Only `can_press` permits a choice.
    Pending(Card),
}

/// The review card for one computer, independent of any overview rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// Pass back this key for a choice or to open details.
    pub key: Key,
    /// Service count of automations that can go on, not a count of the app's rows.
    pub count: usize,
    /// Service count of reminders to check, not a claim about whether they were delivered.
    pub missed: usize,
    /// Keep these controls in place during a refresh, disconnect or pending choice.
    pub buttons: Option<Buttons>,
    /// True only after a current status read on a connection that supports status reads and choices.
    pub can_press: bool,
    /// The button to mark busy while its change or the resulting receipt is checked.
    pub sending: Option<Choice>,
    /// The detail the person opened, if any.
    pub detail: Option<Detail>,
}

/// The choices that can be pressed on the current card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buttons {
    /// Show Switch back on and Keep all off, using the card's `count`.
    Choices,
    /// Show only Done. Pressing it explicitly submits [`Choice::KeepAllOff`].
    Done,
}

/// The restore-specific details on a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    /// The app lists its own rows using [`crate::Review::can_go_on`].
    CanGoOn,
    /// The reminders returned by the computer.
    Reminders(Reminders),
}

/// A reminder list may be open before its first page arrives, or end before all reminders are read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reminders {
    /// One slot per returned row, including unknown and identical entries.
    pub rows: Vec<Reminder>,
    /// Offset available for an explicit next-page request.
    pub next_offset: Option<usize>,
    /// No next page was advertised and the number of rows matched the review.
    pub complete: bool,
}

impl Default for Reminders {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            next_offset: Some(0),
            complete: false,
        }
    }
}

/// One reminder slot. The cell may be unreadable without changing the order of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reminder {
    /// A row that could not be identified and read as a reminder.
    Unknown,
    /// A readable reminder, possibly with an unknown outcome.
    Readable {
        /// Automation id.
        flow_id: String,
        /// Optional agent id, to be resolved by the app.
        agent_id: Option<String>,
        /// Optional external reminder body.
        note: Option<String>,
        /// Optional external title.
        title: Option<String>,
        /// Time of the reminder; the app chooses its time zone and rendering.
        at_ms: i64,
        /// What the backup says about the run.
        outcome: Outcome,
    },
}

/// The reminder outcome describes the backup, not whether the person got the reminder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The backup shows no start.
    NotStarted,
    /// It started but the backup has no result.
    StartedUnknown,
    /// The outcome could not be read or is not known to this app.
    Unknown,
}

/// Facts about the last choice or a changed review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The review changed while it was displayed; only a fresh press can submit.
    Changed,
    /// A choice was requested but its outcome has not yet been established.
    Waiting,
    /// The actual recorded choice, which can differ from the attempted one.
    Confirmed(Choice),
    /// We cannot establish what was recorded.
    Unknown {
        /// An explicit check can try a new receipt read.
        can_check: bool,
    },
    /// The change never left the app.
    NotSent(Option<Causes>),
    /// The service definitely refused the change.
    Refused {
        /// The machine-readable code, not prose.
        code: String,
        /// Optional structured explanation to display.
        causes: Option<Causes>,
    },
}

/// Restore information attached to one of the app's overview rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// A held row routes to the review instead of offering ordinary Resume.
    pub restore_pending: bool,
    /// The row's restore run, if readable.
    pub run: Option<String>,
    /// The row's review revision, if readable.
    pub review_id: Option<String>,
    /// Whether this row would go on if its review were released with that choice.
    pub would_resume: bool,
    /// Reasons the row would stay off; they do not choose an action.
    pub causes: Option<Causes>,
}

impl Row {
    /// Read the optional `restore` object in one overview row. Other row data belongs to the app.
    pub fn read(bytes: &[u8]) -> Self {
        crate::wire::row(bytes)
    }
}
