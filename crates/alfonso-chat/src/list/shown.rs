//! What the panes on one chat draw of its list.
//!
//! [`Shown`] joins the pieces that each know one thing: which entries became
//! different ([`Drawn`]), up to where they show while more is being written
//! ([`Pace`]) and what a row of each looks like ([`Making`]). It adds the
//! person's messages that the list doesn't have yet. All panes on a chat that
//! have the same view and stand in the same part of it draw from one.
//!
//! # The rules
//!
//! 1. **One stretch.** A pane shows a part of the chat without a hole in it: the
//!    chat's end, or what lies around an entry somebody went to ([`Place`]).
//!    When the two have grown together they are one, and the pane stands at the
//!    end again. Where more follows above or below, [`Shown::above`] and
//!    [`Shown::below`] say so.
//!
//!    Runs that touch are one stretch, also when one of them is old
//!    ([`Run::old`]): only a gap between them ends it. Nothing on the screen
//!    goes because the app isn't sure of it any more; it is read again for
//!    that. Where a watch that opened anew brought only the newest entries,
//!    some can be missing right above them. They come in there later, as an
//!    older page does.
//! 2. **Up to the front, in the stretch that reaches the chat's end.** An entry
//!    behind the front isn't there yet: it has no row, and no rule that looks at
//!    other entries counts it. So an ask's card doesn't shrink to one line
//!    before its newer place shows. The person's own messages, typed or said on
//!    a call, are the exception. An answer to an ask is none of them.
//! 3. **The entry the front stands in** is made from the words that show of it
//!    ([`Front::draw`](super::pace::Front::draw)). One word more makes that one
//!    thing again.
//! 4. **The pace begins anew** when a pane begins to show the chat, comes back to
//!    it ([`Shown::leave`]) or goes elsewhere in it, and when the view or
//!    `thinking` changes. Then everything held stands there at once.
//! 5. **An unsent message** stands under everything else, in the order given,
//!    and only in the stretch that reaches the chat's end. It goes in the moment
//!    in which that stretch has an entry of its name, and it has the row key that
//!    entry has. So the row stays and gets other contents. It also goes when its
//!    entry was withdrawn. Once gone it doesn't come back.
//!
//!    That the list holds its entry somewhere isn't enough. It can hold it for
//!    the Simple view alone, and a pane that shows the whole list would then draw
//!    neither the entry nor the message.
//! 6. **Nothing changed costs nothing.** While `revision` and everything else in
//!    [`Look`] is as before, only the words at the front are looked at.
//!
//!    Where all that came are more words of some texts ([`Look::grown`]), only
//!    those are looked at, and the list isn't gone over.
//! 7. **It never looks at how an entry came:** there is no live and no stored.
//! 8. **The line that says how the last turn ended** stands under the list and
//!    above the unsent messages, once the front has passed everything. Until
//!    then the chat still looks as if the Fonso were writing
//!    ([`Shown::is_writing`]), so nothing says "stopped" over words that are
//!    still coming.
//! 9. **The line that says that older messages can't be read** stands above
//!    everything else ([`OLDER_UNAVAILABLE`]), and only where nothing older is
//!    left to load. It belongs to no entry, and it is there as long as the chat's
//!    own entry says so.
//!
//! [`OLDER_UNAVAILABLE`]: super::making::OLDER_UNAVAILABLE
#[cfg(test)]
#[path = "../../tests/unit/list/shown/tests/mod.rs"]
pub(super) mod tests;

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use occipital_chat_list::{Drawn, Entry, Held, Kind, Run, State, View};

use super::follow::Target;
use super::making::{Making, News, Seen, is_the_persons, same};
use super::pace::{Listed, Pace};
use super::thing::{Outside, Setting};
use crate::rows::items::Item;
use crate::rows::steps::Touched;
use crate::transcript::OlderUnavailable;

