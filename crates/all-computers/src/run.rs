//! Several computers, updated one after the other with what the person confirmed once.
//!
//! Nothing here is remembered: whoever asks gives what the computers say now, and gets where everything stands and what comes next. So a
//! phone that was closed in the middle goes on as if it had been open.

use sentences::Millis;

use crate::{
    offer::offer,
    phone::ComputerName,
    rules::{Condition, Reach, Seen, Which, in_order, name},
    snapshot::{Apply, CameTo, ItsWord, Progress, Served, Snapshot, Yes},
    together::{digest, order},
};

const MINUTE: Millis = 60 * 1_000;
const HOUR: Millis = 60 * MINUTE;
/// For so long a lost connection is only the restart that belongs to every update.
const RESTART: Millis = 5 * MINUTE;
/// For so long a computer keeps a yes.
const KEPT: Millis = 2 * HOUR;
/// By so much the clocks of two computers may differ.
const CLOCKS: Millis = 10 * MINUTE;
/// So long after a yes, an update that it began is over, or the computer doesn't come back by itself.
const OVER: Millis = 3 * HOUR;

/// What the person confirmed on this device: each computer and its plan, in the order in which they're updated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The device that signed. Only that one can start the updates.
    by: String,
    computers: Vec<Confirmed>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Confirmed {
    id: String,
    digest: String,
    at: Moment,
}

/// When something was confirmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Moment {
    at_ms: Millis,
    /// Whether it's the moment in what was signed. It's by the clock of the device that signed, and every computer passes on the same number.
    /// Otherwise it's about when it was, by the clock of some computer.
    is_signed: bool,
}

impl Moment {
    fn signed(at_ms: Millis) -> Self {
        Self {
            at_ms,
            is_signed: true,
        }
    }

    fn about(at_ms: Millis) -> Self {
        Self {
            at_ms,
            is_signed: false,
        }
    }

    /// Whether this is surely earlier. Two signed moments of one device can be compared exactly, all others only roughly.
    fn is_before(self, other: Self) -> bool {
        let slack = if self.is_signed && other.is_signed {
            0
        } else {
            CLOCKS
        };
        self.at_ms.saturating_add(slack) < other.at_ms
    }
}

impl Run {
    /// Right after the person has confirmed. `me` is the fingerprint by which the other computers know this device, as they name it in `by`.
    /// `issued_at_ms` is the moment in what was signed. `computers` are the ids with their plans, in the order of [`order`]: all
    /// that were ticked, the one that the app runs on among them.
    ///
    /// If a run is still in sight, take [`Run::confirmed_again`] of that one. Otherwise a computer of it that hasn't come back would be
    /// forgotten.
    ///
    /// Call [`where_it_stands`] with it once every computer has answered `updates.accept` and was read anew after that. Before, a computer
    /// doesn't show yet that it keeps the yes, and would count as [`RunState::NotStarted`].
    #[must_use]
    pub fn new(me: &str, issued_at_ms: Millis, computers: &[(&str, &str)]) -> Self {
        let run = Self {
            by: me.to_owned(),
            computers: Vec::new(),
        };
        run.confirmed_again(issued_at_ms, computers)
    }

    /// The same run after the person has confirmed once more for some of its computers ([`Next::AskAgain`]). The others stay in it, so that
    /// one that hasn't come back still stands in the way.
    #[must_use]
    pub fn confirmed_again(&self, issued_at_ms: Millis, computers: &[(&str, &str)]) -> Self {
        let mut run = self.clone();
        for &(id, digest) in computers {
            let confirmed = Confirmed {
                id: id.to_owned(),
                digest: digest.to_owned(),
                at: Moment::signed(issued_at_ms),
            };
            match run.computers.iter_mut().find(|one| one.id == id) {
                Some(before) => *before = confirmed,
                None => run.computers.push(confirmed),
            }
        }
        run
    }

    /// The ids and plans, in the order in which the computers are updated.
    pub fn computers(&self) -> impl Iterator<Item = (&str, &str)> {
        self.computers
            .iter()
            .map(|one| (one.id.as_str(), one.digest.as_str()))
    }
}

