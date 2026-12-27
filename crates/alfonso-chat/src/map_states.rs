//! What a context map reads of a session: the state of every live message,
//! with what each of its parts costs.
//!
//! A message is live from the one after the newest compartment's summary to
//! the newest. The map reads the messages its transcript holds, newest
//! first, a read of at most [`PER_READ`] at a time, and stops at the first
//! summarized one. When every held message is live and the chat goes on above
//! them, the map has older ones read ([`MapStates::needs_older`]) and goes on.
//! When Magic Context's watch says the session changed, the map reads every
//! live message again, but starts no new round sooner than [`ROUND_GAP`]
//! after the last began, so a busy session doesn't keep Magic Context reading.
//!
//! A chat on screen reads its session the same way ([`MapStates::show`]), so
//! the marks Magic Context puts on its messages (a stamped or dropped tool
//! result, dropped reasoning) show all the way up its live history, not only
//! on the newest messages the chat's own overlay reads. A chat never has its
//! transcript read further back for this: it reads only what the chat holds.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::context::{MessageState, SessionRef, State, States};
use crate::list::messages::Messages;
use crate::list::shown::Edge;

/// The most message ids one `context.states` read may name.
pub const PER_READ: usize = 100;

/// The least time between the starts of two rounds of reads of one session.
pub const ROUND_GAP: Duration = Duration::from_secs(10);

/// The stored messages of a session that a reader of their states has.
#[derive(Clone, Copy)]
pub struct Holds<'a> {
    /// Their names, the oldest first.
    pub names: &'a [String],
    pub revision: Revision,
    /// The chat goes on above the first of them.
    pub older: bool,
}

/// Tells one state of the messages from another. The ways in which chats are
/// held count for themselves, so the same number means nothing between them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Revision {
    #[default]
    None,
    /// Of the chat's list told as messages.
    List(u64),
    /// Of the messages that a chat's rows show.
    Rows(u64),
}

impl<'a> From<&'a Messages> for Holds<'a> {
    /// Only what is stored. Magic Context knows no others, and one it doesn't
    /// know would be asked about without end.
    fn from(messages: &'a Messages) -> Self {
        Self {
            names: messages.stored(),
            revision: Revision::List(messages.version()),
            older: messages.above() == Edge::More,
        }
    }
}

/// What the maps on screen read, by session.
#[derive(Default)]
pub struct MapStates {
    by: HashMap<SessionRef, MapRead>,
}

/// One session's map reads.
#[derive(Default)]
pub struct MapRead {
    /// How many maps on screen show the session.
    holders: usize,
    /// A chat on screen shows the session ([`MapStates::show`]).
    shown: bool,
    /// Each message read, with the round it was read in.
    states: HashMap<String, (u64, MessageState)>,
    /// The round under way, or last finished. A message read in an earlier
    /// round is read again in this one.
    round: u64,
    started: Option<Instant>,
    /// A read is under way.
    reading: bool,
    /// The watch said the session changed since the round began.
    stale: bool,
    /// This round met a summarized message, so no older one is live.
    met_summary: bool,
    /// Some round met one. A summarized message is never live again, so what
    /// was read reaches the first live message while a later round is still
    /// on its way there.
    reached: bool,
    /// Why the last read failed, until one succeeds.
    pub failed: Option<String>,
    /// A timer will look again once the round's gap has passed.
    waiting: bool,
    cursor: Cursor,
    #[cfg(test)]
    id_checks: usize,
}

#[derive(Default)]
struct Cursor {
    revision: Revision,
    round: u64,
    /// Everything after this prefix has been read in this round.
    left: usize,
    /// The prefix is empty or ends in an unread message.
    checked: bool,
}

/// A read of some of a session's messages, as [`MapStates::request`] built
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct MapRequest {
    session: SessionRef,
    /// Oldest first, as the transcript holds them.
    ids: Vec<String>,
    /// It starts a new round.
    new_round: bool,
}

/// What a map of a session has read: each live message's state, and whether
/// the reads reached the first live message.
pub struct Read<'a> {
    pub states: HashMap<&'a str, &'a MessageState>,
    pub complete: bool,
    pub failed: Option<&'a str>,
}

impl MapStates {
    pub fn of(&self, session: &SessionRef) -> Option<&MapRead> {
        self.by.get(session)
    }

    /// Counts one more map showing `session`, which starts its reads.
    pub fn acquire(&mut self, session: &SessionRef) {
        let read = self.by.entry(session.clone()).or_default();
        read.holders += 1;
    }

    /// Counts one map less; with none left and no chat showing the session,
    /// what was read is let go.
    pub fn release(&mut self, session: &SessionRef) {
        if let Some(read) = self.by.get_mut(session) {
            read.holders = read.holders.saturating_sub(1);
            if read.holders == 0 && !read.shown {
                self.by.remove(session);
            }
        }
    }

