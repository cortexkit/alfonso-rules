//! All automations of a person, put in order once for all the pages that are made of them.

use std::{
    collections::{BTreeSet, HashMap},
    fmt,
    sync::{Arc, OnceLock},
};

use crate::{
    Automation, Key, Stands, TheirWords, Work,
    letters::{folded, id_in_words},
    search::{Texts, Words},
    work::Counter,
};

/// What the person looks for: words, and the filter.
///
/// Both narrow every page. In the filter an empty list lets everything through. With several Fonsos an automation needs one of them,
/// and with Fonsos and workspaces it needs one of each. One that reaches every
/// Fonso fits each filter, and one without a Fonso none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// What was typed. Each of its words has to be found somewhere.
    pub typed: TheirWords,
    /// Only what belongs to one of these Fonsos.
    pub fonsos: Vec<Arc<str>>,
    /// Only what belongs to a Fonso in one of these workspaces.
    pub workspaces: Vec<Arc<str>>,
}

/// How many automations belong to a page and are neither in a row nor in a count there. Each counts once, for the first reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// The filter hides them.
    pub filter: u64,
    /// They don't have all the words that were typed.
    pub search: u64,
    /// They're off and wait in the review after a restore. Its card says so.
    pub review: u64,
}

/// The page behind the row “Paused”.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PausedPage {
    /// The paused ones, by name.
    pub paused: Vec<Key>,
    /// How many paused ones aren't here.
    pub left_out: LeftOut,
}

/// All automations of all computers.
///
/// Make it anew when the answer of a computer changes something, and keep it for everything else: another search, another filter and
/// another hour don't sort or fold anything again.
pub struct Automations {
    /// By name.
    pub(crate) rows: Vec<Row>,
    /// By title.
    pub(crate) kinds: Vec<KindRow>,
    /// The folded texts of each row, from the first search on.
    pub(crate) texts: OnceLock<Vec<Texts>>,
    pub(crate) work: Counter,
}

/// One automation with what it's sorted by.
pub(crate) struct Row {
    pub(crate) its: Automation,
    /// The folded name.
    pub(crate) name: String,
    /// The place of its kind in [`Automations::kinds`].
    pub(crate) kind: Option<usize>,
}

/// A kind as all of its rows call it, whichever computers they're on.
pub(crate) struct KindRow {
    pub(crate) id: Arc<str>,
    pub(crate) title: TheirWords,
    /// The folded title.
    pub(crate) name: String,
    pub(crate) line: Option<TheirWords>,
    /// What more than half of them have as their purpose.
    pub(crate) purpose: Option<TheirWords>,
}

/// What the automations of one kind say about it, and how many say the same. Computers of different versions can disagree.
#[derive(Default)]
struct Votes<'a> {
    all: u64,
    titles: HashMap<&'a TheirWords, u64>,
    lines: HashMap<&'a TheirWords, u64>,
    purposes: HashMap<&'a TheirWords, u64>,
}

impl<'a> Votes<'a> {
    fn add(&mut self, its: &'a Automation) {
        self.all += 1;
        let kind = its.kind.as_ref();
        for (votes, text) in [
            (&mut self.titles, kind.and_then(|kind| kind.title.as_ref())),
            (&mut self.lines, kind.and_then(|kind| kind.line.as_ref())),
            (&mut self.purposes, its.purpose.as_ref()),
        ] {
            if let Some(text) = text.filter(|text| text.is_seen()) {
                *votes.entry(text).or_default() += 1;
            }
        }
    }
}

/// The most frequent text, and between equals the first by name.
fn most<'a>(votes: &HashMap<&'a TheirWords, u64>, work: &Counter) -> Option<&'a TheirWords> {
    let highest = votes.values().max()?;
    let mut best = (votes.iter()).filter(|(_, count)| *count == highest);
    let first = *best.next()?.0;
    let mut first = (None, first);
    for (text, _) in best {
        let of = |text: &TheirWords| {
            work.folded();
            folded(text.as_str())
        };
        let before = first.0.take().unwrap_or_else(|| of(first.1));
        let name = of(text);
        first = if (&name, text.as_str()) < (&before, first.1.as_str()) {
            (Some(name), *text)
        } else {
            (Some(before), first.1)
        };
    }
    Some(first.1)
}

impl KindRow {
    fn new(id: &Arc<str>, votes: &Votes<'_>, work: &Counter) -> Self {
        let title = most(&votes.titles, work).cloned();
        let title = title.unwrap_or_else(|| id_in_words(id).into());
        // One of several purposes would say something wrong about the others.
        let purpose = (votes.purposes.iter()).find(|(_, count)| **count * 2 > votes.all);
        work.folded();
        Self {
            id: id.clone(),
            name: folded(title.as_str()),
            title,
            line: most(&votes.lines, work).cloned(),
            purpose: purpose.map(|(text, _)| (*text).clone()),
        }
    }
}

