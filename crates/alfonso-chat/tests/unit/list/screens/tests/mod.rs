//! Screens on one chat or several, played as an app plays them: what a screen
//! has in sight goes to [`Chats`] and [`Screens`], the questions of [`Chats`] go
//! to a computer that has the chat, and after every pass each screen takes the
//! changes into rows of its own.
//!
//! [`Desk::passes`] holds what is true after every pass: the rows made by the
//! changes are the ones made from the top, nothing that showed goes or changes
//! its place unless the chat itself took it back, and a screen that isn't named
//! has nothing new. [`Both`] holds that a pass which looks only at what grew does
//! what one over the whole list does.
//!
//! Each rule of [`super`] is held by the tests named after its number, in
//! [`rules`], and by the played chats in [`recorded`] and [`moving`].

mod both;
mod costs;
mod made_up;
mod moving;
mod older;
mod recorded;
mod rules;
mod sees;
mod words;

use std::collections::BTreeSet;

use occipital_chat_list::{Answer, Entry, Growth, Kind, State, Stretch, Taken};
use serde_json::json;

use self::both::Both;
use super::*;
use crate::chat_levels::Level;
use crate::list::chats::Room;
use crate::list::follow::{Ask, AskId, Event, Found, Limits, Of, Target, What};
use crate::list::making::tests::{
    App, answer, apply, call, entry, in_state, person, reply, same, setting,
};
use crate::list::shown::tests::{unsent, withdrawn, writes};
use crate::list::shown::{Edge, stretches};
use crate::list::thing::{key, line};
use crate::rows::items::LineTone;
use crate::rows::steps::{self, Row, ViewChange};

const FRAME: Duration = Duration::from_millis(16);
/// Within so many frames everything shows that waits.
const ALL: usize = 80;

const ROOM: Room = Room {
    watched: 3,
    held: 5,
    chat: Limits {
        read: 6,
        ahead: 3,
        held: 10_000,
    },
};

fn chat(name: &str) -> Key {
    ("pi".into(), name.into())
}

/// The computer that has a chat, and answers what is asked about it.
struct Computer {
    has: Held,
    as_of: u64,
    /// A watch's opening brings at least so many entries.
    brings: usize,
    log: String,
}

impl Computer {
    fn new(entries: Vec<Entry>) -> Self {
        let mut opened = answer(1);
        opened.stretches = vec![Stretch::default()];
        opened.entries = entries;
        Self::opened(&opened)
    }

    fn opened(opened: &Answer) -> Self {
        let mut has = Held::new();
        assert_eq!(has.opened(opened), Taken::Done);
        Self {
            has,
            as_of: opened.as_of,
            brings: 0,
            log: opened.log.clone(),
        }
    }

    fn entries(&self, view: View) -> Vec<Entry> {
        let runs = self.has.runs(view);
        let entries = runs.iter().flat_map(|run| &run.entries);
        entries.map(|entry| (*entry).clone()).collect()
    }

    /// `up` entries above the place `at`, and `down` from there on. No place is
    /// the chat's end.
    fn part(&self, view: View, at: Option<&str>, up: usize, down: usize) -> Answer {
        let all = self.entries(view);
        let middle = at.map_or(all.len(), |at| {
            all.partition_point(|entry| *entry.place < *at)
        });
        let first = middle.saturating_sub(up);
        let end = (middle + down).min(all.len());
        let place = |at: usize| all.get(at).map(|entry| entry.place.clone());
        let given = at.map(str::to_owned);
        let from = match (first, up) {
            (0, 1..) => None,
            (_, 0) => given.clone(),
            _ => place(first),
        };
        let before = match down {
            0 => given,
            _ => place(end),
        };
        let mut part = answer(self.as_of);
        part.view = view;
        part.entries = all[first..end].to_vec();
        if before.is_none() {
            part.entries.extend(self.has.chat().cloned());
        }
        part.stretches = vec![Stretch::new(from, before)];
        part
    }

