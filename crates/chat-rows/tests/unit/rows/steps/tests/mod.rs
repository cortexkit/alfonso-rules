//! The rows made in steps held to the rows made from the top, after every
//! change: in made-up chats ([`made_up`]), and by how much is gone over for each
//! kind of change ([`limits`]). The tests of the chat's list hold the rows of
//! recorded chats to the same.

mod goes_on;
mod limits;
pub(in crate::rows) mod made_up;
mod marked;

use std::collections::HashMap;

use super::*;
use crate::chat_levels::{Kind, KindView, Level, Stretches, View as Settings};
use crate::rows::call_facts::HeldFacts;
use crate::rows::{self, fold, fold::Live, rows_with};
use crate::transcript::CallFacts;

#[test]
fn a_gap_that_cannot_be_ordered_leaves_no_keys_and_can_be_filled_later() {
    let mut parts = Parts::default();
    let facts = HeldFacts::default();
    let left = limits::user("left");
    let middle = limits::user("middle");
    let another = limits::user("another");
    let right = limits::user("right");
    parts.take(&[left, middle.clone(), right], &|_| false, &facts);
    fn laid(item: &Item) -> Laid<'_> {
        Laid {
            what: LaidThing::Item(item),
            begins_work: None,
            open: false,
            stopped: false,
            hand_off: None,
            origin: None,
            entry: None,
        }
    }
    let (refresh, keys) = parts.fit(
        &[
            Gap {
                above: Some("left".into()),
                below: Some("right".into()),
                laid: vec![laid(&middle)],
            },
            Gap {
                above: Some("right".into()),
                below: Some("left".into()),
                laid: vec![laid(&another)],
            },
        ],
        &facts,
    );
    assert!(refresh.all);
    assert_eq!(keys, [vec![], vec![]]);
    assert!(parts.get("middle").is_none());
    assert_eq!(
        parts.iter().map(|part| &*part.key).collect::<Vec<_>>(),
        ["left", "right"]
    );

    let (_, keys) = parts.fit(
        &[Gap {
            above: Some("left".into()),
            below: Some("right".into()),
            laid: vec![laid(&middle), laid(&another)],
        }],
        &facts,
    );
    assert_eq!(keys, [vec![Arc::<str>::from("middle"), "another".into()]]);
    assert_eq!(
        parts.iter().map(|part| &*part.key).collect::<Vec<_>>(),
        ["left", "middle", "another", "right"]
    );
}

/// `view`'s rows in the form [`rows_with`] gives them: a block of calls as
/// one row, and a stretch's line with its calls and the keys folded under it.
fn grouped(view: &View, parts: &Parts) -> Vec<rows::Row> {
    let mut folded: HashMap<&str, Vec<String>> = HashMap::new();
    for part in parts.iter() {
        let row = view.row_of(parts, &part.key);
        if let Some(row) = row.filter(|row| matches!(row.what, What::Line { .. })) {
            let keys = folded.entry(&row.key).or_default();
            keys.push(part.what.id().to_string());
        }
    }
    // The key a line has when its first part's id is taken as it is, also
    // where another part has the same one.
    let line_key = |key: &str| {
        let first = key.strip_prefix(fold::STRETCH)?;
        Some(fold::stretch_key(parts.get(first)?.what.id()))
    };
    let mut out: Vec<rows::Row> = Vec::new();
    for row in view.rows() {
        let above = match (row.above, &row.what, out.last_mut()) {
            (Above::Room(room), _, _) => room,
            (Above::SameBlock, What::Entry(entry), Some(before)) => {
                let rows::What::Block(entries) = &mut before.what else {
                    panic!("{} goes on in no block", row.key)
                };
                assert_eq!(row.stretch.as_deref().and_then(line_key), before.stretch);
                entries.push((**entry).clone());
                continue;
            }
            _ => panic!("{} goes on in no block", row.key),
        };
        let (key, what) = match &row.what {
            What::Item(item) => (item.id().to_string(), rows::What::Item((**item).clone())),
            What::Entry(entry) => {
                let from = if view.in_stretch(parts, &row.key) {
                    "s"
                } else {
                    "a"
                };
                let block = rows::What::Block(vec![(**entry).clone()]);
                (format!("{from}:{}", entry.id()), block)
            }
            What::Line { summary, open } => {
                let did = (**summary).clone();
                let summary = fold::Summary {
                    phrases: did.phrases,
                    failed: did.failed,
                    long: did.long,
                    took: did.took,
                    tokens: did.tokens,
                    calls: view.calls_under(parts, &row.key).cloned().collect(),
                };
                let what = rows::What::Stretch {
                    summary,
                    open: *open,
                    folded: folded.remove(&*row.key).unwrap_or_default(),
                };
                (line_key(&row.key).unwrap(), what)
            }
            What::Now(now) => (row.key.to_string(), rows::What::Now(*now)),
            What::End => (row.key.to_string(), rows::What::End),
        };
        out.push(rows::Row {
            language: row.language,
            key,
            above,
            what,
            stretch: row.stretch.as_deref().and_then(line_key),
            show_standing: row.show_standing,
        });
    }
    out
}

