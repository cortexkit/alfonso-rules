//! What a tap does in a list of things to tick, also where a thing lies inside another.
//!
//! A person ticks what a Fonso may reach: calendars, chats, mailboxes. A tick can give access, so every app has to understand a tap
//! the same way, and the list has to show everything that a yes would allow. This crate holds those rules. It has no words, no
//! picture and no connection: the app hands in the rows and the ids ticked, and gets back the ids ticked afterwards and a mark
//! for every row.
//!
//! # Things inside another
//!
//! A row can lie [`within`](Row::within) one above it, for example a mailbox in its account. There is one such layer, never more.
//! **A ticked account stands for everything in it, also for what comes later.** So its id says more than the ids of all its
//! mailboxes together, and the two are never mixed:
//!
//! ```text
//! [x] iCloud                the account is ticked: `icloud`
//!     [x] Inbox             through its account; its own id isn't in the answer
//!     [x] Archive           through its account
//!     [ ] Junk              stays out until it's ticked itself
//! [-] Google                only some of it: `google-inbox`
//!     [x] Inbox
//!     [ ] Receipts
//! ```
//!
//! | A tap on | does |
//! |---|---|
//! | an account that isn't ticked, or only partly | ticks it. A mailbox that [stays out](Row::stays_out) keeps its own tick |
//! | a ticked account | takes away everything in it, also a ticked Junk: with the account closed, nobody would see that it's still allowed |
//! | a mailbox under a ticked account | takes it out. The account's tick goes, and exactly the others stay ticked, one by one. New ones no longer come along: [`Change::no_longer_follows`] |
//! | a mailbox that stays out | ticks it or takes the tick away, whatever its account has |
//!
//! An account whose mailboxes are all ticked one by one is still only [`Mark::Partly`] ticked, because a new one doesn't come along.
//!
//! # A list that makes no sense
//!
//! If the layers can't be right (a mailbox before its account, an account within
//! another, one that stays out of nothing, an id twice), the list counts as flat:
//! every row for itself, by its own id. A row's full label names its account, so such a list still says what each tick allows.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

use std::collections::{BTreeMap, BTreeSet};

/// One thing in the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// Names it in a tap and in the answer.
    pub id: String,
    /// The id of the row that it lies in. That one comes before it, with only its other things between them.
    pub within: Option<String>,
    /// A tick on the row that it lies in doesn't mean this one. It has to be ticked itself.
    pub stays_out: bool,
    /// It means everything there is, such as "All chats". So it's never ticked together with another one.
    pub stands_alone: bool,
}

impl Row {
    /// A row that lies in no other.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            ..Self::default()
        }
    }
}

/// How a row is ticked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Nothing of it is allowed.
    Off,
    /// Only some of what lies in it.
    Partly,
    /// It's ticked itself.
    On,
    /// It's allowed because the row that it lies in is ticked.
    Through,
}

/// How a row stands, for drawing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    /// Its tick.
    pub mark: Mark,
    /// Whether a tap on it would change anything. If not, more would be ticked than the list allows.
    pub can_change: bool,
}

/// What a tap did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tapped {
    /// The ticks have changed.
    Changed(Change),
    /// Nothing has changed: so many would have to be ticked, and the list allows fewer.
    TooMany {
        /// How many ids there would be.
        needs: u64,
    },
    /// Nothing has changed: there's no such row, or nothing can be ticked in this list.
    Nothing,
}

/// The ticks after a tap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The ids ticked, in the list's order. That's the answer, too.
    pub ticked: Vec<String>,
    /// The row that no longer stands for everything in it, because one thing was taken out. Say that what's new in it doesn't
    /// come along any more.
    pub no_longer_follows: Option<String>,
}

/// A list to tick in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TickList {
    rows: Vec<Entry>,
    places: BTreeMap<String, usize>,
    max: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    id: String,
    within: Option<usize>,
    stays_out: bool,
    stands_alone: bool,
}

impl TickList {
    /// A list in the order in which it's drawn. At most `max` ids can be ticked; with one, a tick takes the place of the other.
    pub fn new(rows: Vec<Row>, max: u64) -> Self {
        let layers = layers(&rows);
        let mut entries = Vec::with_capacity(rows.len());
        let mut places = BTreeMap::new();
        for (place, row) in rows.into_iter().enumerate() {
            let within = (layers.as_ref()).and_then(|layers| layers.get(place).copied().flatten());
            places.entry(row.id.clone()).or_insert(place);
            entries.push(Entry {
                id: row.id,
                within,
                stays_out: row.stays_out && within.is_some(),
                stands_alone: row.stands_alone,
            });
        }
        Self {
            rows: entries,
            places,
            max,
        }
    }

    /// Whether any row lies in another. Without that, a list is drawn as it always was.
    pub fn has_layers(&self) -> bool {
        self.rows.iter().any(|row| row.within.is_some())
    }

    /// Each row's id with the id of the row that it lies in, as far as the layers make sense.
    pub fn rows(&self) -> impl Iterator<Item = (&str, Option<&str>)> {
        (self.rows.iter()).map(|row| {
            let within = row.within.and_then(|place| self.rows.get(place));
            (row.id.as_str(), within.map(|row| row.id.as_str()))
        })
    }

