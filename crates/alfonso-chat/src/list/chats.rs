//! The chats an app holds, and which of them have a watch.
//!
//! # The rules
//!
//! 1. **A chat on a screen always has a watch.** Of the others, those left last
//!    have one, up to [`Room::watched`] together. So going back and forth between
//!    a few chats changes nothing in them.
//! 2. **A chat without a watch keeps what is held.** Shown again, it stands there
//!    at once and is brought up to date.
//! 3. **Above [`Room::held`] chats** the one left longest ago is forgotten, never
//!    one on a screen.
//! 4. **While the app is in the back** ([`Chats::rest`]) no chat has a watch, and
//!    nothing counts as a failure.
//! 5. **A chat that nobody has shown for five minutes takes little room.** Its
//!    newest entries stay, and those around the place it was read at. Shown
//!    again, it stands there, and what is missing around it is read
//!    ([`Chats::cut_unseen`]).

use super::follow::{Event, Follow, Limits, Millis, Output, Screen, Sees};
use super::shared::Held;
use crate::transcript::Key;
use std::cmp::Reverse;
use std::collections::HashMap;

/// How long a chat that no screen shows keeps everything that is held of it.
const UNSEEN: Millis = 5 * 60 * 1000;

/// About how many entries stay of such a chat: two answers' worth, one for its
/// end and one for the place it was read at.
fn at_rest(limits: Limits) -> usize {
    2 * limits.read as usize
}

/// What an app has room for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub watched: usize,
    pub held: usize,
    pub chat: Limits,
}

/// What to do for one chat. A call can give more than one for the same chat:
/// they are done in their order.
#[derive(Debug)]
pub struct Step {
    pub chat: Key,
    pub output: Output,
}

#[derive(Debug)]
pub struct Chats {
    room: Room,
    by: HashMap<Key, Chat>,
    screens: HashMap<Screen, Key>,
    resting: bool,
    connected: bool,
    /// How often a chat was left.
    departures: u64,
}

#[derive(Debug)]
struct Chat {
    follow: Follow,
    watched: bool,
    /// The number of its last departure.
    left: u64,
    /// When a screen last showed it, or when it was last cut.
    whole_at: Millis,
}

impl Chats {
    pub fn new(room: Room) -> Self {
        Self {
            room,
            by: HashMap::new(),
            screens: HashMap::new(),
            resting: false,
            connected: true,
            departures: 0,
        }
    }

    pub fn room(&self) -> Room {
        self.room
    }

    pub fn of(&self, chat: &Key) -> Option<&Follow> {
        self.by.get(chat).map(|chat| &chat.follow)
    }

    /// How many chats have a watch, or are to get one.
    pub fn watched(&self) -> usize {
        self.by.values().filter(|chat| chat.watched).count()
    }

    /// `screen` shows `chat` from now on, or another part of it. If it showed
    /// another chat, it leaves that one. `kept` is asked for a chat that isn't
    /// held: what the app has of it on its disk, already read
    /// ([`Held::from_kept`]). Reading that can take tens of milliseconds, so an
    /// app does it before, on a thread that nobody waits for.
    pub fn show(
        &mut self,
        screen: Screen,
        chat: &Key,
        sees: Sees,
        kept: impl FnOnce() -> Option<Held>,
        now: Millis,
    ) -> Vec<Step> {
        let mut steps = Vec::new();
        let is_new = self.screens.get(&screen) != Some(chat);
        if is_new {
            self.departs(screen, now, &mut steps);
            self.screens.insert(screen, chat.clone());
            if !self.by.contains_key(chat) {
                let mut follow = Follow::new(kept(), self.room.chat);
                follow.handle(Event::Connection(self.connected), now);
                let new = Chat {
                    follow,
                    watched: false,
                    left: 0,
                    whole_at: now,
                };
                self.by.insert(chat.clone(), new);
            }
        }
        // First what the screen shows, so that the watch is opened for that.
        self.give(chat, Event::Shows(screen, sees), now, &mut steps);
        if is_new {
            self.share(now, &mut steps);
        }
        steps
    }

    pub fn leave(&mut self, screen: Screen, now: Millis) -> Vec<Step> {
        let mut steps = Vec::new();
        if self.departs(screen, now, &mut steps) {
            self.share(now, &mut steps);
        }
        steps
    }

    /// Forgets a chat that is no longer there. One on a screen stays: what the
    /// person reads doesn't go from under their eyes. The next chat that is shown
    /// or left hands on the watch it had.
    pub fn forget(&mut self, chat: &Key) {
        if !self.is_shown(chat) {
            self.by.remove(chat);
        }
    }

    /// The app is in the back, or in front again.
    pub fn rest(&mut self, resting: bool, now: Millis) -> Vec<Step> {
        let mut steps = Vec::new();
        self.resting = resting;
        self.share(now, &mut steps);
        steps
    }