/// Does to a list what a change set says, as an app's list on a phone does.
/// A change that names a row the list doesn't hold, or puts one it does, is
/// an error.
fn apply(list: &mut Vec<Row>, changes: &ChangeSet) -> Result<(), String> {
    let find = |list: &[Row], key: &str| list.iter().position(|row| &*row.key == key);
    for change in &changes.changes {
        match change {
            Change::Put { row, after, was } => {
                if find(list, &row.key).is_some() {
                    return Err(format!("{} is put twice", row.key));
                }
                if let Some(was) = was {
                    let at = find(list, was)
                        .ok_or_else(|| format!("{} goes on for no row: {was}", row.key))?;
                    list.remove(at);
                }
                let at = match after {
                    None => 0,
                    Some(after) => {
                        1 + find(list, after)
                            .ok_or_else(|| format!("{} comes after no row: {after}", row.key))?
                    }
                };
                list.insert(at, row.clone());
            }
            Change::Replace { row } => {
                let at = find(list, &row.key).ok_or_else(|| format!("no row {}", row.key))?;
                list[at] = row.clone();
            }
            Change::Remove { key } => {
                let at = find(list, key).ok_or_else(|| format!("no row {key} to remove"))?;
                list.remove(at);
            }
        }
    }
    Ok(())
}

pub(in crate::rows) fn equal<T: PartialEq + std::fmt::Debug>(
    what: &str,
    new: &[T],
    old: &[T],
) -> Result<(), String> {
    if new == old {
        return Ok(());
    }
    let at = new.iter().zip(old).take_while(|(a, b)| a == b).count();
    Err(format!(
        "{what}: {} rows, {} expected; at {at}\n   is {:?}\n  not {:?}",
        new.len(),
        old.len(),
        new.get(at),
        old.get(at)
    ))
}

/// One view of a chat, with what [`rows_with`] is told of it and a list that
/// only its change sets keep up to date.
pub(in crate::rows) struct Watched {
    settings: Settings,
    language: crate::Language,
    chosen: HashMap<Arc<str>, bool>,
    working: bool,
    told_working: bool,
    worked: bool,
    folded: Vec<Arc<str>>,
    pub(in crate::rows) view: View,
    list: Vec<Row>,
    drawn: super::list::tests::Drawn,
    /// Each stretch with a line, and its parts.
    lines: Vec<(Arc<str>, Vec<Arc<str>>)>,
}

/// The keys of the lines that go on under another one: the new, then the old.
fn goes_on(changes: &ChangeSet) -> Vec<(Arc<str>, Arc<str>)> {
    let on = |change: &Change| match change {
        Change::Put { row, was, .. } if matches!(row.what, What::Line { .. }) => {
            Some((row.key.clone(), was.clone()?))
        }
        _ => None,
    };
    changes.changes.iter().filter_map(on).collect()
}

