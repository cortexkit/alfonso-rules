//! A model change, from the person's pick to the moment the app can send it.
//!
//! The app reads and sends on behalf of this crate, supplies fresh facts, and
//! draws the returned sentences. A choice never reads a clock or a connection.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod choosing;
mod view;
mod wire;

use std::time::Duration;

pub use cause_words::{Names, Where};
pub use choosing::Choosing;
use sentences::Millis;
pub use sentences::{Filling, Language, Of, Sentence as Shown};
pub use view::row;
pub use wire::{Cost, Costs, Failed, ModelChange, ModelFrom, Selection};

/// How long the app waits before calling [`Choosing::slow`] on a new pick.
pub const OPENS_AFTER: Duration = Duration::from_millis(700);

/// A reading's number, scoped to a single [`Choosing`].
pub type AskId = u64;

/// What the app knows when drawing a reason. These values change the words, not the choice.
pub struct Around<'a> {
    /// Where the computer that ran the model is, relative to the person reading.
    pub on: Where,
    /// Names that the app can supply for the things a reason mentions.
    pub names: &'a dyn Names,
}

/// Who the change is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    /// The Fonso's displayed name, not its id.
    Fonso(String),
    /// A chat without a named Fonso.
    ThisChat,
}

/// A model selection with the app's display name, including effort and speed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// What the service accepts.
    pub selection: Selection,
    /// What the model is called, without effort or speed.
    pub name: String,
    /// The app's display name for the selection, including effort and speed.
    pub full: Shown,
}

/// What the app knows about paying to read the conversation again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pays {
    /// The app does not know how the reading is paid for.
    Unknown,
    /// A plan, with the displayed name if known.
    Plan(Option<String>),
    /// Usage is paid for separately, with the input price if known.
    ByUse(Option<Price>),
}

/// The price to read one million tokens, before rounding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Price {
    /// Billionths of the currency's unit per million input tokens.
    pub nanos_per_million: u64,
    /// The currency's three uppercase letters, such as `USD`.
    pub currency: String,
}

/// Whether work is running and whether it is held by a model limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Turn {
    /// No turn is running.
    None,
    /// A turn is running.
    Running {
        /// The runner's id for the turn, where the app knows it.
        run_id: Option<String>,
    },
    /// A turn is running but waiting for its model's limit to reset.
    WaitingForLimit {
        /// The runner's id for the turn, where the app knows it.
        run_id: Option<String>,
        /// The reset time in Unix milliseconds, where known.
        resets_at_ms: Option<Millis>,
    },
}

/// What the app knows about this pick. Update it when the running turn or its
/// selection changes, and use the same picked selection for this choice's life.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// The language of the app.
    pub language: Language,
    /// The Fonso or chat whose model is changing.
    pub about: About,
    /// The model the person picked.
    pub picked: Model,
    /// The running model (or the chat's current model when it is at rest).
    pub current: Model,
    /// How another reading would be paid for.
    pub pays: Pays,
    /// The app's latest view of the turn.
    pub turn: Turn,
}

/// The end of a read. Bytes are the reply value, not the transport envelope.
#[derive(Clone, Copy, Debug)]
pub enum CostsAnswer<'a> {
    /// The service returned a reply. Unreadable bytes are treated as a lost reply.
    Answer(&'a [u8]),
    /// The read failed or no reply came.
    Lost,
    /// The caller knows the service does not offer this read.
    NotOffered,
}

/// One action for the app to carry out. `Send` also ends the choice and closes its sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Does {
    /// Read costs for the picked selection and hand the answer back under this id.
    Read(AskId),
    /// Apply a selection once.
    Send {
        /// The selection to send, with effort and speed as picked or kept.
        model: Selection,
        /// The requested moment. Absent while nobody knows whether the computer
        /// takes this member; it then means the next turn.
        model_from: Option<ModelFrom>,
        /// The opaque value from the answer, only with `next_step`.
        model_basis: Option<String>,
    },
    /// Close the sheet without sending a change.
    Close,
}

/// A stable button id, independent of the displayed words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonId {
    /// Apply from the next model request, including retrying a failed change.
    Now,
    /// Apply after the turn ends.
    AfterTurn,
    /// Change the model after the turn has already ended.
    Change,
    /// Keep the running selection.
    Keep,
    /// Read the costs again; this does not change the model.
    TryAgain,
    /// Cancel an unsent change.
    Cancel,
    /// Close the sheet for a change that is already waiting.
    Close,
}

impl ButtonId {
    /// The fixed id an app can use on any platform.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Now => "now",
            Self::AfterTurn => "after_turn",
            Self::Change => "change",
            Self::Keep => "keep",
            Self::TryAgain => "try_again",
            Self::Cancel => "cancel",
            Self::Close => "close",
        }
    }
}

/// One offered action and the lines that apply only to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// What to pass to [`Choosing::press`].
    pub id: ButtonId,
    /// The words on the button.
    pub title: Shown,
    /// The lines immediately below this button, in order.
    pub below: Vec<Shown>,
    /// Whether to draw a filled button.
    pub filled: bool,
}

/// The open sheet, without any platform-specific drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// The question or the state of a waiting change.
    pub title: Shown,
    /// The lines that are not specific to a button, in order.
    pub lines: Vec<Line>,
    /// The offered actions in display order.
    pub buttons: Vec<Button>,
}

/// A sheet line and the kind of signal the app can draw beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What to draw and speak for this line.
    pub says: Shown,
    /// What the line is telling the person.
    pub kind: LineKind,
}

/// The role of a line, independent of its position or language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// The app is reading, including a new reading after a turn change.
    Reading,
    /// The running model is held by a limit.
    Holds,
    /// A model or the reading is unavailable, or a previous change failed.
    Problem,
    /// A consequence of applying the change.
    Cost,
}

/// The row of an accepted change that hasn't taken effect. The row itself
/// opens [`Choosing::waiting`]; only keeping the current model is a direct action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What to draw and speak for the row itself.
    pub text: Shown,
    /// Whether the change was tried and didn't happen.
    pub problem: bool,
    /// The direct action's name for a screen reader.
    pub keep: Shown,
}
