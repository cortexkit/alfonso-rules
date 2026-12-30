//! The order of the Fonsos in the dock, and when it's made anew.
//!
//! A dock that sorts itself while a person reaches for it takes the Fonso away from under the finger. So the order is
//! made at quiet moments only, and stays otherwise, however much the needs change.

use std::cmp::Ordering;
use std::collections::HashSet;

use crate::ids::FonsoId;
use crate::known::Millis;

/// How long after the first answer the dock waits for the other computers before it sorts.
const WAIT_FOR_THE_OTHERS: Millis = 2_000;
/// Someone who was away for longer than this gets a new order. For a shorter time the old one is still in the mind.
const LONG_AWAY: Millis = 5 * 60 * 1_000;

/// How much a Fonso needs the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    /// The Fonso.
    pub fonso: FonsoId,
    /// How many questions and approvals it stands still for.
    pub stopping: u32,
    /// How many others wait.
    pub others: u32,
    /// Whether its board says that it can't go on.
    pub blocked: bool,
    /// Whether its board says that it works.
    pub working: bool,
    /// When it last did something.
    pub latest_activity: Option<Millis>,
}

impl Need {
    /// The neediest first. Each line decides only when all lines above are equal, so a hundred of the weaker never
    /// outweigh one of the stronger. The id at the end makes the order the same each time.
    pub fn neediest_first(&self, other: &Self) -> Ordering {
        (other.stopping.cmp(&self.stopping))
            .then(other.others.cmp(&self.others))
            .then(other.blocked.cmp(&self.blocked))
            .then(other.working.cmp(&self.working))
            .then(other.latest_activity.cmp(&self.latest_activity))
            .then_with(|| self.fonso.cmp(&other.fonso))
    }
}

/// The dock from left to right, and the place of the chosen Fonso in it.
///
/// The chosen one stands in the middle and the neediest right beside it, first right, then left, then right again: so
/// the shortest ways lead to those who need the person most. If the chosen one isn't in the list, all stand in the order
/// of their need, beginning at the left.
pub fn arrange(chosen: Option<&FonsoId>, needs: &[Need]) -> (Vec<FonsoId>, usize) {
    let mut others: Vec<&Need> = needs
        .iter()
        .filter(|need| Some(&need.fonso) != chosen)
        .collect();
    others.sort_by(|a, b| a.neediest_first(b));
    let others = others.into_iter().map(|need| need.fonso.clone());
    let Some(chosen) = chosen.filter(|chosen| needs.iter().any(|need| need.fonso == **chosen))
    else {
        return (others.collect(), 0);
    };
    let mut left = Vec::new();
    let mut right = Vec::new();
    for (index, fonso) in others.enumerate() {
        if index % 2 == 0 {
            right.push(fonso)
        } else {
            left.push(fonso)
        }
    }
    let middle = left.len();
    left.reverse();
    left.push(chosen.clone());
    left.append(&mut right);
    (left, middle)
}

/// Something that the dock has to know about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DockEvent {
    /// The list has changed, or the moment of [`Dock::wake_at`] has come.
    Rows,
    /// A computer has answered since the app was started or came back to the front.
    Answered {
        /// Whether all paired computers have now.
        all: bool,
    },
    /// `true` when a finger is put on the dock, `false` when it leaves.
    Touched(bool),
    /// The app has come back to the front after this long.
    Front {
        /// How long it was away.
        away: Millis,
    },
    /// The person has changed the filter, and `view` is what it lets through now.
    Filter,
    /// The person has picked a Fonso.
    Chosen(FonsoId),
}

/// The Fonsos that belong in the dock at the moment, in any order. [`crate::Merged::dock_view`] makes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DockView {
    /// Every Fonso that the filter lets through, without those that rest in the archive.
    pub needs: Vec<Need>,
    /// Whether any computer's names were read yet. While they weren't, an empty list doesn't mean that all are gone.
    pub names_read: bool,
}

/// Decides in which order the Fonsos stand in the dock.
///
/// It remembers the order and changes it as little as possible: one that joins is put at the right end, one that leaves
/// is taken out, and all others stay where they are. Everything is made anew only
///
/// - with the first list,
/// - when the filter changes,
/// - once after a start or after more than five minutes away: when all computers have answered or two seconds after the
///   first answer, unless a finger was faster.
///
/// It's never made anew while a finger is on the dock, and what was missed by that isn't made up for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dock {
    order: Vec<FonsoId>,
    chosen: Option<FonsoId>,
    /// Who was chosen when the last Fonso left the dock.
    before_none: Option<FonsoId>,
    touching: bool,
    waiting: Waiting,
}

/// Whether a new order is due after a start or a return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waiting {
    No,
    ForTheFirstAnswer,
    ForTheOthersUntil(Millis),
}

impl Dock {
    /// The dock after a start, with the order and the chosen Fonso from the disk, or empty the first time.
    pub fn new(order: Vec<FonsoId>, chosen: Option<FonsoId>) -> Self {
        Self {
            order,
            chosen,
            before_none: None,
            touching: false,
            waiting: Waiting::ForTheFirstAnswer,
        }
    }

