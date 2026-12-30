//! One message: what is kept of it, and what is known of it while the app runs.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::answer::{self, Stop};
use crate::causes::Causes;
use crate::events::{Command, Millis, Now, RequestId, WriteId};
use crate::files::Files;
use crate::limits::{BARE_ID, LATER_TRY, LISTED_ID, NEXT_TRY, QUICK_TRIES, QUIET, TAKEN, UNSENT};
use crate::lists::Awaits;
use crate::names::{ComputerId, Door, Line, MessageId, To};
use crate::refused::Refused;
use crate::retry::Retry;
use crate::shown::{Message, WaitsFor, Why};
use crate::turn::{Ending, Turn};
use crate::wishes::{Wish, Wished};

/// A message that the outbox knows, or only its id.
#[derive(Debug)]
pub(crate) struct Held {
    pub stand: Stand,
    /// Whether the storage has something older.
    pub dirt: Dirt,
    /// The write that has this message in it and isn't confirmed, and how much it was needed.
    pub writing: Option<(WriteId, Dirt)>,
    /// It has never been stored, so nobody sees it yet.
    pub begins: Option<Begins>,
    /// The id from the other store when it couldn't be used here. Not the message's first id on the page.
    pub intake_id: Option<MessageId>,
    /// A command of the person that isn't stored yet.
    pub command: Option<Open>,
    /// The person waits to hear whether the computer has let go of the message.
    pub wished: Option<Wished>,
    /// What the page has seen last.
    pub shown: Option<Message>,
    /// Its files, when its words go: whether the computer may have given them to the message.
    pub leaves_files: Option<bool>,
}

/// How much a change has to be stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Dirt {
    None,
    /// Nobody would miss it. It joins the next write.
    Lazy,
    Now,
}

/// The first record of a message is on its way to the storage.
#[derive(Debug)]
pub(crate) struct Begins {
    pub from: BeginFrom,
    /// How often Send has come meanwhile.
    pub times: usize,
    /// The ids on TakeIn commands waiting for the first write.
    pub take_ins: Vec<MessageId>,
}

#[derive(Debug)]
pub(crate) enum BeginFrom {
    Draft,
    Replaces(MessageId),
    Outside,
}

impl Begins {
    pub fn replaces(&self) -> Option<&MessageId> {
        match &self.from {
            BeginFrom::Replaces(old) => Some(old),
            _ => None,
        }
    }
}

/// A command that has changed a message, but not yet its record.
#[derive(Debug)]
pub(crate) struct Open {
    /// `None` when the outbox itself gives the message a new id, so nobody waits for an answer.
    pub command: Option<Command>,
    pub times: usize,
    pub write: Option<WriteId>,
    /// The id that the message has when it's done.
    pub new_id: MessageId,
    /// The message as it was. It's also what the page shows until the command is stored, and what is true again when
    /// that fails.
    pub undo: Box<Live>,
}

#[derive(Clone, Debug)]
pub(crate) enum Stand {
    Live(Box<Live>),
    /// Only the id is left.
    Gone {
        until: Ending,
        guarded: bool,
    },
    /// Nothing is left but the record.
    Over,
}

/// A message with its words.
#[derive(Clone, Debug)]
pub(crate) struct Live {
    pub to: To,
    pub line: Line,
    pub text: Arc<str>,
    pub files: Files,
    pub written: Millis,
    /// Its place in the order of all messages.
    pub place: u64,
    /// The computer that the person had in mind. It only counts when the app has to agree to another one.
    pub home: Option<ComputerId>,
    /// See [`Message::first_id`]. `None` while it has that one.
    pub first_id: Option<MessageId>,
    /// An owner may have done other work beside the first try, even if the message was later refused.
    pub has_tried: bool,
    pub step: Step,

