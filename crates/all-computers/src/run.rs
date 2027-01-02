//! Several computers, updated one after the other with what the person confirmed once: where that stands, and what comes next.
//!
//! It follows from what the computers say now and from what the run remembers (`memory.rs`). Nothing is kept here.

use sentences::Millis;

use crate::{
    memory::{Confirmed, GoneOn, Run, Start, Stopped},
    offer::{Offer, offer},
    phone::ComputerName,
    refused::{ALLOW_THERE, Refusal, Then, refused},
    rules::{Condition, FromHere, Reach, Seen, Which, in_order, name},
    snapshot::{Apply, CameTo, ItsWord, Phase, Progress, Served, Snapshot, Yes},
    together::{digest, order},
};

const MINUTE: Millis = 60 * 1_000;
const HOUR: Millis = 60 * MINUTE;
/// For so long a lost connection is only the restart that belongs to every update.
const RESTART: Millis = 5 * MINUTE;
/// For so long a computer keeps a yes, from the moment in what was signed.
const KEPT: Millis = 2 * HOUR;
/// For so long a signed yes can be handed in, from the same moment.
const FRESH: Millis = 10 * MINUTE;
/// By so much the clocks of two computers may differ.
const CLOCKS: Millis = 10 * MINUTE;
/// For so long after an update that didn't begin because the list had changed, the computer may still show the old list. It looks for the new one about
/// a second after such an end.
const NEW_LIST: Millis = MINUTE;
/// For so long after an update its parts may still be coming up. One that isn't well yet is no trouble until then.
const COMING_UP: Millis = MINUTE;
/// After so many starts that came to nothing, the person decides. With ten seconds between two of them, and the time that each one takes, that's at least
/// three minutes.
const TRIES: u8 = 15;

/// So long after the last yes, an update that it began is over, or the computer doesn't come back by itself.
const OVER: Millis = 3 * HOUR;

/// Where a run stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stand {
    /// One for each computer that the app still knows, in the order in which they're updated ([`order`]).
    pub lines: Vec<RunLine>,
    /// What the app does now.
    pub next: Next,
    /// Whether the person can stop the run, or has done that.
    pub stop: Stop,
}

/// Whether the run can end after the computer that is being updated, so that the others stay as they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// There's no button and nothing to say: nothing is under way, or nothing would begin after it anyway.
    No,
    /// The button can stand there. It stops the run after this one: [`words::stop_after`](crate::words::stop_after) and [`Run::stops`].
    Possible(ComputerName),
    /// The person has pressed it, and this one isn't finished yet. [`words::stops_after`](crate::words::stops_after) stands in the place of
    /// [`words::may_close`](crate::words::may_close) then.
    After {
        /// The one that is finished first.
        computer: ComputerName,
        /// How many stay as they are.
        others: u32,
    },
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
    /// Why it has refused the yes or the start, if that's why nothing began there. [`words::refused`](crate::words::refused) has the sentence, which
    /// stands below the line.
    ///
    /// That another update is under way there is never the reason here. As long as it's true, the state says so ([`RunState::Busy`]).
    pub refusal: Option<Refusal>,
}

