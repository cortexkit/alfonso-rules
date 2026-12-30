//! What is kept of a message, as bytes.
//!
//! One record for each message, under the message's id. It holds everything that is needed to go on after the app was
//! ended at any moment. The bytes are JSON behind one byte for the version. They aren't sealed: a message is as secret
//! as the photos of any app.

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::events::{Millis, Now};
use crate::files::Files;
use crate::message::{Live, Stand, Step, Trying};
use crate::names::{ComputerId, MessageId, To};
use crate::turn::Ending;

/// The first byte of a record. One with another first byte is from another version of the app, and is reported as
/// unreadable and left alone.
const VERSION: u8 = 1;

/// What is kept of one message.
#[derive(Clone, PartialEq, Eq)]
pub struct Record(Vec<u8>);

impl Record {
    /// Takes over what was kept, whatever it is.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// What has to be stored.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for Record {
    /// Somebody's words don't belong in a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Record")
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Wire<'a> {
    #[serde(borrow)]
    Message(Box<Words<'a>>),
    /// The words aren't needed any more. The id stays until this moment.
    Gone {
        until: Ending,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        intake_id: Option<Cow<'a, MessageId>>,
    },
    /// An older reader must not mistake this id for an invitation to withdraw the original.
    GuardedGone {
        until: Ending,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        intake_id: Option<Cow<'a, MessageId>>,
    },
}

#[derive(Serialize, Deserialize)]
struct Words<'a> {
    to: Cow<'a, To>,
    #[serde(borrow)]
    text: Cow<'a, str>,
    #[serde(default, skip_serializing_if = "has_none")]
    files: Cow<'a, Files>,
    written: Millis,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    age: Option<Age>,
    /// Its place in the order of all messages.
    place: u64,
    /// The computer that the person had in mind.
    home: Cow<'a, Option<ComputerId>>,
    /// The id under which the person has sent it, if it has another one by now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    first_id: Option<Cow<'a, MessageId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    intake_id: Option<Cow<'a, MessageId>>,
    #[serde(default, skip_serializing_if = "is_false")]
    has_tried: bool,
    step: Cow<'a, Step>,
}

#[derive(Serialize, Deserialize)]
struct Age {
    at: Millis,
    ms: Millis,
}

fn is_false(value: &bool) -> bool {
    !value
}

fn has_none(files: &Files) -> bool {
    files.is_empty()
}

/// The bytes for this message. `None` when nothing is to be kept any more.
pub(crate) fn write(stand: &Stand, now: Now, intake_id: Option<&MessageId>) -> Option<Record> {
    let intake_id = intake_id.map(Cow::Borrowed);
    let wire = match stand {
        Stand::Live(live) => Wire::Message(Box::new(Words {
            to: Cow::Borrowed(&live.to),
            text: Cow::Borrowed(&live.text),
            files: Cow::Borrowed(&live.files),
            written: live.written,
            // Write the age alongside the rest of the message, never in a separate write.
            age: (!matches!(live.to, To::Room { .. })).then(|| Age {
                at: now.real,
                ms: live.age(now),
            }),
            place: live.place,
            home: Cow::Borrowed(&live.home),
            first_id: live.first_id.as_ref().map(Cow::Borrowed),
            intake_id,
            // Write the first-try boundary along with "may have left", before anything can go out.
            has_tried: live.has_tried || matches!(live.trying, Trying::Writing(_)),
            step: Cow::Borrowed(&live.step),
        })),
        Stand::Gone { until, guarded } => {
            let until = *until;
            if *guarded {
                Wire::GuardedGone { until, intake_id }
            } else {
                Wire::Gone { until, intake_id }
            }
        }
        Stand::Over => return None,
    };
    let mut bytes = vec![VERSION];
    #[expect(
        clippy::expect_used,
        reason = "writing into memory can't fail, and all keys of a record are text"
    )]
    serde_json::to_writer(&mut bytes, &wire).expect("a record has only text as keys");
    Some(Record(bytes))
}

/// Reads a record, with its intake id and whether the clock was set back since. `None` if it can't be read.
pub(crate) fn read(record: &Record, now: Now) -> Option<(Stand, bool, Option<MessageId>)> {
    let json = record.bytes().strip_prefix(&[VERSION])?;
    let (mut stand, intake_id) = match serde_json::from_slice(json).ok()? {
        Wire::Message(words) => {
            let (to, text) = (words.to.into_owned(), words.text.into());
            let mut live = Live::new(to, text, words.written, words.place);
            let age = words.age.map_or_else(
                || now.real.saturating_sub(words.written),
                |age| {
                    age.ms
                        .saturating_add(now.real.saturating_sub(age.at).max(0))
                },
            );
            live.anchor_age(now, age);
            live.files = words.files.into_owned();
            live.home = words.home.into_owned();
            live.first_id = words.first_id.map(Cow::into_owned);
            live.has_tried = words.has_tried
                || matches!(words.step.as_ref(), Step::Waiting(waiting) if waiting.left.is_some());
            live.step = words.step.into_owned();
            // A saved retry offer alone doesn't prove the message never ran.
            if let Step::Stopped(stopped) = &mut live.step
                && !stopped.refused_before_turn
                && match &stopped.why {
                    crate::Why::NotChecked => true,
                    crate::Why::Refused {
                        by: crate::ForNow::NoAccountNow,
                        ..
                    } => stopped.is_final,
                    // Older receipts kept only the outer code and discarded the runner code.
                    crate::Why::NotDelivered(Some(reason)) => {
                        stopped.code.as_deref() == Some("not_delivered")
                            && matches!(reason.as_str(), "error" | "routing_refused")
                    }
                    _ => false,
                }
            {
                stopped.again = crate::message::Again::No;
            }
            if let Step::Retrying(retry) = &mut live.step {
                // A finished request may have left after the write, even if its answer was never stored.
                retry.ambiguous = retry.may_have_left();
            }
            (Stand::Live(Box::new(live)), words.intake_id)
        }
        Wire::Gone { until, intake_id } => (
            Stand::Gone {
                until,
                guarded: false,
            },
            intake_id,
        ),
        Wire::GuardedGone { until, intake_id } => (
            Stand::Gone {
                until,
                guarded: true,
            },
            intake_id,
        ),
    };
    let was_set_back = stand.restore(now);
    Some((stand, was_set_back, intake_id.map(Cow::into_owned)))
}
