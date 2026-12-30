//! Messages that another store has kept until now, and how they become records of this crate.
//!
//! An app that had an outbox of its own before has unsent messages in it on the day it changes over. [`bring`] takes them
//! over before the outbox starts. [`Event::TakeIn`](crate::Event::TakeIn) does the same for one message while it runs.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::events::{Kept, Millis, Now};
use crate::files::{Files, Part};
use crate::limits::{CLOCK_WAS_SET, REFUSALS, REPEATS, UNSENT};
use crate::message::{Again, Left, Live, Stand, Step, Stopped, Waiting};
use crate::names::{ComputerId, Door, FileId, MessageId, To};
use crate::record;
use crate::refused::Refused;
use crate::shown::{ForNow, Why};
use crate::turn::Ending;

/// A message as another store has kept it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Brought {
    /// Its id. It has to be the one under which the message has left or would have left.
    pub id: MessageId,
    /// The id under which the person has sent it, if it has another one by now.
    pub first_id: Option<MessageId>,
    /// Whom it's for.
    pub to: To,
    /// The words.
    pub text: Arc<str>,
    /// The files that go with it, in their order.
    pub files: Vec<FileId>,
    /// When it was written, as the time of day in Unix milliseconds.
    pub written: Millis,
    /// How it stood there.
    pub was: Was,
}

/// How a message stood in the other store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Was {
    /// It surely never left.
    NeverLeft {
        /// The computer that the person had in mind.
        home: Option<ComputerId>,
        /// The last refusal that can pass, if there was one.
        refused: Option<Turned>,
    },
    /// It may have arrived.
    MayHaveLeft {
        /// Where it went.
        door: Door,
        /// When the first try left that may have arrived, as the time of day. If somebody has set the clock back since, the
        /// outbox sees it only as long as this moment is in the future. Otherwise it takes the try for younger than it is.
        first_at: Millis,
        /// What that try carried of its files, one [`Part`] for each in their order. Empty when that isn't known: then the
        /// files are brought anew, with the same bytes. When the text of that try has named a file in the project, its path
        /// belongs here, because a repeat with another text is another message.
        given: Vec<Part>,
    },
    /// It doesn't go by itself any more.
    Stopped {
        /// Why.
        why: Why,
        /// The computer's code for it, for the details.
        code: Option<String>,
        /// Since when, as the time of day.
        since: Millis,
        /// Whether and how the person can send it again.
        again: SendAgain,
        /// The door behind which something is known about it. `None` for one that surely never left.
        left: Option<Door>,
    },
}

/// A refusal that can pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turned {
    /// Why the computer has refused the message.
    pub by: ForNow,
    /// The computer's code for it, for the details.
    pub code: String,
    /// The computer that has refused it is behind this door.
    pub door: Door,
    /// The first of them, as the time of day. The ten minutes count from here, or from
    /// [`not_before`](Self::not_before), as they do for any other message.
    pub first_at: Millis,
    /// Until when the computer wants to be left alone, if it has said so. As the time of day.
    pub not_before: Option<Millis>,
}

/// Whether and how the person can send a stopped message again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendAgain {
    /// Not at all.
    No,
    /// Under the id that it has.
    SameId,
    /// Under a new one, because the computer keeps a final answer under the old one.
    NewId {
        /// Not before this moment, as the time of day.
        not_before: Option<Millis>,
    },
}

