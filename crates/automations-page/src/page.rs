//! The main page: what needs the person, and what runs.

use std::{collections::HashMap, sync::Arc};

use chrono::TimeZone;
use sentences::Millis;

use crate::{
    Asked, Automations, Found, Key, LeftOut, Need, Stands, TheirWords, When,
    automations::{KindRow, Narrow, Row},
    days::Calendar,
};

/// So many automations of one kind stand singly under NEEDS YOU for one reason. With more of them they're one row.
const SINGLY: u64 = 2;

/// What the main page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Nothing was typed.
    Page(Page),
    /// What was found for the words that were typed.
    Found(Found),
}

/// The page while nothing is typed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// Under NEEDS YOU: first what waits for an approval, a key or a sign-in, then what failed, then what was stopped. Inside of each
    /// by name.
    pub needs: Vec<NeedRow>,
    /// Under RUNNING: everything that is on, also what stands in `needs`. The kinds with several come first, the largest at the top,
    /// then the single ones, each by name.
    pub running: Vec<RunRow>,
    /// How many are paused. At 0 the row isn't there.
    pub paused: u64,
    /// There isn't a single automation. If none was removed either, the app says [`words::nothing_yet`](crate::words::nothing_yet).
    /// A page that is empty because of the filter or a review has `false` here, and `left_out` says why it's empty.
    pub is_empty: bool,
    /// What isn't on the page.
    pub left_out: LeftOut,
    /// The next moment at which the same facts give another page. The app asks again then.
    pub changes_at: Option<Millis>,
}

/// A row under NEEDS YOU.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NeedRow {
    /// One automation. The app says why in words of its own, because only it knows when it failed and what the computer said.
    One {
        /// Which one.
        key: Key,
        /// What it needs.
        need: Need,
    },
    /// More than two of one kind for the same reason. A tap opens the page of the kind, and
    /// [`words::several`](crate::words::several) has the line.
    Several {
        /// The id of the kind.
        kind: Arc<str>,
        /// Its name.
        title: TheirWords,
        /// What all of them need.
        need: Need,
        /// How many there are.
        count: u64,
        /// How many of the kind are on, if all of these are. When some of them are off, there's no whole to compare them with.
        of: Option<u64>,
    },
}

/// A row under RUNNING.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunRow {
    /// Two or more of one kind. A tap opens its page.
    Kind {
        /// The id of the kind.
        kind: Arc<str>,
        /// Its name.
        title: TheirWords,
        /// What stands below it, if there's anything to say.
        says: Option<KindSays>,
        /// How many are on.
        count: u64,
    },
    /// One of a kind, one without a kind, or one in a state that the app doesn't know.
    One {
        /// Which one.
        key: Key,
    },
}

/// What stands below the name of a kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KindSays {
    /// The short line of the kind, or a purpose that most of them have. The app cuts it to one line.
    Line(TheirWords),
    /// Each of them runs a single time, and this is the next time: see [`words::next`](crate::words::next).
    Next(When),
}

/// What of one kind is on.
#[derive(Default)]
struct Running {
    count: u64,
    /// How many of them run a single time.
    once: u64,
    /// The first time that isn't over.
    next: Option<Millis>,
}

/// How many of one kind have the same need.
#[derive(Default)]
struct Needing {
    count: u64,
    /// How many of them are on.
    on: u64,
}

/// A row with all by which it's sorted.
struct Placed<'a> {
    urgency: u8,
    name: &'a str,
    written: &'a str,
    /// Where the names are equal: a kind before an automation, then the place among its own.
    place: (bool, usize, Need),
    row: NeedRow,
}

