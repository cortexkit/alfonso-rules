//! A chat's things, kept up to date by what [`Drawn::next`] says became
//! different.
//!
//! [`thing`](super::thing::thing) makes each of them from one entry. Here
//! stands which of them have to be made again: the entries a [`Cut`] names,
//! and those that asked the app something it now answers otherwise
//! ([`Making::heard`]). Eight rules then look at more than one entry
//! ([`ties`]). What comes out are [`Parts`], which the rows of each level of
//! detail are made from.
//!
//! While more is being written, a screen shows the list up to the [`Front`].
//! An entry behind it isn't made at all, so no rule counts it, and the entry
//! that the front stands in is made from the words that show. What the
//! person sends stands under the list until the list has it.
//!
//! When a passage gets one more word, only the thing of that passage is made
//! again, however many entries the chat has.
//!
//! [`Drawn::next`]: occipital_chat_list::Drawn::next

mod asked;
mod facts;
mod models;
mod ties;

#[cfg(test)]
#[path = "../../tests/unit/list/making/tests/mod.rs"]
pub(super) mod tests;

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;
use std::sync::Arc;

use occipital_chat_list::{Change, Cut, Entry, Held, Kind, State};
use serde_json::Value;

pub use self::asked::About;
use self::asked::{Asked, Noting, Question};
use self::facts::Facts;
use self::ties::{Index, Stale, Thread};
use super::follow::Target;
use super::pace::Front;
use super::shown::Unsent;
use super::thing::{self, Does, Made, Outside, Setting, line, thing_with_clock};
use crate::Language;
use crate::model_names;
use crate::rows::items::{self, Item, LineTone, PassedOn};
use crate::rows::steps::{Gap, Laid, LaidThing, Parts, Thing, Touched};
use crate::transcript::{ModelFallback, OlderUnavailable, computer_where};

/// The key of the row that says that the chat has older messages which can't be
/// read. It is an [`Item::Line`] above everything else and belongs to no entry.
pub const OLDER_UNAVAILABLE: &str = "older-unavailable";

/// What a chat's things are made from.
#[derive(Clone, Copy)]
pub struct Seen<'a> {
    /// What the last [`Cut`] was made from.
    pub held: &'a Held,
    pub setting: &'a Setting,
    pub outside: &'a dyn Outside,
}

/// What a screen shows from now on. Each of these but the cut is given whole
/// every time: what isn't given any more goes.
#[derive(Clone, Copy, Default)]
pub struct News<'a> {
    /// What [`Drawn::next`](occipital_chat_list::Drawn::next) gave.
    pub cut: Option<&'a Cut<'a>>,
    /// Entries that got more words since the last time, while the list has no
    /// cut otherwise. Those that aren't in it are passed over.
    pub grown: &'a [&'a Entry],
    /// Up to where the list shows. `None` for all of it.
    pub front: Option<Front<'a>>,
    /// How the last turn ended. It stands under the list once all of that
    /// shows. That the person stopped it isn't said here where the words it
    /// was stopped at show: the line under those says so.
    pub ending: Option<&'a Arc<Item>>,
    /// The person's messages under everything else, in their order.
    pub unsent: &'a [Unsent],
}

/// The things of one list on a screen.
///
/// It is for one [`Drawn`](occipital_chat_list::Drawn), and takes each cut
/// that one gives, in their order.
#[derive(Default)]
pub struct Making {
    parts: Parts,
    setting: Option<Setting>,
    /// The list's entries by their place, and under them the turn's end and
    /// the unsent messages. Above them is one row if `older` is there.
    rows: Vec<Row>,
    /// Why the messages above the list can't be read.
    older: Option<OlderUnavailable>,
    /// How many of `rows` are the list's.
    listed: usize,
    front: Option<Upto>,
    /// Some of the list doesn't show, because the front stands before it.
    writing: bool,
    /// How many of the list's rows wait behind the front.
    waiting: usize,
    /// The entry of each call that is made, by the call's key.
    calls: HashMap<String, Arc<str>>,
    asked: Asked,
    index: Index,
    /// Rows whose parts couldn't be placed and must be tried at the next update.
    unplaced: BTreeSet<Spot>,
    /// Ordered by time so that a growing reply doesn't scan every countdown on each word.
    reset_wakes: BTreeSet<(i64, Spot)>,
    /// The parts whose words go on after what the entry holds, by their key,
    /// with the length of all of them.
    cut_short: HashMap<Arc<str>, u64>,
}

/// Where an entry stands: entries sort by their place, and those at one place
/// by their id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Spot {
    place: Arc<str>,
    id: Arc<str>,
}

/// The [`Front`], by where its entry stands.
#[derive(Clone, Debug, PartialEq)]
struct Upto {
    spot: Spot,
    /// How many bytes of its words show.
    shown: usize,
}