/// What a chat is drawn from.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub held: &'a Held,
    /// Rises whenever `held` changed.
    pub revision: u64,
    /// The only entries of `held` that look different since the revision before
    /// this one, from the top, if each of them got more words and nothing else
    /// happened. `None` when anything can be different.
    pub grown: Option<&'a [&'a Entry]>,
    /// The Simple view for the panes that show the conversation alone. They
    /// draw from a `Shown` of their own: the Simple view is often held further
    /// back than the whole list, and rows would go from such a pane when
    /// another one shows the chat's work.
    pub view: View,
    /// One of these panes draws thinking in full, so its words appear at the
    /// pace.
    pub thinking: bool,
    pub place: Place<'a>,
    /// The person's messages that are only on this computer.
    pub unsent: &'a [Unsent],
    /// How the last turn ended, where that has to be said.
    pub ending: Option<&'a Arc<Item>>,
    pub setting: &'a Setting,
    pub outside: &'a dyn Outside,
}

/// Which part of the chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place<'a> {
    End,
    /// The stretch that has this entry, by its name.
    Around(&'a str),
}

/// A message of the person's that the list may not have yet.
#[derive(Clone, Debug)]
pub struct Unsent {
    /// The name its entry gets: the `clientMessageId` it is sent with.
    pub id: String,
    /// The row it has until then. Its own id is replaced by the row's key.
    pub item: Arc<Item>,
}

impl PartialEq for Unsent {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && same(&self.item, &other.item)
    }
}

/// Whether the chat goes on beyond what is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edge {
    /// Nothing is held of the chat yet.
    #[default]
    Unknown,
    /// The chat begins, or ends, here: there is nothing more to load. Older
    /// messages that can't be read may stand above it even so, and then the
    /// first row says that.
    Whole,
    More,
}

/// What taking a look at the chat changed.
#[derive(Debug, Default)]
pub struct Took {
    /// What [`View::update`](crate::rows::steps::View::update) takes.
    pub touched: Touched,
    /// How long until more words are due. `None` when nothing waits on the
    /// clock.
    pub due: Option<Duration>,
}

/// What the panes that stand in one part of a chat draw.
#[derive(Default)]
pub struct Shown {
    making: Making,
    drawn: Drawn,
    pace: Pace,
    last: Option<Last>,
    /// Nobody draws from this at the moment.
    left: bool,
    /// The place of the entry that [`Place::Around`] names, from when it was
    /// last held. If the entry is taken back, the pane stays where it is.
    around: Option<String>,
    /// What is shown reaches the chat's end.
    at_end: bool,
    above: Edge,
    below: Edge,
    /// The unsent messages as they were handed in, and those of them that
    /// show.
    given: Vec<Unsent>,
    unsent: Vec<Unsent>,
    /// The ones handed in whose entry was drawn here or withdrawn.
    arrived: HashSet<String>,
    /// How often the whole list was gone over.
    #[cfg(test)]
    walks: usize,
}

/// What the list was last gone over for.
struct Last {
    revision: u64,
    view: View,
    thinking: bool,
    /// The entry of [`Place::Around`]. `None` for the chat's end.
    around: Option<String>,
}

impl Last {
    fn of(look: &Look) -> Self {
        Self {
            revision: look.revision,
            view: look.view,
            thinking: look.thinking,
            around: match look.place {
                Place::End => None,
                Place::Around(id) => Some(id.to_owned()),
            },
        }
    }

    /// Whether the same place is shown in the same way, so that the words
    /// that came since appear at the pace.
    fn goes_on(&self, look: &Look) -> bool {
        self.view == look.view && self.thinking == look.thinking && self.is_at(look.place)
    }

    fn is_at(&self, place: Place) -> bool {
        match (&self.around, place) {
            (None, Place::End) => true,
            (Some(held), Place::Around(id)) => held == id,
            _ => false,
        }
    }
}