impl Automations {
    /// The main page, or what was found if something was typed.
    pub fn page<Zone: TimeZone>(&self, asked: &Asked, now: Millis, zone: &Zone) -> Shown {
        self.work.looked_at(self.rows.len());
        let mut narrow = Narrow::new(self, asked);
        if !narrow.words.is_empty() {
            return Shown::Found(self.found(narrow));
        }
        let mut page = Page {
            is_empty: self.rows.is_empty(),
            ..Page::default()
        };
        let mut waiting: Vec<(usize, &Row, Need)> = Vec::new();
        let mut on: Vec<&Row> = Vec::new();
        let mut kinds: HashMap<usize, Running> = HashMap::new();
        let mut needing: HashMap<(usize, Need), Needing> = HashMap::new();
        for (place, row) in self.rows.iter().enumerate() {
            if !narrow.lets_through(place, row) {
                continue;
            }
            let need = row.its.need();
            if let Some(need) = need {
                waiting.push((place, row, need));
                if let Some(kind) = row.in_fold() {
                    let of = needing.entry((kind, need)).or_default();
                    of.count += 1;
                    of.on += u64::from(row.its.stands == Stands::On);
                }
            }
            match row.its.stands {
                Stands::Paused => page.paused += 1,
                Stands::Off(_) => narrow.left_out.review += u64::from(need.is_none()),
                Stands::On | Stands::Unknown => {
                    on.push(row);
                    if let Some(kind) = row.in_fold() {
                        kinds.entry(kind).or_default().add(row, now);
                    }
                }
            }
        }
        page.left_out = narrow.left_out;
        page.needs = self.needs(waiting, &needing, &kinds);
        let calendar = Calendar::new(now, zone);
        for (place, kind) in self.kinds.iter().enumerate() {
            if let Some(running) = kinds.get(&place).filter(|running| running.count > 1) {
                page.running.push(running.row(kind, &calendar));
            }
        }
        // It keeps the order by name between equal counts.
        page.running.sort_by_key(|row| {
            let count = match row {
                RunRow::Kind { count, .. } => *count,
                RunRow::One { .. } => 0,
            };
            std::cmp::Reverse(count)
        });
        page.changes_at = changes_at(&page.running, &calendar);
        let is_single = |row: &&Row| {
            let running = row.in_fold().and_then(|kind| kinds.get(&kind));
            running.is_none_or(|running| running.count == 1)
        };
        let single = on.into_iter().filter(is_single).map(|row| RunRow::One {
            key: row.its.key.clone(),
        });
        page.running.extend(single);
        Shown::Page(page)
    }

    fn needs(
        &self,
        waiting: Vec<(usize, &Row, Need)>,
        needing: &HashMap<(usize, Need), Needing>,
        kinds: &HashMap<usize, Running>,
    ) -> Vec<NeedRow> {
        let is_folded = |kind: Option<usize>, need: Need| {
            kind.and_then(|kind| needing.get(&(kind, need)))
                .is_some_and(|needing| needing.count > SINGLY)
        };
        let ones = (waiting.into_iter())
            .filter(|(_, row, need)| !is_folded(row.in_fold(), *need))
            .map(|(place, row, need)| Placed {
                urgency: need.urgency(),
                name: &row.name,
                written: row.its.name.as_str(),
                place: (true, place, need),
                row: NeedRow::One {
                    key: row.its.key.clone(),
                    need,
                },
            });
        let several = needing.iter().filter_map(|((place, need), needing)| {
            let kind = self.kinds.get(*place).filter(|_| needing.count > SINGLY)?;
            let of = kinds.get(place).map(|running| running.count);
            Some(Placed {
                urgency: need.urgency(),
                name: &kind.name,
                written: kind.title.as_str(),
                place: (false, *place, *need),
                row: NeedRow::Several {
                    kind: kind.id.clone(),
                    title: kind.title.clone(),
                    need: *need,
                    count: needing.count,
                    of: of.filter(|_| needing.on == needing.count),
                },
            })
        });
        let mut rows: Vec<Placed<'_>> = ones.chain(several).collect();
        rows.sort_by(|one, other| {
            self.work.compared();
            (one.urgency.cmp(&other.urgency))
                .then_with(|| one.name.cmp(other.name))
                .then_with(|| one.written.cmp(other.written))
                .then_with(|| one.place.cmp(&other.place))
        });
        rows.into_iter().map(|placed| placed.row).collect()
    }
}

impl Row {
    /// Its kind, if it may stand in one row with others of it. One in an unknown state may not: a number would hide it.
    fn in_fold(&self) -> Option<usize> {
        self.kind.filter(|_| self.its.stands != Stands::Unknown)
    }
}

impl Running {
    fn add(&mut self, row: &Row, now: Millis) {
        self.count += 1;
        if let Some(at) = row.its.once() {
            self.once += 1;
            if at > now && self.next.is_none_or(|next| at < next) {
                self.next = Some(at);
            }
        }
    }

    fn row<Zone: TimeZone>(&self, kind: &KindRow, calendar: &Calendar<'_, Zone>) -> RunRow {
        // When every time is over, nothing is next, and the kind says what it's for.
        let next = self.next.filter(|_| self.once == self.count);
        let line = || kind.line.clone().or_else(|| kind.purpose.clone());
        RunRow::Kind {
            kind: kind.id.clone(),
            title: kind.title.clone(),
            says: next.map_or_else(
                || line().map(KindSays::Line),
                |at| Some(KindSays::Next(calendar.when(at))),
            ),
            count: self.count,
        }
    }
}

/// When the first of these rows says something else: its time is over, or it's written as another day.
fn changes_at<Zone: TimeZone>(rows: &[RunRow], calendar: &Calendar<'_, Zone>) -> Option<Millis> {
    let next = || {
        rows.iter().filter_map(|row| match row {
            RunRow::Kind {
                says: Some(KindSays::Next(when)),
                ..
            } => Some(*when),
            _ => None,
        })
    };
    let over = next().map(|when| when.at).min();
    let turn = calendar.next_turn(next());
    over.into_iter().chain(turn).min()
}
