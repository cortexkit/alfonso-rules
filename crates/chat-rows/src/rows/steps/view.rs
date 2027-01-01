//! One list of a chat's rows, kept up to date in small steps.
//!
//! The rows are gathered in stands: what stands in the chat, in order, each
//! an item by itself, a block of calls, or a stretch of work. A stand reaches
//! from its first part to the next stand's, so the parts that don't show
//! belong to the stand before them. Each keeps a place up to which its parts
//! are settled, with what was counted there, and an update goes on from the
//! last such place before the change.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::Bound;
use std::sync::Arc;

use super::changes::{ChangeSet, Changing};
use super::parts::{HandOff, Order, Part, Parts, Thing, Touched};
use super::tally::{Summary, Tally};
use super::{Above, Row, What};
use crate::chat_levels::{Stretches, View as Settings};
use crate::rows::fold::{self, Goes, How};
use crate::rows::items::Pinned;
use crate::rows::{Room, beside_a_prompt, under_the_last_row, wait_alike};

/// How many choices are kept for stretches that aren't in the chat now.
const AWAY: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The start of the chat, before anything stands in it.
    Top,
    /// An item by itself.
    Alone,
    /// Calls in the chat outside any stretch, in one block.
    Apart,
    Stretch,
}

/// The rows a stand has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Nothing,
    /// One for each part, with no line above them.
    Bare,
    /// Only the notes of a stretch that has nothing to say for itself.
    Notes,
    Line,
    /// A shut line through this part, with later parts drawn separately.
    Marked(Order),
    /// The line, and one for each part under it.
    UnderLine,
}

/// The part of a stand that isn't expected to change any more, and what the
/// rules know after it. An update that touches only later parts begins here.
#[derive(Clone, Debug, Default)]
struct Settled {
    /// The last settled part, shown or not. None while the stand's first
    /// part is open.
    to: Option<Order>,
    /// How many of the stand's parts that show are settled.
    members: usize,
    went: Goes,
    tally: Tally,
}

/// Which rows of a stand the running update makes again. Only they are
/// compared with the ones before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stale {
    No,
    /// The line, and the rows of the parts after this one.
    After(Order),
    All,
}

#[derive(Clone, Debug)]
struct Stand {
    kind: Kind,
    /// Where the newest call before it went ([`fold::entry_goes`]), as far as
    /// its first part may know ([`before`]).
    went: Goes,
    /// The parts of it that show, with their keys: the parts may be gone
    /// when a new stand is found to go on for this one.
    members: Vec<(Order, Arc<str>)>,
    settled: Settled,
    /// What a stretch's line says, unless it has nothing to say.
    summary: Option<Arc<Summary>>,
    form: Form,
    line: Option<Row>,
    /// The other rows, each with its part.
    rows: Vec<(Order, Row)>,
    stale: Stale,
}

impl Stand {
    fn new(kind: Kind, went: Goes) -> Self {
        Self {
            kind,
            went,
            members: Vec::new(),
            settled: Settled::default(),
            summary: None,
            form: Form::Nothing,
            line: None,
            rows: Vec::new(),
            stale: Stale::All,
        }
    }

    fn top() -> Self {
        let mut top = Self::new(Kind::Top, Goes::Nowhere);
        top.settled.to = Some(Order::TOP);
        top
    }

    fn rows(&self) -> impl Iterator<Item = &Row> {
        self.line.iter().chain(self.rows.iter().map(|(_, row)| row))
    }

    /// Where among its parts the one at this place is.
    fn member(&self, at: Order) -> Option<usize> {
        self.members.binary_search_by_key(&at, |(at, _)| *at).ok()
    }

    fn folds(&self, at: Order) -> bool {
        self.form == Form::Line || matches!(self.form, Form::Marked(mark) if at <= mark)
    }

    fn line_candidate(&self) -> bool {
        self.summary.is_some() || matches!(self.form, Form::Marked(_))
    }

    /// The key of its line, if it is a stretch, drawn or not.
    fn stretch_key(&self) -> Option<Arc<str>> {
        let (_, first) = self.members.first()?;
        (self.kind == Kind::Stretch).then(|| fold::stretch_key(first).into())
    }

    fn has_rows(&self) -> bool {
        self.line.is_some() || !self.rows.is_empty()
    }

    /// How many of its rows, the line aside, this update leaves alone.
    fn kept_rows(&self) -> usize {
        match self.stale {
            Stale::No => self.rows.len(),
            Stale::After(to) => self.rows.partition_point(|(at, _)| *at <= to),
            Stale::All => 0,
        }
    }

    fn last(&self) -> Option<&Row> {
        self.rows.last().map(|(_, row)| row).or(self.line.as_ref())
    }

    /// Its first or last row, and whether this update compares it with the
    /// one before anyway.
    fn edge(&mut self, first: bool) -> Option<(&mut Row, bool)> {
        let kept = self.kept_rows();
        let stale = self.stale != Stale::No;
        let row = if first {
            0
        } else {
            self.rows.len().saturating_sub(1)
        };
        match &mut self.line {
            Some(line) if first || self.rows.is_empty() => Some((line, stale)),
            _ => self.rows.get_mut(row).map(|(_, held)| (held, row >= kept)),
        }
    }
}

/// A change to what a view shows that comes from its reader and not from the
/// chat.
#[derive(Clone, Debug)]
pub enum ViewChange {
    /// The settings of its level, or of another one.
    Level(Settings),
    /// The app's language changed. Use parts made in the new language.
    Language(chat_words::Language),
    /// The person opened or shut the stretch whose line has this key.
    Opened { key: Arc<str>, open: bool },
    /// What the person did to the stretches with these keys no longer
    /// counts: the settings alone say whether each is open.
    Forgotten(Vec<Arc<str>>),
    /// Whether the Fonso works. Send this right after making a view, even
    /// when false. The first value describes what is already happening; it
    /// never marks a new folded prefix. When new parts come at the same
    /// moment, say it with [`View::works_from_now`] before they do.
    Working(bool),
    /// Restore the folding history of a view rebuilt for the same pane.
    /// Send this before its first [`Self::Working`].
    Remembers(Memory),
}