impl Shown {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes in how the chat looks at `now`. An app calls it after an answer
    /// of the chat's, when something in [`Look`] changed, and when
    /// [`Took::due`] is over, always before it draws.
    pub fn take(&mut self, look: Look<'_>, now: Instant) -> Took {
        let goes_on = self.last.as_ref().filter(|last| last.goes_on(&look));
        let goes_on = goes_on.filter(|_| !self.left);
        let is_same = goes_on.is_some_and(|last| last.revision == look.revision);
        let is_next = goes_on.is_some_and(|last| last.revision + 1 == look.revision);
        let grown = look.grown.filter(|_| is_next);
        if goes_on.is_none() {
            self.pace = Pace::new();
        }
        self.left = false;
        let runs;
        let mut stretch: &[Run] = &[];
        let mut cut = None;
        if let Some(grown) = grown {
            if let Some(last) = &mut self.last {
                last.revision = look.revision;
            }
            for entry in grown.iter().filter(|_| self.at_end) {
                self.pace.grew(listed(entry, false, look.thinking), now);
            }
        } else if !is_same {
            #[cfg(test)]
            {
                self.walks += 1;
            }
            if self
                .last
                .as_ref()
                .is_none_or(|last| !last.is_at(look.place))
            {
                self.around = None;
            }
            self.last = Some(Last::of(&look));
            runs = look.held.runs(look.view);
            stretch = self::stretch(look.held, look.place, &mut self.around, &runs);
            // The pace goes over them, and then the comparison with what is drawn.
            let entries = stretch.iter().map(|run| run.entries.len());
            super::cost::visits(2 * entries.sum::<usize>());
            (self.above, self.below) = edges(stretch);
            self.at_end = self.below == Edge::Whole;
            if self.at_end {
                let entries = stretch.iter().flat_map(|run| {
                    let entries = run.entries.iter();
                    entries.map(|entry| listed(entry, run.old, look.thinking))
                });
                self.pace.observe(entries, true, now);
            } else {
                self.pace = Pace::new();
            }
            cut = self.drawn.next(look.held, stretch);
        }
        self.pace.step(now);
        // The same entries stand here as at the last look.
        let is_same = is_same || grown.is_some();
        if !is_same || self.given != look.unsent {
            self.given = look.unsent.to_vec();
            let is_drawn = |id: &str| match is_same {
                true => self.making.from(id).next().is_some(),
                false => {
                    let mut entries = stretch.iter().flat_map(|run| &run.entries);
                    entries.any(|entry| entry.id == id)
                }
            };
            let arrives = |id: &str| match look.held.entry(id) {
                Some(_) => is_drawn(id),
                None => look.held.is_withdrawn(id),
            };
            let names = look.unsent.iter().map(|one| &one.id);
            let new = names.filter(|id| !self.arrived.contains(*id) && arrives(id));
            let new: Vec<String> = new.cloned().collect();
            self.arrived.extend(new);
            self.unsent = self.under_the_end(&look);
        }
        let seen = Seen {
            held: look.held,
            setting: look.setting,
            outside: look.outside,
        };
        let news = News {
            cut: cut.as_ref(),
            grown: grown.unwrap_or_default(),
            front: self.pace.front(),
            ending: look.ending.filter(|_| self.at_end),
            unsent: &self.unsent,
        };
        let older = look.held.chat();
        let older = older.and_then(|chat| OlderUnavailable::of_chat(&chat.content));
        let older = older.filter(|_| self.above == Edge::Whole);
        let touched = self.making.update_below(older, seen, news);
        let reset_due = self.making.next_reset_wake().and_then(|wake| {
            u64::try_from(wake.saturating_sub(look.setting.now))
                .ok()
                .map(Duration::from_millis)
        });
        let due = self.pace.due_in(now).into_iter().chain(reset_due).min();
        Took { touched, due }
    }

    /// The unsent messages that show: those that didn't arrive yet, where the
    /// chat ends. A pane at the end of a chat that nothing is held of shows
    /// them, too: it can be a new chat with nothing else in it.
    fn under_the_end(&mut self, look: &Look) -> Vec<Unsent> {
        let given = |id: &String| look.unsent.iter().any(|one| one.id == *id);
        self.arrived.retain(given);
        if self.below == Edge::More {
            return Vec::new();
        }
        let shows = |one: &&Unsent| !self.arrived.contains(&one.id);
        look.unsent.iter().filter(shows).cloned().collect()
    }

    /// No pane draws from this any more. What is shown stays as it is, so that
    /// coming back finds it.
    pub fn leave(&mut self) {
        self.left = true;
    }

