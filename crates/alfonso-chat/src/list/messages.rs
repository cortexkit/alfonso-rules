//! A part of the chat's list told as messages with parts.
//!
//! A pane draws rows from the list's entries. Other readers of a chat want to
//! know which stored message something belongs to and which part of it: the
//! dialog of a call, the log of a reply's steps, the map of the context. For
//! them [`Messages`] makes [`Message`]s and [`Part`]s from the entries, and
//! nothing else in the app does.
//!
//! # The rules
//!
//! 1. **One stretch,** chosen as for the panes ([`shown`]): the chat's end, or
//!    what lies around an entry. It has no hole, and [`Messages::above`] and
//!    [`Messages::below`] say whether the chat goes on. A message that lies
//!    across its edge has only the parts that are in it.
//! 2. **A step that has just begun is a message like any other.** It has the
//!    name its entries give, and no number until it is stored. When they give
//!    another name, the message of the old name is gone in the same step.
//! 3. **A call is named by its entry.** That name stays when the step is stored
//!    and when the runner gives the message another one, so a dialog can hold
//!    on to it ([`Messages::call`]).
//! 4. **Left out** are what came along with a call's result, the chat's own
//!    state and messages that never reached the Fonso. None of them is a
//!    stored message or a part of one.
//! 5. **What can't be shown keeps its place:** an entry of a kind this version
//!    doesn't know is a [`Part::Other`], one that can't be read a
//!    [`Part::Unreadable`].
//! 6. **What a chat draws nothing for is told, too:** what a run was told before
//!    its first message is a `system` message, and a step that only closed its turn
//!    has a [`Part::ClosingOnly`].
//! 7. **A text held only in part** says how long it is in all
//!    ([`Messages::whole`]).
//! 8. **The parts are read by the decoder of stored messages.** An entry's
//!    content has the members a stored part has, by the same names. So both
//!    ways to read a chat understand them alike.
//! 9. **Only what changed is made again:** the messages whose entries look
//!    different. While `revision` and the place are as before, nothing is
//!    looked at, and where some texts only got more words, nothing but their
//!    messages.

mod telling;
#[cfg(test)]
#[path = "../../tests/unit/list/messages/tests/mod.rs"]
mod tests;

use std::collections::hash_map::Entry as Slot;
use std::collections::{BTreeSet, HashMap};

use occipital_chat_list::{Change, Cut, Drawn, Entry, Held, Run, View};

use super::commands;
use super::grown::Saw;
use super::shown::{self, Edge, Place};
use crate::transcript::{Message, Part};
use telling::{Made, told};

/// The messages of one stretch of a chat, kept from change to change.
#[derive(Default)]
pub struct Messages {
    /// The revision and the place that were last looked at. The place is an
    /// entry's name, and none for the chat's end.
    last: Option<(u64, Option<String>)>,
    /// Where the entry of [`Place::Around`] last stood.
    around: Option<String>,
    drawn: Drawn,
    /// What was seen when the whole list was last gone over.
    saw: Option<Saw>,
    all: Vec<Message>,
    /// What each message is made of, in the order of `all`.
    made: Vec<Made>,
    finds: Finds,
    above: Edge,
    below: Edge,
    version: u64,
    /// How often the whole list was gone over, and how many messages were
    /// made.
    #[cfg(test)]
    cost: (usize, usize),
}

/// A call of a tool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call<'a> {
    /// The name of its entry, which it keeps as long as it exists.
    pub entry: &'a str,
    pub message: &'a Message,
    /// Its [`Part::Tool`].
    pub part: &'a Part,
    /// It is still being written or runs.
    pub runs: bool,
}

/// Where a call stands among all calls of the stretch. The others are named by
/// their entries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Neighbours<'a> {
    /// Counted from one. Zero when the stretch doesn't have the call.
    pub number: usize,
    pub total: usize,
    pub before: Option<&'a str>,
    pub after: Option<&'a str>,
    /// Up to two on each side, the nearest first and of two equally near the
    /// earlier one. A dialog reads these ahead.
    pub near: Vec<&'a str>,
}

/// Where a message stands in [`Messages::all`], and an entry in what that one
/// is made of.
type At = (usize, usize);

