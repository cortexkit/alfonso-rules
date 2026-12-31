//! A finished sentence, in the pieces that an app draws.

use std::fmt::Write as _;

use crate::Language;

/// Milliseconds: a moment since the beginning of 1970, or how long something takes.
pub type Millis = i64;

/// A sentence, ready to be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    /// The language of the whole sentence. It isn't always the one that was asked for, so a screen reader's voice and the form of
    /// numbers and times go by this.
    pub language: Language,
    /// What to draw, one behind the other, with nothing added between.
    pub pieces: Vec<Piece>,
}

/// One piece of a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// The app's own words, with their spaces and marks.
    Words(String),
    /// A name, which the app draws as a name, so that it can't read as a part of the sentence.
    Name {
        /// The name to show.
        text: String,
        /// Whose name it is, so that an app can put a face or a picture beside it.
        of: Of,
        /// The id as it came, to look something up. It isn't cleaned, so it's never shown.
        id: Option<String>,
    },
    /// Words from outside. The marks around them are in the [`Piece::Words`] beside them.
    Quote {
        /// The words to show.
        text: String,
        /// Who said them, if that is known.
        from: Option<String>,
    },
    /// A whole number.
    Count(u64),
    /// Bytes.
    Size(u64),
    /// An amount of money. Show at least two decimal digits and every digit up to the last nonzero one: a request can cost
    /// less than a cent.
    Money {
        /// Billionths of the currency's unit.
        nanos: u64,
        /// The currency's three letters, such as `USD`.
        currency: String,
    },
    /// A moment.
    Time {
        /// Since the beginning of 1970.
        at: Millis,
        /// What of it is shown.
        form: TimeForm,
    },
    /// Time left on the app's steady clock, not the clock that shows the time of day.
    Countdown {
        /// The deadline in steady-clock milliseconds, not a duration.
        until: Millis,
    },
    /// How long something takes, to the millisecond. An app shows seconds at the smallest and rounds up, so that nobody reads "Try again
    /// in 0 seconds".
    Duration(Millis),
}

/// Whose name a name is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Of {
    /// A Fonso.
    Fonso,
    /// A computer.
    Computer,
    /// A project.
    Project,
    /// A provider of models.
    Provider,
    /// A program.
    Program,
    /// A part of CortexKit.
    Module,
    /// A model.
    Model,
    /// Something without an id or a picture, such as a file or a setting.
    Other,
    /// A workspace.
    Workspace,
    /// A plugin.
    Plugin,
    /// An address, path or version written in plain characters.
    Address,
}

impl Of {
    /// All of them. The table keeps their places in this order.
    pub const ALL: [Self; 11] = [
        Self::Fonso,
        Self::Computer,
        Self::Project,
        Self::Provider,
        Self::Program,
        Self::Module,
        Self::Model,
        Self::Other,
        Self::Workspace,
        Self::Plugin,
        Self::Address,
    ];

    /// Whether only the person's own app knows a name for it. Then a neutral word stands in for a missing name and never the id,
    /// which says nothing to a person.
    pub const fn can_be_unnamed(self) -> bool {
        matches!(self, Self::Fonso | Self::Computer | Self::Project)
    }
}

/// What a sentence shows of a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimeForm {
    /// The time of day, with the day if it isn't today.
    Moment,
    /// Only the day.
    Day,
    /// Only the time of day, because the words beside it name the day. The app writes it with 12 or 24 hours, as the device is set.
    Clock,
    /// How long it is from now until then. The app counts it down.
    Left,
}

/// The sentence as plain text, with numbers and times as they came. For tests and logs: an app writes them in the person's form.
pub fn text(sentence: &Sentence) -> String {
    let mut out = String::new();
    for piece in &sentence.pieces {
        // Writing into a String can't fail.
        let _ = match piece {
            Piece::Words(text) | Piece::Name { text, .. } | Piece::Quote { text, .. } => {
                out.write_str(text)
            }
            Piece::Count(count) => write!(out, "{count}"),
            Piece::Size(bytes) => write!(out, "<{bytes} bytes>"),
            Piece::Money { nanos, currency } => write!(out, "<{nanos} nanos {currency}>"),
            Piece::Time { at, form } => {
                let form = match form {
                    TimeForm::Moment => "at",
                    TimeForm::Day => "day of",
                    TimeForm::Clock => "clock at",
                    TimeForm::Left => "left until",
                };
                write!(out, "<{form} {at}>")
            }
            Piece::Duration(millis) => write!(out, "<{millis} ms>"),
            Piece::Countdown { until } => write!(out, "<left until {until}>"),
        };
    }
    out
}