    /// Cuts the chats that no screen has shown for five minutes. One that still
    /// has a watch grows again, so its turn comes again after five more. An app
    /// calls it whenever it looks for what is due. Usually nothing is, and that
    /// costs a look at each chat.
    pub fn cut_unseen(&mut self, now: Millis) -> Vec<Step> {
        let mut steps = Vec::new();
        let due = |chat: &Chat| now.saturating_sub(chat.whole_at) >= UNSEEN;
        let unseen: Vec<Key> = self
            .by
            .iter()
            .filter(|(key, chat)| due(chat) && !self.is_shown(key))
            .map(|(key, _)| key.clone())
            .collect();
        for key in unseen {
            if let Some(chat) = self.by.get_mut(&key) {
                chat.whole_at = now;
            }
            let most = at_rest(self.room.chat);
            self.give(&key, Event::Rests(most), now, &mut steps);
        }
        steps
    }

    /// The app's connection went away or came back.
    pub fn connection(&mut self, there: bool, now: Millis) -> Vec<Step> {
        let mut steps = Vec::new();
        if self.connected != there {
            self.connected = there;
            for chat in self.most_needed_first() {
                self.give(&chat, Event::Connection(there), now, &mut steps);
            }
        }
        steps
    }

    /// Something happened to one chat. An event about a chat that isn't held
    /// does nothing, and neither does one that has a call of its own here.
    ///
    /// Of [`Event::Connection`] only this chat is told: the way to it can come
    /// and go alone, when an app's chats are served by more than one computer. A
    /// chat that is new begins with what [`Self::connection`] said last.
    pub fn handle(&mut self, chat: &Key, event: Event, now: Millis) -> Vec<Step> {
        let mut steps = Vec::new();
        match event {
            Event::Shows(..) | Event::Leaves(_) | Event::Watch(_) => {}
            event => {
                self.give(chat, event, now, &mut steps);
                // One that no app may read needs no watch, so another gets it. It
                // gets one again when a screen begins to show it.
                if steps.iter().any(|step| step.output.draw) && !self.may_be_watched(chat) {
                    self.share(now, &mut steps);
                }
            }
        }
        steps
    }

    fn give(&mut self, chat: &Key, event: Event, now: Millis, steps: &mut Vec<Step>) {
        if let Some(held) = self.by.get_mut(chat) {
            steps.push(Step {
                chat: chat.clone(),
                output: held.follow.handle(event, now),
            });
        }
    }

    /// Whether `screen` showed a chat, which it leaves.
    fn departs(&mut self, screen: Screen, now: Millis, steps: &mut Vec<Step>) -> bool {
        let Some(chat) = self.screens.remove(&screen) else {
            return false;
        };
        self.departures += 1;
        if let Some(held) = self.by.get_mut(&chat) {
            held.left = self.departures;
            held.whole_at = now;
        }
        self.give(&chat, Event::Leaves(screen), now, steps);
        true
    }

    fn is_shown(&self, chat: &Key) -> bool {
        self.screens.values().any(|shown| shown == chat)
    }

    fn may_be_watched(&self, chat: &Key) -> bool {
        self.of(chat)
            .is_some_and(|follow| follow.refused().is_none())
    }

    /// Those on a screen, then the others, the one left last before all.
    fn most_needed_first(&self) -> Vec<Key> {
        let mut chats: Vec<&Key> = self.by.keys().collect();
        chats.sort_by_key(|chat| {
            let left = self.by.get(*chat).map_or(0, |held| held.left);
            (Reverse(self.is_shown(chat)), Reverse(left), *chat)
        });
        chats.into_iter().cloned().collect()
    }

    /// Forgets the chats there is no room for, and gives the watches to those
    /// that need them most.
    fn share(&mut self, now: Millis, steps: &mut Vec<Step>) {
        let mut watches = self.room.watched;
        let mut opens = Vec::new();
        for (at, chat) in self.most_needed_first().into_iter().enumerate() {
            let is_shown = self.is_shown(&chat);
            let forgets = at >= self.room.held && !is_shown;
            let gets_one = !self.resting
                && !forgets
                && self.may_be_watched(&chat)
                && (is_shown || watches > 0);
            if gets_one {
                watches = watches.saturating_sub(1);
            }
            let Some(held) = self.by.get_mut(&chat) else {
                continue;
            };
            let had_one = std::mem::replace(&mut held.watched, gets_one);
            match (had_one, gets_one) {
                (true, false) => self.give(&chat, Event::Watch(false), now, steps),
                (false, true) => opens.push(chat.clone()),
                _ => {}
            }
            if forgets {
                self.by.remove(&chat);
            }
        }
        // Closed ones first: the service has room for only so many.
        for chat in opens {
            self.give(&chat, Event::Watch(true), now, steps);
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/list/chats/tests/mod.rs"]
mod tests;