impl Watched {
    pub(in crate::rows) fn new(settings: Settings) -> Self {
        Self {
            view: View::new(settings.clone(), crate::Language::English),
            language: crate::Language::English,
            settings,
            chosen: HashMap::new(),
            working: false,
            told_working: false,
            worked: false,
            folded: Vec::new(),
            list: Vec::new(),
            drawn: Default::default(),
            lines: Vec::new(),
        }
    }

    /// Holds the view, after `changes`, to the rows made from the top.
    pub(in crate::rows) fn check(
        &mut self,
        parts: &Parts,
        items: &[Item],
        facts: &dyn CallFacts,
        changes: &ChangeSet,
    ) -> Result<(), String> {
        let rows: Vec<Row> = self.view.rows().cloned().collect();
        self.check_lines(changes)?;
        // A choice under a new key is taken from the view, since the rows
        // made from the top know nothing of the ones before.
        self.chosen = self.view.chosen().clone();
        let chosen: HashMap<_, _> = self
            .chosen
            .iter()
            .map(|(key, open)| (key.to_string(), *open))
            .collect();
        let folded = self
            .folded
            .iter()
            .rev()
            .find(|key| parts.get(key).is_some());
        let mut live = match (self.working, self.worked) {
            (true, _) => Live::Works,
            (false, true) => Live::HasWorked,
            (false, false) => Live::Rests,
        };
        if let Some(key) = folded {
            let running = fold::running_keys(items, &self.settings, facts);
            if let Some(last) = running.iter().position(|id| id == &**key)
                && !chosen.contains_key(&fold::stretch_key(&running[0]))
            {
                self.folded = running[..=last]
                    .iter()
                    .map(|id| id.as_str().into())
                    .collect();
                live = Live::Marked {
                    working: self.working,
                    folded: last + 1,
                };
            } else {
                self.folded.clear();
            }
        } else {
            self.folded.clear();
        }
        let expected = rows_with(items, &self.settings, &chosen, live, facts, self.language);
        // A mark whose parts have nothing to say has no line, and is none from then on.
        if let Some(first) = self.folded.first() {
            let line = fold::stretch_key(first);
            let shut = |row: &super::super::Row| {
                row.key == line
                    && matches!(row.what, super::super::What::Stretch { open: false, .. })
            };
            if !expected.iter().any(shut) {
                self.folded.clear();
            }
        }
        equal("in steps", &grouped(&self.view, parts), &expected)?;
        apply(&mut self.list, changes)?;
        equal("by the changes", &self.list, &rows)?;
        self.drawn.apply(changes, &rows)?;
        for row in &rows {
            if matches!(row.what, What::Item(_) | What::Entry(_))
                && self.view.row_of(parts, &row.key) != Some(row)
            {
                return Err(format!("{} isn't found by its key", row.key));
            }
        }
        Ok(())
    }

    /// Holds the lines that go on under a new key, and the choices that go
    /// along, to what was there before.
    fn check_lines(&mut self, changes: &ChangeSet) -> Result<(), String> {
        let before = std::mem::replace(&mut self.lines, self.view.lines());
        let find = |lines: &[(Arc<str>, Vec<Arc<str>>)], key: &str| {
            lines.iter().position(|(line, _)| **line == *key)
        };
        let share = |a: &[Arc<str>], b: &[Arc<str>]| a.iter().any(|key| b.contains(key));
        let on = goes_on(changes);
        for (key, was) in &on {
            let new = find(&self.lines, key).ok_or_else(|| format!("{key} is no line"))?;
            let old = find(&before, was).ok_or_else(|| format!("{was} was no line"))?;
            if find(&before, key).is_some() || find(&self.lines, was).is_some() {
                return Err(format!("{was} goes on as {key}, and one is there still"));
            }
            if !share(&self.lines[new].1, &before[old].1) {
                return Err(format!("{key} has no part of {was}"));
            }
            let choice = self.chosen.get(key).or(self.chosen.get(was));
            if self.view.chosen().get(key) != choice || self.view.chosen().contains_key(was) {
                return Err(format!("the choice for {was} is not the one for {key}"));
            }
        }
        // No line goes while a new one has a part of it.
        for (was, old) in &before {
            let went = find(&self.lines, was).is_none() && on.iter().all(|(_, on)| on != was);
            for (key, new) in &self.lines {
                let fresh = find(&before, key).is_none() && on.iter().all(|(on, _)| on != key);
                if went && fresh && share(old, new) {
                    return Err(format!("{was} could go on as {key}"));
                }
            }
        }
        // Where several could, the first of them does.
        for (key, was) in &on {
            let new = find(&self.lines, key).map(|at| &self.lines[at].1);
            for (other, old) in &before {
                if other == was {
                    break;
                }
                let went = find(&self.lines, other).is_none();
                let free = went && on.iter().all(|(_, on)| on != other);
                if free && new.is_some_and(|new| share(new, old)) {
                    return Err(format!("{other} stood before {was}, which goes on"));
                }
            }
        }
        Ok(())
    }

