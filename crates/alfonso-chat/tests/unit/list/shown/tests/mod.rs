//! A pane on a chat, held after every look at it to what the rules say it
//! draws. The rules say it in the simplest way: a chat that has only the
//! entries that show, made anew. [`Pane::looks`] does that after each look,
//! and holds that nothing which shows goes away or changes its place.
//!
//! Recorded chats are played in [`recorded`], and made-up ones in
//! [`made_up`]. Each rule by name is in [`rules`], [`places`], [`older`] and
//! [`unsent`], and what a look costs in [`costs`].

mod costs;
mod made_up;
mod older;
mod places;
pub(in crate::list) mod recorded;
mod restored;
mod rules;
mod unsent;

use std::collections::{HashMap, HashSet};

use occipital_chat_list::{Answer, Growth, Stretch, Taken};
use serde_json::{Value, json};

use super::*;
use crate::chat_levels::Level;
use crate::list::making::OLDER_UNAVAILABLE;
use crate::list::making::tests::recorded::Dice;
use crate::list::making::tests::{
    App, answer, answered, apply, call, entry, in_state, parts, person, reply, same, say, setting,
    waiting, with_record,
};
use crate::list::thing::{key, line};
use crate::rows::items::{LineTone, User};
use crate::rows::steps::{self, Thing};

/// One picture on a screen that draws sixty a second.
const FRAME: Duration = Duration::from_millis(16);
/// Within this everything shows that waits: half a second, and the time a
/// finished text takes to show its rest.
const ALL: usize = 41;

/// What a pane showed at the last look.
#[derive(Default)]
struct Before {
    keys: Vec<Arc<str>>,
    /// The entry of each key.
    entries: HashMap<Arc<str>, String>,
    /// The words that showed of each entry with any.
    words: HashMap<String, String>,
    /// The entries that stood at no place of their own yet.
    waited: HashSet<String>,
    at: Option<(View, bool, Option<String>)>,
}

/// A pane on one chat, with the list at each level of detail it can have.
struct Pane {
    held: Held,
    revision: u64,
    app: App,
    setting: Setting,
    view: View,
    thinking: bool,
    /// The entry it went to. `None` at the chat's end.
    around: Option<String>,
    unsent: Vec<Unsent>,
    /// How the last turn ended.
    ending: Option<Arc<Item>>,
    /// The unsent messages whose entry this pane drew or that were withdrawn, as
    /// the test knows it.
    arrived: HashSet<String>,
    now: Instant,
    shown: Shown,
    before: Before,
    levels: Vec<(Level, steps::View, Vec<steps::Row>)>,
    /// Whether each look is checked. A check goes over the whole chat.
    checks: bool,
}

impl Pane {
    fn new() -> Self {
        let levels = Level::ALL.map(|level| {
            (
                level,
                steps::View::new(level.view(), alfonso_chat_facts::Language::English),
                Vec::new(),
            )
        });
        Self {
            held: Held::new(),
            revision: 0,
            app: App::default(),
            setting: setting(),
            view: View::Full,
            thinking: true,
            around: None,
            unsent: Vec::new(),
            ending: None,
            arrived: HashSet::new(),
            now: Instant::now(),
            shown: Shown::new(),
            before: Before::default(),
            levels: levels.into(),
            checks: true,
        }
    }

    /// A pane on a chat of which all is held, from the top.
    fn of(entries: Vec<Entry>) -> Self {
        let mut pane = Self::new();
        pane.opens(None, entries);
        pane.looks();
        pane
    }

    /// The watch opens and brings everything from this place on.
    fn opens(&mut self, from: Option<&str>, entries: Vec<Entry>) {
        let last = self.held.resume(View::Full);
        let last = last.map_or(1, |(_, last)| last + 10);
        self.opens_in(View::Full, last, from, entries);
    }

    /// The same in one of the views, and with this number.
    fn opens_in(&mut self, view: View, last: u64, from: Option<&str>, entries: Vec<Entry>) {
        let mut opened = answer(last);
        opened.view = view;
        opened.stretches = vec![Stretch::new(from.map(str::to_owned), None)];
        opened.entries = entries;
        for entry in &mut opened.entries {
            entry.rev = last;
        }
        assert_eq!(self.held.opened(&opened), Taken::Done);
        self.changed();
    }