/// Everything that is looked up by a name.
#[derive(Default)]
struct Finds {
    messages: HashMap<String, usize>,
    entries: HashMap<String, At>,
    /// By the key of a call. None for one that two entries have: it names
    /// neither.
    keys: HashMap<String, Option<At>>,
    /// Every call from the top.
    calls: Vec<At>,
    /// The names of the stored messages in the order they are stored.
    stored: Vec<String>,
    /// What each command left in the background is called, by its task.
    commands: HashMap<String, String>,
}

impl Finds {
    fn new(all: &[Message], made: &[Made]) -> Self {
        let mut finds = Self::default();
        for (at, (message, made)) in all.iter().zip(made).enumerate() {
            finds.messages.insert(message.message_id.clone(), at);
            for (index, of) in made.of.iter().enumerate() {
                let here = (at, index);
                finds.entries.insert(of.entry.clone(), here);
                if of.runs.is_some() {
                    finds.calls.push(here);
                }
                if let Some(command) = &of.began {
                    let name = finds.commands.entry(command.task.clone());
                    name.or_insert_with(|| command.name.clone());
                }
                match of.key.clone().map(|key| finds.keys.entry(key)) {
                    Some(Slot::Vacant(free)) => _ = free.insert(Some(here)),
                    Some(Slot::Occupied(mut taken)) => _ = taken.insert(None),
                    None => {}
                }
            }
            if made.is_stored {
                finds.stored.push(message.message_id.clone());
            }
        }
        finds
    }
}

/// The entries of one stored message.
struct Group<'a> {
    name: &'a str,
    entries: Vec<&'a Entry>,
    /// One of them is new or looks different.
    changed: bool,
}

/// The entries of `stretch` that belong to messages, by their message. `cut`
/// says which of them changed.
fn groups<'a>(stretch: &[Run<'a>], cut: &Cut) -> Vec<Group<'a>> {
    let changed = |at: usize| {
        let row = at.checked_sub(cut.from).and_then(|at| cut.rows.get(at));
        row.is_some_and(|row| !matches!(row, Change::Same(_)))
    };
    let mut groups: Vec<Group<'a>> = Vec::new();
    let mut by_name: HashMap<&str, usize> = HashMap::new();
    let entries = stretch.iter().flat_map(|run| run.entries.iter().copied());
    for (at, entry) in entries.enumerate() {
        if !telling::is_told(entry) {
            continue;
        }
        let name = telling::message(entry);
        let group = *by_name.entry(name).or_insert_with(|| {
            groups.push(Group {
                name,
                entries: Vec::new(),
                changed: false,
            });
            groups.len() - 1
        });
        if let Some(group) = groups.get_mut(group) {
            group.entries.push(entry);
            group.changed |= changed(at);
        }
    }
    groups
}

impl Messages {
    /// Messages whose [`Messages::version`] begins above `version`. What was
    /// kept of others with a lower version is never taken for theirs.
    pub fn after(version: u64) -> Self {
        Self {
            version,
            ..Self::default()
        }
    }

    /// Takes in the stretch at `place` of what is held. `revision` rises
    /// whenever `held` changed. True when something a reader sees changed.
    pub fn take(&mut self, held: &Held, revision: u64, place: Place) -> bool {
        let entry = match place {
            Place::End => None,
            Place::Around(id) => Some(id),
        };
        let stays = self
            .last
            .as_ref()
            .filter(|(_, last)| last.as_deref() == entry);
        if stays.is_some_and(|(last, _)| *last == revision) {
            return false;
        }
        let saw = self.saw.as_mut().filter(|_| stays.is_some());
        if let Some(grown) = saw.and_then(|saw| saw.grown(held)) {
            self.last = Some((revision, entry.map(str::to_owned)));
            let changed = self.grow(held, &grown);
            self.version += u64::from(changed);
            return changed;
        }
        #[cfg(test)]
        {
            self.cost.0 += 1;
        }
        if stays.is_none() {
            self.around = None;
        }
        self.last = Some((revision, entry.map(str::to_owned)));
        let runs = held.runs(View::Full);
        let stretch = shown::stretch(held, place, &mut self.around, &runs);
        self.saw = Some(Saw::of(held, stretch.iter()));
        // The runs are put together, compared with what was told, and sorted by
        // their messages.
        let entries = |runs: &[Run]| runs.iter().map(|run| run.entries.len()).sum::<usize>();
        super::cost::visits(entries(&runs) + 2 * entries(stretch));
        let edges = shown::edges(stretch);
        let mut changed = edges != (self.above, self.below);
        (self.above, self.below) = edges;
        if let Some(cut) = self.drawn.next(held, stretch) {
            changed |= self.tell(groups(stretch, &cut));
        }
        self.version += u64::from(changed);
        changed
    }