    /// Drops the message states and marks the session unasked when it will be
    /// read from another computer. Open maps and chats keep their holds, so
    /// they can read again without closing and reopening.
    pub fn forget(&mut self, session: &SessionRef) {
        if let Some(read) = self.by.get_mut(session) {
            *read = MapRead {
                holders: read.holders,
                shown: read.shown,
                ..MapRead::default()
            };
        }
    }

    /// Whether a map shows `session`: only a map has the transcript read its
    /// older pages ([`Self::needs_older`]).
    pub fn held(&self, session: &SessionRef) -> bool {
        self.by.get(session).is_some_and(|read| read.holders > 0)
    }

    /// Whether `session`'s messages are read: a map or a chat shows it.
    pub fn reads(&self, session: &SessionRef) -> bool {
        self.by.contains_key(session)
    }

    /// Whether the chats on screen are other than `sessions`, so
    /// [`Self::show`] would change anything. Changes nothing.
    pub fn shows_other_than(&self, sessions: &[SessionRef]) -> bool {
        sessions
            .iter()
            .any(|session| self.by.get(session).is_none_or(|read| !read.shown))
            || self
                .by
                .iter()
                .any(|(session, read)| read.shown && !sessions.contains(session))
    }

    /// Records `sessions` as the sessions of the chats on screen, so their
    /// messages are read; a session no chat or map shows any more is let go.
    pub fn show(&mut self, sessions: &[SessionRef]) {
        for session in sessions {
            self.by.entry(session.clone()).or_default().shown = true;
        }
        self.by.retain(|session, read| {
            read.shown = sessions.contains(session);
            read.shown || read.holders > 0
        });
    }

    /// What Magic Context last said of message `id` of `session`.
    pub fn state(&self, session: &SessionRef, id: &str) -> Option<&MessageState> {
        self.by.get(session)?.states.get(id).map(|(_, state)| state)
    }

    /// Marks `session`'s messages to be read again, as when the watch says
    /// it changed.
    pub fn read_again(&mut self, session: &SessionRef) {
        if let Some(read) = self.by.get_mut(session) {
            read.stale = true;
        }
    }

    /// A new reader shows `session` after none did: its next read begins a
    /// round at once, however lately the last one began, and a read or a
    /// timer the last reader left counts for nothing. What was read stays to
    /// be shown until the round reads it again.
    pub fn start_over(&mut self, session: &SessionRef) {
        if let Some(read) = self.by.get_mut(session) {
            read.started = None;
            read.reading = false;
            read.waiting = false;
            read.stale = false;
            read.failed = None;
        }
    }

    /// How long until `session`'s next round may start, when the watch said
    /// it changed and the last round began less than [`ROUND_GAP`] ago, and
    /// no timer is set for it yet ([`begin_wait`](Self::begin_wait)). Changes
    /// nothing.
    pub fn wait(&self, session: &SessionRef, now: Instant) -> Option<Duration> {
        let read = self.by.get(session)?;
        if !read.stale || read.reading || read.waiting {
            return None;
        }
        let since = now.duration_since(read.started?);
        ROUND_GAP.checked_sub(since).filter(|left| !left.is_zero())
    }