    /// The Fonsos from left to right.
    pub fn order(&self) -> &[FonsoId] {
        &self.order
    }

    /// The Fonso that belongs in the middle of the screen. Read it after each new order: when the chosen one has left,
    /// it's a neighbour.
    pub fn chosen(&self) -> Option<&FonsoId> {
        self.chosen.as_ref()
    }

    /// Whom the disk should remember as the chosen one. When a filter has emptied the dock it's the one from before, because that one
    /// is chosen again as soon as it's back.
    pub fn to_remember(&self) -> Option<&FonsoId> {
        self.chosen.as_ref().or(self.before_none.as_ref())
    }

    /// When [`Dock::handle`] has to be called again although nothing happens, with [`DockEvent::Rows`]. The dock has no
    /// clock of its own.
    pub fn wake_at(&self) -> Option<Millis> {
        match self.waiting {
            Waiting::ForTheOthersUntil(moment) => Some(moment),
            Waiting::No | Waiting::ForTheFirstAnswer => None,
        }
    }

    /// Takes in an event together with the list as it is now, and returns the new order if it has changed.
    ///
    /// `now` is the reading of any clock that only runs forward.
    pub fn handle(
        &mut self,
        event: DockEvent,
        view: &DockView,
        now: Millis,
    ) -> Option<Vec<FonsoId>> {
        let mut anew = false;
        match event {
            DockEvent::Rows => {}
            DockEvent::Answered { all } => {
                if self.waiting != Waiting::No && all {
                    self.waiting = Waiting::No;
                    anew = true;
                } else if self.waiting == Waiting::ForTheFirstAnswer {
                    self.waiting =
                        Waiting::ForTheOthersUntil(now.saturating_add(WAIT_FOR_THE_OTHERS));
                }
            }
            DockEvent::Touched(on) => {
                self.touching = on;
                if on {
                    self.waiting = Waiting::No;
                }
            }
            DockEvent::Front { away } => {
                // The end of a touch gets lost when the app leaves the front under the finger.
                self.touching = false;
                if away > LONG_AWAY || self.waiting != Waiting::No {
                    self.waiting = Waiting::ForTheFirstAnswer;
                }
            }
            DockEvent::Filter => anew = true,
            DockEvent::Chosen(fonso) => {
                // One that isn't in the dock can't stand in the middle. Before the first list, it may still come.
                if self.order.is_empty() || view.needs.iter().any(|need| need.fonso == fonso) {
                    self.chosen = Some(fonso);
                }
            }
        }
        if matches!(self.waiting, Waiting::ForTheOthersUntil(moment) if now >= moment) {
            self.waiting = Waiting::No;
            anew = true;
        }
        if view.needs.is_empty() && !view.names_read {
            return None;
        }

        let before = self.order.clone();
        self.take_out_and_add(&view.needs);
        if before.is_empty() || (anew && !self.touching) {
            self.order = arrange(self.chosen.as_ref(), &view.needs).0;
        }
        (self.order != before).then(|| self.order.clone())
    }

    /// Takes out who has left, puts the new ones at the right end, and finds a new chosen one if that one has left.
    fn take_out_and_add(&mut self, needs: &[Need]) {
        let present: HashSet<&FonsoId> = needs.iter().map(|need| &need.fonso).collect();
        if !self
            .chosen
            .as_ref()
            .is_some_and(|chosen| present.contains(chosen))
        {
            // Somebody who has tried a filter in vain wants to be back where they were.
            let before = (self.before_none.as_ref()).filter(|fonso| present.contains(fonso));
            let next = self.neighbour_of_chosen(&present).or(before).cloned();
            let next = next.or_else(|| {
                let neediest = needs.iter().min_by(|a, b| a.neediest_first(b));
                neediest.map(|need| need.fonso.clone())
            });
            self.before_none = match next {
                Some(_) => None,
                None => self.to_remember().cloned(),
            };
            self.chosen = next;
        }
        self.order.retain(|fonso| present.contains(fonso));
        let standing: HashSet<&FonsoId> = self.order.iter().collect();
        let mut new: Vec<&Need> = needs
            .iter()
            .filter(|need| !standing.contains(&need.fonso))
            .collect();
        new.sort_by(|a, b| a.neediest_first(b));
        let new: Vec<FonsoId> = new.into_iter().map(|need| need.fonso.clone()).collect();
        self.order.extend(new);
    }

    /// The nearest Fonso to the right of the chosen one that is still there, else the nearest to the left.
    fn neighbour_of_chosen(&self, present: &HashSet<&FonsoId>) -> Option<&FonsoId> {
        let chosen = self.chosen.as_ref()?;
        let place = self.order.iter().position(|fonso| fonso == chosen)?;
        let right = self.order[place + 1..]
            .iter()
            .find(|fonso| present.contains(fonso));
        right.or_else(|| {
            self.order[..place]
                .iter()
                .rev()
                .find(|fonso| present.contains(fonso))
        })
    }
}