    // From here on nothing is kept.
    /// A steady-clock anchor, restored from the last durable age and the wall clock.
    pub age_anchor: Option<(Millis, Millis)>,
    /// The send was ready on arrival, apart from the write every send requires.
    pub immediate: bool,
    /// The age in the write that has to land before this attempt can leave.
    pub prepared_age: Option<Millis>,
    pub trying: Trying,
    /// With a session, the next try isn't before this.
    pub again_at: Option<Millis>,
    /// So many tries in a row surely didn't run or got lost, since the last session or address.
    pub vain: u32,
    /// How the last try went wrong, unless it was refused.
    pub last: Option<Last>,
    /// Its Fonso moves, as far as anybody has said since the app has started.
    pub is_moving: bool,
    /// What it waited for when it was last looked at. It stays while the app tries by itself.
    pub waits: Option<Waits>,
    /// From this moment on the page says that it waits.
    pub mark: Option<Millis>,
    /// "Try now" would do something.
    pub can_try: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Step {
    Waiting(Waiting),
    Taken(Taken),
    Stopped(Stopped),
    Retrying(Box<Retry>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Waiting {
    /// If it can't leave until then, it stops.
    pub until: Ending,
    /// It may have left through this door. As long as that is so, no other one may see it.
    pub left: Option<Left>,
    pub refused: Option<Refused>,
    pub moving: Option<Moving>,
    pub since: Option<Millis>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Left {
    pub door: Door,
    /// Until then the computer surely recognizes a repeat.
    pub until: Ending,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Moving {
    /// The door that has refused it, if it's still known.
    pub door: Option<Door>,
    /// Nothing counts down while a computer's list says that it's moving. A record with a deadline keeps that deadline.
    pub until: Option<Ending>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Taken {
    pub door: Door,
    /// When it was taken, by this device's clock. It changes when somebody sets that.
    pub at: Millis,
    pub until: Ending,
    /// The id that a post has in its room.
    pub event: Option<String>,
    /// A post was in a whole list of waiting ones. When it isn't in a later one before this moment, it has arrived.
    /// After it, the list may also have dropped it because it never did.
    pub listed: Option<Ending>,
    #[serde(skip)]
    pub awaits: Option<Awaits>,
    /// The chat's list says that it still waits for its turn.
    #[serde(skip)]
    pub is_in_line: bool,
    /// The person wants to have it back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wish: Option<Wish>,
    /// Another device has sent it, and its chat lists it as refused. It's here only for the wish, see
    /// [`Event::TakeOver`](crate::Event::TakeOver).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_anothers: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Stopped {
    pub why: Why,
    pub code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub causes: Option<Causes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_reset_at_ms: Option<Millis>,
    pub again: Again,
    pub since: Millis,
    /// The computer has said it about this very message, so an older list can't say otherwise.
    pub is_final: bool,
    /// The door behind which something is known about it: it was taken there, may have arrived there, or was ended there for
    /// good. `None` for one that surely never left. Only this chat can say what has become of it since: a Fonso can live
    /// elsewhere by now, and nobody knows there what the old computer was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Door>,
    /// The door behind which somebody has refused it. Unlike `left` it says nothing about where the message may be, only whose
    /// program or model is missing. Records from before this was kept don't have it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused_by: Option<Door>,
    /// The person has asked for the words while the computer had the message. So when its entry is withdrawn, that may be the
    /// answer to them, and the words stay here. Otherwise it's somebody else who has deleted it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_wanted_back: bool,
    /// The retry lost its claim; a stale list must not discard this local copy or offer another retry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retry_lost: bool,
    /// Older records could offer a retry for an unchecked message or a failed account
    /// selection without knowing whether the failure preceded the turn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub refused_before_turn: bool,
    /// Proof from the list at `left`, not from a receipt or a previous store's retry offer.
    #[serde(default, skip_serializing_if = "ListedRetry::is_unproved")]
    pub listed_retry: ListedRetry,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ListedRetry {
    #[default]
    Unproved,
    Proved,
    // The chat no longer confirms this refusal. Replaying the old list cannot restore the proof.
    Revoked,
}

impl ListedRetry {
    fn is_unproved(&self) -> bool {
        *self == Self::Unproved
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Again {
    No,
    SameId,
    /// The message stopped because the Fonso was out of reach. It needs a paired address before it can go again.
    AtPairedPlace,
    NewId {
        not_before: Option<Ending>,
    },
}

/// How far a try is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Trying {
    Rest,
    /// "It may have left" is on its way to the storage. The request goes when it's there.
    Writing(Option<WriteId>),
    Asked {
        number: RequestId,
        until: Millis,
        /// No earlier try was in doubt. So when this one surely didn't run, the message surely hasn't left.
        is_first: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Last {
    NoConnection,
    /// With what the computer has said for it.
    NotReady(Option<Causes>),
    Restoring,
    Lost,
    Moving,
}

/// What a message waits for, and what its computer has said for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Waits {
    pub what: WaitsFor,
    pub causes: Option<Causes>,
}

impl From<WaitsFor> for Waits {
    fn from(what: WaitsFor) -> Self {
        Self { what, causes: None }
    }
}

/// The pause after so many tries in a row that led to nothing.
pub(crate) fn pause_after(vain: u32) -> Millis {
    if vain <= QUICK_TRIES {
        NEXT_TRY
    } else {
        LATER_TRY
    }
}

impl Open {
    /// The command, once for each time that it came. Each of them gets an answer.
    pub fn answers(&self) -> impl Iterator<Item = Command> + use<> {
        std::iter::repeat_n(self.command, self.times).flatten()
    }
}

impl Held {
    pub fn new(stand: Stand) -> Self {
        Self {
            stand,
            dirt: Dirt::None,
            writing: None,
            begins: None,
            intake_id: None,
            command: None,
            wished: None,
            shown: None,
            leaves_files: None,
        }
    }

    /// The message whose files may be on their way, also while a command about it is being stored.
    pub fn with_files(&mut self) -> Option<&mut Live> {
        let live = match (&mut self.command, &mut self.stand) {
            (Some(open), _) => &mut open.undo,
            (None, Stand::Live(live)) => live,
            _ => return None,
        };
        (!live.files.is_empty()).then_some(live)
    }

    pub fn has_to_write(&mut self, dirt: Dirt) {
        self.dirt = self.dirt.max(dirt);
    }

    pub fn is_taking_in(&self) -> bool {
        self.begins
            .as_ref()
            .is_some_and(|begins| matches!(begins.from, BeginFrom::Outside))
    }

    /// The message, if it has words and no command waits to be stored.
    pub fn free(&mut self) -> Option<&mut Live> {
        if self.is_taking_in() {
            return None;
        }
        match &mut self.stand {
            Stand::Live(live) if self.command.is_none() => Some(live),
            _ => None,
        }
    }

    /// The message as the person knows it: with an open command, as it was before.
    pub fn seen(&self) -> Option<&Live> {
        match (&self.command, &self.stand) {
            (Some(open), _) => Some(&open.undo),
            (None, Stand::Live(live)) => Some(live),
            _ => None,
        }
    }

    /// Whether the person has just sent it again under its old id. Then it's in line already, and leaves with the same
    /// write.
    fn goes_again(&self) -> bool {
        let command = self.command.as_ref().and_then(|open| open.command);
        command == Some(Command::SendAgain) && matches!(self.stand, Stand::Live(_))
    }

    /// The message as it stands in line. One that is just being deleted keeps its place until that is stored.
    pub fn in_line(&self) -> Option<&Live> {
        match &self.stand {
            Stand::Live(live) if self.goes_again() => Some(live),
            _ => self.seen(),
        }
    }

    /// The message, if it may leave.
    pub fn leaving(&mut self) -> Option<&mut Live> {
        if !self.goes_again() {
            return self.free();
        }
        match &mut self.stand {
            Stand::Live(live) => Some(live),
            _ => None,
        }
    }

    /// The words aren't needed any more.
    pub fn lose_words(&mut self, dirt: Dirt, now: Now) {
        let guarded = self.seen().is_some_and(
            |live| matches!(&live.step, Step::Stopped(stopped) if stopped.requires_guarded_retry()),
        );
        self.frees_files(true);
        self.stand = Stand::Gone {
            until: Ending::after(BARE_ID, now),
            guarded,
        };
        self.has_to_write(dirt);
    }

    /// It's gone, and its chat still lists it as undelivered. See [`LISTED_ID`].
    pub fn stays_listed(&mut self, now: Now) {
        if let Stand::Gone { until, .. } = &mut self.stand {
            *until = Ending::after(LISTED_ID, now);
        }
    }

    /// Notes that the files have to be let go as soon as the end of the message is stored.
    pub fn frees_files(&mut self, may_be_used: bool) {
        if self.with_files().is_some() {
            self.leaves_files = Some(may_be_used);
        }
    }
}

impl Stand {
    /// Brings all times to the clocks of a new run. Says whether the clock was set back since.
    pub fn restore(&mut self, now: Now) -> bool {
        let mut has_lost_count = false;
        if let Self::Live(live) = self {
            has_lost_count = live.loses_count(now);
            for since in live.moments() {
                *since = (*since).min(now.real);
            }
            if let Some(strict) = live.strict_ending() {
                strict.is_strict = true;
            }
        }
        // All of them, not only up to the first that is wrong.
        let restore = |was_set_back, ending: &mut Ending| ending.restore(now) || was_set_back;
        self.endings().into_iter().fold(has_lost_count, restore)
    }

    /// Somebody has set the clock by this much.
    pub fn shift(&mut self, by: Millis) {
        match self {
            Self::Live(live) => live.shift(by),
            Self::Gone { until, .. } => until.shift(by),
            Self::Over => {}
        }
    }

    fn endings(&mut self) -> Vec<&mut Ending> {
        match self {
            Self::Live(live) => live.endings(),
            Self::Gone { until, .. } => vec![until],
            Self::Over => Vec::new(),
        }
    }
}

impl Live {
    pub fn new(to: To, text: Arc<str>, written: Millis, place: u64) -> Self {
        Self {
            line: to.line(),
            to,
            text,
            files: Files::default(),
            written,
            place,
            home: None,
            first_id: None,
            has_tried: false,
            age_anchor: None,
            immediate: false,
            prepared_age: None,
            step: Step::Waiting(Waiting {
                until: Ending::default(),
                left: None,
                refused: None,
                moving: None,
                since: None,
            }),
            trying: Trying::Rest,
            again_at: None,
            vain: 0,
            last: None,
            is_moving: false,
            waits: None,
            mark: None,
            can_try: false,
        }
    }

    pub fn age(&self, now: Now) -> Millis {
        self.age_anchor.map_or_else(
            || now.real.saturating_sub(self.written).max(0),
            |(at, age)| age.saturating_add(now.steady.saturating_sub(at).max(0)),
        )
    }

    pub fn anchor_age(&mut self, now: Now, age: Millis) {
        self.age_anchor = Some((now.steady, age.max(0)));
    }

    /// The moments that have passed and that a page shows.
    fn moments(&mut self) -> impl Iterator<Item = &mut Millis> {
        match &mut self.step {
            Step::Waiting(waiting) => waiting.since.as_mut(),
            Step::Stopped(stopped) => Some(&mut stopped.since),
            Step::Retrying(retry) => Some(&mut retry.original.since),
            Step::Taken(_) => None,
        }
        .into_iter()
    }

    /// The ending that must not come too late, unlike all others. After the first one, the computer may have forgotten the
    /// id, and a repeat would arrive twice. After the second one, a post that has left the room's list may have been refused
    /// long ago, and its words would go as if it had arrived. After the third one, the computer may have forgotten that it
    /// has given a message back.
    fn strict_ending(&mut self) -> Option<&mut Ending> {
        match &mut self.step {
            Step::Waiting(waiting) => waiting.left.as_mut().map(|left| &mut left.until),
            Step::Taken(taken) => {
                let wish = taken.wish.as_mut().filter(|wish| !wish.is_over);
                (taken.listed.as_mut()).or(wish.map(|wish| &mut wish.until))
            }
            Step::Stopped(_) | Step::Retrying(_) => None,
        }
    }

    /// Whether the clock was set back since the last run, so that nobody knows how much is left until the strict ending.
    /// Then nothing is done any more that is only safe before it.
    fn loses_count(&mut self, now: Now) -> bool {
        let strict = self.strict_ending();
        if !strict.is_some_and(|strict| strict.began_in_the_future(now)) {
            return false;
        }
        match &mut self.step {
            Step::Waiting(_) => self.stops_because(Why::MayHaveArrived, None, now),
            Step::Taken(taken) => {
                taken.listed = None;
                taken.wish_is_over();
            }
            Step::Stopped(_) | Step::Retrying(_) => {}
        }
        true
    }

    fn endings(&mut self) -> Vec<&mut Ending> {
        match &mut self.step {
            Step::Waiting(waiting) => {
                let mut endings = vec![&mut waiting.until];
                endings.extend(waiting.left.as_mut().map(|left| &mut left.until));
                endings.extend(
                    waiting
                        .moving
                        .as_mut()
                        .and_then(|moving| moving.until.as_mut()),
                );
                endings.extend(waiting.refused.iter_mut().flat_map(Refused::endings));
                endings
            }
            Step::Taken(taken) => {
                let mut endings = vec![&mut taken.until];
                endings.extend(&mut taken.listed);
                endings.extend(taken.wish.as_mut().map(|wish| &mut wish.until));
                endings
            }
            Step::Stopped(stopped) => stopped.endings(),
            Step::Retrying(retry) => {
                let mut endings = retry.original.endings();
                endings.push(&mut retry.until);
                endings
            }
        }
    }

    /// Somebody has set the clock by this much.
    pub fn shift(&mut self, by: Millis) {
        for since in self.moments() {
            *since = since.saturating_add(by);
        }
        if let Step::Taken(taken) = &mut self.step {
            taken.at = taken.at.saturating_add(by);
        }
        for ending in self.endings() {
            ending.shift(by);
        }
    }

    /// It stands in line as if nothing had happened yet.
    pub fn waits_anew(&mut self, place: u64, now: Now) {
        let mut anew = Self::new(self.to.clone(), self.text.clone(), self.written, place);
        if let Step::Waiting(waiting) = &mut anew.step {
            waiting.until = Ending::after(UNSENT, now);
        }
        anew.files = std::mem::take(&mut self.files);
        anew.files.go_again();
        // On the page it stays where it is.
        anew.first_id = self.first_id.take();
        *self = anew;
    }

    /// Only its id is left from now on.
    pub fn is_gone(&self, now: Now) -> Stand {
        let is_listed = match &self.step {
            Step::Stopped(stopped) => {
                matches!(stopped.left, Some(Door::Chat(_))) && stopped.why != Why::TakenBack
            }
            Step::Waiting(waiting) => {
                (waiting.left.as_ref()).is_some_and(|left| matches!(left.door, Door::Chat(_)))
            }
            Step::Taken(_) | Step::Retrying(_) => false,
        };
        let guarded = match &self.step {
            // Explicit Edit and Delete still authorize cleanup. Losing a retry claim never does.
            Step::Stopped(stopped) => {
                stopped.retry_lost || stopped.listed_retry == ListedRetry::Revoked
            }
            Step::Retrying(_) => true,
            _ => false,
        };
        let stays = if is_listed { LISTED_ID } else { BARE_ID };
        Stand::Gone {
            until: Ending::after(stays, now),
            guarded,
        }
    }

    pub fn waiting(&self) -> Option<&Waiting> {
        match &self.step {
            Step::Waiting(waiting) => Some(waiting),
            _ => None,
        }
    }

    pub fn waiting_mut(&mut self) -> Option<&mut Waiting> {
        match &mut self.step {
            Step::Waiting(waiting) => Some(waiting),
            _ => None,
        }
    }

    pub fn rests(&self) -> bool {
        self.trying == Trying::Rest
    }

    /// Whether an earlier try may have arrived. The one that is under way doesn't count: it will still be answered.
    pub fn is_in_doubt(&self) -> bool {
        let is_the_first = match self.trying {
            Trying::Rest => false,
            Trying::Writing(_) => true,
            Trying::Asked { is_first, .. } => is_first,
        };
        let has_left = self.waiting().is_some_and(|waiting| waiting.left.is_some());
        has_left && !is_the_first
    }

    /// Whether it has left, and no answer has said what became of it.
    pub fn has_left_unanswered(&self) -> bool {
        match &self.step {
            Step::Waiting(waiting) => {
                // Until "it may have left" is on the storage, the request hasn't gone.
                waiting.left.is_some() && !matches!(self.trying, Trying::Writing(_))
            }
            Step::Taken(_) => false,
            Step::Stopped(stopped) => stopped.why == Why::MayHaveArrived,
            Step::Retrying(retry) => retry.ambiguous || !self.rests(),
        }
    }

    /// The last try led to nothing, so there's a pause before the next one.
    pub fn pauses(&mut self, turn: &Turn) {
        self.vain = self.vain.saturating_add(1);
        self.again_at = Some(turn.after(pause_after(self.vain)));
    }

    /// Something has changed, so the next try begins at once, and quickly again if it leads to nothing.
    pub fn tries_afresh(&mut self) {
        self.vain = 0;
        self.again_at = None;
    }

    /// It waits for this now. The page says so after six seconds.
    pub fn waits_for(&mut self, what: Waits, turn: &Turn) {
        self.waits = Some(what);
        if self.mark.is_none() {
            self.mark = Some(turn.after(QUIET));
        }
        let now = turn.now.real;
        if let Some(waiting) = self.waiting_mut() {
            waiting.since.get_or_insert(now);
        }
    }

    pub fn take(&mut self, taken: Taken) {
        self.step = Step::Taken(taken);
        self.trying = Trying::Rest;
    }

    pub fn stops(&mut self, stop: Stop, now: Now) {
        let again = match stop.again {
            answer::Again::No => Again::No,
            answer::Again::SameId => Again::SameId,
            answer::Again::NewId { pause } => {
                let left = |pause: answer::Pause| {
                    let left = pause.until.saturating_sub(now.real).min(pause.length);
                    (left > 0).then(|| Ending::after(left, now))
                };
                Again::NewId {
                    not_before: pause.and_then(left),
                }
            }
        };
        let left = match &self.step {
            Step::Waiting(waiting) => waiting.left.as_ref().map(|left| left.door.clone()),
            Step::Taken(taken) => Some(taken.door.clone()),
            Step::Stopped(stopped) => stopped.left.clone(),
            Step::Retrying(retry) => retry.original.left.clone(),
        };
        let is_wanted_back = match &self.step {
            Step::Waiting(_) => false,
            Step::Taken(taken) => (taken.wish.as_ref()).is_some_and(Wish::is_for_the_words),
            Step::Stopped(stopped) => stopped.is_wanted_back,
            Step::Retrying(retry) => retry.original.is_wanted_back,
        };
        self.step = Step::Stopped(Stopped {
            listed_retry: ListedRetry::Unproved,
            refused_before_turn: match &stop.why {
                Why::NotChecked => again == Again::SameId && !stop.is_final,
                Why::Refused {
                    by: crate::ForNow::NoAccountNow,
                    ..
                } => stop.is_final && matches!(again, Again::NewId { .. }),
                _ => false,
            },
            left,
            refused_by: None,
            is_wanted_back,
            why: stop.why,
            code: stop.code,
            causes: stop.causes,
            account_reset_at_ms: stop.account_reset_at_ms,
            again,
            since: now.real,
            is_final: stop.is_final,
            retry_lost: false,
        });
        self.trying = Trying::Rest;
    }

    /// Stops it for a reason of this crate's own.
    pub fn stops_because(&mut self, why: Why, code: Option<String>, now: Now) {
        let again = match why {
            Why::MayHaveArrived | Why::Archived => answer::Again::No,
            _ => answer::Again::SameId,
        };
        self.stops(
            Stop {
                why,
                code,
                causes: None,
                account_reset_at_ms: None,
                again,
                is_final: false,
            },
            now,
        );
    }
}

impl Stopped {
    /// The chat may still have the original. This includes old records that stored only a new-id retry offer.
    pub fn requires_guarded_retry(&self) -> bool {
        matches!(self.left, Some(Door::Chat(_)))
            && (self.is_final || matches!(self.again, Again::NewId { .. }))
            && self.why != Why::TakenBack
    }

    fn endings(&mut self) -> Vec<&mut Ending> {
        match &mut self.again {
            Again::NewId { not_before } => not_before.iter_mut().collect(),
            Again::No | Again::SameId | Again::AtPairedPlace => Vec::new(),
        }
    }
}

impl Taken {
    pub fn new(door: Door, event: Option<String>, now: Now) -> Self {
        Self {
            door,
            at: now.real,
            until: Ending::after(TAKEN, now),
            event,
            listed: None,
            awaits: None,
            is_in_line: false,
            wish: None,
            is_anothers: false,
        }
    }
}
