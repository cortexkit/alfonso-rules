//! The page of one kind.

use chrono::TimeZone;
use sentences::Millis;

use crate::{
    Asked, Automations, Day, Key, LeftOut, Need, Stands, TheirWords, When,
    automations::{Narrow, Row},
    days::Calendar,
};

/// Everything of one kind. Each automation stands in one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindPage {
    /// The name of the kind.
    pub title: TheirWords,
    /// What stands below the name.
    pub about: Option<About>,
    /// Those that need the person, in the order of the main page.
    pub needs: Vec<Key>,
    /// The others that are on.
    pub others: Others,
    /// Under PAUSED, by name.
    pub paused: Vec<Key>,
    /// How many of this kind aren't on the page.
    pub left_out: LeftOut,
    /// The next moment at which the same facts give another page. The app asks again then. How long ago a run was isn't on this page, so
    /// it isn't in here either.
    pub changes_at: Option<Millis>,
}

/// What a kind is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    /// The whole purpose that more than half of its automations have. It can be long: the app shows two lines of it and then “More”.
    Purpose(TheirWords),
    /// The automations have purposes of their own, so this is only the short line of the kind. There's no longer text behind it, so an
    /// app never offers “More” for it.
    Line(TheirWords),
}

/// Those of a kind that are on and don't need the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Others {
    /// By name.
    ByName(Vec<Key>),
    /// Every one of the kind that is on runs a single time, so they stand by time. At the same time they stand by name.
    ByDay {
        /// Under TODAY. First comes what is late: its time is over, on whatever day that was.
        today: Vec<Due>,
        /// Under TOMORROW.
        tomorrow: Vec<Due>,
        /// Under LATER.
        later: Vec<Due>,
    },
}

/// One that runs a single time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    /// Which one.
    pub key: Key,
    /// When. [`words::moment`](crate::words::moment) writes it for the right side of the row.
    pub when: When,
}

impl Automations {
    /// The page of a kind, or `None` if there isn't a single automation of it.
    pub fn kind_page<Zone: TimeZone>(
        &self,
        id: &str,
        asked: &Asked,
        now: Millis,
        zone: &Zone,
    ) -> Option<KindPage> {
        self.work.looked_at(self.rows.len());
        let (kind_place, kind) =
            (self.kinds.iter().enumerate()).find(|(_, kind)| &*kind.id == id)?;
        let mut narrow = Narrow::new(self, asked);
        let mut needs: Vec<(Need, &Row)> = Vec::new();
        let mut others: Vec<&Row> = Vec::new();
        let mut paused = Vec::new();
        let mut is_by_day = true;
        for (place, row) in self.rows.iter().enumerate() {
            if row.kind != Some(kind_place) || !narrow.lets_through(place, row) {
                continue;
            }
            let is_on = matches!(row.its.stands, Stands::On | Stands::Unknown);
            is_by_day &= !is_on || row.its.once().is_some();
            match row.its.need() {
                Some(need) => needs.push((need, row)),
                None if is_on => others.push(row),
                None if row.its.stands == Stands::Paused => paused.push(row.its.key.clone()),
                None => narrow.left_out.review += 1,
            }
        }
        // It keeps the order by name.
        needs.sort_by_key(|(need, _)| need.urgency());
        let calendar = Calendar::new(now, zone);
        let mut changes_at = None;
        let others = if is_by_day && !others.is_empty() {
            let (by_day, turn) = by_day(&others, &calendar);
            changes_at = turn;
            by_day
        } else {
            Others::ByName(others.iter().map(|row| row.its.key.clone()).collect())
        };
        let purpose = kind.purpose.clone().map(About::Purpose);
        Some(KindPage {
            title: kind.title.clone(),
            about: purpose.or_else(|| kind.line.clone().map(About::Line)),
            needs: (needs.iter()).map(|(_, row)| row.its.key.clone()).collect(),
            others,
            paused,
            left_out: narrow.left_out,
            changes_at,
        })
    }
}

/// Puts them under their days, and says when one of them comes under another day or is written in another way.
fn by_day<Zone: TimeZone>(
    rows: &[&Row],
    calendar: &Calendar<'_, Zone>,
) -> (Others, Option<Millis>) {
    let mut all: Vec<Due> = (rows.iter())
        .filter_map(|row| {
            Some(Due {
                key: row.its.key.clone(),
                when: calendar.when(row.its.once()?),
            })
        })
        .collect();
    all.sort_by_key(|due| due.when.at);
    let turn = calendar.next_turn(all.iter().map(|due| due.when));
    let (mut today, mut tomorrow, mut later) = (Vec::new(), Vec::new(), Vec::new());
    for due in all {
        match due.when.day {
            Day::Earlier | Day::Today => today.push(due),
            Day::Tomorrow => tomorrow.push(due),
            Day::Later | Day::OtherYear => later.push(due),
        }
    }
    let others = Others::ByDay {
        today,
        tomorrow,
        later,
    };
    (others, turn)
}