    fn set(&mut self, parts: &Parts, change: ViewChange) -> ChangeSet {
        match &change {
            ViewChange::Level(settings) => {
                if self.settings != *settings {
                    self.folded.clear();
                }
                self.settings = settings.clone();
            }
            ViewChange::Language(language) => self.language = *language,
            ViewChange::Opened { key, open } => {
                self.forget(key);
                self.chosen.insert(key.clone(), *open);
            }
            ViewChange::Forgotten(keys) => {
                for key in keys {
                    self.forget(key);
                }
                self.chosen.retain(|key, _| !keys.contains(key));
            }
            ViewChange::Working(working) => self.works_from_now(*working),
            ViewChange::Remembers(_) => panic!("a new pane restores memory separately"),
        }
        let forgotten = match &change {
            ViewChange::Forgotten(keys) => keys.clone(),
            _ => Vec::new(),
        };
        let changes = self.view.set(parts, change);
        for key in forgotten {
            assert!(!self.view.chosen().contains_key(&key), "{key} is forgotten");
        }
        changes
    }

    fn works_from_now(&mut self, working: bool) {
        if working
            && !self.working
            && self.told_working
            && self.settings.stretches == Stretches::Collapsed
            && self.folded.is_empty()
            && let Some(line) = self
                .list
                .iter()
                .rev()
                .find(|row| matches!(row.what, What::Line { .. }))
            && matches!(line.what, What::Line { open: false, .. })
            && !self.chosen.contains_key(&line.key)
            && let Some((_, keys)) = self.lines.iter().find(|(key, _)| *key == line.key)
        {
            self.folded.clone_from(keys);
        }
        self.told_working = true;
        self.working = working;
        self.worked |= working;
    }

    fn forget(&mut self, line: &str) {
        if self
            .folded
            .first()
            .is_some_and(|first| fold::stretch_key(first) == line)
        {
            self.folded.clear();
        }
    }
}

/// A chat in several views at once, each checked after every change.
struct Bench {
    items: Vec<Item>,
    facts: HeldFacts,
    parts: Parts,
    views: Vec<Watched>,
    /// Whether each change is checked. A check goes over the whole chat many
    /// times, which only counting what one costs doesn't need.
    checks: bool,
}

impl Bench {
    fn new(settings: impl IntoIterator<Item = Settings>) -> Self {
        Self {
            items: Vec::new(),
            facts: HeldFacts::default(),
            parts: Parts::default(),
            views: settings.into_iter().map(Watched::new).collect(),
            checks: true,
        }
    }

    fn take(&mut self, items: Vec<Item>, open: &dyn Fn(&str) -> bool) -> Touched {
        self.items = items;
        self.parts.take(&self.items, open, &self.facts)
    }

    /// Gives every view the change, and says how much each went over.
    fn update(&mut self, touched: &Touched) -> Result<Vec<(usize, usize)>, String> {
        let changes = self.changes(touched)?;
        Ok(changes.iter().map(|one| (one.parts, one.rows())).collect())
    }