/// Automatic folding history for a pane, not its reader's choices or the
/// chat's current working state. Get it from [`View::memory`].
#[derive(Clone, Debug)]
pub struct Memory {
    worked: bool,
    folded: Option<(Settings, Vec<Arc<str>>)>,
}

/// The rows of one list that shows a chat.
///
/// It has none until its first [`Self::update`] or [`Self::set`], whose
/// changes are then the whole list, as an app needs them.
#[derive(Clone, Debug)]
pub struct View {
    settings: Settings,
    language: chat_words::Language,
    /// What the person last did to each stretch, by its key, true for open.
    chosen: HashMap<Arc<str>, bool>,
    /// The chosen stretches that left the chat, the last one to go last.
    away: VecDeque<Arc<str>>,
    working: bool,
    told_working: bool,
    /// It has worked at some time since this view was made.
    worked: bool,
    /// The last part of the running stretch that stays under its shut line.
    /// By key, because the places may all be numbered anew.
    mark: Option<Arc<str>>,
    /// The parts' revision and the language the rows were made with.
    seen: Option<(u64, chat_words::Language)>,
    /// By the place of each stand's first part.
    stands: BTreeMap<Order, Stand>,
    /// The stretches with something to say for themselves.
    worded: BTreeSet<Order>,
    /// The last of them, and the stretch the Fonso works in or has worked in last.
    newest: Option<Order>,
    running: Option<Order>,
    /// The line that says the Fonso works, and the room at the end.
    tail: Vec<Row>,
}

/// Stands made again, up to the first stand after them.
struct Region {
    from: Order,
    to: Option<Order>,
    old: Vec<Row>,
}

impl Region {
    fn holds(&self, at: Order) -> bool {
        self.from <= at && self.to.is_none_or(|to| at < to)
    }
}

/// What one update did so far.
#[derive(Default)]
struct Pass {
    regions: Vec<Region>,
    /// The stretches with something to say that were made again or went, as
    /// they were, in order.
    stretches: Vec<Stand>,
    /// How many parts were gone over.
    parts: usize,
}

/// Stands being made, from one place on.
struct Run {
    language: chat_words::Language,
    /// The stand the last part went into, by its first part.
    stand: Option<(Order, Stand)>,
    /// Whether all its parts so far are settled.
    settling: bool,
    /// What its other parts did.
    open: Tally,
    went: Goes,
    done: Vec<(Order, Stand)>,
}

impl Run {
    fn new(stand: Option<(Order, Stand)>, went: Goes, language: chat_words::Language) -> Self {
        Self {
            language,
            stand,
            settling: true,
            open: Tally::default(),
            went,
            done: Vec::new(),
        }
    }

    /// Whether a part that goes into a stand of this kind begins it.
    fn begins(&self, kind: Kind) -> bool {
        kind == Kind::Alone
            || self
                .stand
                .as_ref()
                .is_none_or(|(_, stand)| stand.kind != kind)
    }

    /// Puts a part where it goes: into the last stand or a new one, or
    /// nowhere.
    fn step(&mut self, part: &Part, settings: &Settings) {
        let went = before(part, self.went);
        let kind = match goes(part, settings, &mut self.went) {
            Goes::Alone => Some(Kind::Alone),
            Goes::Apart => Some(Kind::Apart),
            Goes::Folded => Some(Kind::Stretch),
            Goes::Nowhere => None,
        };
        if let Some(kind) = kind
            && self.begins(kind)
        {
            self.close();
            self.stand = Some((part.at, Stand::new(kind, went)));
        }
        let Some((_, stand)) = &mut self.stand else {
            return;
        };
        self.settling &= !part.open;
        if kind.is_some() {
            stand.members.push((part.at, part.key.clone()));
            if stand.kind == Kind::Stretch {
                stand.summary = None;
                let tally = if self.settling {
                    &mut stand.settled.tally
                } else {
                    &mut self.open
                };
                tally.add(&part.counted);
            }
        }
        if self.settling {
            stand.settled.to = Some(part.at);
            stand.settled.members = stand.members.len();
            stand.settled.went = self.went;
        }
    }

    fn close(&mut self) {
        let open = std::mem::take(&mut self.open);
        self.settling = true;
        if let Some((at, mut stand)) = self.stand.take() {
            if stand.kind == Kind::Stretch && stand.summary.is_none() {
                let summary = stand.settled.tally.summary(&open, self.language);
                stand.summary = (!summary.phrases.is_empty()).then(|| Arc::new(summary));
            }
            self.done.push((at, stand));
        }
    }
}

/// Where a part goes under the settings. `went` is where the newest call
/// before it went, and is kept up to date.
fn goes(part: &Part, settings: &Settings, went: &mut Goes) -> Goes {
    *went = before(part, *went);
    let other_form = match part.hand_off {
        Some(HandOff::Line) => fold::hand_offs_in_full(settings),
        Some(HandOff::Sent) => !fold::hand_offs_in_full(settings),
        None => false,
    };
    if other_form {
        return Goes::Nowhere;
    }
    match &part.what {
        Thing::Item(item) => fold::item_goes(item, part.counted.kind, settings),
        Thing::Entry(entry) => fold::entry_goes(entry, part.counted.kind, settings, went),
    }
}

/// Where the newest call before `part` went, as far as the part may know:
/// what came with a result never belongs to a call of an earlier block.
fn before(part: &Part, went: Goes) -> Goes {
    match part.what {
        Thing::Entry(_) if !part.begins_work => went,
        _ => Goes::Nowhere,
    }
}

impl View {
    pub fn new(settings: Settings, language: chat_words::Language) -> Self {
        Self {
            settings,
            language,
            chosen: HashMap::new(),
            away: VecDeque::new(),
            working: false,
            told_working: false,
            worked: false,
            mark: None,
            seen: None,
            stands: BTreeMap::from([(Order::TOP, Stand::top())]),
            worded: BTreeSet::new(),
            newest: None,
            running: None,
            tail: Vec::new(),
        }
    }