impl Automations {
    /// Puts them in order. Each has a key of its own.
    pub fn new(all: Vec<Automation>) -> Self {
        let work = Counter::default();
        let mut votes: HashMap<Arc<str>, Votes<'_>> = HashMap::new();
        for its in &all {
            if let Some(kind) = kind_of(its) {
                votes.entry(kind.clone()).or_default().add(its);
            }
        }
        let mut kinds: Vec<KindRow> = (votes.iter())
            .map(|(id, votes)| KindRow::new(id, votes, &work))
            .collect();
        kinds.sort_by(|one, other| {
            work.compared();
            (one.name.cmp(&other.name))
                .then_with(|| one.title.as_str().cmp(other.title.as_str()))
                .then_with(|| one.id.cmp(&other.id))
        });
        let places: HashMap<Arc<str>, usize> = (kinds.iter().enumerate())
            .map(|(place, kind)| (kind.id.clone(), place))
            .collect();
        let computers = in_order(&all, &work);
        let mut rows: Vec<(usize, Row)> = (all.into_iter())
            .map(|its| {
                work.folded();
                let row = Row {
                    name: folded(its.name.as_str()),
                    kind: kind_of(&its).and_then(|id| places.get(id).copied()),
                    its,
                };
                let computer = computers.get(&row.its.computer).copied();
                (computer.unwrap_or_default(), row)
            })
            .collect();
        rows.sort_by(|(one_on, one), (other_on, other)| {
            work.compared();
            (one.name.cmp(&other.name))
                .then_with(|| one.its.name.as_str().cmp(other.its.name.as_str()))
                .then_with(|| one_on.cmp(other_on))
                .then_with(|| one.its.key.cmp(&other.its.key))
        });
        Self {
            rows: rows.into_iter().map(|(_, row)| row).collect(),
            kinds,
            texts: OnceLock::new(),
            work,
        }
    }

    /// The paused ones: everything that a person or a Fonso has turned off.
    pub fn paused_page(&self, asked: &Asked) -> PausedPage {
        self.work.looked_at(self.rows.len());
        let mut narrow = Narrow::new(self, asked);
        let mut paused = Vec::new();
        for (place, row) in self.rows.iter().enumerate() {
            if row.its.stands == Stands::Paused && narrow.lets_through(place, row) {
                paused.push(row.its.key.clone());
            }
        }
        PausedPage {
            paused,
            left_out: narrow.left_out,
        }
    }

    /// What was done so far.
    pub fn work(&self) -> Work {
        self.work.so_far()
    }
}

/// How many there are and nothing else: the folded names in it are private.
impl fmt::Debug for Automations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Automations")
            .field("rows", &self.rows.len())
            .field("kinds", &self.kinds.len())
            .finish_non_exhaustive()
    }
}

/// The id of its kind. One without anything to see could not be told from no kind.
fn kind_of(its: &Automation) -> Option<&Arc<str>> {
    let id = &its.kind.as_ref()?.id;
    let is_seen = |one: char| !one.is_whitespace() && sentences::is_visible(one);
    id.contains(is_seen).then_some(id)
}

/// Each computer's place by name.
fn in_order(all: &[Automation], work: &Counter) -> HashMap<TheirWords, usize> {
    let names: BTreeSet<&str> = all.iter().map(|its| its.computer.as_str()).collect();
    let mut names: Vec<(String, &str)> = (names.into_iter())
        .map(|name| {
            work.folded();
            (folded(name), name)
        })
        .collect();
    names.sort_by(|one, other| {
        work.compared();
        one.cmp(other)
    });
    (names.into_iter().enumerate())
        .map(|(place, (_, name))| (name.into(), place))
        .collect()
}

/// What is asked for, and how much it has kept away so far.
pub(crate) struct Narrow<'a> {
    all: &'a Automations,
    asked: &'a Asked,
    pub(crate) words: Words,
    pub(crate) left_out: LeftOut,
}

impl<'a> Narrow<'a> {
    pub(crate) fn new(all: &'a Automations, asked: &'a Asked) -> Self {
        Self {
            all,
            asked,
            words: Words::new(asked.typed.as_str(), &all.work),
            left_out: LeftOut::default(),
        }
    }

    /// Whether an automation belongs to what is asked for. Otherwise it's counted as left out.
    pub(crate) fn lets_through(&mut self, place: usize, row: &Row) -> bool {
        let fonso = row.its.fonso.as_ref();
        let has = |ids: &[Arc<str>], id: Option<&Arc<str>>| {
            ids.is_empty() || id.is_some_and(|id| ids.contains(id))
        };
        let fits = row.its.reaches_everyone
            || has(&self.asked.fonsos, fonso.map(|fonso| &fonso.id))
                && has(
                    &self.asked.workspaces,
                    fonso.and_then(|fonso| fonso.workspace.as_ref()),
                );
        if !fits {
            self.left_out.filter += 1;
            return false;
        }
        if !self.all.has_words(place, &self.words) {
            self.left_out.search += 1;
            return false;
        }
        true
    }
}