    /// A read brings everything between two places.
    fn reads(&mut self, from: Option<&str>, before: Option<&str>, entries: Vec<Entry>) {
        let as_of = self.held.resume(View::Full).expect("the chat is open").1;
        let place = |place: Option<&str>| place.map(str::to_owned);
        let mut read = answer(as_of);
        read.stretches = vec![Stretch::new(place(from), place(before))];
        read.entries = entries;
        assert_eq!(self.held.read(&read, self.held.openings()), Taken::Done);
        self.changed();
    }

    /// What is held is another list now.
    fn changed(&mut self) {
        self.revision += 1;
    }

    /// The person goes over to the other view, which is drawn by itself.
    fn goes_over(&mut self, view: View) {
        self.view = view;
        self.shown = Shown::new();
        self.before = Before::default();
        self.arrived.clear();
        for (level, view, list) in &mut self.levels {
            (*view, *list) = (
                steps::View::new(level.view(), alfonso_chat_facts::Language::English),
                Vec::new(),
            );
        }
    }

    /// Whether the stretch the pane stands in has an entry of this name.
    fn draws(&self, id: &str) -> bool {
        let stretch = self.stretch();
        let mut entries = stretch.iter().flat_map(|run| &run.entries);
        entries.any(|entry| entry.id == id)
    }

    /// No message of the person's is lost on its way, and none stands there
    /// twice: at the chat's end each is on one row, by itself or as the entry it
    /// became. It can be on none only once it was withdrawn, or once it was drawn
    /// as an entry in a part of the chat that this pane doesn't show any more.
    fn has_a_row_for_each(&self) {
        let ends = |run: &Run| run.stretch.before.is_none();
        let at_end = self.stretch().last().is_none_or(ends);
        let keys = self.keys();
        for Unsent { id, .. } in &self.unsent {
            let shows = self.draws(id) || at_end && !self.arrived.contains(id);
            let rows = keys.iter().filter(|key| **key == format!("{id}:person"));
            assert_eq!(rows.count(), usize::from(shows), "{id} in {keys:?}");
        }
    }

    /// The watch says that these are new or changed.
    fn notice(&mut self, entries: Vec<Entry>) -> Took {
        self.notices(entries, Vec::new())
    }

    fn notices(&mut self, entries: Vec<Entry>, growth: Vec<Growth>) -> Took {
        self.hears(entries, growth);
        self.looks()
    }

    /// The same without a look at it yet.
    fn hears(&mut self, mut entries: Vec<Entry>, growth: Vec<Growth>) {
        let after = self.held.resume(View::Full).expect("the chat is open").1;
        let mut notice = answer(after + 1);
        notice.after = Some(after);
        for entry in &mut entries {
            entry.rev = after + 1;
            if entry.is_withdrawn() {
                self.arrived.insert(entry.id.clone());
            }
        }
        notice.entries = entries;
        notice.growth = growth;
        assert_eq!(self.held.noticed(&notice), Taken::Done);
        self.changed();
    }

    /// A text gets these words more.
    fn grows(&mut self, id: &str, more: &str) -> Took {
        let onto = self.held.entry(id).expect("a text").rev;
        let rev = self.held.resume(View::Full).expect("the chat is open").1 + 1;
        self.notices(Vec::new(), vec![Growth::new(id, rev, onto, more)])
    }

    fn takes_back(&mut self, id: &str) -> Took {
        self.notice(vec![withdrawn(id)])
    }

    /// Goes on by so many frames, and looks at each.
    fn plays(&mut self, frames: usize) {
        for _ in 0..frames {
            self.now += FRAME;
            self.looks();
        }
    }