/// What begins the place of the rows under the list: it is behind every place
/// that Chat Views gives, which are letters, digits, dots and "~".
const LAST: char = char::MAX;

/// One entry of the list, or a row above or under it.
struct Row {
    spot: Spot,
    /// What was handed in for a row under the list.
    given: Option<Arc<Item>>,
    /// The person wrote or said it, so it never waits.
    person: bool,
    /// It is behind the front and isn't made.
    waits: bool,
    /// The key of its call.
    call: Option<String>,
    made: Made,
    /// Together with `spot`, identifies the app-made words held in this row.
    made_in: Option<Language>,
    /// The entry's timestamp when its current row was made.
    at_ms: Option<i64>,
    asked: Vec<Question>,
    stands: Stands,
    /// Its things as they stand in this chat, and the keys of their parts.
    shown: Vec<Thing>,
    keys: Vec<Arc<str>>,
    /// More of it may come soon. That changes only what the next change
    /// costs, and nothing that is shown.
    open: bool,
    message: Option<Arc<str>>,
    /// The key of the call it is, or that it was sent with.
    with_call: Option<Arc<str>>,
}

/// What the rules that look at other entries say of one.
#[derive(Default)]
struct Stands {
    /// Its card of an ask, or its pointer to one, as it stands among the
    /// others of that ask.
    ask: Option<Thing>,
    /// Its quote says nothing here.
    unquoted: bool,
    /// The note that another model answered goes under it.
    note: bool,
    /// The messages that the call passed on, for a call's card.
    passed_on: Vec<PassedOn>,
    /// The line that says so goes under it: it is the last thing that the Fonso
    /// was stopped at.
    ends_stopped: bool,
    /// What the command is called that the call is about.
    command: Option<String>,
    /// The divider above the first block of a changed step.
    model: Option<Arc<Item>>,
    /// A call above it doesn't show yet, and as little is known of this one.
    waits_below: bool,
}

/// What one update still has to do.
#[derive(Default)]
struct Work {
    /// Entries to be made again.
    make: BTreeSet<Spot>,
    /// The calls among them that were made before. What their records say may
    /// have changed, even if their things stay the same.
    told: Vec<Spot>,
    rules: Stale,
    /// The rows whose parts are to be laid out again, and the rows right
    /// above which some went.
    lay: BTreeSet<usize>,
    gone: BTreeSet<usize>,
    made: usize,
}

/// The same pointer is the same value, so that comparing it costs nothing.
pub(super) fn same(a: &Arc<Item>, b: &Arc<Item>) -> bool {
    Arc::ptr_eq(a, b) || a == b
}

impl Spot {
    fn of(entry: &Entry) -> Self {
        Self {
            place: entry.place.as_str().into(),
            id: entry.id.as_str().into(),
        }
    }
}

fn call_key(entry: &Entry) -> Option<&str> {
    let is_call = entry.kind == Kind::Call;
    let key = entry.content.get("callKey").filter(|_| is_call)?;
    key.as_str().filter(|key| !key.is_empty())
}

/// Whether an entry is the person's own message, typed or said on a call. An
/// answer to an ask isn't: it is a card about something the Fonso asked, and
/// some of them say that nobody answered.
pub(super) fn is_the_persons(kind: Kind) -> bool {
    matches!(kind, Kind::Person | Kind::HandOff)
}

impl Row {
    /// The row above the list. Its place is before every other.
    fn above() -> Self {
        Self::at(Spot {
            place: "".into(),
            id: "".into(),
        })
    }

    fn new(entry: &Entry) -> Self {
        Self {
            person: is_the_persons(entry.kind),
            ..Self::at(Spot::of(entry))
        }
    }

    /// The `at`th row under the list. `id` is the name that the entry of an
    /// unsent message will have. The message gets that entry's key, so that
    /// its row stays when the entry comes. The turn's end is no entry, so it
    /// has no such name and keeps its own key.
    fn under(at: usize, id: &str, given: &Arc<Item>) -> Self {
        let key = thing::key(id, Kind::Person);
        let item = match &**given {
            Item::User(user) if !id.is_empty() && user.id != key => {
                Arc::new(Item::User(items::User {
                    id: key,
                    ..user.clone()
                }))
            }
            _ => given.clone(),
        };
        Self {
            given: Some(given.clone()),
            person: true,
            made: Made {
                things: vec![Thing::Item(item)],
                ..Made::default()
            },
            open: true,
            ..Self::at(Spot {
                place: format!("{LAST}{at:06}").into(),
                id: id.into(),
            })
        }
    }