    /// Gives every view the change, and what each made of it.
    fn changes(&mut self, touched: &Touched) -> Result<Vec<ChangeSet>, String> {
        let mut all = Vec::new();
        for (nth, watched) in self.views.iter_mut().enumerate() {
            let changes = watched.view.update(&self.parts, touched);
            if self.checks {
                watched
                    .check(&self.parts, &self.items, &self.facts, &changes)
                    .map_err(|error| format!("view {nth}: {error}"))?;
            }
            all.push(changes);
        }
        Ok(all)
    }

    /// The Fonso begins or stops, and the next change has the parts of that moment.
    fn works_from_now(&mut self, working: bool) {
        for watched in &mut self.views {
            watched.works_from_now(working);
            watched.view.works_from_now(working);
        }
    }

    fn set(&mut self, nth: usize, change: ViewChange) -> Result<(usize, usize), String> {
        let changes = self.set_changes(nth, change)?;
        Ok((changes.parts, changes.rows()))
    }

    fn set_changes(&mut self, nth: usize, change: ViewChange) -> Result<ChangeSet, String> {
        let watched = &mut self.views[nth];
        let changes = watched.set(&self.parts, change);
        if self.checks {
            watched
                .check(&self.parts, &self.items, &self.facts, &changes)
                .map_err(|error| format!("view {nth}: {error}"))?;
        }
        Ok(changes)
    }

    fn set_all(&mut self, change: &ViewChange) -> Result<(), String> {
        for nth in 0..self.views.len() {
            self.set(nth, change.clone())?;
        }
        Ok(())
    }
}

/// Settings with every kind of thing treated alike.
fn alike(stretches: Stretches, show: bool, group: bool) -> Settings {
    let mut settings = Level::Work.view();
    settings.stretches = stretches;
    for kind in Kind::ALL {
        *settings.kind_mut(kind) = KindView {
            show,
            group,
            collapse: false,
        };
    }
    settings
}

/// The four levels, and settings made by hand: everything shown in stretches
/// or apart, only some kinds shown, some kinds in stretches and some apart.
fn all_settings() -> Vec<Settings> {
    let mut mixed = alike(Stretches::Older, true, true);
    for kind in [Kind::Reads, Kind::Sent, Kind::Commentary] {
        mixed.kind_mut(kind).group = false;
    }
    let mut few = alike(Stretches::Collapsed, false, true);
    for kind in [Kind::Shell, Kind::Rides, Kind::Commentary] {
        few.kind_mut(kind).show = true;
    }
    let mut quiet = Level::Conversation.view();
    for kind in [Kind::Thinking, Kind::Reads, Kind::Rides] {
        quiet.kind_mut(kind).show = true;
    }
    Level::ALL
        .into_iter()
        .map(Level::view)
        .chain([
            alike(Stretches::Older, true, true),
            alike(Stretches::Open, true, false),
            mixed,
            few,
            quiet,
        ])
        .collect()
}