/// Where a run stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stand {
    /// One for each computer that the app still knows, in the order in which they're updated.
    pub lines: Vec<RunLine>,
    /// What the app does now.
    pub next: Next,
}

/// One computer in the window that shows the progress.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunLine {
    /// The computer's key.
    pub id: String,
    /// Its name as the app gave it.
    pub name: String,
    /// How far it is.
    pub state: RunState,
}

/// How far one computer of a run is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunState {
    /// It can begin, and this other one goes first.
    Waits(ComputerName),
    /// It's its turn. The start goes out now, or is on its way.
    Starts,
    /// It's being updated.
    Working(Progress),
    /// The connection was lost during its update, which belongs to every update. Also if it's connected and has said nothing yet.
    Restarting,
    /// It should have been back by now.
    Away {
        /// Since when it's gone, if somebody knows.
        since_ms: Option<Millis>,
    },
    /// It's updated, and nothing is worse than before.
    Updated,
    /// It's updated, and these parts aren't well now.
    Trouble {
        /// At least one.
        parts: Vec<TroubledPart>,
    },
    /// The update failed, and the computer says for certain that nothing changed there.
    NothingChanged {
        /// What it says about it itself.
        says: Option<Served>,
    },
    /// The update failed or was cut off, and something may be half done there.
    NotFinished {
        /// What the computer says about it itself.
        says: Option<Served>,
    },
    /// It went off before anything began there.
    OffNow,
    /// Another update is under way there, which wasn't confirmed here.
    Busy,
    /// Nothing began there, and it doesn't keep the yes any more.
    NotStarted,
}

/// A part that isn't well after an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TroubledPart {
    /// Its id.
    pub id: String,
    /// What it's called.
    pub name: String,
    /// Whether it doesn't run. Otherwise it runs and has a problem, or nobody can say yet that it's well.
    pub not_running: bool,
}

/// What the app does now. All of them are ids of computers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// Start this one, with its plan from the run. The same call twice is harmless: the computer answers with the same update. The one that the
    /// app runs on gets no call; the app updates it as it always does.
    Start(String),
    /// Something is under way. The next answer of a computer, or five minutes without one, can change that.
    Wait,
    /// `about` is in the way, because it hasn't come back or isn't well. Only the person can say whether `then` begins all the same. If so,
    /// the app gives `about` in `past` from then on.
    AskToGoOn {
        /// The one in the way.
        about: String,
        /// The one that would begin.
        then: String,
    },
    /// Nothing is left that can begin, and these need to be confirmed once more. Their plans are in [`ticks`](crate::ticks).
    AskAgain {
        /// In the order in which they're updated.
        ids: Vec<String>,
        /// Why one confirmation wasn't enough.
        because: Because,
    },
    /// There's nothing to do. The lines can still change: a computer that was off can come back while it keeps its yes, and gets its turn then.
    /// So ask anew with every answer of a computer, as long as the app is open.
    Done,
}

/// Why the person has to confirm once more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Because {
    /// Two hours are over, for all of them.
    TooLate,
    /// At least one has other updates now than the ones that were confirmed.
    PlanChanged,
    /// Something else, for example somebody took the confirmation back.
    Other,
}