    fn says(&self, what: &What) -> Answer {
        let mut said = self.answers(what);
        said.log.clone_from(&self.log);
        said
    }

    fn answers(&self, what: &What) -> Answer {
        match what {
            What::Watch {
                view,
                entries,
                after,
            } => match after {
                Some((log, after)) if *log == self.log && *after == self.as_of => {
                    let mut same = answer(self.as_of);
                    same.view = *view;
                    same.after = Some(*after);
                    same
                }
                _ => self.part(*view, None, self.brings.max(*entries as usize), 0),
            },
            What::Read { view, entries, of } => {
                let count = *entries as usize;
                match of {
                    Of::Before(place) => self.part(*view, Some(place), count, 0),
                    Of::From(place) => self.part(*view, Some(place), 0, count),
                    Of::Around(target) => {
                        let (Target::Entry(name) | Target::Message(name) | Target::Call(name)) =
                            target;
                        let all = self.entries(View::Full);
                        let is_it = |one: &&Entry| match target {
                            Target::Entry(id) => one.id == *id,
                            Target::Message(name) => one.message.as_ref() == Some(name),
                            Target::Call(key) => one.content.get("callKey") == Some(&json!(key)),
                        };
                        let Some(found) = all.iter().find(is_it) else {
                            let mut never = answer(self.as_of);
                            never.never_seen = vec![name.clone()];
                            return never;
                        };
                        self.part(*view, Some(&found.place), count / 2, count - count / 2)
                    }
                    Of::Entries(names) => {
                        let mut named = answer(self.as_of);
                        named.entries = names
                            .iter()
                            .map(|name| match self.has.entry(name) {
                                Some(entry) => entry.clone(),
                                None => withdrawn(name),
                            })
                            .collect();
                        named
                    }
                }
            }
        }
    }

    /// Something changes, and this is what the watch says of it.
    fn changes(&mut self, mut entries: Vec<Entry>, growth: Vec<(&str, &str)>) -> Answer {
        let mut notice = answer(self.as_of + 1);
        notice.log.clone_from(&self.log);
        notice.after = Some(self.as_of);
        for entry in &mut entries {
            entry.rev = notice.as_of;
        }
        notice.entries = entries;
        let growth = growth.into_iter().map(|(id, more)| {
            let onto = self.has.entry(id).expect("a text").rev;
            Growth::new(id, notice.as_of, onto, more)
        });
        notice.growth = growth.collect();
        self.hears(&notice);
        notice
    }

    /// The chat has moved to another computer: everything has another name and
    /// another place there.
    fn moves(&mut self) {
        let mut entries = self.entries(View::Full);
        for entry in &mut entries {
            entry.id.push('\'');
            entry.place.insert(0, '5');
            entry.rev = 1;
        }
        let mut opened = answer(1);
        opened.log = "other".into();
        opened.stretches = vec![Stretch::default()];
        opened.entries = entries;
        *self = Self {
            log: opened.log.clone(),
            ..Self::opened(&opened)
        };
    }

    fn hears(&mut self, notice: &Answer) {
        assert_eq!(self.has.noticed(notice), Taken::Done);
        self.as_of = notice.as_of;
    }
}

/// What the app knows beside a chat.
struct Known {
    setting: Setting,
    app: App,
    unsent: Vec<Unsent>,
    /// What stands at the end of a turn that is over.
    ending: Option<Arc<Item>>,
}

impl Beside for Known {
    fn setting(&self) -> &Setting {
        &self.setting
    }

    fn outside(&self) -> &dyn Outside {
        &self.app
    }

    fn unsent(&self) -> &[Unsent] {
        &self.unsent
    }

    fn ending(&self, now: &Now) -> Option<Arc<Item>> {
        now.ending_run()?;
        self.ending.clone()
    }
}

/// A pane, by what it needs of a [`Drawn`].
struct Pane {
    /// Its rows, and the list that only their changes keep up to date.
    rows: steps::View,
    list: Vec<Row>,
    level: Level,
    taken: u64,
    works: bool,
    /// The key of the first row in sight. `None` at the end of its rows.
    top: Option<Arc<str>>,
    /// More follows below its rows.
    more: bool,
    /// How many rows are in sight.
    height: usize,
    /// The number of the last change it missed was too far back.
    missed: usize,
}

