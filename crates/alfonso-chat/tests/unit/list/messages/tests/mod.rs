//! A reader of a chat's messages, held after every look to messages made anew
//! from the same list.
//!
//! Each rule by name is in [`rules`], what the reader of stored messages makes
//! of the same chats in [`today`], what a look costs in [`costs`], and the
//! recorded chats told with chance in between in [`at_random`]. The way back, from
//! stored messages to entries, is held to the recorded lists in [`samples`].

mod at_random;
mod costs;
mod rules;
mod samples;
mod today;

use occipital_chat_list::{Answer, Growth, Kind, State, Stretch, Taken};
use serde_json::{Value, json};

use super::*;
use crate::list::making::tests::{
    answer, call, entry, in_background, in_state, person, reply, same, say, waiting,
};

/// Someone who reads a chat's messages.
struct Reader {
    held: Held,
    revision: u64,
    as_of: u64,
    /// The entry they went to. None at the chat's end.
    around: Option<String>,
    messages: Messages,
}

impl Reader {
    fn new() -> Self {
        Self {
            held: Held::new(),
            revision: 0,
            as_of: 1,
            around: None,
            messages: Messages::default(),
        }
    }

    /// A reader of a chat of which all is held.
    fn of(entries: Vec<Entry>) -> Self {
        let mut reader = Self::new();
        reader.opens(None, entries);
        reader.looks();
        reader
    }

    /// The watch opens and brings everything from this place on.
    fn opens(&mut self, from: Option<&str>, mut entries: Vec<Entry>) {
        self.as_of += 1;
        let mut opened = answer(self.as_of);
        opened.stretches = vec![Stretch::new(from.map(str::to_owned), None)];
        for entry in &mut entries {
            entry.rev = self.as_of;
        }
        opened.entries = entries;
        assert_eq!(self.held.opened(&opened), Taken::Done);
        self.revision += 1;
    }

    /// The watch says that these are new or changed.
    fn hears(&mut self, mut entries: Vec<Entry>, mut growth: Vec<Growth>) {
        let mut notice = answer(self.as_of + 1);
        notice.after = Some(self.as_of);
        self.as_of += 1;
        for entry in &mut entries {
            entry.rev = self.as_of;
        }
        for growth in &mut growth {
            growth.rev = self.as_of;
        }
        notice.entries = entries;
        notice.growth = growth;
        assert_eq!(self.held.noticed(&notice), Taken::Done);
        self.revision += 1;
    }

    /// A read brings everything between two places. The entries have the
    /// versions the computer has them in.
    fn reads(&mut self, stretch: Stretch, entries: Vec<Entry>) {
        let mut read = answer(self.as_of);
        read.stretches = vec![stretch];
        read.entries = entries;
        let openings = self.held.openings();
        assert_eq!(self.held.read(&read, openings), Taken::Done);
        self.revision += 1;
    }

    fn lets_go(&mut self, stretch: &Stretch) {
        self.held.let_go(stretch);
        self.revision += 1;
    }

    /// The watch says this, and the reader looks. Whether they see a change.
    fn told(&mut self, entries: Vec<Entry>) -> bool {
        self.hears(entries, Vec::new());
        self.looks()
    }

    fn takes(&mut self) -> bool {
        let place = self.around.as_deref().map_or(Place::End, Place::Around);
        self.messages.take(&self.held, self.revision, place)
    }

    fn looks(&mut self) -> bool {
        let shows = |messages: &Messages| {
            let edges = (messages.above(), messages.below());
            (messages.all.clone(), messages.made.clone(), edges)
        };
        let (before, version) = (shows(&self.messages), self.messages.version());
        let changed = self.takes();
        let now = shows(&self.messages);
        assert_eq!(changed, before != now, "whether it says that it changed");
        assert_eq!(self.messages.version(), version + u64::from(changed));
        self.is_as_made_anew();
        changed
    }

    #[track_caller]
    fn is_as_made_anew(&self) {
        let place = self.around.as_deref().map_or(Place::End, Place::Around);
        if self
            .around
            .as_ref()
            .is_some_and(|id| self.held.entry(id).is_none())
        {
            // Only who saw the entry knows where it stood.
            return;
        }
        let mut anew = Messages::default();
        anew.take(&self.held, self.revision, place);
        let kept = &self.messages;
        same("messages", kept.all(), anew.all());
        same("entries", &kept.made, &anew.made);
        assert_eq!((kept.above, kept.below), (anew.above, anew.below));
        let (finds, new) = (&kept.finds, &anew.finds);
        assert_eq!(finds.messages, new.messages);
        assert_eq!(finds.entries, new.entries);
        assert_eq!((&finds.keys, &finds.calls), (&new.keys, &new.calls));
        assert_eq!(finds.stored, new.stored);
        assert_eq!(finds.commands, new.commands);
    }

    fn names(&self) -> Vec<&str> {
        let all = self.messages.all().iter();
        all.map(|message| message.message_id.as_str()).collect()
    }

    fn one(&self, name: &str) -> &Message {
        let mut all = self.messages.all().iter();
        let one = all.find(|message| message.message_id == name);
        one.unwrap_or_else(|| panic!("no message {name}"))
    }
}

/// A block of a reply that is stored.
fn block(mut entry: Entry, message: &str, part: &str) -> Entry {
    entry.message = Some(message.into());
    entry.part = Some(part.into());
    entry
}

fn withdrawn(id: &str) -> Entry {
    in_state(Entry::new(id, Kind::Other), State::Withdrawn)
}

fn text(words: &str) -> Part {
    Part::Text(words.into())
}