    fn at(spot: Spot) -> Self {
        Self {
            spot,
            given: None,
            person: false,
            waits: false,
            call: None,
            made: Made::default(),
            made_in: None,
            at_ms: None,
            asked: Vec::new(),
            stands: Stands::default(),
            shown: Vec::new(),
            keys: Vec::new(),
            open: false,
            message: None,
            with_call: None,
        }
    }

    /// Its things under what the rules say of it.
    fn stand(&mut self, language: Language) {
        if self.given.is_none() && self.made_in != Some(language) {
            self.shown.clear();
            return;
        }
        if self.stands.waits_below {
            self.shown.clear();
            return;
        }
        self.shown.clone_from(&self.made.things);
        let Some(first) = self.shown.first_mut() else {
            return;
        };
        if let Some(ask) = &self.stands.ask {
            *first = ask.clone();
        }
        if self.stands.unquoted
            && let Thing::Item(item) = &*first
            && let Item::Said(said) = &**item
        {
            *first = Thing::Item(Arc::new(Item::Said(items::Said {
                quote: None,
                ..said.clone()
            })));
        }
        if !self.stands.passed_on.is_empty()
            && let Thing::Item(item) = &*first
            && let Item::CallCard(card) = &**item
        {
            *first = Thing::Item(Arc::new(Item::CallCard(items::CallCard {
                passed_on: self.stands.passed_on.clone(),
                ..card.clone()
            })));
        }
        if let Some(command) = &self.stands.command
            && let Thing::Entry(entry) = &*first
            && let items::Entry::Call(call) = &**entry
        {
            *first = Thing::Entry(Arc::new(items::Entry::Call(items::Call {
                subtitle: command.clone(),
                ..call.clone()
            })));
        }
        if self.stands.note
            && let Some((_, models)) = &self.made.ties.stood_in
        {
            let note = note(first.id(), models, language);
            self.shown.push(note);
        }
        if self.stands.ends_stopped
            && let Some(first) = self.made.things.first()
        {
            let line = line(
                format!("{}:stopped", first.id()),
                LineTone::Quiet,
                chat_words::text(&chat_words::list::stopped_without_part(language)),
            );
            self.shown.push(Thing::Item(Arc::new(Item::Line(line))));
        }
        if let Some(model) = &self.stands.model {
            self.shown.insert(0, Thing::Item(model.clone()));
        }
    }

    /// The entry's first part, skipping any model divider above it.
    fn first_key(&self) -> Option<&Arc<str>> {
        self.keys.get(usize::from(self.stands.model.is_some()))
    }
}

/// The line that says which model answered instead of which. It names them by
/// their ids; an app that draws it puts in the names it knows.
///
/// It is named after what it stands under. So where the step says one more
/// thing, this line goes and another comes, and no row moves past others.
fn note(under: &str, models: &ModelFallback, language: Language) -> Thing {
    let words = model_names::fallback_note(models, &model_names::Names::new(), language);
    Thing::Item(Arc::new(Item::Line(items::Line {
        models: Some(models.clone()),
        ..line(format!("{under}:fallback"), LineTone::Model, words)
    })))
}

/// Whether this line at a chat's end says that the person stopped the turn.
fn is_a_stop(ending: &Item) -> bool {
    matches!(ending, Item::Line(line) if line.cancelled)
}

impl Making {
    /// Takes what is shown from now on. The answer is what
    /// [`View::update`](crate::rows::steps::View::update) takes.
    pub fn update(&mut self, seen: Seen, news: News) -> Touched {
        self.update_below(None, seen, news)
    }

    /// The same with a row above the list, if its older messages can't be read.
    pub(super) fn update_below(
        &mut self,
        older: Option<OlderUnavailable>,
        seen: Seen,
        news: News,
    ) -> Touched {
        let mut work = Work::default();
        // First, so that every place in `work` is already the one it has below
        // this row.
        self.put_above(older, &mut work);
        if let Some(cut) = news.cut {
            self.splice(cut, &mut work);
        }
        let grown = news.grown.iter().map(|entry| Spot::of(entry));
        work.make
            .extend(grown.filter(|spot| self.at(spot).is_some()));
        self.stand_at(news.front, news.cut.is_some(), seen, &mut work);
        self.writing = self.is_behind(seen);
        // Only the entries' own things say whether stopped words show.
        self.make_all(seen, &mut work);
        let is_told = |item: &Arc<Item>| self.index.stopped().next().is_some() && is_a_stop(item);
        let ending = news.ending.filter(|item| !self.writing && !is_told(item));
        self.put_under(ending, news.unsent, &mut work);
        self.step(seen, work)
    }

    /// The app has other answers about each of these. Naming one that nothing
    /// asked for costs nothing.
    pub fn heard(&mut self, seen: Seen, about: About, of: &[&str]) -> Touched {
        let mut work = Work {
            make: self.asked.heard(about, of, seen.outside),
            ..Work::default()
        };
        if about == About::Model {
            work.rules.models = self.index.models.heard(seen.outside, of);
        }
        self.step(seen, work)
    }