impl Pane {
    fn new(level: Level) -> Self {
        Self {
            rows: steps::View::new(level.view(), alfonso_chat_facts::Language::English),
            list: Vec::new(),
            level,
            taken: 0,
            works: false,
            top: None,
            more: false,
            height: 4,
            missed: 0,
        }
    }

    /// The first and the last row in sight.
    fn in_sight(&self) -> Option<(usize, usize)> {
        let last = self.list.len().checked_sub(1)?;
        let top = self.top.as_ref();
        let top = top.map(|top| self.place(top));
        Some(match top {
            Some(top) => (top, (top + self.height - 1).min(last)),
            None => ((last + 1).saturating_sub(self.height), last),
        })
    }

    fn place(&self, key: &str) -> usize {
        let at = self.list.iter().position(|row| *row.key == *key);
        at.unwrap_or_else(|| panic!("the row {key} at the top went away"))
    }

    fn sees(&self, drawn: &Drawn) -> Sees {
        let in_sight = self.in_sight();
        let key = |at: usize| &*self.list[at].key;
        let in_sight = in_sight.map(|(first, last)| (key(first), key(last)));
        drawn.sees(&self.rows, in_sight, self.top.is_none())
    }

    /// Moves by so many rows. At the last one it stands at the end, and goes
    /// along with it, unless the chat goes on below.
    fn scrolls(&mut self, by: isize) {
        let Some((first, _)) = self.in_sight() else {
            return;
        };
        let end = self.list.len().saturating_sub(self.height);
        let to = first.saturating_add_signed(by).min(end);
        self.top = (to < end || self.more).then(|| self.list[to].key.clone());
    }

    /// Takes what changed, as a pane does after each pass.
    fn takes(&mut self, drawn: &Drawn) {
        self.more = drawn.shown().below() == Edge::More;
        let (touched, all) = drawn.since(self.taken);
        self.missed += usize::from(!all);
        let parts = drawn.shown().making().parts();
        let mut changes = Vec::new();
        if !all || !touched.is_empty() {
            changes.extend(self.rows.update(parts, &touched).changes);
        }
        if self.list.is_empty() || self.works != drawn.works() {
            self.works = drawn.works();
            let working = ViewChange::Working(self.works);
            changes.extend(self.rows.set(parts, working).changes);
        }
        self.taken = drawn.number();
        let before: Vec<Arc<str>> = self.list.iter().map(|row| row.key.clone()).collect();
        for change in changes {
            if let steps::Change::Put { row, was, .. } = &change
                && was.is_some()
                && *was == self.top
            {
                self.top = Some(row.key.clone());
            }
            apply(&mut self.list, change);
        }
        // The row at the top can be taken back. The one below it is there then.
        if let Some(top) = &self.top
            && self.list.iter().all(|row| row.key != *top)
        {
            let has = |key: &&Arc<str>| self.list.iter().any(|row| row.key == **key);
            let below = before.iter().skip_while(|key| *key != top);
            self.top = below.clone().find(has).cloned();
        }
        let mut anew = steps::View::new(self.level.view(), alfonso_chat_facts::Language::English);
        anew.set(parts, ViewChange::Remembers(self.rows.memory()));
        anew.set(parts, ViewChange::Working(self.works));
        let anew: Vec<Row> = anew.rows().cloned().collect();
        same("rows by their changes", &self.list, &anew);
    }
}

/// What a screen drew before a pass.
struct Before {
    id: u64,
    number: u64,
    works: bool,
    /// Each part with its entry and what it said.
    parts: Vec<(Arc<str>, Option<Arc<str>>, String)>,
    /// The keys of the parts under the rows in sight.
    in_sight: Vec<Arc<str>>,
}