/// A run that this device has confirmed and that hasn't ended, worked out from the computers alone. `me` is the one from
/// [`Run::new`].
///
/// There's one as long as a computer keeps a yes from this device or carries out an update that this device confirmed. In it are all those
/// computers, and the ones on which an update from this device began since, so that the window also shows what is done. A computer that has
/// dropped its yes without having begun isn't in it: nobody can tell any more that it was confirmed. Neither is the one that the app runs on,
/// until its own update began, because it keeps no yes for itself.
///
/// After the app was opened, call it once every computer has answered or is known to be off.
#[must_use]
pub fn run_in_sight(seen: &[Seen<'_>], me: &str) -> Option<Run> {
    let others = || seen.iter().filter(|seen| !seen.here);
    let own = seen.iter().filter(|seen| seen.here).find_map(|seen| {
        let apply = seen.live()?.apply.as_ref()?;
        let is_mine = apply.by.as_deref().is_none_or(|by| by == me);
        let started_at_ms = apply.started_at_ms.filter(|_| is_mine)?;
        Some((seen.id, apply, started_at_ms))
    });
    // The newest moment that any computer names. Whoever is off can't tell itself that its two hours are over.
    let newest = seen
        .iter()
        .filter_map(|seen| seen.live()?.read_at_ms())
        .max();
    let earliest = others()
        .filter_map(|seen| held(seen, me, newest))
        .map(|(_, at)| at)
        .min_by_key(|at| at.at_ms);
    // The update of the computer that the app runs on is the last one of its run, when no other computer keeps or does anything any more.
    // Alfonso restarts in the middle of it.
    let since = earliest.or_else(|| {
        let (_, _, started_at_ms) = own.filter(|(_, apply, _)| goes_on(apply))?;
        others()
            .filter_map(|seen| done(seen, me))
            .map(|(_, at)| at)
            .filter(|at| {
                let after = started_at_ms.saturating_sub(at.at_ms);
                (-CLOCKS..OVER).contains(&after)
            })
            .max_by_key(|at| at.at_ms)
    })?;
    let mut computers: Vec<Confirmed> = Vec::new();
    for one in others() {
        let done = || done(one, me).filter(|(_, at)| !at.is_before(since));
        if let Some((digest, at)) = held(one, me, newest).or_else(done) {
            computers.push(Confirmed {
                id: one.id.to_owned(),
                digest: digest.to_owned(),
                at,
            });
        }
    }
    if let Some((id, apply, started_at_ms)) = own
        && let Some(digest) = &apply.digest
        && !began_before(started_at_ms, since, true)
    {
        computers.push(Confirmed {
            id: id.to_owned(),
            digest: digest.clone(),
            at: since,
        });
    }
    let ids: Vec<&str> = computers.iter().map(|one| one.id.as_str()).collect();
    let order = order(seen, &ids);
    let place = |one: &Confirmed| order.iter().position(|id| *id == one.id);
    computers.sort_by_cached_key(place);
    Some(Run {
        by: me.to_owned(),
        computers,
    })
}

/// The plan that a computer carries out or still keeps for this device, and when it was confirmed.
fn held<'a>(seen: &Seen<'a>, me: &str, newest: Option<Millis>) -> Option<(&'a str, Moment)> {
    let snapshot = seen.known()?;
    let is_over = |end_ms: Millis| {
        let is_off = seen.live().is_none();
        is_off && newest.is_some_and(|newest| end_ms.saturating_add(CLOCKS) < newest)
    };
    if let Some(apply) = snapshot.apply.as_ref().filter(|apply| goes_on(apply)) {
        let (digest, at) = confirmed(apply, me)?;
        return (!is_over(at.at_ms.saturating_add(OVER))).then_some((digest, at));
    }
    let yes = snapshot.kept.as_ref().filter(|yes| yes.by == me)?;
    let end_ms = yes
        .good_until_ms
        .or_else(|| Some(yes.issued_at_ms?.saturating_add(KEPT)))?;
    let at = yes.issued_at_ms.map_or_else(
        || Moment::about(end_ms.saturating_sub(KEPT)),
        Moment::signed,
    );
    // The start that was sent may have begun it.
    let end_ms = if seen.start_sent {
        at.at_ms.saturating_add(OVER)
    } else {
        end_ms
    };
    (!is_over(end_ms)).then_some((&yes.digest, at))
}

/// The plan of an update that this device confirmed and that has ended, and when it was confirmed.
fn done<'a>(seen: &Seen<'a>, me: &str) -> Option<(&'a str, Moment)> {
    let apply = seen.known()?.apply.as_ref()?;
    confirmed(apply, me).filter(|_| !goes_on(apply))
}

/// What of an update this device confirmed, and when. Without the signed moment it's about when the update began.
fn confirmed<'a>(apply: &'a Apply, me: &str) -> Option<(&'a str, Moment)> {
    let digest = apply.digest.as_deref()?;
    let at = match (apply.issued_at_ms, apply.started_at_ms) {
        (Some(at_ms), _) => Moment::signed(at_ms),
        (None, Some(at_ms)) => Moment::about(at_ms),
        (None, None) => return None,
    };
    (apply.by.as_deref() == Some(me)).then_some((digest, at))
}