/// What somebody sees who looks at a Fonso that works through notices: each turn ends without a word, and the next one begins a second later.
#[test]
fn what_it_was_doing_stays_open_when_a_turn_ends_without_a_word() {
    let calls = |ids: &[&str]| limits::work(ids.iter().map(|id| limits::call(id, true)).collect());
    let is_open = |bench: &Bench, key: &str| {
        let mut rows = bench.views[0].view.rows();
        rows.find_map(|row| match &row.what {
            What::Line { open, .. } if *row.key == *key => Some(*open),
            _ => None,
        })
    };
    let all = |_: &str| true;
    let mut bench = Bench::new([Level::Activity.view()]);
    let touched = bench.take(vec![calls(&["a", "b", "c"])], &all);
    bench.update(&touched).unwrap();
    assert_eq!(
        is_open(&bench, "run:a"),
        Some(false),
        "nobody has worked since it's there"
    );

    bench.set_all(&ViewChange::Working(true)).unwrap();
    assert_eq!(is_open(&bench, "run:a"), Some(true));
    let keys = |bench: &Bench| {
        let rows = bench.views[0].view.rows();
        rows.filter(|row| !matches!(row.what, What::Now(_)))
            .map(|row| row.key.clone())
            .collect::<Vec<_>>()
    };
    let before = keys(&bench);
    bench.set_all(&ViewChange::Working(false)).unwrap();
    assert_eq!(is_open(&bench, "run:a"), Some(true));
    assert_eq!(keys(&bench), before, "the turn's end moves nothing");

    // The next turn goes on in the same list.
    bench.set_all(&ViewChange::Working(true)).unwrap();
    let touched = bench.take(vec![calls(&["a", "b", "c", "d"])], &all);
    let changes = bench.changes(&touched).unwrap();
    assert!(
        changes[0]
            .changes
            .iter()
            .all(|one| !matches!(one, Change::Remove { .. })),
        "{changes:?}"
    );
    bench.set_all(&ViewChange::Working(false)).unwrap();

    // Words of the Fonso fold it, as they always did.
    let said = limits::reply("said", "All of it is done.");
    let touched = bench.take(vec![calls(&["a", "b", "c", "d"]), said], &all);
    bench.update(&touched).unwrap();
    assert_eq!(is_open(&bench, "run:a"), Some(false));
}

// Both ways ask one function for these rooms, so that they agree says nothing
// of whether they are right.
#[test]
fn a_prompt_stands_closer_to_the_rows_beside_it() {
    use crate::rows::items::{Prompt, PromptFrom};
    let prompt = |id: &str| {
        Item::Prompt(Prompt {
            id: id.into(),
            message: id.into(),
            from: PromptFrom::System,
            time: String::new(),
            excerpt: String::new(),
            more: false,
            whole: "".into(),
        })
    };
    let mut bench = Bench::new([Level::Activity.view()]);
    bench.set_all(&ViewChange::Working(true)).unwrap();
    let work = limits::work(vec![limits::call("a", true)]);
    for (items, expected) in [
        (
            vec![prompt("p")],
            vec![Room::AbovePrompt, Room::UnderPrompt],
        ),
        (
            vec![
                limits::user("u"),
                prompt("p"),
                prompt("q"),
                work,
                limits::user("v"),
            ],
            vec![
                Room::Apart,
                Room::AbovePrompt,
                Room::AbovePrompt,
                Room::UnderPrompt,
                // The message after the stretch's line, and the line that
                // says the Fonso works.
                Room::Apart,
                Room::Apart,
            ],
        ),
    ] {
        let touched = bench.take(items, &|_| false);
        bench.update(&touched).unwrap();
        let rooms = bench.views[0]
            .view
            .rows()
            .filter_map(|row| match row.above {
                Above::Room(Room::End { .. }) | Above::SameBlock => None,
                Above::Room(room) => Some(room),
            });
        assert_eq!(rooms.collect::<Vec<_>>(), expected);
    }
}

/// A pane can go over to other parts of the same chat, which have more of it or
/// less.
#[test]
fn a_view_given_other_parts_names_only_the_rows_that_differ() {
    let items = limits::messages("m", 6);
    for settings in all_settings() {
        let of = |items: &[Item]| {
            let mut parts = Parts::default();
            let touched = parts.take(items, &|_| false, &HeldFacts::default());
            (parts, touched)
        };
        // As many changes in both, so that only their numbers tell them apart.
        let (whole, touched) = of(&items);
        let (rest, of_the_rest) = of(&items[2..]);
        let (again, of_the_other) = of(&items);
        let mut view = View::new(settings.clone(), crate::Language::English);
        view.update(&whole, &touched);
        assert!(whole.get("m-u0").is_some());
        assert!(view.rows().any(|row| row.key.as_ref() != "end"));
        assert!(view.update(&again, &of_the_other).is_empty());
        view.update(&rest, &of_the_rest);
        let mut anew = View::new(settings, crate::Language::English);
        anew.update(&rest, &of_the_rest);
        let rows = |view: &View| view.rows().cloned().collect::<Vec<Row>>();
        assert!(rows(&view) == rows(&anew));
    }
}