struct Desk {
    chats: Chats,
    screens: Both,
    computers: HashMap<Key, Computer>,
    known: HashMap<Key, Known>,
    watches: HashMap<Key, AskId>,
    /// What was asked for and isn't answered yet.
    reads: Vec<(Key, Ask)>,
    /// Reads are answered at once.
    answers: bool,
    found: Option<Found>,
    panes: BTreeMap<Screen, Pane>,
    now: Instant,
    /// The two clocks of the app, in milliseconds.
    clock: u64,
    unix: i64,
    /// Whether each pass is checked. A check goes over whole chats.
    checks: bool,
}

impl Desk {
    fn new(room: Room) -> Self {
        Self {
            chats: Chats::new(room),
            screens: Both::new(),
            computers: HashMap::new(),
            known: HashMap::new(),
            watches: HashMap::new(),
            reads: Vec::new(),
            answers: true,
            found: None,
            panes: BTreeMap::new(),
            now: Instant::now(),
            clock: 0,
            unix: 1_000_000,
            checks: true,
        }
    }

    fn has(&mut self, name: &str, computer: Computer) {
        self.computers.insert(chat(name), computer);
        let known = Known {
            setting: setting(),
            app: App::default(),
            unsent: Vec::new(),
            ending: None,
        };
        self.known.insert(chat(name), known);
    }

    /// One chat with these entries, and nobody looks yet.
    fn of(entries: Vec<Entry>) -> Self {
        let mut desk = Self::new(ROOM);
        desk.has("a", Computer::new(entries));
        desk
    }

    fn a(&mut self) -> &mut Computer {
        self.computers.get_mut(&chat("a")).unwrap()
    }

    fn known(&mut self) -> &mut Known {
        self.known.get_mut(&chat("a")).unwrap()
    }

    /// Does what [`Chats`] said.
    fn does(&mut self, steps: Vec<Step>) {
        self.screens.answered(&steps, self.unix);
        for Step { chat, output } in steps {
            if self
                .watches
                .get(&chat)
                .is_some_and(|id| output.drop.contains(id))
            {
                self.watches.remove(&chat);
            }
            self.reads.retain(|(_, ask)| !output.drop.contains(&ask.id));
            if output.found.is_some() {
                self.found = output.found;
            }
            for ask in output.asks {
                match ask.what {
                    What::Watch { .. } => {
                        self.watches.insert(chat.clone(), ask.id);
                        let said = self.computers[&chat].says(&ask.what);
                        self.tells(&chat, Event::Notice(ask.id, bytes(&said)));
                    }
                    What::Read { .. } => self.reads.push((chat.clone(), ask)),
                }
            }
        }
        while self.answers && !self.reads.is_empty() {
            self.answers_one();
        }
    }

    /// The watch ends, and is opened again.
    fn opens_again(&mut self) {
        let id = self.watches.remove(&chat("a")).unwrap();
        self.tells(&chat("a"), Event::Ended(id, Ok(())));
        self.clock += 2_000;
        self.tells(&chat("a"), Event::Tick);
    }

    fn answers_one(&mut self) {
        let (chat, ask) = self.reads.remove(0);
        let said = self.computers[&chat].says(&ask.what);
        self.tells(&chat, Event::Answer(ask.id, Ok(bytes(&said))));
    }

    fn tells(&mut self, chat: &Key, event: Event) {
        let steps = self.chats.handle(chat, event, self.clock);
        self.does(steps);
    }

    /// The watch of the chat says this.
    fn notices(&mut self, name: &str, notice: &Answer) {
        if let Some(id) = self.watches.get(&chat(name)) {
            let event = Event::Notice(*id, bytes(notice));
            self.tells(&chat(name), event);
        }
    }

    /// Entries of the chat `a` are new or changed.
    fn changes(&mut self, entries: Vec<Entry>) {
        let notice = self.a().changes(entries, Vec::new());
        self.notices("a", &notice);
    }

    fn grows(&mut self, id: &str, more: &str) {
        let notice = self.a().changes(Vec::new(), vec![(id, more)]);
        self.notices("a", &notice);
    }