/// Makes records of messages that another store has kept.
///
/// `there` is everything that this crate has stored already. What comes back is only what is new. It stands in the order
/// of `brought`, and behind everything that is there.
///
/// The app calls this before [`Outbox::start`](crate::Outbox::start), in this order:
///
/// 1. It stores all that comes back **in one write**, and its files with it.
/// 2. It marks the messages in the other store, so that they are never brought again and never sent from there.
/// 3. It starts the outbox with everything that is stored.
///
/// If the app ends before the second step is done, it does all of them again, and nothing comes in twice: a message whose
/// id is known here is left out, whatever has become of it. But the bare id of a message that has arrived stays for only
/// 48 hours. So the outbox isn't started before the messages are marked.
///
/// # What each one becomes
///
/// | In the other store | After the start |
/// |---|---|
/// | [`NeverLeft`](Was::NeverLeft) | it waits in its line. The seven days in which it may leave count from now, so nothing stops on the day of the change |
/// | `NeverLeft`, refused | it waits, and the ten minutes go on. If they are over, it gets one more try before it stops |
/// | [`MayHaveLeft`](Was::MayHaveLeft), less than 47 hours ago | it goes again by itself, under the same id and through that door only |
/// | `MayHaveLeft`, longer ago or in the future | it has stopped with [`MayHaveArrived`](Why::MayHaveArrived). The computer may have forgotten the id, so a repeat could arrive twice |
/// | [`Stopped`](Was::Stopped) | as it was. With `MayHaveArrived` it's never sent again, whatever [`SendAgain`] says |
///
/// # What can't go
///
/// Some messages could never be sent: one with files for a room, one with an id that the services don't take, one whose
/// door doesn't belong to whom it's for, or one with another number of parts than files. Nothing is lost of them, either.
/// Each comes back as a stopped one with its words, without "Send again": as [`Invalid`](Why::Invalid), as
/// `MayHaveArrived` if it may have left, or for the reason that it had already.
///
/// The same is true of a second message with an id that another one in `brought` has. Only this one comes back under an id
/// that it didn't have, because two records can't have the same.
pub fn bring(there: &[Kept], brought: Vec<Brought>, now: Now) -> Vec<Kept> {
    let mut known = BTreeSet::new();
    let mut place = 0_u64;
    for Kept { id, record } in there {
        known.insert(id.clone());
        if let Some((stand, _, intake_id)) = record::read(record, now) {
            known.extend(intake_id);
            if let Stand::Live(live) = stand {
                place = place.max(live.place.saturating_add(1));
                // Sent again under another id, it's still the same message.
                known.extend(live.first_id);
            }
        }
    }
    let ids = brought.iter().map(|message| &message.id);
    let mut used: BTreeSet<_> = known.iter().chain(ids).cloned().collect();
    let mut same_id: BTreeMap<MessageId, Vec<Brought>> = BTreeMap::new();
    let mut new = Vec::new();
    for mut message in brought {
        if known.contains(&message.id) {
            continue;
        }
        let others = same_id.entry(message.id.clone()).or_default();
        if others.contains(&message) {
            continue;
        }
        let mut id = message.id.clone();
        let keeps_its_id = others.is_empty();
        if !keeps_its_id {
            while !used.insert(id.clone()) {
                id = id.next();
            }
        }
        others.push(message.clone());
        if !keeps_its_id {
            // On the page it's a message of its own.
            message.first_id = None;
        }
        let can_go = keeps_its_id && message.can_go();
        let stand = Stand::Live(Box::new(message.into_live(can_go, place, now)));
        place = place.saturating_add(1);
        new.extend(record::write(&stand, now, None).map(|record| Kept { id, record }));
    }
    new
}

impl Brought {
    /// Whether a computer could ever take it as it is.
    pub(crate) fn can_go(&self) -> bool {
        let has_files_for_a_room = matches!(self.to, To::Room { .. }) && !self.files.is_empty();
        let (door, given) = match &self.was {
            Was::NeverLeft { refused, .. } => (refused.as_ref().map(|it| &it.door), &[][..]),
            Was::MayHaveLeft { door, given, .. } => (Some(door), &given[..]),
            Was::Stopped { left, .. } => (left.as_ref(), &[][..]),
        };
        self.id.is_good()
            && !has_files_for_a_room
            && door.is_none_or(|door| belongs_to(door, &self.to))
            && (given.is_empty() || given.len() == self.files.len())
    }