    /// Makes the messages again that have one of these entries, which differ in
    /// their words alone. Everything that a name finds stays where it is. True
    /// when any of the messages is different from before.
    fn grow(&mut self, held: &Held, grown: &[&Entry]) -> bool {
        let at = grown.iter().filter_map(|entry| {
            let (at, _) = self.finds.entries.get(&entry.id)?;
            Some(*at)
        });
        let messages: BTreeSet<usize> = at.collect();
        let mut changed = false;
        for at in messages {
            let Some((message, made)) = self.all.get_mut(at).zip(self.made.get_mut(at)) else {
                continue;
            };
            super::cost::visits(made.of.len());
            let entries = made.of.iter().filter_map(|of| held.entry(&of.entry));
            let new = told(&message.message_id, &entries.collect::<Vec<_>>());
            #[cfg(test)]
            {
                self.cost.1 += 1;
            }
            changed |= (&*message, &*made) != (&new.0, &new.1);
            (*message, *made) = new;
        }
        changed
    }

    /// Makes the messages of these entries, or takes over those that stay as
    /// they are. True when any is different from before or stands elsewhere.
    fn tell(&mut self, groups: Vec<Group>) -> bool {
        let count = groups.len();
        let all = std::mem::replace(&mut self.all, Vec::with_capacity(count));
        let made = std::mem::replace(&mut self.made, Vec::with_capacity(count));
        let mut before: Vec<Option<(Message, Made)>> =
            all.into_iter().zip(made).map(Some).collect();
        let mut changed = before.len() != count;
        // Whether what a name finds is somewhere else now. More words of a
        // text move nothing.
        let mut moved = changed;
        for (at, group) in groups.into_iter().enumerate() {
            let was = self.finds.messages.get(group.name).copied();
            let stays = was.filter(|_| !group.changed).filter(|was| {
                let held = before.get(*was).and_then(Option::as_ref);
                held.is_some_and(|(_, made)| {
                    let made = made.of.iter().map(|of| of.entry.as_str());
                    made.eq(group.entries.iter().map(|entry| entry.id.as_str()))
                })
            });
            let (message, made) = match stays.and_then(|was| before.get_mut(was)?.take()) {
                Some(kept) => {
                    changed |= stays != Some(at);
                    moved |= stays != Some(at);
                    kept
                }
                None => {
                    #[cfg(test)]
                    {
                        self.cost.1 += 1;
                    }
                    let new = told(group.name, &group.entries);
                    let old = before.get(at).and_then(Option::as_ref);
                    let same_name = old.filter(|old| old.0.message_id == new.0.message_id);
                    changed |= old != Some(&new);
                    let place = |made: &Made| (made.of.clone(), made.is_stored);
                    moved |= same_name.is_none_or(|old| place(&old.1) != place(&new.1));
                    new
                }
            };
            self.all.push(message);
            self.made.push(made);
        }
        if moved {
            self.finds = Finds::new(&self.all, &self.made);
        }
        changed
    }

    /// The messages from the oldest to the newest.
    pub fn all(&self) -> &[Message] {
        &self.all
    }

    /// Whether this entry is part of one of the messages.
    pub fn has(&self, entry: &str) -> bool {
        self.finds.entries.contains_key(entry)
    }

    /// The message with this name.
    pub fn message(&self, name: &str) -> Option<&Message> {
        self.all.get(*self.finds.messages.get(name)?)
    }

    /// For each of a message's parts, which part of the stored message that is,
    /// counted from zero ([`Messages::stored_part`]). Another module that names a
    /// part by its number means that one. Empty for a message that isn't here.
    pub fn stored_parts(&self, message: &str) -> &[Option<usize>] {
        self.finds
            .messages
            .get(message)
            .and_then(|at| self.made.get(*at))
            .map_or(&[], |made| &made.stored)
    }