    /// Takes a change of the chat. `parts` is the chat after it. A view that
    /// missed a change, or is given other parts than before, makes all its
    /// rows again, and names those that differ.
    pub fn update(&mut self, parts: &Parts, touched: &Touched) -> ChangeSet {
        self.keep_mark(parts);
        let mut pass = Pass::default();
        let revision = (parts.revision(), self.language);
        let next = self.seen == Some((touched.from, self.language)) && touched.to == revision.0;
        if next && !touched.all {
            let places: Vec<Order> = touched.places.iter().copied().collect();
            let mut at = 0;
            while at < places.len() {
                self.run(parts, &places, &mut at, &mut pass);
            }
        } else if next || self.seen != Some(revision) {
            self.anew(parts, &mut pass);
        }
        self.finish(parts, pass, &touched.redrawn)
    }

    /// Says whether the Fonso works, before the parts of the same moment come with [`Self::update`]. Otherwise the first step of a turn
    /// would join a line that is shut, and only what comes after it would stand below. The rows follow with the next [`Self::update`] or
    /// [`Self::set`].
    pub fn works_from_now(&mut self, working: bool) {
        if working
            && !self.working
            && self.told_working
            && self.settings.stretches == Stretches::Collapsed
            && self.mark.is_none()
            && let Some(stand) = self.newest.and_then(|at| self.stands.get(&at))
            && stand.form == Form::Line
            && stand
                .line
                .as_ref()
                .is_some_and(|line| !self.chosen.contains_key(&line.key))
        {
            self.mark = stand.members.last().map(|(_, key)| key.clone());
        }
        self.told_working = true;
        self.working = working;
        self.worked |= working;
    }

    /// Takes a change that comes from the view's reader.
    pub fn set(&mut self, parts: &Parts, change: ViewChange) -> ChangeSet {
        let mut pass = Pass::default();
        let mut anew = self.seen != Some((parts.revision(), self.language));
        match change {
            ViewChange::Level(settings) => {
                if self.settings != settings {
                    self.mark = None;
                }
                self.settings = settings;
                anew = true;
            }
            ViewChange::Language(language) => {
                anew |= self.language != language;
                self.language = language;
            }
            ViewChange::Opened { key, open } => {
                let stretch = self.stretch(parts, &key).map(|(at, _)| at);
                self.forget_mark(&key, &mut pass);
                self.chosen.insert(key, open);
                if !anew {
                    self.reconsider(stretch, &mut pass);
                }
            }
            ViewChange::Forgotten(keys) => {
                for key in keys {
                    self.forget_mark(&key, &mut pass);
                    self.away.retain(|away| *away != key);
                    if self.chosen.remove(&key).is_some() && !anew {
                        let stretch = self.stretch(parts, &key).map(|(at, _)| at);
                        self.reconsider(stretch, &mut pass);
                    }
                }
            }
            ViewChange::Working(working) => self.works_from_now(working),
            ViewChange::Remembers(memory) => {
                self.worked |= memory.worked;
                self.mark = memory
                    .folded
                    .filter(|(settings, _)| settings == &self.settings)
                    .and_then(|(_, keys)| {
                        keys.into_iter().rev().find(|key| parts.get(key).is_some())
                    });
                if !anew {
                    self.reconsider(self.running, &mut pass);
                }
            }
        }
        self.keep_mark(parts);
        if anew {
            pass.regions.clear();
            self.anew(parts, &mut pass);
        }
        self.finish(parts, pass, &BTreeSet::new())
    }

    /// Whether the Fonso has worked since this pane came into sight. Its
    /// latest work stays open if it stops without a word, until something
    /// else stands below it.
    ///
    /// To rebuild a view for a pane that stays in sight, use [`Self::memory`]
    /// instead of replaying working states.
    pub fn has_worked(&self) -> bool {
        self.worked
    }

    /// What to carry to a new view for the same pane. Send it with
    /// [`ViewChange::Remembers`], then send the chat's current working state.
    pub fn memory(&self) -> Memory {
        let folded = self
            .running
            .and_then(|at| self.stands.get(&at))
            .and_then(|stand| {
                let Form::Marked(mark) = stand.form else {
                    return None;
                };
                let keys = stand
                    .members
                    .iter()
                    .take_while(|(at, _)| *at <= mark)
                    .map(|(_, key)| key.clone())
                    .collect();
                Some((self.settings.clone(), keys))
            });
        Memory {
            worked: self.worked,
            folded,
        }
    }

    /// If the marked part was replaced, use the nearest surviving part that
    /// was folded before it, not something newly inserted in its place.
    fn keep_mark(&mut self, parts: &Parts) {
        let Some(mark) = self.mark.as_ref().filter(|key| parts.get(key).is_none()) else {
            return;
        };
        self.mark = [self.running, self.newest]
            .into_iter()
            .flatten()
            .find_map(|at| {
                let stand = self.stands.get(&at)?;
                let end = match stand.form {
                    Form::Marked(at) => {
                        let nth = stand.member(at)?;
                        (stand.members.get(nth)?.1 == *mark).then_some(nth)?
                    }
                    Form::Line if &stand.members.last()?.1 == mark => stand.members.len() - 1,
                    _ => return None,
                };
                stand
                    .members
                    .get(..end)?
                    .iter()
                    .rev()
                    .find(|(_, key)| parts.get(key).is_some())
                    .map(|(_, key)| key.clone())
            });
    }

    fn forget_mark(&mut self, key: &str, pass: &mut Pass) {
        if self.mark.is_some()
            && let Some(at) = self.running
            && self
                .stands
                .get(&at)
                .and_then(|stand| stand.line.as_ref())
                .is_some_and(|line| &*line.key == key)
        {
            self.mark = None;
            self.reconsider(Some(at), pass);
        }
    }