    fn look(&self) -> Look<'_> {
        Look {
            held: &self.held,
            revision: self.revision,
            grown: None,
            view: self.view,
            thinking: self.thinking,
            place: self.around.as_deref().map_or(Place::End, Place::Around),
            unsent: &self.unsent,
            ending: self.ending.as_ref(),
            setting: &self.setting,
            outside: &self.app,
        }
    }

    fn looks(&mut self) -> Took {
        let sent = self.unsent.iter().map(|one| one.id.clone());
        let arrived: Vec<String> = sent.filter(|id| self.draws(id)).collect();
        self.arrived.extend(arrived);
        let mut shown = std::mem::take(&mut self.shown);
        let took = shown.take(self.look(), self.now);
        self.shown = shown;
        self.checks(&took.touched);
        self.has_a_row_for_each();
        took
    }

    /// The runs of the stretch the pane stands in.
    fn stretch(&self) -> Vec<Run<'_>> {
        let mut stretches: Vec<Vec<Run>> = Vec::new();
        for run in self.held.runs(self.view) {
            match stretches.last_mut() {
                Some(above) if above.last().unwrap().stretch.before == run.stretch.from => {
                    above.push(run);
                }
                _ => stretches.push(vec![run]),
            }
        }
        let around = self.around.as_ref().and_then(|id| self.held.entry(id));
        let around = around.and_then(|entry| {
            let has_it = |run: &Run| run.stretch.covers(&entry.place);
            stretches.iter().position(|runs| runs.iter().any(has_it))
        });
        let end = |runs: &Vec<Run>| runs.last().unwrap().stretch.before.is_none();
        let at = around.or_else(|| stretches.iter().position(end));
        at.map_or_else(Vec::new, |at| stretches.swap_remove(at))
    }

    /// The entries that show by the rules, each as it is or, where the front
    /// stands, with the words that show.
    fn shows(&self) -> Vec<Entry> {
        let stretch = self.stretch();
        let mut shows: Vec<Entry> = Vec::new();
        let at_end = stretch
            .last()
            .is_some_and(|run| run.stretch.before.is_none());
        let front = self.shown.pace.front().filter(|_| at_end);
        let mut is_behind = false;
        for entry in stretch.iter().flat_map(|run| &run.entries) {
            let front = front.filter(|front| front.id == entry.id);
            let persons = matches!(entry.kind, Kind::Person | Kind::HandOff);
            if is_behind && !persons {
                continue;
            }
            let mut entry = (*entry).clone();
            if let Some(front) = front {
                assert!(matches!(entry.kind, Kind::Passage | Kind::Thinking));
                assert!(entry.kind == Kind::Passage || self.thinking);
                let words = front.draw(entry.text().unwrap_or_default());
                entry.content.insert("text".into(), words.into());
                entry.state = State::Writing;
                is_behind = true;
            }
            shows.push(entry);
        }
        assert_eq!(front.is_some(), is_behind, "the front stands in the list");
        shows
    }

    /// What the line above the list says by the rules: the chat's own entry says
    /// that there are older messages, and nothing older is left to load.
    fn older(&self) -> Option<OlderUnavailable> {
        let stretch = self.stretch();
        let begins = stretch.first()?.stretch.from.is_none();
        let member = self.held.chat()?.content.get("olderUnavailable")?;
        let is_known = member["cause"] == "sealed_history_not_requested";
        (begins && !member.is_null()).then_some(match is_known {
            true => OlderUnavailable::NeedsUpdate,
            false => OlderUnavailable::Other,
        })
    }

    /// The unsent messages that show by the rules.
    fn sends(&self) -> Vec<Unsent> {
        let at_end = self
            .stretch()
            .last()
            .is_none_or(|run| run.stretch.before.is_none());
        let shows = |one: &&Unsent| at_end && !self.arrived.contains(&one.id);
        self.unsent.iter().filter(shows).cloned().collect()
    }

    /// Whether something of the stretch doesn't show yet, and the line that
    /// says how the turn ended, which waits for it.
    fn ends(&self) -> (bool, Option<&Arc<Item>>) {
        let stretch = self.stretch();
        let at_end = stretch
            .last()
            .is_some_and(|run| run.stretch.before.is_none());
        let held: usize = stretch.iter().map(|run| run.entries.len()).sum();
        let front = self.shown.pace.front().filter(|_| at_end);
        let is_cut = front.is_some_and(|front| {
            let text = self.held.entry(front.id).and_then(Entry::text);
            front.shown < text.unwrap_or_default().len()
        });
        let is_writing = is_cut || self.shows().len() < held;
        let ending = self.ending.as_ref().filter(|_| at_end && !is_writing);
        (is_writing, ending)
    }

    fn checks(&mut self, touched: &Touched) {
        if !self.checks {
            for (_, view, list) in &mut self.levels {
                view.update(self.shown.making().parts(), touched);
                *list = view.rows().cloned().collect();
            }
            return;
        }
        let mut anew = Held::new();
        let mut opened = answer(1);
        opened.stretches = vec![Stretch::default()];
        opened.entries = self.shows();
        anew.opened(&opened);
        let runs = anew.runs(View::Full);
        let cut = Drawn::new().next(&anew, &runs);
        let mut making = Making::default();
        let seen = Seen {
            held: &anew,
            setting: &self.setting,
            outside: &self.app,
        };
        let (is_writing, ending) = self.ends();
        assert_eq!(self.shown.is_writing(), is_writing);
        let news = News {
            cut: cut.as_ref(),
            grown: &[],
            front: None,
            ending,
            unsent: &self.sends(),
        };
        let all = making.update_below(self.older(), seen, news);
        same("parts", &parts(self.shown.making()), &parts(&making));
        // Rows change only with the parts that a look says it touched.
        let is_new = !touched.is_empty();
        for (level, view, list) in self.levels.iter_mut().filter(|_| is_new) {
            for change in view.update(self.shown.making().parts(), touched).changes {
                apply(list, change);
            }
            let rows: Vec<steps::Row> = view.rows().cloned().collect();
            same("rows by their changes", list, &rows);
            let mut fresh = steps::View::new(level.view(), alfonso_chat_facts::Language::English);
            fresh.update(making.parts(), &all);
            let fresh: Vec<steps::Row> = fresh.rows().cloned().collect();
            same(&level.name(crate::Language::English), &rows, &fresh);
        }
        self.keeps_what_shows();
    }

    /// Nothing that showed at the last look went away or changed its place,
    /// but for what the chat itself took back or gave its place.
    fn keeps_what_shows(&mut self) {
        let making = self.shown.making();
        let front = self.shown.pace.front();
        let full: Vec<Entry> = {
            let stretch = self.stretch();
            let entries = stretch.iter().flat_map(|run| &run.entries);
            entries.map(|entry| (*entry).clone()).collect()
        };
        let mut now = Before {
            at: Some((self.view, self.thinking, self.around.clone())),
            ..Before::default()
        };
        for part in making.parts().iter() {
            // The turn's end is no entry. It goes when a new turn begins.
            let Some(entry) = part.entry.as_deref() else {
                if *part.key == *OLDER_UNAVAILABLE {
                    assert!(self.older().is_some() && now.keys.is_empty());
                    continue;
                }
                let ending = self
                    .ending
                    .as_ref()
                    .is_some_and(|item| item.id() == &*part.key);
                assert!(ending || part.key.starts_with("model-change:"));
                continue;
            };
            now.keys.push(part.key.clone());
            now.entries.insert(part.key.clone(), entry.to_owned());
        }
        let shows: HashSet<&str> = now.entries.values().map(String::as_str).collect();
        for entry in &full {
            let Some(text) = entry.text().filter(|_| shows.contains(&*entry.id)) else {
                continue;
            };
            let front = front.filter(|front| front.id == entry.id);
            let shown = front.map_or(text.len(), |front| front.shown);
            now.words.insert(entry.id.clone(), text[..shown].to_owned());
        }
        let waits = full.iter().filter(|entry| entry.place.starts_with('~'));
        now.waited = waits.map(|entry| entry.id.clone()).collect();
        now.waited
            .extend(self.unsent.iter().map(|one| one.id.clone()));

        let before = std::mem::replace(&mut self.before, now);
        let now = &self.before;
        if before.at != now.at {
            return;
        }
        let held: HashMap<&str, &Entry> = full.iter().map(|one| (&*one.id, one)).collect();
        let is_there: HashSet<&Arc<str>> = now.keys.iter().collect();
        for before_key in before.keys.iter().filter(|key| !is_there.contains(key)) {
            let id = &before.entries[before_key];
            let sent = self.sends().iter().any(|one| one.id == *id);
            let is_gone = match held.get(&**id) {
                None => !sent,
                // Another kind under its name is another row, and a text can
                // be written anew from nothing.
                Some(entry) => {
                    *key(id, entry.kind) != *before_key.trim_end_matches(":fallback")
                        || entry.text().is_none_or(|text| text.trim().is_empty())
                }
            };
            // The note about another model stands under the last thing a step
            // says, so it goes when the step says more.
            let is_note = before_key.ends_with(":fallback");
            assert!(is_gone || is_note, "{before_key} went away");
        }
        let moves = |id: &String| before.waited.contains(id) || now.waited.contains(id);
        let stay = |keys: &[Arc<str>], entries: &HashMap<Arc<str>, String>, other: &[Arc<str>]| {
            let other: HashSet<&Arc<str>> = other.iter().collect();
            let keys = keys.iter().filter(|key| other.contains(key));
            let keys = keys.filter(|key| !moves(&entries[*key]));
            keys.cloned().collect::<Vec<_>>()
        };
        assert_eq!(
            stay(&before.keys, &before.entries, &now.keys),
            stay(&now.keys, &now.entries, &before.keys),
            "a row changed its place"
        );
        for (id, words) in &before.words {
            let entry = held.get(&**id);
            let text = entry.and_then(|entry| entry.text()).unwrap_or_default();
            if let Some(now) = now.words.get(id)
                && text.starts_with(words)
            {
                assert!(now.starts_with(words), "{id} got shorter");
            }
        }
    }

    /// Everything that is held of the stretch shows, whole.
    #[track_caller]
    fn is_whole(&self) {
        let stretch = self.stretch();
        let entries = stretch.iter().flat_map(|run| run.entries.iter().copied());
        // The whole pane begins at the top, whether or not this one does.
        let entries = entries.chain(self.older().and(self.held.chat()));
        let mut whole = Pane::new();
        whole.setting = self.setting.clone();
        whole.app = self.app.clone();
        whole.thinking = self.thinking;
        whole.unsent = self.sends();
        whole.ending = self.ends().1.cloned();
        whole.opens(None, entries.cloned().collect());
        whole.looks();
        if let Some(front) = self.shown.pace.front().filter(|_| self.shown.at_end) {
            let text = self.held.entry(front.id).and_then(Entry::text);
            assert_eq!(front.shown, text.unwrap_or_default().len(), "{}", front.id);
        }
        same(
            "whole",
            &parts(self.shown.making()),
            &parts(whole.shown.making()),
        );
    }

    fn keys(&self) -> Vec<String> {
        let parts = self.shown.making().parts().iter();
        parts.map(|part| part.key.to_string()).collect()
    }

    fn item(&self, key: &str) -> Item {
        match self.shown.making().parts().get(key).map(|part| &part.what) {
            Some(Thing::Item(item)) => (**item).clone(),
            other => panic!("{key} is no item but {other:?}"),
        }
    }
}

pub(in crate::list) fn withdrawn(id: &str) -> Entry {
    in_state(Entry::new(id, Kind::Other), State::Withdrawn)
}

/// A message of the person's on its way.
pub(in crate::list) fn unsent(id: &str, text: &str) -> Unsent {
    Unsent {
        id: id.into(),
        item: Arc::new(Item::User(User {
            // The outbox names it in its own way.
            id: format!("outbox-{id}"),
            text: text.into(),
            quote: None,
            changed_by: Vec::new(),
            about: None,
            photos: 0,
            files: Vec::new(),
            sending: None,
            time: String::new(),
        })),
    }
}

/// How a turn ended.
fn ended(words: &str) -> Arc<Item> {
    Arc::new(Item::Line(line(
        "end".into(),
        LineTone::Stopped,
        words.into(),
    )))
}

/// Words that are being written.
pub(in crate::list) fn writes(id: &str, at: u32, text: &str) -> Entry {
    in_state(reply(id, at, text), State::Writing)
}