/// How far one computer of a run is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunState {
    /// It can begin, and this other one goes first, or has to say first how it is now.
    Waits(ComputerName),
    /// It's its turn. The start goes out now, or is on its way, or nobody knows yet what came of it.
    Starts,
    /// It's being updated. Also right after that, for a minute at most, as long as a part is still coming up: with [`Phase::Check`] then.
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
        /// The computer says that some parts are updated and nothing is worse than before. Then starting the update there once more finishes it,
        /// and nobody has to look for anything.
        once_more: bool,
        /// What the computer says about it itself.
        says: Option<Served>,
    },
    /// It hasn't taken the yes yet: somebody has to allow this device there first, and it asks that on its own screen now. Until then it's in nobody's
    /// way. **Send it the same `updates.accept` again every ten seconds while its line says so,** and report each answer. Once it has taken the yes, it
    /// gets its turn. After ten minutes the signature is too old, and the person is asked once more.
    AllowThere,
    /// It went off before anything began there.
    OffNow,
    /// Another update is under way there, which wasn't confirmed here.
    Busy,
    /// It answers, keeps the yes, and shows no update after many starts. One of them can still arrive there late.
    DoesntStart,
    /// Nothing began there, and nothing will with this yes: the computer doesn't keep it any more or has refused it, or the run is over.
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
///
/// After `Done`, `AskAgain` and `AskToGoOn`, the button that updates more computers can stand there again. What is ticked then joins the same run with
/// [`Run::confirmed_again`]. After `Over` it's a new run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// Start this one, with its plan from the run, as [`Run`] describes it.
    ///
    /// It can be the same one again: if nobody knows whether its last start has arrived, the same start goes out once more, before any other one. That's
    /// harmless, because the computer answers the same call with the same update. That can happen up to fifteen times, so don't send the next one sooner
    /// than ten seconds after the last one ended. After that the person is asked ([`RunState::DoesntStart`]).
    ///
    /// The id of the computer that the app runs on means "the app updates itself now". No call goes out for it, and [`Run::starts`] is stored before, as for
    /// all others. Once an update with this plan shows there, however it ended, that one isn't named again.
    Start(String),
    /// Something is under way, or a connected computer hasn't said yet how it is now. The next answer of a computer, or five minutes without one, can
    /// change that.
    Wait,
    /// `about` is in the way, because it hasn't come back, doesn't start or isn't well. Only the person can say whether `then` begins all the same. If so, the
    /// app reports it with [`Run::goes_on`].
    AskToGoOn {
        /// The one in the way.
        about: String,
        /// The one that would begin.
        then: String,
    },
    /// These need to be confirmed once more. Their plans are in [`ticks`](crate::ticks). One that accepts nothing that is confirmed on this device isn't
    /// among them. Its line says so ([`RunLine::refusal`]).
    ///
    /// Mostly nothing is left then that can begin. It also comes before anything has begun, if a computer has other updates by then than the ones that the
    /// person confirmed. Then the others that can begin are among them, too, so that one check is enough for all. What the person leaves out there
    /// goes on with the yes that it has, without a second question.
    AskAgain {
        /// In the order in which they're updated.
        ids: Vec<String>,
        /// Why one confirmation wasn't enough.
        because: Because,
    },
    /// There's nothing to do. The lines can still change: a computer that was off can come back while it keeps its yes, and gets its turn then.
    /// So ask anew with every answer of a computer, as long as the app is open.
    Done,
    /// Nothing of this run can change by itself any more, or nobody can find out. The app forgets what it has stored. The lines stay true for as long as
    /// they're shown.
    ///
    /// That's so when all have ended, and three hours after the last confirmation, unless a computer says that it's still at work. It's also so when the
    /// app doesn't know a computer of the run any more, because somebody has unpaired it: its update may still go on, so no other one begins. What had
    /// begun on the others by then is followed to its end first.
    Over,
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