    /// The same ticks as they're kept and sent: in the list's order, without an id that isn't in it, and without one that is
    /// ticked through the row that it lies in.
    pub fn settled<'a>(&self, ticked: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        self.ids(&self.places_of(ticked))
    }

    /// How every row stands, in the list's order.
    pub fn shown<'a>(&self, ticked: impl IntoIterator<Item = &'a str>) -> Vec<Shown> {
        let ticked = self.places_of(ticked);
        (0..self.rows.len())
            .map(|place| Shown {
                mark: self.mark(&ticked, place),
                can_change: matches!(self.tapped(&ticked, place), After::Changed { .. }),
            })
            .collect()
    }

    /// A tap on the row with this id.
    pub fn tap<'a>(&self, ticked: impl IntoIterator<Item = &'a str>, id: &str) -> Tapped {
        let Some(&place) = self.places.get(id) else {
            return Tapped::Nothing;
        };
        match self.tapped(&self.places_of(ticked), place) {
            After::Changed { ticked, left } => Tapped::Changed(Change {
                ticked: self.ids(&ticked),
                no_longer_follows: left
                    .and_then(|place| self.rows.get(place))
                    .map(|row| row.id.clone()),
            }),
            After::TooMany(needs) => Tapped::TooMany { needs },
            After::Nothing => Tapped::Nothing,
        }
    }

    fn places_of<'a>(&self, ticked: impl IntoIterator<Item = &'a str>) -> BTreeSet<usize> {
        let mut places: BTreeSet<usize> = (ticked.into_iter())
            .filter_map(|id| self.places.get(id).copied())
            .collect();
        self.leave_out_covered(&mut places);
        places
    }

    fn ids(&self, places: &BTreeSet<usize>) -> Vec<String> {
        (places.iter())
            .filter_map(|&place| self.rows.get(place))
            .map(|row| row.id.clone())
            .collect()
    }

    fn leave_out_covered(&self, places: &mut BTreeSet<usize>) {
        let all = places.clone();
        places.retain(|&place| self.covering(&all, place).is_none());
    }

    /// The ticked row that this one is allowed through.
    fn covering(&self, ticked: &BTreeSet<usize>, place: usize) -> Option<usize> {
        let row = self.rows.get(place)?;
        row.within
            .filter(|within| !row.stays_out && ticked.contains(within))
    }

    fn inside(&self, place: usize) -> impl Iterator<Item = usize> {
        (self.rows.iter().enumerate())
            .filter(move |(_, row)| row.within == Some(place))
            .map(|(place, _)| place)
    }

    fn mark(&self, ticked: &BTreeSet<usize>, place: usize) -> Mark {
        if ticked.contains(&place) {
            Mark::On
        } else if self.covering(ticked, place).is_some() {
            Mark::Through
        } else if self.inside(place).any(|inner| ticked.contains(&inner)) {
            Mark::Partly
        } else {
            Mark::Off
        }
    }

    fn tapped(&self, ticked: &BTreeSet<usize>, place: usize) -> After {
        let Some(row) = self.rows.get(place) else {
            return After::Nothing;
        };
        if self.max == 0 {
            return After::Nothing;
        }
        let mut after = ticked.clone();
        let mut left = None;
        if after.remove(&place) {
            after.retain(|inner| self.rows.get(*inner).and_then(|row| row.within) != Some(place));
            return After::Changed {
                ticked: after,
                left,
            };
        }
        let whole = self.covering(ticked, place);
        // A tap on something that is allowed through its account takes it out, also where only one thing can be ticked.
        if row.stands_alone || (self.max == 1 && whole.is_none()) {
            return After::Changed {
                ticked: BTreeSet::from([place]),
                left,
            };
        }
        after.retain(|other| self.rows.get(*other).is_some_and(|row| !row.stands_alone));
        if let Some(whole) = whole {
            after.remove(&whole);
            after.extend(self.inside(whole).filter(|inner| {
                *inner != place && self.rows.get(*inner).is_some_and(|row| !row.stays_out)
            }));
            left = Some(whole);
        } else {
            after.insert(place);
            self.leave_out_covered(&mut after);
        }
        let needs = after.len() as u64;
        if needs > self.max {
            After::TooMany(needs)
        } else {
            After::Changed {
                ticked: after,
                left,
            }
        }
    }
}

enum After {
    Changed {
        ticked: BTreeSet<usize>,
        left: Option<usize>,
    },
    TooMany(u64),
    Nothing,
}

/// For each row the place of the one that it lies in. `None` if the layers can't be right.
fn layers(rows: &[Row]) -> Option<Vec<Option<usize>>> {
    let ids: BTreeSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    if ids.len() != rows.len() {
        return None;
    }
    let mut layers = Vec::with_capacity(rows.len());
    // The last row that lies in no other. Only that one can hold the next.
    let mut open: Option<(usize, &Row)> = None;
    for (place, row) in rows.iter().enumerate() {
        match &row.within {
            // A thing that stays out has to say out of what.
            None if row.stays_out => return None,
            None => {
                open = Some((place, row));
                layers.push(None);
            }
            Some(within) => {
                let (whole, _) = open.filter(|(_, whole)| {
                    whole.id == *within && !whole.stands_alone && !row.stands_alone
                })?;
                layers.push(Some(whole));
            }
        }
    }
    Some(layers)
}