    /// The next read of `session`'s messages: the newest [`PER_READ`] not read in
    /// this round, down to the summarized message the round met. None while
    /// a read is under way, before the round's gap has passed, and when
    /// nothing is left to read. Remembers the scanned range but sends nothing.
    pub fn request<'a>(
        &mut self,
        session: &SessionRef,
        held: impl Into<Holds<'a>>,
        now: Instant,
    ) -> Option<MapRequest> {
        let held = held.into();
        if self.wait(session, now).is_some() {
            return None;
        }
        let read = self.by.get_mut(session)?;
        if read.reading || read.waiting {
            return None;
        }
        let new_round = read.stale || read.started.is_none();
        let round = if new_round {
            read.round + 1
        } else {
            read.round
        };
        // This round met a summarized message: no older message is live.
        if !new_round && read.met_summary {
            return None;
        }
        let left = read.unread_prefix(&held, round);
        let newest = held.names.get(left.checked_sub(1)?)?;
        let mut ids = Vec::with_capacity(left.min(PER_READ));
        ids.push(newest.to_owned());
        let earlier = held.names.iter().take(left - 1).rev();
        ids.extend(
            earlier
                .filter(|name| !read.read_in_round(name, round))
                .take(PER_READ - 1)
                .cloned(),
        );
        ids.reverse();
        Some(MapRequest {
            session: session.clone(),
            ids,
            new_round,
        })
    }

    /// Records that a timer will look again when `session`'s gap has passed.
    pub fn begin_wait(&mut self, session: &SessionRef) {
        if let Some(read) = self.by.get_mut(session) {
            read.waiting = true;
        }
    }

    /// The timer set by [`begin_wait`](Self::begin_wait) has run.
    pub fn end_wait(&mut self, session: &SessionRef) {
        if let Some(read) = self.by.get_mut(session) {
            read.waiting = false;
        }
    }

    /// Records `request` as sent, at `now`.
    pub fn begin(&mut self, request: &MapRequest, now: Instant) {
        let Some(read) = self.by.get_mut(&request.session) else {
            return;
        };
        read.reading = true;
        if request.new_round {
            read.round += 1;
            read.started = Some(now);
            read.stale = false;
            read.met_summary = false;
        }
    }

    /// Applies the answer to `request`. A failure is kept to show; the next
    /// round reads again.
    pub fn apply(&mut self, request: &MapRequest, result: Result<States, String>) {
        let Some(read) = self.by.get_mut(&request.session) else {
            return;
        };
        read.reading = false;
        // Only returned states count as read. Resume at the last unread
        // message, not past the end of the batch that was sent.
        read.cursor.checked = false;
        match result {
            Ok(States::Ready { messages, .. }) => {
                read.failed = None;
                for state in messages {
                    if state.state == State::Summarized {
                        read.met_summary = true;
                        read.reached = true;
                    }
                    read.states
                        .insert(state.message_id.clone(), (read.round, state));
                }
            }
            // The read named no version, so Magic Context sends every row.
            Ok(States::Unchanged { .. }) => read.failed = None,
            Err(reason) => {
                read.failed = Some(reason);
                // Read again in the next round, after its gap.
                read.stale = true;
            }
        }
    }

    /// Whether `session`'s map needs older messages: the state of every one
    /// held was read this round, none was summarized, and the chat goes on
    /// above them.
    pub fn needs_older<'a>(&mut self, session: &SessionRef, held: impl Into<Holds<'a>>) -> bool {
        let held = held.into();
        let Some(read) = self.by.get_mut(session) else {
            return false;
        };
        held.older
            && !read.reading
            && !read.met_summary
            && read.failed.is_none()
            && !held.names.is_empty()
            && read.unread_prefix(&held, read.round) == 0
    }

    /// What has been read of `session` for the messages `held`, and whether
    /// it is the whole of the live conversation: a round met a summarized
    /// message, or the transcript holds the session's first message (no
    /// `older`) and every held one was read.
    pub fn read<'a>(
        &'a self,
        session: &SessionRef,
        held: &'a [String],
        older: bool,
    ) -> Option<Read<'a>> {
        Some(self.of(session)?.read(held, older))
    }
}

impl MapRead {
    fn unread_prefix(&mut self, held: &Holds, round: u64) -> usize {
        let revision = held.revision;
        if (self.cursor.revision, self.cursor.round) != (revision, round) {
            self.cursor = Cursor {
                revision,
                round,
                left: held.names.len(),
                checked: false,
            };
        }
        if !self.cursor.checked {
            while let Some(i) = self.cursor.left.checked_sub(1) {
                let name = held.names.get(i);
                if !name.is_some_and(|name| self.read_in_round(name, round)) {
                    break;
                }
                self.cursor.left = i;
            }
            self.cursor.checked = true;
        }
        self.cursor.left
    }

    fn read_in_round(&mut self, id: &str, round: u64) -> bool {
        #[cfg(test)]
        {
            self.id_checks += 1;
        }
        self.states.get(id).is_some_and(|(at, _)| *at == round)
    }

    pub fn read<'a>(&'a self, held: &'a [String], older: bool) -> Read<'a> {
        let states: HashMap<&str, &MessageState> = held
            .iter()
            .filter_map(|id| self.states.get(id).map(|(_, state)| (id.as_str(), state)))
            .collect();
        let complete = self.reached || (!older && states.len() == held.len());
        Read {
            states,
            complete,
            failed: self.failed.as_deref(),
        }
    }
}

impl MapRequest {
    /// Whether `answer` gives the state of any message the read asked for.
    /// Each was unread in its round, so an answer with none of them would be
    /// asked for again, the same, for as long as nothing changes.
    pub fn advanced_by(&self, answer: &Result<States, String>) -> bool {
        matches!(answer, Ok(States::Ready { messages, .. })
            if messages.iter().any(|state| self.ids.contains(&state.message_id)))
    }

    /// The params of a `context.states` read that asks it.
    pub fn params(&self) -> serde_json::Value {
        serde_json::json!({ "session": self.session, "message_ids": self.ids })
    }
}

#[cfg(test)]
#[path = "../tests/unit/map_states/tests.rs"]
mod tests;