/// Where a run stands, and what the app does now.
///
/// `seen` has **all computers that the app knows, also those that are off.** One of the run that isn't in it counts as gone for good, and nothing new
/// begins any more. So ask only when the app has that list. The same answers of the computers always give the same result, in whatever order they're handed in.
/// `now_ms` is this device's clock. It's compared with [`Reach::Off`] and with the confirmations, which are by the same clock, and never with what
/// a computer says.
#[must_use]
pub fn where_it_stands(seen: &[Seen<'_>], run: &Run, now_ms: Millis) -> Stand {
    let ids: Vec<&str> = run.computers().map(|(id, _)| id).collect();
    let mut computers: Vec<Place<'_, '_>> = order(seen, &ids)
        .into_iter()
        .filter_map(|id| {
            let this = seen.iter().find(|seen| seen.id == id)?;
            let one = run.computers.iter().find(|one| one.id == id)?;
            Some(Place::of(seen, this, one, &run.by, now_ms))
        })
        .collect();
    let is_missing = computers.len() < ids.len();
    // Without one of the computers nothing new begins, but a start can still go out once more.
    let is_any_ready = !is_missing && computers.iter().any(|place| place.fact == Fact::Ready);
    let again = computers.iter().filter(|place| place.fact == Fact::Again);
    let oldest_again = again.map(|place| place.one.turn).min();
    for place in &mut computers {
        if is_any_ready || oldest_again.is_some_and(|turn| turn < place.one.turn) {
            place.has_to_be_there(now_ms);
        }
    }
    let way = Way::of(&computers, at_work_besides(seen, run));
    let next = if is_late(run, now_ms) && !way.is_surely_at_work {
        Next::Over
    } else if way.at_work.is_some() {
        Next::Wait
    } else if is_missing {
        let is_gone = |one: &&Confirmed| seen.iter().all(|seen| seen.id != one.id);
        let gone = run.computers.iter().filter(is_gone);
        followed_to_its_end(&computers, &way, gone.map(|one| one.turn).max())
    } else if way.silent.is_some() {
        Next::Wait
    } else {
        what_begins(&computers, &way, now_ms)
    };
    let lines = computers
        .iter()
        .enumerate()
        .map(|(at, place)| {
            let state = match &place.fact {
                Fact::Is(state) => state.clone(),
                Fact::Again | Fact::Ready if next.starts(place.seen) => RunState::Starts,
                Fact::Again | Fact::Ready if next == Next::Over => RunState::NotStarted,
                Fact::Again if way.keeps_back_again() => RunState::DoesntStart,
                Fact::Again => {
                    let others = [way.at_work, way.again, way.after_again];
                    let mut others = others.into_iter().flatten();
                    waits(place, others.find(|other| other.id != place.seen.id))
                }
                Fact::Ready if is_missing => RunState::NotStarted,
                Fact::Ready => {
                    // The nearest one before it, because that's what it really waits for. One that came back late has none before it.
                    let before = computers.iter().take(at).rev().find(|other| {
                        matches!(other.fact, Fact::Again | Fact::Ready)
                            || other.fact.is_at_work()
                            || other.is_doubtful()
                    });
                    waits(place, before.map(|other| other.seen).or(way.first(place)))
                }
            };
            RunLine {
                id: place.seen.id.to_owned(),
                name: place.seen.name.to_owned(),
                refusal: place.refusal(&state),
                state,
            }
        })
        .collect();
    let stop = stop(&computers, &next, is_missing);
    Stand { lines, next, stop }
}

fn stop(computers: &[Place<'_, '_>], next: &Next, is_missing: bool) -> Stop {
    // Only once its start has gone out. Before that, another one can still turn out to be in the way.
    let is_under_way = |place: &&Place<'_, '_>| {
        let is_at_work = matches!(
            place.fact,
            Fact::Is(RunState::Starts | RunState::Working(_) | RunState::Restarting)
        );
        place.one.start.may_have_begun() && (is_at_work || next.starts(place.seen))
    };
    let Some(this) = computers.iter().find(is_under_way) else {
        return Stop::No;
    };
    let computer = ComputerName::of(this.seen);
    let mut others = computers.iter().filter(|one| one.seen.id != this.seen.id);
    match this.one.stopped {
        Stopped::AfterThis => Stop::After {
            computer,
            others: others
                .filter(|one| one.fact == Fact::Is(RunState::NotStarted))
                .count()
                .try_into()
                .unwrap_or(u32::MAX),
        },
        Stopped::No if !is_missing && others.any(Place::may_still_begin) => {
            Stop::Possible(computer)
        }
        Stopped::No | Stopped::BeforeThis => Stop::No,
    }
}

fn waits(place: &Place<'_, '_>, other: Option<&Seen<'_>>) -> RunState {
    let other = other.filter(|other| other.id != place.seen.id);
    other.map_or(RunState::Starts, |other| {
        RunState::Waits(ComputerName::of(other))
    })
}

/// Whether the run has gone on for so long that no update of it can still be under way, unless a computer says so.
fn is_late(run: &Run, now_ms: Millis) -> bool {
    let newest = run.computers.iter().map(|one| one.at_ms).max();
    newest.is_some_and(|newest| now_ms.saturating_sub(newest) >= OVER)
}

/// The next thing while a computer of the run isn't known any more. Nothing new begins, because its update may still go on. But if the run were over
/// while another one may be at work, the app would forget that one, and a new run would begin beside it.
fn followed_to_its_end(
    computers: &[Place<'_, '_>],
    way: &Way<'_, '_>,
    newest_gone: Option<u32>,
) -> Next {
    match way.again {
        // Another one was started after it and can be at work, and nobody can be asked about that any more.
        Some(_) if way.after_again.is_some() || newest_gone > Some(way.again_turn) => Next::Wait,
        // What a connected one said before can be out of date: it may have begun to fail since then.
        Some(_) if way.silent.is_some() => Next::Wait,
        Some(again) => Next::Start(again.id.to_owned()),
        None if computers.iter().any(Place::may_be_at_work) => Next::Wait,
        None => Next::Over,
    }
}

/// The next thing while nothing is at work and every computer has said how it is now.
fn what_begins(computers: &[Place<'_, '_>], way: &Way<'_, '_>, now_ms: Millis) -> Next {
    let id = |seen: &Seen<'_>| seen.id.to_owned();
    // After the person has stopped the run, nobody is asked. The one in doubt has to become clear first, unless something new was confirmed.
    // That one was decided already, so nobody is asked about it, unless another one was started since then.
    if let Some(again) = way.again.filter(|_| !way.keeps_back_again()) {
        return match way.after_again {
            None => Next::Start(id(again)),
            Some(doubtful) => Next::AskToGoOn {
                about: id(doubtful),
                then: id(again),
            },
        };
    }
    if let Some(first) = before_the_first(computers, now_ms) {
        return first;
    }
    match (way.ready, way.doubtful) {
        (Some(ready), None) => return Next::Start(id(ready)),
        (Some(ready), Some(doubtful)) => {
            return Next::AskToGoOn {
                about: id(doubtful),
                then: id(ready),
            };
        }
        (None, _) => {}
    }
    let again: Vec<(&Confirmed, String)> = computers
        .iter()
        .filter(|place| {
            matches!(
                place.fact,
                Fact::Is(RunState::NotStarted | RunState::DoesntStart)
            )
        })
        .filter_map(Place::to_confirm)
        .collect();
    if !again.is_empty() {
        return ask_again(&again, now_ms);
    }
    if computers.iter().any(Place::can_still_change) {
        Next::Done
    } else {
        Next::Over
    }
}

/// What comes before the first start of all if a computer has other updates now than the ones that the person confirmed. By then the others have probably
/// changed as well, and the next one in turn can be the computer that the app runs on, whose update restarts the app.
fn before_the_first(computers: &[Place<'_, '_>], now_ms: Millis) -> Option<Next> {
    let first = computers.first()?.one.at_ms;
    // If they weren't all confirmed at once, the person has left one out when they were asked, and isn't asked about it again before the others.
    let is_first = computers
        .iter()
        .all(|place| place.one.at_ms == first && !place.has_begun());
    if !is_first || computers.iter().all(|place| place.fact != Fact::Ready) {
        return None;
    }
    let has_new_plan = |place: &Place<'_, '_>| place.has_changed() && place.new_plan().is_some();
    if computers.iter().any(has_new_plan) {
        let all = computers
            .iter()
            .filter(|place| place.fact == Fact::Ready || has_new_plan(place));
        return Some(ask_again(
            &all.filter_map(Place::to_confirm).collect::<Vec<_>>(),
            now_ms,
        ));
    }
    computers
        .iter()
        .any(Place::looks_for_its_list)
        .then_some(Next::Wait)
}

/// Each computer has the plan with it that it has now.
fn ask_again(computers: &[(&Confirmed, String)], now_ms: Millis) -> Next {
    Next::AskAgain {
        because: because(computers, now_ms),
        ids: computers.iter().map(|(one, _)| one.id.clone()).collect(),
    }
}

impl Next {
    fn starts(&self, seen: &Seen<'_>) -> bool {
        matches!(self, Self::Start(id) if id == seen.id)
    }
}

/// What is in the way of the next one: the first computer of each kind.
struct Way<'s, 'a> {
    at_work: Option<&'s Seen<'a>>,
    /// Whether one of those at work has said so itself. About the others nobody knows more than that.
    is_surely_at_work: bool,
    /// Of several, the one that was started last. The person went on without the others then, and this one can be at work without showing it yet.
    again: Option<&'s Seen<'a>>,
    /// Which start that was.
    again_turn: u32,
    /// Whether `again` is the one after which the person has stopped the run.
    is_last: bool,
    /// Like `doubtful`, and it was started after `again`.
    after_again: Option<&'s Seen<'a>>,
    /// The person wasn't asked about it yet.
    doubtful: Option<&'s Seen<'a>>,
    ready: Option<&'s Seen<'a>>,
    /// It's connected and hasn't said yet how it is now. What it said last can be out of date: since then it may have begun to fail.
    silent: Option<&'s Seen<'a>>,
    /// It has other updates now than the ones that were confirmed.
    changed: Option<&'s Seen<'a>>,
}

impl<'s, 'a> Way<'s, 'a> {
    fn of(computers: &[Place<'s, 'a>], besides: Option<&'s Seen<'a>>) -> Self {
        let first = |is: &dyn Fn(&Place<'_, '_>) -> bool| {
            computers
                .iter()
                .find(|place| is(place))
                .map(|place| place.seen)
        };
        let is_any_left = computers
            .iter()
            .any(|place| matches!(place.fact, Fact::Ready | Fact::Again));
        let is_again = |place: &&Place<'_, '_>| place.fact == Fact::Again;
        let again = computers
            .iter()
            .filter(is_again)
            .max_by_key(|place| place.one.turn);
        let is_after = |place: &Place<'_, '_>| {
            again.is_some_and(|again| place.one.turn > again.one.turn) && place.is_doubtful()
        };
        let is_surely = |place: &Place<'_, '_>| place.fact.is_at_work() && place.says_at_work();
        Self {
            at_work: first(&|place| place.fact.is_at_work()).or(besides),
            is_surely_at_work: besides.is_some() || computers.iter().any(is_surely),
            again: again.map(|place| place.seen),
            again_turn: again.map_or(0, |place| place.one.turn),
            is_last: again.is_some_and(|place| place.one.stopped == Stopped::AfterThis),
            after_again: first(&is_after),
            doubtful: first(&|place| place.is_doubtful()),
            ready: first(&|place| place.fact == Fact::Ready),
            // One on which the person has stopped the run doesn't have to say anything, unless another one would begin beside it.
            silent: first(&|place| {
                place.seen.reach == Reach::Connected
                    && !place.seen.is_current
                    && (is_any_left || place.one.stopped != Stopped::BeforeThis)
            }),
            changed: first(&|place| place.has_changed()),
        }
    }

    /// Whether the last start of `again` doesn't go out once more, because that would take a question and the person has stopped the run.
    fn keeps_back_again(&self) -> bool {
        self.is_last && self.after_again.is_some() && self.ready.is_none()
    }

    /// The one that is in the way of this one before all others.
    fn first(&self, place: &Place<'_, '_>) -> Option<&'s Seen<'a>> {
        [
            self.at_work,
            self.again,
            self.doubtful,
            self.ready,
            self.silent,
            self.changed,
        ]
        .into_iter()
        .flatten()
        .find(|other| other.id != place.seen.id)
    }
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

/// `again` are those to ask for, each with the plan that it has now.
fn because(again: &[(&Confirmed, String)], now_ms: Millis) -> Because {
    let is_same = again.iter().all(|(one, now)| one.digest == *now);
    // This device's clock has given the moment from which on each computer counts the two hours, by its own clock.
    let is_over = again
        .iter()
        .all(|(one, _)| now_ms.saturating_sub(one.at_ms) > KEPT - CLOCKS);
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
    /// Its start was sent, and it keeps the yes and shows no update. So the start was probably lost, and the same one goes out once more.
    Again,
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
}

/// One computer of the run: what it says, what the run remembers of it, and what follows from both.
struct Place<'s, 'a> {
    seen: &'s Seen<'a>,
    one: &'s Confirmed,
    /// Whether it still keeps the yes, as far as anybody knows.
    has_yes: bool,
    /// Its update ended before it began, because the computer had found another list by then.
    found_another_list: bool,
    fact: Fact,
}

impl<'s, 'a> Place<'s, 'a> {
    fn of(
        all: &[Seen<'_>],
        seen: &'s Seen<'a>,
        one: &'s Confirmed,
        me: &str,
        now_ms: Millis,
    ) -> Self {
        let has_yes = has_yes(seen, one, me);
        let fact = fact(all, seen, one, has_yes, me, now_ms);
        let last = seen
            .snapshot
            .and_then(|snapshot| ours(seen, snapshot, one, me));
        Self {
            seen,
            one,
            has_yes,
            found_another_list: fact == Fact::Is(RunState::NotStarted)
                && last.is_some_and(|apply| apply.came_to == CameTo::PlanChanged),
            fact,
        }
    }

    /// Whether nothing began there because its updates aren't the confirmed ones any more. It can say so when it gets the yes, or when it's started.
    fn has_changed(&self) -> bool {
        let code = self.one.refused.as_deref();
        self.found_another_list
            || self.fact == Fact::Is(RunState::NotStarted)
                && !self.has_yes
                && code.is_some_and(|code| refused(code) == Refusal::PlanChanged)
    }

    /// Whether an update of this run may have begun there.
    fn has_begun(&self) -> bool {
        self.one.start.may_have_begun() && !self.found_another_list
    }

    /// The plan that it offers now, if that's another one than the confirmed one.
    fn new_plan(&self) -> Option<String> {
        let now = digest(&offer(self.seen))?.to_owned();
        (now != self.one.digest).then_some(now)
    }

    /// Whether its new list may come at any moment. What it still shows would be refused once more.
    fn looks_for_its_list(&self) -> bool {
        let apply = self.seen.live().and_then(|now| now.apply.as_ref());
        self.may_have_another_list()
            && self.new_plan().is_none()
            && apply
                .and_then(|apply| apply.over_for_ms)
                // Also if its clock was set back since.
                .is_some_and(|ms| ms.unsigned_abs() < NEW_LIST.unsigned_abs())
    }

    fn may_have_another_list(&self) -> bool {
        // What is confirmed here may have stopped counting there since.
        self.found_another_list
            && !self.refuses_this_device()
            && offer(self.seen) != Offer::UpToDate
    }

    /// What can be confirmed once more, with the plan that it has now.
    fn to_confirm(&self) -> Option<(&'s Confirmed, String)> {
        if self.one.stopped != Stopped::No {
            return None;
        }
        // Confirmed once more, it would refuse once more.
        if self.refuses() || self.refuses_this_device() || self.looks_for_its_list() {
            return None;
        }
        // To ask for one that has nothing to confirm would end in the same place.
        Some((self.one, digest(&offer(self.seen))?.to_owned()))
    }

    /// As long as another computer can still begin, one that was updated and is gone counts as gone. Its new version can have begun to fail after the
    /// update had ended, and the next one may be needed to repair it.
    fn has_to_be_there(&mut self, now_ms: Millis) {
        if self.fact == Fact::Is(RunState::Updated) && self.seen.reach != Reach::Connected {
            self.fact = Fact::Is(gone(self.seen.reach, now_ms));
        }
    }

    /// Nothing else begins unless the person says so. A new version that took one computer away must not take the next one, from which
    /// the first could be repaired.
    fn is_doubtful(&self) -> bool {
        let Fact::Is(state) = &self.fact else {
            return false;
        };
        let is_in_the_way = matches!(
            state,
            RunState::Away { .. }
                | RunState::DoesntStart
                | RunState::Trouble { .. }
                | RunState::NotFinished { .. }
        );
        let has_gone_on = |gone_on: &GoneOn| gone_on.covers(state);
        is_in_the_way && !self.one.gone_on.as_ref().is_some_and(has_gone_on)
    }

    /// Whether an update went on there when it spoke last.
    fn says_at_work(&self) -> bool {
        self.seen.snapshot.is_some_and(is_at_work)
    }

    /// Whether it has an update that may have begun or may still begin, and the person wasn't asked about it.
    fn may_be_at_work(&self) -> bool {
        matches!(
            self.fact,
            Fact::Is(RunState::Away { .. } | RunState::DoesntStart)
        ) && (self.says_at_work() || self.one.start.may_have_begun())
            && self.is_doubtful()
    }

    /// Whether it still keeps the yes and has refused to start with it.
    fn refuses(&self) -> bool {
        self.has_yes && self.one.start == Start::Refused
    }

    /// Whether it has said that nothing confirmed on this device counts there. The same press would end in the same place, over and over.
    fn refuses_this_device(&self) -> bool {
        let code = self.one.refused.as_deref();
        code.is_some_and(|code| refused(code).then() == Then::Stop)
    }

    /// Whether it may come back from its update, or get its turn later with the yes that it keeps.
    fn can_still_change(&self) -> bool {
        let is_stopped = self.one.stopped != Stopped::No;
        match self.fact {
            Fact::Is(RunState::Away { .. }) => true,
            // Nobody is asked about it, but one of its starts can still arrive there.
            Fact::Is(RunState::DoesntStart) => is_stopped && self.may_be_at_work(),
            _ if self.may_have_another_list() => !is_stopped,
            _ => self.may_still_begin(),
        }
    }

    /// Whether its update can begin without a new yes, now or later.
    fn may_still_begin(&self) -> bool {
        match self.fact {
            Fact::Ready | Fact::Again | Fact::Is(RunState::AllowThere) => true,
            Fact::Is(RunState::OffNow | RunState::NotStarted) => {
                self.has_yes && !self.refuses() && self.one.stopped == Stopped::No
            }
            Fact::Is(_) => false,
        }
    }

    /// Why nothing began there, for its line.
    fn refusal(&self, state: &RunState) -> Option<Refusal> {
        if self.found_another_list && *state == RunState::NotStarted && !self.refuses_this_device()
        {
            return Some(match offer(self.seen) {
                Offer::UpToDate => Refusal::NothingToUpdate,
                _ => Refusal::PlanChanged,
            });
        }
        let has_begun = !matches!(
            state,
            RunState::NotStarted | RunState::OffNow | RunState::AllowThere
        );
        match refused(self.one.refused.as_deref().filter(|_| !has_begun)?) {
            // By now that other update can have ended.
            Refusal::UpdateRunning => None,
            // Nobody has allowed it in time.
            Refusal::AllowThere
                if *state == RunState::NotStarted && self.one.stopped == Stopped::No =>
            {
                Some(Refusal::TooLate)
            }
            Refusal::AllowThere => None,
            refusal => Some(refusal),
        }
    }
}

fn goes_on(apply: &Apply) -> bool {
    matches!(apply.came_to, CameTo::GoesOn(_))
}

/// Whether an update goes on there, by what it says.
fn is_at_work(snapshot: &Snapshot) -> bool {
    let is_running = matches!(
        &snapshot.its_word,
        ItsWord::Not { code: Some(code), .. } if code == "update_running"
    );
    is_running || snapshot.goes_on().is_some()
}

/// Whether the computer still keeps the yes.
fn has_yes(seen: &Seen<'_>, one: &Confirmed, me: &str) -> bool {
    let Some(snapshot) = seen.snapshot else {
        return false;
    };
    if seen.here {
        // It keeps no yes for itself. As on the others, each update since then has ended it. After an update was undone, the same plan is there again, and
        // the person didn't confirm that.
        let begun_at_ms = snapshot
            .apply
            .as_ref()
            .and_then(|apply| apply.started_at_ms);
        ours(seen, snapshot, one, me).is_none()
            && begun_at_ms.is_none_or(|at_ms| at_ms <= one.at_ms)
            && snapshot
                .report
                .as_ref()
                .is_some_and(|report| report.digest.as_ref() == Some(&one.digest))
    } else {
        // Every update there ends the yes, so this one is newer than the last update, also if that had the same plan.
        snapshot.kept.iter().any(|yes| is_of(yes, one, me))
    }
}

fn fact(
    all: &[Seen<'_>],
    seen: &Seen<'_>,
    one: &Confirmed,
    has_yes: bool,
    me: &str,
    now_ms: Millis,
) -> Fact {
    let is_connected = seen.reach == Reach::Connected;
    // Without a connection, nobody knows more than that it's away with what was going on there.
    let working = |fact: Fact| {
        if is_connected {
            fact
        } else {
            Fact::Is(gone(seen.reach, now_ms))
        }
    };
    // Not only what may be shown: that an update went on there counts as well if the computer doesn't show its parts any more.
    let Some(snapshot) = seen.snapshot else {
        return working(Fact::Is(RunState::Restarting));
    };
    let ours = ours(seen, snapshot, one, me);
    if is_at_work(snapshot) {
        return working(Fact::Is(match (ours, snapshot.goes_on()) {
            (Some(_), Some(progress)) => RunState::Working(progress),
            _ => RunState::Busy,
        }));
    }
    // The one that is still followed has been started. If that came to nothing for certain, nothing begins there either.
    let is_stopped = match one.stopped {
        Stopped::No => false,
        Stopped::AfterThis => one.start == Start::NotSent,
        Stopped::BeforeThis => true,
    };
    match one.start {
        Start::NotSent if is_stopped && (has_yes || ours.is_none()) => {
            return Fact::Is(RunState::NotStarted);
        }
        Start::UnderWay | Start::Unclear(_) => return working(Fact::Is(RunState::Starts)),
        // By now it takes no start from this device, so the last one begins nothing any more either.
        Start::Again if has_yes && takes_no_start(seen) => return Fact::Is(RunState::NotStarted),
        Start::Again if has_yes && (one.tries >= TRIES || is_stopped) => {
            return working(Fact::Is(RunState::DoesntStart));
        }
        Start::Again if has_yes => return working(Fact::Again),
        // Some reasons only show when it's tried, and what the computer says stays the same after the refusal.
        Start::Refused if has_yes => return Fact::Is(RunState::NotStarted),
        Start::NotSent | Start::Again | Start::Refused => {}
    }
    if !has_yes && let Some(apply) = ours {
        let state = ended(all, snapshot, apply);
        return Fact::Is(if is_connected && is_coming_up(apply, &state) {
            RunState::Working(Progress {
                phase: Phase::Check,
                percent: None,
            })
        } else {
            state
        });
    }
    match seen.reach {
        Reach::Off { .. } => Fact::Is(RunState::OffNow),
        // Something else speaks against it there now, for example a full disk. It would refuse the start.
        Reach::Connected if !seen.here && matches!(snapshot.its_word, ItsWord::Not { .. }) => {
            Fact::Is(RunState::NotStarted)
        }
        // The start couldn't be sent, and the next one would wait for it until the yes ends.
        Reach::Connected if takes_no_start(seen) => Fact::Is(RunState::NotStarted),
        Reach::Connected if has_yes => Fact::Ready,
        Reach::Connected if has_to_allow(one, now_ms) => Fact::Is(RunState::AllowThere),
        _ => Fact::Is(RunState::NotStarted),
    }
}

/// Whether it asks on its own screen for this device, and the signed yes can still be handed in.
fn has_to_allow(one: &Confirmed, now_ms: Millis) -> bool {
    one.start == Start::NotSent
        && one.refused.as_deref() == Some(ALLOW_THERE)
        && now_ms.saturating_sub(one.at_ms) < FRESH
}

/// Whether a connected computer doesn't let this device start an update, for example because somebody has switched that off there since.
fn takes_no_start(seen: &Seen<'_>) -> bool {
    !seen.here
        && seen.reach == Reach::Connected
        && matches!(
            seen.updates_from_here,
            FromHere::SwitchedOff | FromHere::TooOld
        )
}

/// Whether this is the yes of that confirmation. The signed moment is its name: a computer that the last one didn't reach can still keep an earlier
/// one for the same plan, and what it did with that would count as an earlier try.
fn is_of(yes: &Yes, one: &Confirmed, me: &str) -> bool {
    yes.digest == one.digest
        && yes.by == me
        && yes.issued_at_ms.is_none_or(|at_ms| at_ms == one.at_ms)
}

/// Its update, or its last one, if that's the one that was confirmed. The same plan can have been tried before, so an old one doesn't count.
fn ours<'a>(
    seen: &Seen<'_>,
    snapshot: &'a Snapshot,
    one: &Confirmed,
    me: &str,
) -> Option<&'a Apply> {
    let apply = snapshot.apply.as_ref()?;
    let is_mine = apply.by.as_deref() == Some(me);
    let has_begun_here = seen.here && one.start.may_have_begun();
    match &apply.digest {
        Some(digest) if *digest != one.digest => return None,
        Some(_) => {}
        // The service doesn't always know the plan. Who confirmed it and when is then enough, because one signature is for one plan of a computer. What
        // the app has begun on its own computer has no signature.
        None if is_mine && apply.issued_at_ms == Some(one.at_ms) => {}
        None if has_begun_here => {}
        None => return None,
    }
    let is_old = match (apply.issued_at_ms, apply.started_at_ms) {
        // The app's own update has nothing signed in it, and the clock can have been set back since the person confirmed. By its time alone it would then be
        // an old one, and the app would update itself over and over. So once the app has begun, any update with this plan is this one.
        _ if has_begun_here && apply.digest.is_some() => false,
        (Some(at_ms), _) if is_mine => at_ms != one.at_ms,
        (_, Some(at_ms)) => {
            // This device's clock has given both moments for the computer that the app runs on.
            let slack = if seen.here { 0 } else { CLOCKS };
            at_ms.saturating_add(slack) < one.at_ms
        }
        (_, None) => false,
    };
    (goes_on(apply) || !is_old).then_some(apply)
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

/// Whether what isn't well after an update may only need a moment more. A part that surely doesn't run counts at once.
fn is_coming_up(apply: &Apply, state: &RunState) -> bool {
    let RunState::Trouble { parts } = state else {
        return false;
    };
    let is_just_over = apply
        .over_for_ms
        // Also if its clock was set back since.
        .is_some_and(|ms| ms.unsigned_abs() < COMING_UP.unsigned_abs());
    apply.came_to == CameTo::Succeeded && is_just_over && parts.iter().all(|part| !part.not_running)
}

fn ended(all: &[Seen<'_>], snapshot: &Snapshot, apply: &Apply) -> RunState {
    let says = || apply.says.clone();
    match apply.came_to {
        CameTo::GoesOn(progress) => RunState::Working(progress),
        // It can have finished or undone an earlier update first, and that one can have left a part that isn't well.
        CameTo::PlanChanged => {
            let worse = apply.worse.as_deref().unwrap_or_default();
            let parts = troubled(all, snapshot, Some(worse));
            if parts.is_empty() {
                RunState::NotStarted
            } else {
                RunState::Trouble { parts }
            }
        }
        CameTo::NothingChanged => RunState::NothingChanged { says: says() },
        CameTo::NotFinished { once_more } => RunState::NotFinished {
            once_more,
            says: says(),
        },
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
