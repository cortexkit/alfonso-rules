//! The person deletes a message that waits at its computer and that another device has sent. The outbox has no words of it, and it needs
//! none: there is nothing to bring back.

use std::collections::BTreeMap;

use serde_json::json;

use crate::answer::TookBack;
use crate::events::{Millis, Outcome};
use crate::limits::{MOST_IDS, SECOND, TAKE_BACK};
use crate::lists::Shows;
use crate::names::{Address, MessageId};

/// The next call comes so long after one that has settled nothing.
const SOON: Millis = 5 * SECOND;

/// After so many of them, which is about a minute, it comes after [`LATER`].
const QUICK: u32 = 12;

const LATER: Millis = 30 * SECOND;

/// Why a message that the person has deleted is still there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stays {
    /// The Fonso has it already.
    HasArrived,
    /// It didn't work, and the message goes on waiting.
    StillWaits,
    /// The same, and no message can be taken back in this chat now.
    CannotBe,
}

/// A message that the person has deleted.
#[derive(Clone, Debug)]
struct Wanted {
    /// Why it's still there, when it has come to nothing.
    stays: Option<Stays>,
    /// No call can have run before this moment, and then the person hears that it didn't work. `None` as soon as one may have run.
    sure_until: Option<Millis>,
    again_at: Option<Millis>,
    vain: u32,
}

impl Wanted {
    fn pauses(&mut self, now: Millis) {
        self.vain = self.vain.saturating_add(1);
        let pause = if self.vain <= QUICK { SOON } else { LATER };
        self.again_at = Some(now.saturating_add(pause));
    }
}

/// The messages of other devices that the person takes back in **one chat**.
///
/// **A row stays until its message is surely gone.** The Fonso can take it at any moment, and nobody may read that it was deleted when it
/// wasn't. The computer's answer means what it means for the outbox ([`TookBack`]), and the list of the chat can settle it first. While
/// nobody can say what has become of a message, the same call goes again.
///
/// Nothing of this is kept: when the app ends, the message waits as before, or its entry is withdrawn.
///
/// The app offers "Delete" at such a message while the chat says `sender.takeBack: true`, its computer is there and
/// [`is_refused`](Self::is_refused) says no. Then:
///
/// - [`takes_back`](Self::takes_back) with the person's tap,
/// - [`list_shows`](Self::list_shows) after every change of the list,
/// - [`asks`](Self::asks) after each of these, whenever the computer is there: it gives the next call, one at a time,
/// - [`has_ended`](Self::has_ended) for how that call ended, and [`is_new_session`](Self::is_new_session) when the connection to the
///   computer was lost or is a new one,
/// - [`tick`](Self::tick) at [`wake_at`](Self::wake_at).
///
/// Times are those of the steady clock, as [`Now::steady`](crate::Now::steady).
#[derive(Clone, Debug, Default)]
pub struct Others {
    wanted: BTreeMap<MessageId, Wanted>,
    /// What the call that is under way asks for.
    asked: Vec<MessageId>,
    is_refused: bool,
}

/// The call [`Others`] wants, for the program `occipital`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakeBack {
    /// The operation.
    pub operation: &'static str,
    /// The body.
    pub params: String,
}

impl Others {
    /// Whether the computer has answered that it can't take back anything in this chat, although the chat says so.
    pub fn is_refused(&self) -> bool {
        self.is_refused
    }

    /// The chat was opened anew, or says something else in `sender.takeBack`. So it can be offered again.
    pub fn chat_says_anew(&mut self) {
        self.is_refused = false;
    }

    /// The person deletes this message, which waits.
    pub fn takes_back(&mut self, id: MessageId, now: Millis) {
        if (self.wanted.get(&id)).is_some_and(|wanted| wanted.stays.is_none()) {
            return;
        }
        let wanted = Wanted {
            stays: None,
            sure_until: Some(now.saturating_add(TAKE_BACK)),
            again_at: None,
            vain: 0,
        };
        self.wanted.insert(id, wanted);
    }

    /// What the rows of these messages say: `None` that it's being taken back, or why it stays.
    pub fn rows(&self) -> impl Iterator<Item = (&MessageId, Option<Stays>)> {
        self.wanted.iter().map(|(id, wanted)| (id, wanted.stays))
    }