    /// The names of those in [`Messages::all`] that are stored, from the oldest on.
    /// Some runners keep the results of calls in messages of their own. Those aren't
    /// here: what is said of a result is said of its call.
    pub fn stored(&self) -> &[String] {
        &self.finds.stored
    }

    /// Rises with every change that a reader sees.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Whether the chat goes on above the first message.
    pub fn above(&self) -> Edge {
        self.above
    }

    /// Whether the chat goes on below the last message.
    pub fn below(&self) -> Edge {
        self.below
    }

    /// The names of the first and the last entry a message is made of. A
    /// screen that shows the message says with them what it sees.
    pub fn entries_of(&self, message: &str) -> Option<(&str, &str)> {
        let made = &self.made.get(*self.finds.messages.get(message)?)?.of;
        Some((&made.first()?.entry, &made.last()?.entry))
    }

    /// The call that this entry is. None when it is no call or not in the
    /// stretch.
    pub fn call(&self, entry: &str) -> Option<Call<'_>> {
        let (at, index) = *self.finds.entries.get(entry)?;
        let of = self.made.get(at)?.of.get(index)?;
        let message = self.all.get(at)?;
        Some(Call {
            entry: &of.entry,
            message,
            runs: of.runs?,
            part: message.parts.get(of.part)?,
        })
    }

    /// Every call in these messages, from the top.
    pub fn calls(&self) -> impl Iterator<Item = Call<'_>> {
        let calls = self.finds.calls.iter();
        calls.filter_map(|at| self.call(self.entry(*at)))
    }

    /// The entry of the call with this key, by which other modules name it. It
    /// can also be what the Fonso said to the person: that was a call of a
    /// tool, too, and a notice of it names its key. [`Messages::call`] has only
    /// calls that are shown as such.
    pub fn by_key(&self, call_key: &str) -> Option<&str> {
        let at = (*self.finds.keys.get(call_key)?)?;
        Some(self.entry(at))
    }

    /// What the command is called that a call of `tool` with these arguments
    /// waits for, looks at, writes to or stops: the description on the call that
    /// began it. None for any other call, and while the call that began it isn't
    /// in this part of the chat.
    pub fn command_of(&self, tool: &str, arguments: &str) -> Option<&str> {
        if self.finds.commands.is_empty() {
            return None;
        }
        let input = serde_json::from_str(arguments).ok()?;
        let task = commands::about(tool, &input)?;
        self.finds.commands.get(task).map(String::as_str)
    }

    /// Where the call with this entry stands among those of the stretch.
    pub fn neighbours(&self, entry: &str) -> Neighbours<'_> {
        let calls = &self.finds.calls;
        let at = self.finds.entries.get(entry);
        let Some(at) = at.and_then(|at| calls.binary_search(at).ok()) else {
            return Neighbours {
                total: calls.len(),
                ..Neighbours::default()
            };
        };
        let name = |at: Option<usize>| Some(self.entry(*calls.get(at?)?));
        let near = (1..=2).flat_map(|far| [at.checked_sub(far), Some(at + far)]);
        Neighbours {
            number: at + 1,
            total: calls.len(),
            before: name(at.checked_sub(1)),
            after: name(Some(at + 1)),
            near: near.filter_map(name).collect(),
        }
    }

    /// How long the text of this entry is in all, in bytes, when the list
    /// holds only the beginning of it. None when it holds all of it.
    pub fn whole(&self, entry: &str) -> Option<u64> {
        let (at, index) = *self.finds.entries.get(entry)?;
        self.made.get(at)?.of.get(index)?.whole
    }

    /// Which part of the stored message this entry is, counted from zero, as other
    /// modules name it. It isn't the place in [`Message::parts`] here: the stored
    /// message can have parts that no entry stands for, such as a blank text, and
    /// they count. Of a message given to the Fonso it is the first of its parts.
    /// None while the message isn't stored, and for an entry that is no part.
    pub fn stored_part(&self, entry: &str) -> Option<usize> {
        let (at, index) = *self.finds.entries.get(entry)?;
        self.made.get(at)?.of.get(index)?.stored
    }

    fn entry(&self, (at, index): At) -> &str {
        self.made
            .get(at)
            .and_then(|made| made.of.get(index))
            .map_or("", |of| &of.entry)
    }
}