    /// Whether something the list holds isn't shown yet, because the front
    /// stands before it.
    pub fn is_writing(&self) -> bool {
        self.making.is_writing()
    }

    /// The parts that rows are made from, and how long a text is that the list
    /// holds only the beginning of.
    pub fn making(&self) -> &Making {
        &self.making
    }

    /// For what the app hears beside the chat: [`Making::heard`],
    /// [`Making::ask_again`] and [`Making::views`].
    pub fn making_mut(&mut self) -> &mut Making {
        &mut self.making
    }

    /// Up to where it shows, and how much of that entry's words.
    #[cfg(test)]
    pub(super) fn front(&self) -> Option<super::pace::Front<'_>> {
        self.pace.front()
    }

    pub fn above(&self) -> Edge {
        self.above
    }

    pub fn below(&self) -> Edge {
        self.below
    }

    /// The first part that shows of an entry, a stored message, or a call or
    /// what was sent with it, by its key. `None` when none of it shows here.
    pub fn part_of(&self, target: &Target) -> Option<&str> {
        self.making.part_of(target)
    }
}

/// The runs of the stretch at `place`, one right below the other. Empty while
/// what is to be shown isn't held.
///
/// `around` is for whoever stands at a place to keep, and to empty when they
/// go to another. It is where the entry of [`Place::Around`] stood when it was
/// last held, so that they stay there after it is taken back.
pub(super) fn stretch<'r, 'a>(
    held: &Held,
    place: Place,
    around: &mut Option<String>,
    runs: &'r [Run<'a>],
) -> &'r [Run<'a>] {
    let end = runs.iter().rposition(|run| run.stretch.before.is_none());
    let at = match place {
        Place::End => end,
        Place::Around(id) => {
            if let Some(entry) = held.entry(id) {
                *around = Some(entry.place.clone());
            }
            let around = around.as_deref();
            let has_it = |run: &Run| around.is_some_and(|place| run.stretch.covers(place));
            runs.iter().position(has_it).or(end)
        }
    };
    let Some(at) = at else {
        return &[];
    };
    // The run at `at` is in just one of these.
    let mut from = 0;
    for stretch in stretches(runs) {
        from += stretch.len();
        if at < from {
            return stretch;
        }
    }
    &[]
}

/// Whether the chat goes on above and below a stretch.
pub(super) fn edges(stretch: &[Run]) -> (Edge, Edge) {
    let edge = |is_whole: bool| match is_whole {
        true => Edge::Whole,
        false => Edge::More,
    };
    let above = stretch.first().map(|run| edge(run.stretch.from.is_none()));
    let below = stretch.last().map(|run| edge(run.stretch.before.is_none()));
    (above.unwrap_or_default(), below.unwrap_or_default())
}

/// The parts of a chat that have no hole in them, from the top: runs that touch
/// are one.
pub(super) fn stretches<'r, 'a>(runs: &'r [Run<'a>]) -> impl Iterator<Item = &'r [Run<'a>]> {
    runs.chunk_by(|a, b| a.stretch.before.is_some() && a.stretch.before == b.stretch.from)
}

/// What the pace is told of an entry in a run that may be old. `thinking`:
/// its words are drawn.
fn listed(entry: &Entry, old: bool, thinking: bool) -> Listed<'_> {
    let is_text = match entry.kind {
        Kind::Passage => true,
        Kind::Thinking => thinking,
        _ => false,
    };
    // One in a state this version doesn't know shows as a line without them. And
    // once the person has stopped the Fonso, nothing goes on appearing.
    let is_text = is_text && !matches!(entry.state, State::Other | State::Stopped);
    Listed {
        id: &entry.id,
        words: is_text.then(|| entry.text().unwrap_or_default()),
        thinking: entry.kind == Kind::Thinking,
        // The watch tells of nothing in an old run, so no more words come
        // there. If the front waited for some, the newest entries wouldn't
        // show until the old ones are read again.
        writing: entry.state == State::Writing && !old,
        person: is_the_persons(entry.kind),
    }
}