fn goes_on(apply: &Apply) -> bool {
    matches!(apply.came_to, CameTo::GoesOn(_))
}

/// Whether an update surely began before something was confirmed. `is_here`: by this device's clock, which also gave the signed moment.
fn began_before(started_at_ms: Millis, confirmed: Moment, is_here: bool) -> bool {
    let started = Moment {
        at_ms: started_at_ms,
        is_signed: is_here,
    };
    started.is_before(confirmed)
}

/// Where a run stands, and what the app does now. `past` has the ids of the computers about which the person has said "go on all the same"
/// since the app was opened.
///
/// The same answers of the computers always give the same result. `now_ms` is this device's clock. It's compared with
/// [`Reach::Off`], which is by the same clock, and never with what a computer says.
#[must_use]
pub fn where_it_stands(seen: &[Seen<'_>], run: &Run, past: &[&str], now_ms: Millis) -> Stand {
    let mut computers: Vec<(&Seen<'_>, Fact)> = run
        .computers
        .iter()
        .filter_map(|one| {
            let this = seen.iter().find(|seen| seen.id == one.id)?;
            Some((this, fact(seen, this, one, &run.by, now_ms)))
        })
        .collect();
    // It's the last one in the run already, unless the app gave the computers in another order.
    computers.sort_by_key(|(seen, _)| seen.here);

    let first = |is: &dyn Fn(&Seen<'_>, &Fact) -> bool| {
        computers
            .iter()
            .find(|(seen, fact)| is(seen, fact))
            .map(|(seen, _)| *seen)
    };
    let at_work = first(&|_, fact| fact.is_at_work()).or_else(|| at_work_besides(seen, run));
    let doubtful = first(&|seen, fact| fact.is_doubtful() && !past.contains(&seen.id));
    let ready = first(&|_, fact| *fact == Fact::Ready);
    let id = |seen: &Seen<'_>| seen.id.to_owned();
    let next = match (at_work, ready, doubtful) {
        (Some(_), _, _) => Next::Wait,
        (None, Some(ready), None) => Next::Start(id(ready)),
        (None, Some(ready), Some(doubtful)) => Next::AskToGoOn {
            about: id(doubtful),
            then: id(ready),
        },
        (None, None, _) => {
            let again: Vec<(&Seen<'_>, String)> = computers
                .iter()
                .filter(|(_, fact)| *fact == Fact::Is(RunState::NotStarted))
                // Confirmed once more, it would refuse the start once more.
                .filter(|(seen, _)| !refuses(seen, run))
                // To ask for one that has nothing to confirm would end in the same place.
                .filter_map(|(seen, _)| Some((*seen, digest(&offer(seen))?.to_owned())))
                .collect();
            if again.is_empty() {
                Next::Done
            } else {
                Next::AskAgain {
                    because: because(run, &again, now_ms),
                    ids: again.iter().map(|(seen, _)| id(seen)).collect(),
                }
            }
        }
    };

    let in_the_way = at_work.or(doubtful).or(ready);
    let lines = computers
        .iter()
        .enumerate()
        .map(|(at, (seen, fact))| {
            let state = match fact {
                Fact::Is(state) => state.clone(),
                Fact::Ready if matches!(&next, Next::Start(id) if id == seen.id) => {
                    RunState::Starts
                }
                Fact::Ready => {
                    // The nearest one before it, because that's what it really waits for. One that came back late has none before it.
                    let before = computers.iter().take(at).rev().find(|(other, fact)| {
                        *fact == Fact::Ready
                            || fact.is_at_work()
                            || fact.is_doubtful() && !past.contains(&other.id)
                    });
                    before
                        .map(|(other, _)| *other)
                        .or(in_the_way)
                        .map_or(RunState::Starts, |other| {
                            RunState::Waits(ComputerName::of(other))
                        })
                }
            };
            RunLine {
                id: seen.id.to_owned(),
                name: seen.name.to_owned(),
                state,
            }
        })
        .collect();
    Stand { lines, next }
}

/// A computer that isn't in the run and is being updated from this device all the same: it had been away for so long that nobody counted on
/// it any more, or the app updates its own computer by itself.
fn at_work_besides<'s, 'a>(seen: &'s [Seen<'a>], run: &Run) -> Option<&'s Seen<'a>> {
    in_order(seen).into_iter().find(|seen| {
        let apply = seen.live().and_then(|snapshot| snapshot.apply.as_ref());
        apply.is_some_and(|apply| {
            goes_on(apply)
                && (seen.here || apply.by.as_ref() == Some(&run.by))
                && run.computers.iter().all(|one| one.id != seen.id)
        })
    })
}

fn because(run: &Run, again: &[(&Seen<'_>, String)], now_ms: Millis) -> Because {
    let confirmed = |id: &str| run.computers.iter().find(|one| one.id == id);
    let is_same = again
        .iter()
        .all(|(seen, now)| confirmed(seen.id).is_some_and(|one| one.digest == *now));
    // The moment of the yes is by this device's clock, and each computer counts its two hours from a little later on.
    let is_over = again.iter().all(|(seen, _)| {
        confirmed(seen.id).is_some_and(|one| now_ms.saturating_sub(one.at.at_ms) > KEPT - CLOCKS)
    });
    match (is_same, is_over) {
        (false, _) => Because::PlanChanged,
        (true, true) => Because::TooLate,
        (true, false) => Because::Other,
    }
}

/// What is known about one computer alone. Whether it's its turn depends on the others.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Fact {
    Ready,
    Is(RunState),
}

impl Fact {
    /// Nothing else begins, and nobody has to be asked.
    fn is_at_work(&self) -> bool {
        matches!(
            self,
            Self::Is(
                RunState::Starts | RunState::Working(_) | RunState::Restarting | RunState::Busy
            )
        )
    }

    /// Nothing else begins unless the person says so. A new version that took one computer away must not take the next one, from which
    /// the first could be repaired.
    fn is_doubtful(&self) -> bool {
        matches!(
            self,
            Self::Is(
                RunState::Away { .. } | RunState::Trouble { .. } | RunState::NotFinished { .. }
            )
        )
    }
}

fn fact(all: &[Seen<'_>], seen: &Seen<'_>, one: &Confirmed, me: &str, now_ms: Millis) -> Fact {
    let is_connected = seen.reach == Reach::Connected;
    // Not only what may be shown: that an update went on there counts as well if the computer doesn't show its parts any more.
    let Some(snapshot) = seen.snapshot else {
        return Fact::Is(if is_connected {
            RunState::Restarting
        } else {
            gone(seen.reach, now_ms)
        });
    };
    let apply = snapshot.apply.as_ref();
    let ours = apply.filter(|apply| is_ours(apply, one, me, seen.here));
    let working = |state: RunState| {
        Fact::Is(if is_connected {
            state
        } else {
            gone(seen.reach, now_ms)
        })
    };
    if let Some(progress) = snapshot.goes_on() {
        return working(if ours.is_some() {
            RunState::Working(progress)
        } else {
            RunState::Busy
        });
    }
    let code = match &snapshot.its_word {
        ItsWord::Not { code, .. } => code.as_deref(),
        _ => None,
    };
    if code == Some("update_running") {
        return working(RunState::Busy);
    }
    let has_yes = if seen.here {
        // It keeps no yes for itself. An update that ended already is newer than what was confirmed.
        ours.is_none()
            && snapshot
                .report
                .as_ref()
                .is_some_and(|report| report.digest.as_ref() == Some(&one.digest))
    } else {
        // Every update there ends the yes, so this one is newer than the last update, also if that had the same plan.
        keeps(snapshot.kept.as_ref(), one, me)
    };
    // A full disk shows in its word below. Some reasons only show when it's tried, and then its answers stay the same after the refusal.
    if has_yes && seen.start_refused {
        return Fact::Is(RunState::NotStarted);
    }
    if has_yes && seen.start_sent {
        return working(RunState::Starts);
    }
    if !has_yes && let Some(apply) = ours {
        return Fact::Is(ended(all, snapshot, apply));
    }
    match seen.reach {
        Reach::Off { .. } => Fact::Is(RunState::OffNow),
        // Something else speaks against it there now, for example a full disk. It would refuse the start.
        Reach::Connected if !seen.here && matches!(snapshot.its_word, ItsWord::Not { .. }) => {
            Fact::Is(RunState::NotStarted)
        }
        Reach::Connected if has_yes => Fact::Ready,
        _ => Fact::Is(RunState::NotStarted),
    }
}

/// Whether it still keeps the yes and has refused to start with it.
fn refuses(seen: &Seen<'_>, run: &Run) -> bool {
    let confirmed = run.computers.iter().find(|one| one.id == seen.id);
    let yes = seen.live().and_then(|snapshot| snapshot.kept.as_ref());
    seen.start_refused && confirmed.is_some_and(|one| keeps(yes, one, &run.by))
}

fn keeps(yes: Option<&Yes>, one: &Confirmed, me: &str) -> bool {
    yes.is_some_and(|yes| yes.digest == one.digest && yes.by == me)
}

/// Whether an update is the one that was confirmed. The same plan can have been tried before, so an old one doesn't count.
fn is_ours(apply: &Apply, one: &Confirmed, me: &str, is_here: bool) -> bool {
    if apply.digest.as_ref() != Some(&one.digest) {
        return false;
    }
    let is_mine = apply.by.as_deref() == Some(me);
    let is_old = match (apply.issued_at_ms, apply.started_at_ms) {
        (Some(at_ms), _) if is_mine => Moment::signed(at_ms).is_before(one.at),
        (_, Some(at_ms)) => began_before(at_ms, one.at, is_here),
        (_, None) => false,
    };
    goes_on(apply) || !is_old
}

fn gone(reach: Reach, now_ms: Millis) -> RunState {
    let since_ms = match reach {
        Reach::Off { since_ms } => since_ms,
        _ => None,
    };
    // Also if this device's clock was set back since.
    let is_short = since_ms.is_some_and(|since_ms| {
        now_ms.saturating_sub(since_ms).unsigned_abs() < RESTART.unsigned_abs()
    });
    if is_short {
        RunState::Restarting
    } else {
        RunState::Away { since_ms }
    }
}

fn ended(all: &[Seen<'_>], snapshot: &Snapshot, apply: &Apply) -> RunState {
    let says = || apply.says.clone();
    match apply.came_to {
        CameTo::GoesOn(progress) => RunState::Working(progress),
        CameTo::NothingChanged => RunState::NothingChanged { says: says() },
        CameTo::NotFinished => RunState::NotFinished { says: says() },
        CameTo::Succeeded => {
            let parts = troubled(all, snapshot, apply.worse.as_deref());
            if parts.is_empty() {
                RunState::Updated
            } else {
                RunState::Trouble { parts }
            }
        }
    }
}

/// The parts that aren't well after an update.
fn troubled(all: &[Seen<'_>], snapshot: &Snapshot, worse: Option<&[String]>) -> Vec<TroubledPart> {
    let all = in_order(all);
    let part = |id: &String, not_running: bool| TroubledPart {
        id: id.clone(),
        name: name(&all, &Which::named(id)),
        not_running,
    };
    let condition = |id: &String| snapshot.parts.get(id).map(Condition::of);
    match worse {
        // A part that the update made worse counts until it was seen well again. One that crashes over and over is starting most of the time.
        Some(ids) => ids
            .iter()
            .filter_map(|id| match condition(id) {
                Some(Condition::Fine | Condition::SwitchedOff) => None,
                Some(Condition::NotRunning) => Some(part(id, true)),
                Some(_) => Some(part(id, false)),
                // CortexKit itself isn't in the list of its parts, and it has just answered.
                None => Some(part(
                    id,
                    snapshot.has_all_parts() && matches!(Which::named(id), Which::Part(_)),
                )),
            })
            .collect(),
        None => snapshot
            .parts
            .iter()
            .filter(|(_, part)| Condition::of(part) == Condition::NotRunning)
            .map(|(id, _)| part(id, true))
            .collect(),
    }
}