    /// For an app that knows only that some answers changed: asks everything
    /// about these once more. What has the same answer isn't made again.
    pub fn ask_again(&mut self, seen: Seen, about: &[About]) -> Touched {
        let mut work = Work {
            make: self.asked.again(about, seen.outside),
            ..Work::default()
        };
        if about.contains(&About::Model) {
            work.rules.models = self.index.models.ask_again(seen.outside);
        }
        self.step(seen, work)
    }

    /// The setting may have changed, or the day.
    pub fn set(&mut self, seen: Seen) -> Touched {
        self.step(seen, Work::default())
    }

    /// The views with these pins arrived or changed.
    pub fn views<'a>(&mut self, seen: Seen, pins: impl IntoIterator<Item = &'a str>) -> Touched {
        self.parts.views(pins, &Facts::new(seen, &self.calls))
    }

    pub fn parts(&self) -> &Parts {
        &self.parts
    }

    /// The things that show, from the top, with those above and under the list.
    pub fn things(&self) -> impl DoubleEndedIterator<Item = &Thing> {
        self.rows.iter().flat_map(|row| &row.shown)
    }

    /// How long the words of this part are in all, in bytes, when the chat
    /// holds only their beginning. The rest is read when somebody wants it.
    pub fn whole(&self, key: &str) -> Option<u64> {
        self.cut_short.get(key).copied()
    }

    /// Whether the list holds something that doesn't show yet.
    pub(super) fn is_writing(&self) -> bool {
        self.writing
    }

    /// The first part that shows of an entry, a stored message, or a call or
    /// what was sent with it, by its key.
    pub(super) fn part_of(&self, target: &Target) -> Option<&str> {
        let is_it = |row: &&Row| match target {
            Target::Entry(id) => *row.spot.id == **id,
            Target::Message(name) => row.message.as_deref() == Some(name),
            Target::Call(key) => row.with_call.as_deref() == Some(key),
        };
        let mut shows = self.rows.iter().filter(|row| row.first_key().is_some());
        shows.find(is_it)?.first_key().map(|key| &**key)
    }

    /// The entries of the list from this one on, by their names and those of
    /// their stored messages. None when it isn't among them.
    pub(super) fn from(&self, id: &str) -> impl Iterator<Item = (&str, Option<&str>)> {
        let listed = self.rows.get(self.listed()).unwrap_or_default();
        let from = listed.iter().skip_while(move |row| {
            super::cost::visits(1);
            *row.spot.id != *id
        });
        from.map(|row| (&*row.spot.id, row.message.as_deref()))
    }

    /// Whether this entry is in the list, shown or not. It is found by its
    /// place, not by going over the list.
    pub(super) fn has(&self, entry: &Entry) -> bool {
        self.at(&Spot::of(entry))
            .is_some_and(|at| self.listed().contains(&at))
    }

    /// The name of the list's newest entry, shown or not.
    pub(super) fn newest(&self) -> Option<&str> {
        let last = self.rows.get(self.listed())?.last();
        last.map(|row| &*row.spot.id)
    }

    /// The name of the list's oldest entry, shown or not.
    pub(super) fn oldest(&self) -> Option<&str> {
        let first = self.rows.get(self.listed())?.first();
        first.map(|row| &*row.spot.id)
    }

    /// Whether what stands under this name is a message that the list doesn't
    /// have yet.
    pub(super) fn is_unsent(&self, id: &str) -> bool {
        let under = self.rows.get(self.listed().end..).unwrap_or_default();
        under.iter().any(|row| *row.spot.id == *id)
    }

    /// Where the list's own rows are among all of them.
    fn listed(&self) -> Range<usize> {
        let from = usize::from(self.older.is_some());
        from..from + self.listed
    }

    /// Puts the row about older messages above the list, or takes it away.
    fn put_above(&mut self, older: Option<OlderUnavailable>, work: &mut Work) {
        if self.older == older {
            return;
        }
        if self.older.is_some() {
            let row = self.rows.remove(0);
            self.untie(&row, work);
            work.gone.insert(0);
        }
        self.older = older;
        if older.is_some() {
            let row = Row::above();
            work.make.insert(row.spot.clone());
            self.rows.insert(0, row);
        }
    }

    /// Words the row about older messages.
    fn make_above(&mut self, spot: &Spot, seen: Seen, work: &mut Work) {
        let (Some(older), Some(row)) = (self.older, self.rows.first_mut()) else {
            return;
        };
        let language = seen.setting.language;
        let noting = Noting {
            outside: seen.outside,
            asked: RefCell::default(),
        };
        let computer = computer_where(noting.computer().as_deref(), language);
        let words = older.words(computer, language);
        self.asked.forget(spot, &row.asked);
        let asked = noting.asked.into_inner();
        row.asked = self.asked.note(spot, asked, &mut work.make);
        row.made = Item::Line(line(OLDER_UNAVAILABLE.into(), LineTone::Quiet, words)).into();
        row.made_in = Some(language);
        work.made += 1;
        work.lay.insert(0);
    }

    /// Puts the cut's rows in the place of those it takes out.
    fn splice(&mut self, cut: &Cut, work: &mut Work) {
        super::cost::visits(cut.rows.len());
        // The cut counts from the list's first row.
        let first = cut.from.min(self.listed);
        let above = self.listed().start;
        let from = above + first;
        let unsent = self.rows.len() - self.listed().end;
        let mut old = self.rows.split_off(from);
        let below = old.split_off(cut.gone.min(old.len()));
        let mut old: Vec<Option<Row>> = old.into_iter().map(Some).collect();
        // Where each row that stays stands now.
        let mut stays: Vec<Option<usize>> = vec![None; old.len()];
        let mut take = |at: usize, now: usize| {
            let at = at.checked_sub(first)?;
            let row = old.get_mut(at)?.take()?;
            *stays.get_mut(at)? = Some(now);
            Some(row)
        };
        for change in &cut.rows {
            let now = self.rows.len();
            let row = match change {
                Change::Same(at) => take(*at, now),
                Change::Words { row, .. } => take(*row, now).inspect(|row| {
                    work.make.insert(row.spot.clone());
                }),
                Change::Entry(entry) => {
                    let row = Row::new(entry);
                    work.make.insert(row.spot.clone());
                    if call_key(entry).is_some_and(|call| self.calls.contains_key(call)) {
                        work.told.push(row.spot.clone());
                    }
                    // It is laid out even if nothing comes of it, since it
                    // may stand in the place of another.
                    work.lay.insert(now);
                    Some(row)
                }
                // A change of a kind that is newer than this version.
                _ => None,
            };
            self.rows.extend(row);
        }
        let mut now = from;
        for (row, stays) in old.into_iter().zip(&stays) {
            if let Some(at) = stays {
                now = at + 1;
            }
            if let Some(row) = row {
                self.waiting -= usize::from(row.waits);
                work.gone.insert(now);
                self.untie(&row, work);
            }
        }
        // An entry that only got another version keeps its place among the
        // others. Should a list ever say otherwise, all of it is laid anew.
        let order: Vec<usize> = stays.into_iter().flatten().collect();
        if !order.is_sorted() {
            work.lay.extend(from..self.rows.len());
        }
        self.rows.extend(below);
        self.listed = self.rows.len() - unsent - above;
    }

    /// Nothing counts this row any more.
    fn untie(&mut self, row: &Row, work: &mut Work) {
        if let Some(wake) = row.made.reset_wake {
            self.reset_wakes.remove(&(wake, row.spot.clone()));
        }
        for key in &row.keys {
            self.cut_short.remove(key);
        }
        if let Some(call) = &row.call
            && self.calls.get(call) == Some(&row.spot.id)
        {
            self.calls.remove(call);
        }
        self.asked.forget(&row.spot, &row.asked);
        self.index.untie(&row.spot, &row.made.ties, &mut work.rules);
        if row.made.ties.reply.is_some() {
            self.index
                .models
                .set(&row.spot, None, &mut work.rules.models);
        }
    }

    /// The list shows up to `front`. The entries that it passed since are
    /// made, and those behind it wait. `is_cut`: the list has other rows than
    /// before.
    fn stand_at(&mut self, front: Option<Front>, is_cut: bool, seen: Seen, work: &mut Work) {
        let front = front.and_then(|front| {
            Some(Upto {
                spot: Spot::of(seen.held.entry(front.id)?),
                shown: front.shown,
            })
        });
        let listed = self.listed();
        let rows = self.rows.get(listed.clone()).unwrap_or_default();
        let behind = |front: &Option<Upto>| match front {
            Some(front) => listed.start + rows.partition_point(|row| row.spot <= front.spot),
            None => listed.end,
        };
        // Rows wait only behind where the front stood, so the ones above
        // that place needn't be looked at. In the same list, the ones below both
        // places wait as they did.
        let (was, from) = (behind(&self.front), behind(&front));
        let end = match is_cut {
            true => listed.end,
            false => was.max(from),
        };
        for at in was.min(from)..end {
            super::cost::visits(1);
            let Some(row) = self.rows.get_mut(at) else {
                continue;
            };
            let waits = at >= from && !row.person;
            if waits {
                work.make.remove(&row.spot);
            }
            match (std::mem::replace(&mut row.waits, waits), waits) {
                (true, false) => {
                    self.waiting -= 1;
                    work.make.insert(row.spot.clone());
                }
                (false, true) => {
                    self.waiting += 1;
                    let new = Row {
                        waits,
                        ..Row::at(row.spot.clone())
                    };
                    let old = std::mem::replace(row, new);
                    self.untie(&old, work);
                    work.lay.insert(at);
                }
                _ => {}
            }
        }
        if self.front != front {
            let both = [&self.front, &front].into_iter().flatten();
            work.make.extend(both.map(|front| front.spot.clone()));
            self.front = front;
        }
    }

    /// Whether words of the front's entry don't show yet, or an entry waits
    /// behind it.
    fn is_behind(&self, seen: Seen) -> bool {
        let Some(front) = &self.front else {
            return false;
        };
        let entry = seen.held.entry(&front.spot.id);
        let text = entry.and_then(Entry::text).unwrap_or_default();
        front.shown < text.len() || self.waiting > 0
    }

    /// Puts what the list doesn't have under it: how the last turn ended,
    /// and then the person's messages.
    fn put_under(&mut self, ending: Option<&Arc<Item>>, unsent: &[Unsent], work: &mut Work) {
        let unsent = unsent.iter().map(|one| (&*one.id, &one.item));
        let under = ending.map(|item| ("", item)).into_iter().chain(unsent);
        let end = self.listed().end;
        let held = self.rows.get(end..).unwrap_or_default();
        let is_same = |(row, (id, item)): (&Row, (&str, &Arc<Item>))| {
            let given = row.given.as_ref();
            *row.spot.id == *id && given.is_some_and(|given| same(given, item))
        };
        if held.len() == under.clone().count() && held.iter().zip(under.clone()).all(is_same) {
            return;
        }
        self.rows.truncate(end);
        work.gone.insert(end);
        for (at, (id, item)) in under.enumerate() {
            work.lay.insert(self.rows.len());
            self.rows.push(Row::under(at, id, item));
        }
    }

    fn at(&self, spot: &Spot) -> Option<usize> {
        self.rows.binary_search_by(|row| row.spot.cmp(spot)).ok()
    }

    fn step(&mut self, seen: Seen, mut work: Work) -> Touched {
        self.make_all(seen, &mut work);
        self.settle_models(seen, &mut work);
        self.settle(&mut work);
        self.lay(seen, work)
    }

    /// Makes the things of every entry that a change reached.
    fn make_all(&mut self, seen: Seen, work: &mut Work) {
        work.make.extend(
            self.reset_wakes
                .iter()
                .take_while(|(wake, _)| *wake <= seen.setting.now)
                .map(|(_, spot)| spot.clone()),
        );
        let is_set = |setting: &Setting| setting.is_same(seen.setting);
        if !self.setting.as_ref().is_some_and(is_set) {
            self.setting = Some(seen.setting.clone());
            for row in self.rows.iter_mut().filter(|row| !row.waits) {
                row.made_in = None;
                work.make.insert(row.spot.clone());
            }
        }
        while let Some(spot) = work.make.pop_first() {
            self.make(&spot, seen, work);
        }
    }

    pub(super) fn next_reset_wake(&self) -> Option<i64> {
        self.reset_wakes.first().map(|(wake, _)| *wake)
    }

    /// Makes one entry's thing.
    fn make(&mut self, spot: &Spot, seen: Seen, work: &mut Work) {
        let Some(at) = self.at(spot) else {
            return;
        };
        if at < self.listed().start {
            return self.make_above(spot, seen, work);
        }
        let (Some(row), Some(entry)) = (self.rows.get_mut(at), seen.held.entry(&spot.id)) else {
            return;
        };
        if row.waits || row.given.is_some() {
            return;
        }
        let front = self.front.as_ref().filter(|front| front.spot == *spot);
        let words = front.map(|front| {
            let front = Front {
                id: &spot.id,
                shown: front.shown,
            };
            front.draw(entry.text().unwrap_or_default())
        });
        let noting = Noting {
            outside: seen.outside,
            asked: RefCell::default(),
        };
        let clock = if row.made_in == Some(seen.setting.language) && row.at_ms == entry.at_ms {
            row.made.things.first().and_then(|thing| match thing {
                Thing::Item(item) => match &**item {
                    Item::Said(said) => Some(said.time.as_str()),
                    _ => None,
                },
                _ => None,
            })
        } else {
            None
        };
        let made = thing_with_clock(entry, words.as_deref(), seen.setting, &noting, clock);
        if row.made.reset_wake != made.reset_wake {
            if let Some(wake) = row.made.reset_wake {
                self.reset_wakes.remove(&(wake, spot.clone()));
            }
            if let Some(wake) = made.reset_wake {
                self.reset_wakes.insert((wake, spot.clone()));
            }
        }
        work.made += 1;
        self.asked.forget(spot, &row.asked);
        row.asked = self
            .asked
            .note(spot, noting.asked.into_inner(), &mut work.make);
        self.index.untie(spot, &row.made.ties, &mut work.rules);
        self.index.tie(spot, &made.ties, &mut work.rules);
        if made.ties.reply != row.made.ties.reply {
            self.index
                .models
                .set(spot, made.ties.reply.as_ref(), &mut work.rules.models);
        }
        if row.stands.model.is_some() && row.made_in != Some(seen.setting.language) {
            work.rules.models.insert(spot.clone());
        }
        row.made = made;
        row.made_in = Some(seen.setting.language);
        row.at_ms = entry.at_ms;
        row.stands = Stands {
            model: row.stands.model.take(),
            ..Stands::default()
        };
        row.open = words.is_some()
            || matches!(
                entry.state,
                State::Writing | State::Running | State::Waiting
            );
        row.message = entry.message.as_deref().map(Arc::from);
        let key = entry.content.get("callKey").and_then(Value::as_str);
        row.with_call = key.filter(|key| !key.is_empty()).map(Arc::from);
        if let Some(call) = call_key(entry) {
            row.call = Some(call.to_owned());
            self.calls.insert(call.to_owned(), spot.id.clone());
        }
        work.lay.insert(at);
    }

    /// What the rules say of the entries that changes reach.
    fn settle(&mut self, work: &mut Work) {
        let rules = std::mem::take(&mut work.rules);
        for spot in &rules.quotes {
            let unquoted = self.index.is_idle(spot);
            if let Some(at) = self.at(spot)
                && let Some(row) = self.rows.get_mut(at)
                && row.stands.unquoted != unquoted
            {
                row.stands.unquoted = unquoted;
                work.lay.insert(at);
            }
        }
        for message in &rules.steps {
            let said: Vec<Spot> = self.index.said(message).cloned().collect();
            let last = said.last();
            for spot in &said {
                let note = Some(spot) == last;
                if let Some(at) = self.at(spot)
                    && let Some(row) = self.rows.get_mut(at)
                    && row.stands.note != note
                {
                    row.stands.note = note;
                    work.lay.insert(at);
                }
            }
        }
        for spot in &rules.calls {
            let passed_on = self.index.passed_on(spot);
            if let Some(at) = self.at(spot)
                && let Some(row) = self.rows.get_mut(at)
                && row.stands.passed_on != passed_on
            {
                row.stands.passed_on = passed_on;
                work.lay.insert(at);
            }
        }
        for spot in &rules.commands {
            let command = self.index.command_of(spot);
            if let Some(at) = self.at(spot)
                && let Some(row) = self.rows.get_mut(at)
                && row.stands.command.as_deref() != command
            {
                row.stands.command = command.map(str::to_owned);
                work.lay.insert(at);
            }
        }
        if rules.nameless {
            let calls: Vec<(Spot, bool)> = self
                .index
                .nameless()
                .map(|(spot, waits)| (spot.clone(), waits))
                .collect();
            for (spot, waits_below) in calls {
                if let Some(at) = self.at(&spot)
                    && let Some(row) = self.rows.get_mut(at)
                    && row.stands.waits_below != waits_below
                {
                    row.stands.waits_below = waits_below;
                    work.lay.insert(at);
                }
            }
        }
        if rules.stopped {
            let stopped: Vec<Spot> = self.index.stopped().cloned().collect();
            let last = stopped.last();
            for spot in &stopped {
                let ends_stopped = Some(spot) == last;
                if let Some(at) = self.at(spot)
                    && let Some(row) = self.rows.get_mut(at)
                    && row.stands.ends_stopped != ends_stopped
                {
                    row.stands.ends_stopped = ends_stopped;
                    work.lay.insert(at);
                }
            }
        }
        for ask in &rules.asks {
            let about: Vec<(usize, Does)> = self
                .index
                .about(ask)
                .filter_map(|(spot, does)| Some((self.at(spot)?, does)))
                .collect();
            let newest = about.iter().rfind(|(_, does)| *does != Does::Adds);
            let newest = newest.map(|(at, _)| *at);
            let mut thread = Thread::default();
            for (at, does) in about {
                let Some(row) = self.rows.get_mut(at) else {
                    continue;
                };
                let stands = match row.made.things.first() {
                    Some(Thing::Item(item)) => match &**item {
                        Item::Ask(card) => Item::Ask(thread.card(card, does, Some(at) != newest)),
                        Item::AskReply(added) => Item::AskReply(thread.added(added)),
                        _ => continue,
                    },
                    _ => continue,
                };
                row.stands.ask = Some(Thing::Item(Arc::new(stands)));
                work.lay.insert(at);
            }
        }
    }

    fn settle_models(&mut self, seen: Seen, work: &mut Work) {
        while let Some(spot) = work.rules.models.pop_first() {
            let model = self
                .index
                .models
                .line_at(&spot, seen, &mut work.rules.models);
            if let Some(at) = self.at(&spot)
                && let Some(row) = self.rows.get_mut(at)
                && row.stands.model != model
            {
                row.stands.model = model;
                work.lay.insert(at);
            }
        }
    }

    /// Puts the parts of the rows that changed in the place of those they
    /// had.
    fn lay(&mut self, seen: Seen, mut work: Work) -> Touched {
        work.lay.extend(
            std::mem::take(&mut self.unplaced)
                .iter()
                .filter_map(|spot| self.at(spot)),
        );
        for at in &work.lay {
            if let Some(row) = self.rows.get_mut(*at) {
                row.stand(seen.setting.language);
            }
        }
        // Rows that change with nothing that stays between them are laid out
        // together, between the two parts that stay above and below.
        let rows = &self.rows;
        let stays = |at: &usize| {
            super::cost::visits(1);
            let row = rows.get(*at);
            !work.lay.contains(at) && row.is_some_and(|row| !row.keys.is_empty())
        };
        struct Run {
            above: Option<usize>,
            laid: Vec<usize>,
            last: usize,
        }
        let mut runs: Vec<Run> = Vec::new();
        for at in work.lay.union(&work.gone).copied() {
            let from = runs.last().map_or(0, |run| run.last);
            let above = (from..at).rev().find(stays);
            match runs.last_mut() {
                Some(run) if above.is_none() => run.last = at,
                _ => runs.push(Run {
                    above,
                    laid: Vec::new(),
                    last: at,
                }),
            }
            if work.lay.contains(&at)
                && let Some(run) = runs.last_mut()
            {
                run.laid.push(at);
            }
        }
        let key = |at: Option<usize>, last: bool| {
            let keys = &rows.get(at?)?.keys;
            let key = if last { keys.last() } else { keys.first() };
            key.cloned()
        };
        let gaps: Vec<Gap> = runs
            .iter()
            .map(|run| Gap {
                above: key(run.above, true),
                below: key((run.last..rows.len()).find(stays), false),
                laid: run
                    .laid
                    .iter()
                    .filter_map(|at| rows.get(*at))
                    .flat_map(Row::laid)
                    .collect(),
            })
            .collect();
        let facts = Facts::new(seen, &self.calls);
        let (mut touched, keys) = self.parts.fit(&gaps, &facts);
        drop(gaps);
        let told: Vec<String> = work
            .told
            .iter()
            .filter_map(|spot| self.rows.get(self.at(spot)?)?.call.clone())
            .collect();
        let told = told.iter().map(String::as_str);
        touched = touched.and(self.parts.records(told, &facts));
        let mut redraw = Vec::new();
        for (run, keys) in runs.iter().zip(keys) {
            let mut keys = keys.into_iter();
            for at in &run.laid {
                if let Some(row) = self.rows.get_mut(*at) {
                    let placed: Vec<_> = keys.by_ref().take(row.shown.len()).collect();
                    if placed.len() != row.shown.len() {
                        for key in &row.keys {
                            self.cut_short.remove(key);
                        }
                        self.unplaced.insert(row.spot.clone());
                    }
                    // A divider can be added or removed without changing the
                    // entry's own part or which key holds its text length.
                    row.keys = placed;
                    if let Some(first) = row.first_key()
                        && self.cut_short.get(first).copied() != row.made.whole
                    {
                        redraw.push(first.clone());
                        self.cut_short.remove(first);
                        let whole = row.made.whole.map(|whole| (first.clone(), whole));
                        self.cut_short.extend(whole);
                    }
                }
            }
        }
        if !redraw.is_empty() {
            touched = touched.and(self.parts.redraw(redraw));
        }
        #[cfg(any(test, feature = "test-support"))]
        {
            touched.messages = work.made;
        }
        touched
    }
}

impl Row {
    fn laid(&self) -> impl Iterator<Item = Laid<'_>> {
        let own = self.made.things.len();
        self.shown.iter().enumerate().map(move |(at, thing)| {
            let at = at.checked_sub(usize::from(self.stands.model.is_some()));
            Laid {
                what: LaidThing::Kept(thing),
                // Work goes on in the block of the work above it.
                begins_work: match thing {
                    Thing::Item(_) => Some(false),
                    Thing::Entry(_) => None,
                },
                open: at.is_some() && self.open,
                // Not the lines under it that the rules add.
                stopped: self.made.ties.stopped && at.is_some_and(|at| at < own),
                hand_off: None,
                origin: at.and_then(|_| self.message.clone()),
                entry: at.map(|_| self.spot.id.clone()).filter(|id| !id.is_empty()),
            }
        })
    }
}