    fn draws(name: &str, level: Level, part: Part) -> Draws {
        Draws {
            of: Reading::own(&chat(name)),
            view: match level.view().shows_no_work() {
                true => View::Simple,
                false => View::Full,
            },
            thinking: level == Level::Everything,
            part,
        }
    }

    /// A pane shows the chat.
    fn shows(&mut self, screen: u64, name: &str, level: Level, part: Part) {
        let draws = Self::draws(name, level, part);
        let between = match &draws.part {
            Part::End => None,
            Part::Around(id) => Some((id.clone(), id.clone())),
        };
        let sees = Sees {
            view: draws.view,
            at_end: draws.part == Part::End,
            between,
        };
        let screen = Screen(screen);
        let mut pane = Pane::new(level);
        pane.top = self.panes.get(&screen).and_then(|pane| pane.top.clone());
        if draws.part == Part::End {
            pane.top = None;
        }
        self.panes.insert(screen, pane);
        let steps = self
            .chats
            .show(screen, &draws.of.chat, sees, || None, self.clock);
        self.does(steps);
        self.screens.shows(screen, draws);
    }

    /// A pane goes to an entry of the chat, as it does for a link.
    fn goes(&mut self, screen: u64, name: &str, level: Level, id: &str) {
        self.shows(screen, name, level, Part::End);
        self.tells(&chat(name), Event::Find(Target::Entry(id.into())));
        assert_eq!(self.found.take(), Some(Found::Here(id.into())));
        self.shows(screen, name, level, Part::Around(id.into()));
        self.passes();
        let drawn = self.screens.of(Screen(screen)).unwrap();
        let part = drawn.shown().part_of(&Target::Entry(id.into()));
        let top = part.and_then(|part| {
            let pane = &self.panes[&Screen(screen)];
            let parts = drawn.shown().making().parts();
            pane.rows.row_of(parts, part).map(|row| row.key.clone())
        });
        self.panes.get_mut(&Screen(screen)).unwrap().top = top;
    }

    /// The pane that left comes back to where it stood.
    fn returns(&mut self, screen: u64, draws: Draws) {
        let screen = Screen(screen);
        let sees = Sees {
            view: draws.view,
            at_end: true,
            between: None,
        };
        let steps = self
            .chats
            .show(screen, &draws.of.chat, sees, || None, self.clock);
        self.does(steps);
        self.screens.shows(screen, draws);
    }

    fn leaves(&mut self, screen: u64) {
        let steps = self.chats.leave(Screen(screen), self.clock);
        self.does(steps);
        self.screens.leaves(Screen(screen));
    }

    fn pane(&mut self, screen: u64) -> &mut Pane {
        self.panes.get_mut(&Screen(screen)).unwrap()
    }

    fn drawn(&self, screen: u64) -> &Drawn {
        self.screens.of(Screen(screen)).expect("it is drawn")
    }

    /// The names of the entries that show on a screen, from the top.
    fn ids(&self, screen: u64) -> Vec<String> {
        let parts = self.drawn(screen).shown().making().parts().iter();
        let ids = parts.filter_map(|part| part.entry.as_deref());
        ids.map(str::to_owned).collect()
    }

    /// Each screen says what it has in sight.
    fn looks(&mut self) {
        let screens: Vec<Screen> = self.panes.keys().copied().collect();
        for screen in screens {
            let Some(drawn) = self.screens.of(screen) else {
                continue;
            };
            let sees = self.panes[&screen].sees(drawn);
            let key = self.screens.draws(screen).unwrap().of.chat.clone();
            self.screens.sees(screen, &sees);
            let steps = self.chats.show(screen, &key, sees, || None, self.clock);
            self.does(steps);
        }
    }