    /// Lets the list settle what it can. `shows` says how it shows a message, and `None` that it has no entry for it any more.
    ///
    /// Gives those that have ended there without reaching the Fonso, or of which nobody knows. Their entries stay until they are taken back,
    /// too, so the app owes the chat that as for a message of its own.
    pub fn list_shows<'a>(
        &mut self,
        shows: impl Fn(&MessageId) -> Option<&'a Shows>,
    ) -> Vec<MessageId> {
        let mut ended = Vec::new();
        self.wanted.retain(|id, wanted| {
            let shows = shows(id);
            if matches!(shows, Some(Shows::Refused(_) | Shows::Unknown)) && wanted.stays.is_none() {
                ended.push(id.clone());
            }
            matches!(shows, Some(Shows::Waits { .. } | Shows::Other))
        });
        ended
    }

    /// The next call, if it's time for one and none is under way. Once it's given, the app says how it [ended](Self::has_ended).
    pub fn asks(&mut self, chat: &Address) -> Option<TakeBack> {
        if !self.asked.is_empty() {
            return None;
        }
        let is_due = |wanted: &Wanted| wanted.stays.is_none() && wanted.again_at.is_none();
        let due = self.wanted.iter().filter(|(_, wanted)| is_due(wanted));
        self.asked = due.map(|(id, _)| id.clone()).take(MOST_IDS).collect();
        if self.asked.is_empty() {
            return None;
        }
        let ids: Vec<&str> = self.asked.iter().map(MessageId::as_str).collect();
        let params = json!({"harness": chat.harness, "session": chat.session, "ids": ids});
        Some(TakeBack {
            operation: "session.chat_take_back",
            params: params.to_string(),
        })
    }

    /// The call has ended. A call that never ends has to be ended by the app, as [`Outcome::Unknown`]. Gives the messages that are gone by
    /// it: their rows can go before the list says so.
    pub fn has_ended(&mut self, outcome: &Outcome, now: Millis) -> Vec<MessageId> {
        let mut gone = Vec::new();
        for id in std::mem::take(&mut self.asked) {
            let Some(wanted) = self.wanted.get_mut(&id) else {
                continue;
            };
            match TookBack::read(outcome, &id) {
                TookBack::Gone => {
                    self.wanted.remove(&id);
                    gone.push(id);
                }
                TookBack::HasArrived => wanted.stays = Some(Stays::HasArrived),
                TookBack::StillWaits => wanted.stays = Some(Stays::StillWaits),
                TookBack::CannotBe => {
                    wanted.stays = Some(Stays::CannotBe);
                    self.is_refused = true;
                }
                TookBack::DidNotRun => wanted.pauses(now),
                TookBack::Unknown => {
                    wanted.sure_until = None;
                    wanted.pauses(now);
                }
            }
        }
        gone
    }

    /// The connection to the chat's computer was lost, or there is a new one. A call that was under way may have run.
    pub fn is_new_session(&mut self) {
        for id in std::mem::take(&mut self.asked) {
            if let Some(wanted) = self.wanted.get_mut(&id) {
                wanted.sure_until = None;
            }
        }
        for wanted in self.wanted.values_mut() {
            (wanted.again_at, wanted.vain) = (None, 0);
        }
    }

    /// When [`tick`](Self::tick) has something to do.
    pub fn wake_at(&self) -> Option<Millis> {
        let open = self.wanted.values().filter(|its| its.stays.is_none());
        open.flat_map(|its| [its.again_at, its.sure_until])
            .flatten()
            .min()
    }

    /// The time has gone on. Says whether a row says something else now.
    pub fn tick(&mut self, now: Millis) -> bool {
        // The call that is out may be running just then.
        let is_out = !self.asked.is_empty();
        let mut has_news = false;
        for wanted in self.wanted.values_mut().filter(|its| its.stays.is_none()) {
            wanted.again_at.take_if(|at| *at <= now);
            if let Some(at) = &mut wanted.sure_until
                && *at <= now
            {
                if is_out {
                    *at = now.saturating_add(SECOND);
                } else {
                    wanted.stays = Some(Stays::StillWaits);
                    has_news = true;
                }
            }
        }
        has_news
    }
}