    /// The rows, top to bottom.
    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.stands.values().flat_map(Stand::rows).chain(&self.tail)
    }

    /// What the person last did to each stretch, by its line's key, true for
    /// open. A choice goes along with a stretch that goes on under a new key.
    /// It outlives a stretch that leaves the chat, which can come back: a
    /// reply that is written loses its parts where the stream had a gap, and
    /// is then sent from its start. The newest [`AWAY`] of those are kept.
    pub fn chosen(&self) -> &HashMap<Arc<str>, bool> {
        &self.chosen
    }

    /// The row that shows the part with this key: the part's own, or the line
    /// it is folded under. None for a part the settings hide.
    pub fn row_of(&self, parts: &Parts, key: &str) -> Option<&Row> {
        let at = parts.get(key)?.at;
        let (_, stand) = self.stands.range(..=at).next_back()?;
        stand.member(at)?;
        if stand.folds(at) {
            return stand.line.as_ref();
        }
        let row = stand.rows.binary_search_by_key(&at, |(at, _)| *at).ok()?;
        stand.rows.get(row).map(|(_, row)| row)
    }

    /// The names of the oldest and the newest entry ([`Part::entry`]) under
    /// the row with this key. None for a row that belongs to no entry.
    ///
    /// Under the line of a shut fold are all that are folded there. What the
    /// settings hide right above or below a row takes no room, so whoever sees
    /// the row has come past it, and it counts as being under the row, too.
    pub fn span<'a>(&self, parts: &'a Parts, key: &str) -> Option<(&'a str, &'a str)> {
        // Its own first and last part, and the parts of the rows beside it.
        let (first, last, above, below);
        let line = self.stretch(parts, key);
        if let Some((at, stand)) = line.filter(|(_, stand)| stand.line.is_some()) {
            first = at;
            above = self.end_before(at);
            match stand.form {
                Form::UnderLine => {
                    // Each thing under it has a row of its own.
                    last = at;
                    below = Bound::Included(at);
                }
                Form::Marked(mark) => {
                    last = mark;
                    below = stand
                        .rows
                        .first()
                        .map_or_else(|| self.start_after(at), |(next, _)| Bound::Excluded(*next));
                }
                _ => {
                    last = stand.members.last().map_or(at, |(at, _)| *at);
                    below = self.start_after(at);
                }
            }
        } else {
            let at = parts.get(key)?.at;
            let (from, stand) = self.stands.range(..=at).next_back()?;
            let row = stand.rows.binary_search_by_key(&at, |(at, _)| *at).ok()?;
            (first, last) = (at, at);
            above = match row.checked_sub(1).and_then(|row| stand.rows.get(row)) {
                Some((above, _)) => Bound::Excluded(*above),
                None if let Form::Marked(mark) = stand.form => Bound::Excluded(mark),
                None if stand.line.is_some() => Bound::Included(at),
                None => self.end_before(*from),
            };
            below = match stand.rows.get(row + 1) {
                Some((below, _)) => Bound::Excluded(*below),
                None => self.start_after(*from),
            };
        }
        parts.at(first)?.entry.as_ref()?;
        let named = |part: &'a Part| part.entry.as_deref();
        let oldest = parts.within((above, Bound::Included(last)));
        let newest = parts.within((Bound::Included(first), below)).rev();
        Some((
            oldest.filter_map(named).next()?,
            newest.filter_map(named).next()?,
        ))
    }

    /// The name of the entry with which the row with this key begins: that of
    /// the first thing under the line of a stretch, or of the row's own part.
    /// A heading such as "Yesterday" goes by it. What the settings hide right
    /// above a row counts in [`View::span`] and not here, because the row
    /// didn't begin with it. None for a row that belongs to no entry.
    pub fn first_entry<'a>(&self, parts: &'a Parts, key: &str) -> Option<&'a str> {
        let line = self.stretch(parts, key);
        let first = match line.filter(|(_, stand)| stand.line.is_some()) {
            Some((at, _)) => at,
            None => parts.get(key)?.at,
        };
        parts.at(first)?.entry.as_deref()
    }

    /// Where the parts begin that come after the last row before the stand at
    /// `at`.
    fn end_before(&self, at: Order) -> Bound<Order> {
        let before = self.row_before(at).and_then(|at| self.stands.get(&at));
        let last = before.and_then(|stand| {
            let row = stand.rows.last().map(|(at, _)| *at);
            row.or_else(|| stand.members.last().map(|(at, _)| *at))
        });
        last.map_or(Bound::Unbounded, Bound::Excluded)
    }

    /// Where the parts end that come before the first row after the stand at
    /// `at`.
    fn start_after(&self, at: Order) -> Bound<Order> {
        let mut after = self.stands.range((Bound::Excluded(at), Bound::Unbounded));
        let first = after.find_map(|(at, stand)| match stand.line {
            Some(_) => Some(*at),
            None => stand.rows.first().map(|(at, _)| *at),
        });
        first.map_or(Bound::Unbounded, Bound::Excluded)
    }

    /// The calls that name a view in the stretch whose line has this key, so
    /// that while the line is in sight their views and records are read to
    /// word it.
    pub fn calls_under<'a>(
        &self,
        parts: &'a Parts,
        line: &str,
    ) -> impl Iterator<Item = &'a Arc<Pinned>> {
        self.stretch(parts, line)
            .into_iter()
            .flat_map(|(_, stand)| {
                stand
                    .members
                    .iter()
                    .take_while(|(at, _)| !matches!(stand.form, Form::Marked(mark) if *at > mark))
            })
            .filter_map(|(at, _)| parts.at(*at)?.what.pinned())
    }

    /// The stretch whose line has this key.
    fn stretch(&self, parts: &Parts, line: &str) -> Option<(Order, &Stand)> {
        let first = line.strip_prefix(fold::STRETCH)?;
        let at = parts.get(first)?.at;
        let stand = self.stands.get(&at)?;
        (stand.kind == Kind::Stretch).then_some((at, stand))
    }

    /// Goes over the whole chat.
    fn anew(&mut self, parts: &Parts, pass: &mut Pass) {
        self.worded.clear();
        let stands = std::mem::take(&mut self.stands);
        self.stands.insert(Order::TOP, Stand::top());
        self.run(parts, &[Order::TOP], &mut 0, pass);
        if let Some(region) = pass.regions.last_mut() {
            region.old = stands.values().flat_map(Stand::rows).cloned().collect();
        }
        pass.stretches = stands.into_values().filter(Stand::line_candidate).collect();
    }

    /// Makes the stands again from the last settled place before
    /// `touched[next]` up to the first stand that is what it was with no
    /// touched part before it, and moves `next` past the touched parts it
    /// met.
    fn run(&mut self, parts: &Parts, touched: &[Order], next: &mut usize, pass: &mut Pass) {
        let first = touched.get(*next).copied().unwrap_or(Order::TOP);
        // The first part of a stand may now belong to the one before it.
        let from = self
            .stands
            .range(..first)
            .next_back()
            .map_or(Order::TOP, |(at, _)| *at);
        let mut old = Vec::new();
        let mut went = Vec::new();
        // What the stand gone on from said, and its parts that are gone over.
        let (mut said, mut rest) = (None, Vec::new());
        let held = self.stands.remove(&from).unwrap_or_else(Stand::top);
        let (mut run, start) = match held.settled.to.filter(|to| *to < first) {
            Some(to) => {
                let mut stand = held;
                said = stand.summary.clone().or_else(|| match &stand.line {
                    Some(Row {
                        what: What::Line { summary, .. },
                        ..
                    }) => Some(summary.clone()),
                    _ => None,
                });
                rest = stand.members.split_off(stand.settled.members);
                // A live reply can change without changing the entirely
                // settled stretch before it. Keep its already rendered line.
                if !rest.is_empty() {
                    stand.summary = None;
                }
                stand.stale = Stale::After(to);
                let went = stand.settled.went;
                (
                    Run::new(Some((from, stand)), went, self.language),
                    Bound::Excluded(to),
                )
            }
            // The chat's start holds no part, so it is always there.
            None if held.kind == Kind::Top => {
                let top = Some((from, Stand::top()));
                (
                    Run::new(top, Goes::Nowhere, self.language),
                    Bound::Excluded(from),
                )
            }
            // Nothing before its first part changed, nor did that part, so
            // it begins a stand again.
            None => {
                old.extend(held.rows().cloned());
                let run = Run::new(None, held.went, self.language);
                went.push(held);
                (run, Bound::Included(from))
            }
        };

        let kept = run
            .stand
            .as_ref()
            .map_or(0, |(_, stand)| stand.members.len());
        let mut to = None;
        // An item the last step gave a stand of its own.
        let mut alone = None;
        for part in parts.from(start) {
            while let Some(met) = touched.get(*next).filter(|at| **at < part.at) {
                // A part after the item went.
                alone = alone.filter(|at| met <= at);
                *next += 1;
            }
            let later = touched.get(*next).copied();
            if later != Some(part.at)
                && let Some(held) = self.stands.get(&part.at)
                && held.went == before(part, run.went)
                && run.begins(held.kind)
            {
                to = Some(part.at);
                break;
            }
            // Hidden parts after an item belong to its stand. When only the
            // item changed they are what they were, however many they are.
            if let Some(at) = alone.take()
                && let Some(held) = self.stands.get(&at)
                && held.kind == Kind::Alone
                && let Some((_, stand)) = &mut run.stand
            {
                let after = (Bound::Excluded(at), Bound::Unbounded);
                let end = self.stands.range(after).next().map(|(at, _)| *at);
                if later.is_none_or(|later| end.is_some_and(|end| end < later)) {
                    stand.settled = held.settled.clone();
                    to = end;
                    break;
                }
            }
            pass.parts += 1;
            run.step(part, &self.settings);
            alone = run
                .stand
                .as_ref()
                .filter(|(at, stand)| *at == part.at && stand.kind == Kind::Alone)
                .map(|(at, _)| *at);
        }
        run.close();
        if to.is_none() {
            *next = touched.len();
        }

        // The new stands take the place of the ones up to there.
        let mut region = Region { from, to, old };
        for at in self.stands_in(&region) {
            if let Some(stand) = self.stands.remove(&at) {
                region.old.extend(stand.rows().cloned());
                self.worded.remove(&at);
                went.push(stand);
            }
        }
        self.worded.remove(&from);
        for (at, stand) in run.done {
            if stand.summary.is_some() {
                self.worded.insert(at);
            }
            self.stands.insert(at, stand);
        }
        // Its line can have gone with the parts that said something.
        if said.is_some()
            && let Some(stand) = self.stands.get(&from).filter(|now| now.summary.is_none())
        {
            let mut before = Stand::new(Kind::Stretch, stand.went);
            before.summary = said;
            before.members = stand.members.iter().take(kept).cloned().collect();
            before.members.append(&mut rest);
            went.insert(0, before);
        }
        went.retain(Stand::line_candidate);
        pass.stretches.append(&mut went);
        pass.regions.push(region);
    }

    /// Finds the stretches that go on under a new key, because they have
    /// another first part now, and gives each new key the old one. The
    /// person's choice goes along, unless the new key has one of its own.
    ///
    /// A stretch goes on where any of its parts is. When several do in one,
    /// it is the first of them, and when one does in several, the first of
    /// those. One that keeps its key goes on as itself before all others, so
    /// that a line stays for whoever looks at it. A stretch with nothing to
    /// say has no line that could go on.
    ///
    /// Where none of a stretch's parts is in the chat any more, the choice
    /// waits for them to come back.
    fn go_on(&mut self, parts: &Parts, pass: &mut Pass) -> HashMap<Arc<str>, Arc<str>> {
        let mut goes_on = HashMap::new();
        let mut old = std::mem::take(&mut pass.stretches);
        if old.is_empty() {
            return goes_on;
        }
        // One that was only added to is the same stretch still, unless it had
        // no line before.
        let begins = |stand: &Stand| stand.stale == Stale::All || stand.form == Form::Notes;
        let mut new: Vec<&Stand> = pass
            .regions
            .iter()
            .flat_map(|region| self.stands_in(region))
            .filter_map(|at| {
                let stand = self.stands.get(&at)?;
                (begins(stand)
                    && (stand.summary.is_some() || self.mark_in(parts, at, stand).is_some()))
                .then_some(stand)
            })
            .collect();
        let keys = |stands: &mut dyn Iterator<Item = &Stand>| -> HashSet<Arc<str>> {
            stands.filter_map(Stand::stretch_key).collect()
        };
        let held = keys(&mut old.iter());
        let stay = keys(&mut new.iter().copied());
        let in_one = |stand: &Stand, of: &HashSet<Arc<str>>| {
            stand.stretch_key().is_some_and(|key| of.contains(&key))
        };
        old.retain(|stand| !in_one(stand, &stay));
        new.retain(|stand| !in_one(stand, &held));

        let was_in: HashMap<&str, usize> = old
            .iter()
            .enumerate()
            .flat_map(|(nth, stand)| stand.members.iter().map(move |(_, key)| (&**key, nth)))
            .collect();
        let mut taken = HashSet::new();
        for stand in new {
            let first = stand
                .members
                .iter()
                .filter_map(|(_, key)| was_in.get(&**key).copied())
                .filter(|nth| !taken.contains(nth))
                .min();
            if let Some(nth) = first
                && let (Some(key), Some(was)) = (
                    stand.stretch_key(),
                    old.get(nth).and_then(Stand::stretch_key),
                )
            {
                taken.insert(nth);
                goes_on.insert(key, was);
            }
        }
        for (key, was) in &goes_on {
            if let Some(open) = self.chosen.remove(was) {
                self.chosen.entry(key.clone()).or_insert(open);
            }
        }
        for (nth, stand) in old.iter().enumerate() {
            let gone = |(_, key): &(Order, Arc<str>)| parts.get(key).is_none();
            if !taken.contains(&nth)
                && stand.members.iter().all(gone)
                && let Some(key) = stand.stretch_key()
            {
                self.goes_away(parts, key);
            }
        }
        goes_on
    }

    /// Keeps the choice for a stretch that left the chat, in place of the one
    /// that has waited longest.
    fn goes_away(&mut self, parts: &Parts, key: Arc<str>) {
        if !self.chosen.contains_key(&key) {
            return;
        }
        self.away.retain(|away| *away != key);
        self.away.push_back(key);
        if self.away.len() <= AWAY {
            return;
        }
        // One that came back since isn't away any more.
        let here = |key: &str| {
            let first = key.strip_prefix(fold::STRETCH);
            first.is_some_and(|first| parts.get(first).is_some())
        };
        self.away.retain(|key| !here(key));
        if self.away.len() > AWAY
            && let Some(oldest) = self.away.pop_front()
        {
            self.chosen.remove(&oldest);
        }
    }

    fn stands_in(&self, region: &Region) -> Vec<Order> {
        let end = region.to.map_or(Bound::Unbounded, Bound::Excluded);
        self.stands
            .range((Bound::Included(region.from), end))
            .map(|(at, _)| *at)
            .collect()
    }

    /// The stretch the Fonso is in, or was in last: the one the chat ends on.
    fn runs_in(&self, parts: &Parts) -> Option<Order> {
        let waits = |stand: &Stand| {
            let first = stand.members.first().and_then(|(at, _)| parts.at(*at));
            matches!(first, Some(Part { what: Thing::Item(item), .. }) if fold::queued(item))
        };
        let (at, stand) = self.stands.iter().rev().find(|(_, stand)| !waits(stand))?;
        (self.worked && stand.kind == Kind::Stretch).then_some(*at)
    }

    fn mark_in(&self, parts: &Parts, at: Order, stand: &Stand) -> Option<Order> {
        if self.running != Some(at) {
            return None;
        }
        let mark = parts.get(self.mark.as_deref()?)?.at;
        stand.member(mark).map(|_| mark)
    }

    /// Which rows the stand has, as the settings, the person and the rest of
    /// the chat have it.
    fn form(&self, parts: &Parts, at: Order, stand: &Stand, key: Option<&str>) -> Form {
        match stand.kind {
            Kind::Top => Form::Nothing,
            Kind::Alone | Kind::Apart => Form::Bare,
            Kind::Stretch if let Some(mark) = self.mark_in(parts, at, stand) => Form::Marked(mark),
            Kind::Stretch if stand.summary.is_none() => Form::Notes,
            Kind::Stretch => {
                let chosen = key.and_then(|key| self.chosen.get(key)).copied();
                let (newest, running) = (self.newest == Some(at), self.running == Some(at));
                match fold::stands(self.settings.stretches, newest, running, chosen) {
                    None => Form::Nothing,
                    Some(How::Full) => Form::Bare,
                    Some(How::Line) => Form::Line,
                    Some(How::Open) => Form::UnderLine,
                }
            }
        }
    }

    /// Draws a stretch again if it no longer stands as it did, unless it is
    /// made again already.
    fn reconsider(&mut self, stretch: Option<Order>, pass: &mut Pass) {
        let Some(from) = stretch else { return };
        if !self.stands.contains_key(&from) || pass.regions.iter().any(|region| region.holds(from))
        {
            return;
        }
        let after = (Bound::Excluded(from), Bound::Unbounded);
        pass.regions.push(Region {
            from,
            to: self.stands.range(after).next().map(|(at, _)| *at),
            old: Vec::new(),
        });
    }

    /// Makes the rows of the stands that changed and finds what is new in
    /// them.
    fn finish(&mut self, parts: &Parts, mut pass: Pass, redrawn: &BTreeSet<Arc<str>>) -> ChangeSet {
        self.seen = Some((parts.revision(), self.language));
        // How a stretch stands depends on the rest of the chat in two ways
        // only: whether it is the newest, and whether the Fonso works in it.
        let newest = self.worded.last().copied();
        let running = self.runs_in(parts);
        let (was_newest, was_running) = (self.newest, self.running);
        (self.newest, self.running) = (newest, running);
        let goes_on = self.go_on(parts, &mut pass);
        if self.mark.is_some()
            && !running.is_some_and(|at| {
                self.stands.get(&at).is_some_and(|stand| {
                    self.mark_in(parts, at, stand).is_some()
                        && stand
                            .stretch_key()
                            .is_none_or(|line| !self.chosen.contains_key(&line))
                })
            })
        {
            self.mark = None;
        }
        if newest != was_newest {
            self.reconsider(was_newest, &mut pass);
            self.reconsider(newest, &mut pass);
        }
        if running != was_running {
            self.reconsider(was_running, &mut pass);
            self.reconsider(running, &mut pass);
        }
        let mut regions = pass.regions;
        regions.sort_by_key(|region| region.from);

        for region in &mut regions {
            let mut old = Vec::new();
            for at in self.stands_in(region) {
                pass.parts += self.draw(parts, at, &mut old);
            }
            old.append(&mut region.old);
            region.old = old;
        }
        let mut beside = Vec::new();
        for region in &regions {
            self.meet_neighbors(region, &mut beside);
        }

        let mut changing = Changing::default();
        for region in &regions {
            let new = self.new_rows(region);
            changing.compare(&region.old, new, redrawn);
        }
        // An only row is the first and the last of its stand.
        let mut named = BTreeSet::new();
        for (at, first) in beside {
            if let Some(stand) = self.stands.get_mut(&at)
                && let Some((row, _)) = stand.edge(first)
                && named.insert(row.key.clone())
            {
                changing.replace(row.clone());
            }
        }
        for region in &regions {
            for at in self.stands_in(region) {
                if let Some(stand) = self.stands.get_mut(&at) {
                    stand.stale = Stale::No;
                }
            }
        }
        self.draw_tail(&mut changing);
        ChangeSet {
            changes: changing.done(&goes_on),
            #[cfg(any(test, feature = "test-support"))]
            parts: pass.parts,
        }
    }

    /// Makes the stale rows of a stand and puts the ones they replace into
    /// `old`. The room above its first row and the status line of its last
    /// one are set when it meets its neighbors.
    fn draw(&mut self, parts: &Parts, at: Order, old: &mut Vec<Row>) -> usize {
        let Some(mut stand) = self.stands.remove(&at) else {
            return 0;
        };
        let key = stand.stretch_key();
        let mut form = self.form(parts, at, &stand, key.as_deref());
        let mut summary = stand.summary.clone();
        let mut visited = 0;
        if let Form::Marked(mark) = form {
            visited += self.settle_mark(parts, &mut stand, at, mark);
            let (folded, tallied) = self.marked_summary(parts, &stand, mark);
            visited += tallied;
            if folded.phrases.is_empty() {
                // No line can stand for parts that have nothing to say.
                self.mark = None;
                form = self.form(parts, at, &stand, key.as_deref());
            } else {
                summary = Some(folded);
            }
        }
        if form != stand.form {
            stand.stale = Stale::All;
        } else if stand.stale == Stale::No {
            // Its line is made again below, so it is compared, too.
            stand.stale = stand
                .members
                .last()
                .map_or(Stale::All, |(at, _)| Stale::After(*at));
        }
        let kept = stand.kept_rows();
        old.extend(stand.line.take());
        old.extend(stand.rows.drain(kept..).map(|(_, row)| row));
        stand.form = form;

        if let (Form::Line | Form::UnderLine | Form::Marked(_), Some(key), Some(summary)) =
            (form, &key, summary)
        {
            stand.line = Some(Row {
                language: self.language,
                key: key.clone(),
                above: Above::Room(Room::Apart),
                what: What::Line {
                    summary,
                    open: form == Form::UnderLine,
                },
                stretch: None,
                show_standing: true,
                stopped: false,
            });
        }
        let stretch = key.filter(|_| form == Form::UnderLine);
        let start = match form {
            Form::Marked(mark) => stand.members.partition_point(|(at, _)| *at <= mark),
            _ => 0,
        };
        let first = start.max(match stand.stale {
            Stale::No => stand.members.len(),
            Stale::After(to) => stand.members.partition_point(|(at, _)| *at <= to),
            Stale::All => 0,
        });
        let before = first
            .checked_sub(1)
            .filter(|nth| *nth >= start)
            .and_then(|nth| stand.members.get(nth));
        let before = before.and_then(|(at, _)| parts.at(*at));
        let mut in_block = before.is_some_and(|part| matches!(part.what, Thing::Entry(_)));
        for (nth, (at, _)) in stand.members.iter().enumerate().skip(first) {
            let Some(part) = parts.at(*at) else { continue };
            let what = match (&part.what, form) {
                (_, Form::Nothing | Form::Line) => break,
                (Thing::Item(item), Form::Notes) if fold::shows_without_a_line(item) => {
                    What::Item(item.clone())
                }
                (_, Form::Notes) => continue,
                (Thing::Item(item), _) => What::Item(item.clone()),
                (Thing::Entry(entry), _) => What::Entry(entry.clone()),
            };
            let above = if in_block && matches!(what, What::Entry(_)) {
                Above::SameBlock
            } else if nth == start && matches!(form, Form::UnderLine | Form::Marked(_)) {
                Above::Room(Room::UnderLine)
            } else {
                Above::Room(Room::Apart)
            };
            in_block = matches!(what, What::Entry(_));
            stand.rows.push((
                *at,
                Row {
                    language: self.language,
                    key: part.key.clone(),
                    above,
                    what,
                    stretch: stretch.clone(),
                    show_standing: true,
                    stopped: part.stopped,
                },
            ));
        }
        self.stands.insert(at, stand);
        visited
    }

    /// Once the line holds these parts, the next change below it can start
    /// after them, even if a part above was still expected to change.
    fn settle_mark(&self, parts: &Parts, stand: &mut Stand, from: Order, mark: Order) -> usize {
        let settled = &mut stand.settled;
        if settled.to.is_some_and(|to| to >= mark) {
            return 0;
        }
        let mut went = settled.to.map_or(stand.went, |_| settled.went);
        let start = settled.to.map_or(Bound::Included(from), Bound::Excluded);
        let mut visited = 0;
        for part in parts.within((start, Bound::Included(mark))) {
            visited += 1;
            if goes(part, &self.settings, &mut went) == Goes::Folded {
                settled.tally.add(&part.counted);
                settled.members += 1;
            }
        }
        settled.to = Some(mark);
        settled.went = went;
        visited
    }

    fn marked_summary(&self, parts: &Parts, stand: &Stand, mark: Order) -> (Arc<Summary>, usize) {
        // A step below the line doesn't change what the line says. Reuse its
        // summary without walking the folded parts again.
        if stand.form == Form::Marked(mark)
            && match stand.stale {
                Stale::No => true,
                Stale::After(to) => mark <= to,
                Stale::All => false,
            }
            && let Some(Row {
                what: What::Line { summary, .. },
                ..
            }) = &stand.line
        {
            return (summary.clone(), 0);
        }
        if stand.members.last().is_some_and(|(at, _)| *at == mark) {
            return (stand.summary.clone().unwrap_or_default(), 0);
        }
        if stand.settled.to == Some(mark) {
            return (
                Arc::new(
                    stand
                        .settled
                        .tally
                        .summary(&Tally::default(), self.language),
                ),
                0,
            );
        }
        let mut tally = Tally::default();
        let mut visited = 0;
        for (at, _) in stand.members.iter().take_while(|(at, _)| *at <= mark) {
            if let Some(part) = parts.at(*at) {
                visited += 1;
                tally.add(&part.counted);
            }
        }
        (
            Arc::new(tally.summary(&Tally::default(), self.language)),
            visited,
        )
    }

    /// The nearest stand with a row before `at`. Two stands without one never
    /// follow each other: only stretches can have none, and what is folded
    /// after a stretch joins it.
    fn row_before(&self, at: Order) -> Option<Order> {
        let mut stands = self.stands.range(..at).rev();
        stands
            .find(|(_, stand)| stand.has_rows())
            .map(|(at, _)| *at)
    }

    /// Gives each row in `region`, and the one on each side of it, what
    /// depends on the row beside it. A row outside that changes by it goes
    /// into `beside`: its stand, and whether it is the first row there.
    ///
    /// Only the first and the last row of a stand have such a neighbor: a
    /// prompt and a message the person wrote always stand alone.
    fn meet_neighbors(&mut self, region: &Region, beside: &mut Vec<(Order, bool)>) {
        let mut above = self.row_before(region.from);
        let mut stands = self.stands_in(region);
        stands.retain(|at| self.stands.get(at).is_some_and(Stand::has_rows));
        let after = region.to.and_then(|to| {
            let mut after = self.stands.range(to..);
            after.find(|(_, stand)| stand.has_rows()).map(|(at, _)| *at)
        });
        for at in stands.into_iter().chain(after).map(Some) {
            self.meet(above, at, beside);
            above = at;
        }
        if after.is_none() {
            self.meet(above, None, beside);
        }
    }

    fn meet(&mut self, above: Option<Order>, at: Option<Order>, beside: &mut Vec<(Order, bool)>) {
        let item = |row: Option<&Row>| match row.map(|row| &row.what) {
            Some(What::Item(item)) => Some(item.clone()),
            _ => None,
        };
        let stand = |at: Option<Order>| self.stands.get(&at?);
        let before = item(stand(above).and_then(Stand::last));
        let this = item(stand(at).and_then(|stand| stand.rows().next()));
        if let Some(at) = at
            && let Some((row, compared)) = self.stands.get_mut(&at).and_then(|s| s.edge(true))
        {
            let room = Above::Room(beside_a_prompt(this.as_deref(), before.as_deref()));
            if row.above != room {
                row.above = room;
                if !compared {
                    beside.push((at, true));
                }
            }
        }
        if let Some(at) = above
            && let Some((row, compared)) = self.stands.get_mut(&at).and_then(|s| s.edge(false))
        {
            let shows = !wait_alike(before.as_deref(), this.as_deref());
            if row.show_standing != shows {
                row.show_standing = shows;
                if !compared {
                    beside.push((at, false));
                }
            }
        }
    }

    /// The rows made for `region`, each with the key of the row before it.
    fn new_rows(&self, region: &Region) -> Vec<(Option<Arc<str>>, Row)> {
        let key = |row: &Row| row.key.clone();
        let mut above = self
            .row_before(region.from)
            .and_then(|at| self.stands.get(&at)?.last())
            .map(key);
        let mut rows = Vec::new();
        for at in self.stands_in(region) {
            let Some(stand) = self.stands.get(&at) else {
                continue;
            };
            let kept = stand.kept_rows();
            if let Some(line) = &stand.line {
                rows.push((above.replace(line.key.clone()), line.clone()));
            }
            if let Some((_, last)) = stand.rows.get(..kept).and_then(|rows| rows.last()) {
                above = Some(key(last));
            }
            for (_, row) in stand.rows.iter().skip(kept) {
                rows.push((above.replace(row.key.clone()), row.clone()));
            }
        }
        rows
    }

    /// The rows after everything that stands in the chat.
    fn draw_tail(&mut self, changing: &mut Changing) {
        let last = self.stands.values().rev().find_map(Stand::last);
        let mut above = last.map(|row| row.key.clone());
        let row = |key: &str, above: Room, what: What| Row {
            language: self.language,
            key: key.into(),
            above: Above::Room(above),
            what,
            stretch: None,
            show_standing: true,
            stopped: false,
        };
        let now = self.working.then(|| {
            let room = beside_a_prompt(None, last.and_then(Row::item));
            row("now", room, What::Now(fold::now(&self.settings)))
        });
        let room = under_the_last_row(self.working, last.is_some(), &self.settings);
        let tail: Vec<Row> = now
            .into_iter()
            .chain([row("end", room, What::End)])
            .collect();
        let new = tail
            .iter()
            .map(|row| (above.replace(row.key.clone()), row.clone()))
            .collect();
        changing.compare(&self.tail, new, &BTreeSet::new());
        self.tail = tail;
    }
}

#[cfg(test)]
impl View {
    /// Whether the part with this key is in a stretch, open or not.
    pub(super) fn in_stretch(&self, parts: &Parts, key: &str) -> bool {
        let at = parts.get(key).map(|part| part.at);
        at.and_then(|at| self.stands.range(..=at).next_back())
            .is_some_and(|(_, stand)| stand.kind == Kind::Stretch)
    }

    /// Each stretch with a line, by the line's key, and the keys of its parts.
    pub(super) fn lines(&self) -> Vec<(Arc<str>, Vec<Arc<str>>)> {
        let parts = |stand: &Stand| stand.members.iter().map(|(_, key)| key.clone()).collect();
        self.stands
            .values()
            .filter_map(|stand| Some((stand.line.as_ref()?.key.clone(), parts(stand))))
            .collect()
    }
}