    fn before(&self, screen: Screen) -> Option<Before> {
        let drawn = self.screens.of(screen)?;
        let pane = &self.panes[&screen];
        let parts = drawn.shown().making().parts();
        let mut in_sight = Vec::new();
        if let Some((first, last)) = pane.in_sight() {
            let keys: BTreeSet<&str> = pane.list[first..=last]
                .iter()
                .map(|row| &*row.key)
                .collect();
            let shows = |key: &str| {
                let row = pane.rows.row_of(parts, key);
                row.is_some_and(|row| keys.contains(&*row.key))
            };
            let seen = parts.iter().filter(|part| shows(&part.key));
            in_sight.extend(seen.map(|part| part.key.clone()));
        }
        let parts = parts.iter();
        let parts = parts.map(|part| {
            let says = format!("{:?}", part.what);
            (part.key.clone(), part.entry.clone(), says)
        });
        Some(Before {
            id: drawn.id,
            number: drawn.number(),
            works: drawn.works(),
            parts: parts.collect(),
            in_sight,
        })
    }

    /// One pass, after which every pane takes the changes.
    fn passes(&mut self) -> Passed {
        let screens: Vec<Screen> = match self.checks {
            true => self.panes.keys().copied().collect(),
            false => Vec::new(),
        };
        // One that was sent elsewhere shows something else.
        let stays = |screen: &Screen| {
            let one = self.screens.screens.get(screen);
            one.is_some_and(|one| !one.goes)
        };
        let before: Vec<_> = screens
            .into_iter()
            .filter(stays)
            .map(|screen| (screen, self.before(screen)))
            .collect();
        let known = &self.known;
        let beside = |of: &Reading| known.get(&of.chat).map(|known| known as &dyn Beside);
        let passed = self.screens.pass(&self.chats, beside, self.now);
        for (screen, pane) in &mut self.panes {
            if self.checks
                && let Some(drawn) = self.screens.of(*screen)
            {
                pane.takes(drawn);
            }
        }
        for (screen, before) in before {
            if let Some(before) = before {
                self.keeps(screen, &before, &passed);
            }
        }
        for moved in &passed.moved {
            assert!(passed.changed.contains(moved), "{moved:?}");
        }
        passed
    }

    /// Nothing that a screen showed is gone or stands elsewhere, but for what
    /// the chat took back or what isn't held any more.
    fn keeps(&self, screen: Screen, before: &Before, passed: &Passed) {
        let Some(drawn) = self.screens.of(screen) else {
            return;
        };
        let is_same = drawn.id == before.id;
        if !passed.changed.contains(&screen) {
            assert!(is_same, "{screen:?} isn't told that it moved");
            assert_eq!(drawn.number(), before.number, "{screen:?} isn't told");
            assert_eq!(drawn.works(), before.works, "{screen:?} isn't told");
            return;
        }
        if is_same {
            assert!(drawn.number() >= before.number);
        }
        let draws = self.screens.draws(screen).unwrap();
        let held = self.chats.of(&draws.of.chat).unwrap().held();
        let parts = drawn.shown().making().parts();
        let now: HashMap<&str, String> = parts
            .iter()
            .map(|part| (&*part.key, format!("{:?}", part.what)))
            .collect();
        let has_moved = passed.moved.contains(&screen);
        // Where something in the middle was let go, a part of the chat has what is
        // on its side of the hole.
        let runs = held.runs(draws.view);
        let has_a_hole = stretches(&runs).count() > 1;
        let shows = parts
            .iter()
            .filter_map(|part| held.entry(part.entry.as_deref()?));
        let places: Vec<&str> = shows.map(|entry| &*entry.place).collect();
        let (first, last) = (places.first().copied(), places.last().copied());
        for (part, entry, says) in &before.parts {
            let entry = entry.as_deref().map(|id| (id, held.entry(id)));
            match now.get(&**part) {
                Some(now) => {
                    if has_moved {
                        assert_eq!(now, says, "{part} looks different where it moved to");
                    }
                }
                None => {
                    let is_gone = match entry {
                        // How the turn ended.
                        None => true,
                        Some((_, None)) => true,
                        Some((id, Some(entry))) => {
                            let at = Some(&*entry.place);
                            let is_beyond = has_a_hole && (at < first || at > last);
                            let is_hidden = draws.view == View::Simple && !entry.simple;
                            is_hidden
                                || *key(id, entry.kind) != *part.trim_end_matches(":fallback")
                                || part.ends_with(":fallback")
                                || entry.text().is_none_or(|text| text.trim().is_empty())
                                || is_beyond
                        }
                    };
                    assert!(is_gone, "{screen:?}: {part} went away");
                    let is_there = entry.is_some_and(|(_, entry)| entry.is_some());
                    let in_sight = before.in_sight.contains(part) && is_there;
                    assert!(!(in_sight && has_a_hole), "{part} was in sight");
                }
            }
        }
        // A message that waits gets a place further up once it is read.
        let moves = |id: Option<&str>| {
            let entry = id.and_then(|id| held.entry(id));
            entry.is_none_or(|entry| entry.kind == Kind::Person)
        };
        let old = before.parts.iter();
        let old = old.filter(|(part, id, _)| now.contains_key(&**part) && !moves(id.as_deref()));
        let old: Vec<&str> = old.map(|(part, ..)| &**part).collect();
        let had: BTreeSet<&str> = old.iter().copied().collect();
        let new = parts.iter().map(|part| &*part.key);
        let new: Vec<&str> = new.filter(|part| had.contains(part)).collect();
        assert_eq!(old, new, "{screen:?}: rows changed their order");
    }

