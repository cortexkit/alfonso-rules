//! A text that the person has to read before a yes, for example the mail that a Fonso wants to send.
//!
//! The computer keeps it only as long as the card waits, and the card has nothing of it but a [`Marker`]. Opening it gives the
//! text and a word, the challenge, which the yes has to carry: with it the computer knows that this very text was on this
//! device. **So the challenge goes into a yes only when the end of the text was on the screen.**
//!
//! Neither of the two is ever written anywhere: not into a file, not into a record, not into a `Debug` text. The text isn't even
//! kept here. It's handed out once with its number, and from then on only the number counts.

use std::fmt;

use crate::events::Millis;
use crate::page::CardText;
use crate::raw::{Object, whole};
use crate::reply;
use crate::unseen::{self, Paragraph};

/// The longest text that a service takes, in bytes.
const LONGEST: u64 = 81_920;

/// The longest label, in characters.
const LONGEST_LABEL: usize = 120;

/// One opening of the text, and what came of it. It names what is on the screen, too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextId(pub u64);

/// The text that has to be read, as the page shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToRead {
    /// What the text is, such as "Draft". The screen adds "Shown only here".
    pub label: CardText,
    /// How it stands with it.
    pub is: TextIs,
}

/// How it stands with a text that has to be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextIs {
    /// "Opening…". The yes stands there and can't be tapped.
    Opening,
    /// It's there, in the [`OpenedText`] with this number.
    Here {
        /// Its number.
        text: TextId,
        /// Its end has been on the screen. **As long as it hasn't, no yes can be tapped,** and the button says "Scroll down to
        /// allow". Whoever draws the text says it with [`Event::TextWasRead`](crate::Event::TextWasRead).
        was_read: bool,
    },
    /// "Couldn't open the text.", with "Try again", which is [`Event::LookAgain`](crate::Event::LookAgain). Only the no is offered.
    Failed,
    /// The computer doesn't open it for this device. "Couldn't open the text." without another try. Only the no is offered.
    NotOnThisPhone,
}

/// A text that was opened. It comes once for each opening, and it's to be shown whole.
///
/// It stays on the screen as long as the page names its number, and is to be forgotten then.
#[derive(Clone, PartialEq, Eq)]
pub struct OpenedText {
    /// The number by which the page names it.
    pub number: TextId,
    /// The text, one paragraph for each of its lines, however long. The screen breaks a long one where its own lines end.
    pub paragraphs: Vec<Paragraph>,
}

/// Without a word of it.
impl fmt::Debug for OpenedText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (number, count) = (self.number.0, self.paragraphs.len());
        write!(f, "OpenedText({number}, {count} paragraphs)")
    }
}

/// The end of an opening.
#[derive(Clone, PartialEq, Eq)]
pub enum TextEnd {
    /// The computer has answered. The whole body.
    Answered(Vec<u8>),
    /// The computer has refused it, with this code.
    Refused(String),
    /// No answer came, or the computer isn't there.
    Failed,
}

/// Without the body, which has the text in it.
impl fmt::Debug for TextEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answered(body) => write!(f, "Answered({} bytes)", body.len()),
            Self::Refused(code) => write!(f, "Refused({code})"),
            Self::Failed => f.write_str("Failed"),
        }
    }
}

/// What a card says about its text while it waits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Marker {
    label: String,
    /// The size of the text in bytes.
    bytes: u64,
    /// The asker says that nothing is missing in it.
    pub is_complete: bool,
}

impl Marker {
    /// `None` if it isn't one. What has to be read isn't clear then.
    pub fn read(marker: &mut Object<'_>) -> Option<Self> {
        let label: String = marker.need("label")?;
        let bytes: u64 = marker.need("bytes")?;
        let complete: Option<bool> = marker.take("complete");
        let is_sound = !marker.is_broken()
            && (1..=LONGEST_LABEL).contains(&label.chars().count())
            && (1..=LONGEST).contains(&bytes)
            && complete != Some(false);
        is_sound.then_some(Self {
            label,
            bytes,
            is_complete: complete == Some(true),
        })
    }

    pub fn shown_label(&self) -> CardText {
        CardText::card(unseen::line(&self.label), "transient_preview/label")
    }
}

/// What the yes has to carry.
pub(crate) struct Challenge(String);

impl Challenge {
    pub fn into_text(self) -> String {
        self.0
    }
}

impl fmt::Debug for Challenge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Challenge(..)")
    }
}

/// How it stands with the text of the open card.
#[derive(Debug)]
pub(crate) enum Text {
    /// It has to be opened as soon as somebody can read it.
    Wanted,
    Opening {
        number: TextId,
        /// It counts as failed then.
        until: Millis,
    },
    Here {
        number: TextId,
        /// `None` once a yes has carried it away. Another yes needs another opening.
        challenge: Option<Challenge>,
        was_read: bool,
    },
    Failed {
        can_try_again: bool,
    },
}

impl Text {
    pub fn shown(&self) -> TextIs {
        match self {
            Self::Wanted | Self::Opening { .. } => TextIs::Opening,
            Self::Here {
                number, was_read, ..
            } => TextIs::Here {
                text: *number,
                was_read: *was_read,
            },
            Self::Failed {
                can_try_again: true,
            } => TextIs::Failed,
            Self::Failed {
                can_try_again: false,
            } => TextIs::NotOnThisPhone,
        }
    }

    /// The text was read, and nothing of it has gone out with a yes yet.
    pub fn allows_a_yes(&self) -> bool {
        matches!(
            self,
            Self::Here {
                challenge: Some(_),
                was_read: true,
                ..
            }
        )
    }

    /// The challenge for a yes. There's none before the end of the text was on the screen, and each one goes out once.
    pub fn take_challenge(&mut self) -> Option<Challenge> {
        match self {
            Self::Here {
                challenge,
                was_read: true,
                ..
            } => challenge.take(),
            _ => None,
        }
    }
}

/// What an opening has brought.
pub(crate) enum Opened {
    Text(OpenedText, Challenge),
    Refused(String),
    /// It isn't the text that the card has announced, or nothing that can be read.
    Unfit,
}

impl Opened {
    pub fn read(number: TextId, end: TextEnd, marker: &Marker) -> Self {
        let bytes = match end {
            TextEnd::Answered(bytes) => bytes,
            TextEnd::Refused(code) => return Self::Refused(code),
            TextEnd::Failed => return Self::Unfit,
        };
        let Some(raw) = reply::body(&bytes) else {
            return Self::Unfit;
        };
        if let Some(code) = reply::refusal(&raw) {
            return Self::Refused(code);
        }
        let read = whole(&raw, |reply| {
            let label: String = reply.need("label")?;
            let text: String = reply.need("text")?;
            let challenge: String = reply.need("challenge")?;
            Some((label, text, challenge))
        });
        match read {
            Some((label, text, challenge))
                if label == marker.label
                    && text.len() as u64 == marker.bytes
                    && !challenge.is_empty() =>
            {
                let paragraphs = unseen::paragraphs(&text);
                let text = OpenedText { number, paragraphs };
                Self::Text(text, Challenge(challenge))
            }
            _ => Self::Unfit,
        }
    }
}