    pub(crate) fn into_live(self, can_go: bool, place: u64, now: Now) -> Live {
        let mut live = Live::new(self.to, self.text, self.written, place);
        live.files = Files::new(self.files);
        live.first_id = self.first_id.filter(|first| *first != self.id);
        let waiting = Waiting {
            until: Ending::after(UNSENT, now),
            left: None,
            refused: None,
            moving: None,
            // It has waited since the person has sent it, and not only since today.
            since: Some(self.written.min(now.real)),
        };
        let stopped = |why, left| Stopped {
            listed_retry: Default::default(),
            refused_before_turn: false,
            why,
            code: None,
            causes: None,
            account_reset_at_ms: None,
            again: Again::No,
            since: now.real,
            is_final: false,
            left,
            refused_by: None,
            is_wanted_back: false,
            retry_lost: false,
        };
        live.step = match self.was {
            Was::NeverLeft { home, refused } if can_go => {
                live.home = home;
                Step::Waiting(Waiting {
                    refused: refused.map(|turned| turned.into_refused(now)),
                    ..waiting
                })
            }
            Was::NeverLeft { .. } => Step::Stopped(stopped(Why::Invalid, None)),
            Was::MayHaveLeft {
                door,
                first_at,
                given,
            } if can_go && is_remembered(first_at, now) => {
                live.home = Some(door.computer().clone());
                live.files.given = given;
                let until = Ending::since(first_at, REPEATS, now);
                Step::Waiting(Waiting {
                    left: Some(Left { door, until }),
                    ..waiting
                })
            }
            // Its chat can still say what has become of it. One that can't go has perhaps left under another id or through
            // another door than it says, so there's nobody whose "never seen" would prove anything.
            Was::MayHaveLeft { door, .. } => {
                Step::Stopped(stopped(Why::MayHaveArrived, can_go.then_some(door)))
            }
            Was::Stopped {
                why,
                code,
                since,
                again,
                left,
            } => {
                let again = match again {
                    _ if !can_go || matches!(why, Why::MayHaveArrived | Why::NotChecked) => {
                        Again::No
                    }
                    SendAgain::No => Again::No,
                    SendAgain::SameId => Again::SameId,
                    SendAgain::NewId { not_before } => {
                        let pause =
                            |until: Millis| Ending::since(since, until.saturating_sub(since), now);
                        let not_before = not_before.map(pause);
                        Again::NewId {
                            not_before: not_before.filter(|until| !until.is_over(now)),
                        }
                    }
                };
                Step::Stopped(Stopped {
                    listed_retry: Default::default(),
                    refused_before_turn: false,
                    is_wanted_back: why == Why::TakenBack,
                    retry_lost: false,
                    why,
                    code,
                    causes: None,
                    account_reset_at_ms: None,
                    again,
                    since: since.min(now.real),
                    // Only what this crate has heard itself is better than what the chat's list says.
                    is_final: false,
                    left: left.filter(|_| can_go),
                    refused_by: None,
                })
            }
        };
        live
    }
}

impl Turned {
    fn into_refused(self, now: Now) -> Refused {
        let named = self.not_before.map_or(0, |not_before| {
            not_before.saturating_sub(self.first_at).max(0)
        });
        Refused {
            next: Ending::since(self.first_at, named, now),
            ends: (!self.by.has_no_end())
                .then(|| Ending::since(self.first_at, named.saturating_add(REFUSALS), now)),
            model: None,
            is_named: self.not_before.is_some() && !self.by.has_no_end(),
            by: self.by,
            code: self.code,
            causes: None,
            account_reset_at_ms: None,
            door: self.door,
            is_old: true,
        }
    }
}

/// Whether a computer that has got the message then surely still recognizes it.
///
/// A moment in the future says that somebody has set the clock back since, and nobody knows by how much. So the message can
/// be older than the computer's memory. The minute is for clocks that correct themselves.
fn is_remembered(first_at: Millis, now: Now) -> bool {
    let age = now.real.saturating_sub(first_at);
    (-CLOCK_WAS_SET..REPEATS).contains(&age)
}

/// Whether a message for them can go through this door.
fn belongs_to(door: &Door, to: &To) -> bool {
    match (door, to) {
        // A Fonso may have lived anywhere.
        (Door::Chat(_), To::Fonso { .. }) => true,
        (Door::Chat(chat), To::Chat { chat: its, .. }) => chat == its,
        (Door::Room(room), To::Room { room: its, .. }) => room == its,
        (Door::Chat(_), To::Room { .. }) | (Door::Room(_), To::Fonso { .. } | To::Chat { .. }) => {
            false
        }
    }
}