    /// What an app does in every poll.
    fn polls(&mut self) -> Passed {
        self.now += FRAME;
        self.clock += 16;
        self.unix += 16;
        self.looks();
        self.passes()
    }

    /// Polls until nothing waits on the clock.
    fn rests(&mut self) {
        for _ in 0..ALL {
            if self.polls().due.is_none() {
                return;
            }
        }
        panic!("something still waits");
    }

    /// Holds that everything that is held of a screen's part shows there.
    fn is_whole(&self, screen: u64) {
        let drawn = self.drawn(screen);
        let draws = self.screens.draws(Screen(screen)).unwrap();
        let mut anew = Screens::new();
        anew.shows(Screen(screen), draws.clone());
        let beside = |of: &Reading| self.known.get(&of.chat).map(|known| known as &dyn Beside);
        anew.pass(&self.chats, beside, self.now);
        let is = |screens: &Screens| {
            let making = screens.of(Screen(screen)).unwrap().shown().making();
            crate::list::making::tests::parts(making)
        };
        same("whole", &is(&self.screens), &is(&anew));
        let other = anew.of(Screen(screen)).unwrap();
        assert_eq!(drawn.works(), other.works());
    }
}

/// How a turn ended. Its row has a name that no other row of a list has.
fn ended(words: &str) -> Arc<Item> {
    Arc::new(Item::Line(line(
        "ended".into(),
        LineTone::Stopped,
        words.into(),
    )))
}

fn bytes(answer: &Answer) -> Vec<u8> {
    serde_json::to_vec(answer).unwrap()
}

/// An entry that the Simple view shows, too.
fn simple(mut entry: Entry) -> Entry {
    entry.simple = true;
    entry
}

/// A long talk before everything recorded: each fifth entry is the person's,
/// the one below it an answer to them, and the others are work.
fn history(count: u32) -> Vec<Entry> {
    let one = |at: u32| {
        let id = format!("h{at}");
        let mut one = match at % 5 {
            0 => simple(person(&id, at, "And then?")),
            1 => simple(reply(&id, at, "Then I read some more.")),
            _ => call(&id, at, "read", json!({"filePath": format!("/{at}.rs")})),
        };
        one.place = format!("0000000000.{at:05}");
        one
    };
    (1..=count).map(one).collect()
}

/// The entry `chat` with the recorded content of this state.
fn stands(state: &str) -> Entry {
    let states = fixture!("chat-list-draft-6/chat-states.json");
    let states: serde_json::Value = serde_json::from_str(states).unwrap();
    let mut chat = entry("chat", Kind::Chat, 0, states[state].clone());
    chat.place = "~~".into();
    chat.message = None;
    simple(chat)
}
