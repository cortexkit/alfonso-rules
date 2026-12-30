//! What is looked at after every event: whose time is over, who goes next, what is stored, and what the page shows.

use std::collections::BTreeMap;

use crate::answer::Stop;
use crate::events::{Action, Millis, Outcome, Place, Standing};
use crate::files::{Carries, FileOrder};
use crate::limits::{BARE_ID, MOVE, REPEATS};
use crate::machine::{Outbox, World};
use crate::message::{Again, Dirt, Held, Last, Left, Live, Moving, Stand, Step, Trying, Waits};
use crate::names::{Door, Line, MessageId};
use crate::shown::{Message, Offers, State, WaitsFor, Why};
use crate::tries;
use crate::turn::{Ending, Turn};
use crate::wishes::Calling;

/// The first message in a line through one door.
#[derive(Clone, Default)]
struct Head {
    waits: Option<Waits>,
    can_try: bool,
}

/// A try that is under way.
struct Flight {
    line: Line,
    door: Option<Door>,
    is_first: bool,
}

impl Outbox {
    pub(crate) fn finish(&mut self) -> Vec<Action> {
        self.turn.wake = None;
        let now = self.turn.now.steady;
        self.storage_at = self.storage_at.filter(|at| *at > now);
        self.follow_the_moves();
        self.end_what_is_over();
        self.progress_retries();
        self.look_after_the_wishes();
        self.take_new_ids();
        self.let_go();
        self.order_files();
        self.store();
        self.answer_the_wishes();
        self.show();
        std::mem::take(&mut self.turn.actions)
    }

    /// Messages on one line share the fallback deadline. A confirmed move waits without one.
    fn follow_the_moves(&mut self) {
        let mut lines: BTreeMap<Line, Vec<&mut Held>> = BTreeMap::new();
        for held in self.held.values_mut() {
            let Some(live) = held.free() else {
                continue;
            };
            if live.waiting().is_none() || live.is_in_doubt() {
                continue;
            }
            let line = live.line.clone();
            lines.entry(line).or_default().push(held);
        }
        for (line, mut messages) in lines {
            let place = match &line {
                Line::Fonso(fonso) => self.world.place(fonso),
                _ => None,
            };
            let door = match &line {
                Line::Chat(chat) => Some(Door::Chat(chat.clone())),
                Line::Room(_) => continue,
                Line::Fonso(_) => match place {
                    Some(Place::At(address)) => Some(Door::Chat(address.clone())),
                    _ => None,
                },
            };
            let lives = || messages.iter().filter_map(|held| held.seen());
            let waits = || lives().filter_map(|live| live.waiting()?.moving.as_ref());
            let is_confirmed = place == Some(&Place::Moving);
            let was_refused = match &line {
                Line::Fonso(fonso) => self
                    .world
                    .fonsos
                    .get(fonso)
                    .is_some_and(|it| it.refused.is_some()),
                _ => false,
            } || lives().any(|live| live.last == Some(Last::Moving));
            // After a restart a stored move isn't news. Wait for a place report before applying its deadline.
            let is_without_an_address = place == Some(&Place::Unknown) && waits().next().is_some();
            let is_moving = is_confirmed || was_refused || is_without_an_address;

            // A wait from before the start is the same one, unless the Fonso lives somewhere else by now.
            let is_the_same = |moving: &Moving| {
                door.is_none() || moving.door == door || is_moving && moving.door.is_none()
            };
            let new = is_moving.then(|| {
                let until = (!is_confirmed).then(|| {
                    waits()
                        .filter(|moving| is_the_same(moving))
                        .filter_map(|moving| moving.until)
                        .min_by_key(|until| until.steady)
                        .unwrap_or_else(|| Ending::after(MOVE, self.turn.now))
                });
                Moving {
                    door: door.clone(),
                    until,
                }
            });
            for held in &mut messages {
                let mut has_changed = false;
                if let Some(live) = held.free() {
                    live.is_moving = is_moving;
                    if let Some(waiting) = live.waiting_mut() {
                        let is_over =
                            |old: &Moving| new.is_none() && door.is_some() && !is_the_same(old);
                        let old = waiting.moving.take();
                        let next = new
                            .clone()
                            .or_else(|| old.clone().filter(|it| !is_over(it)));
                        has_changed = next != old;
                        waiting.moving = next;
                    }
                }
                if has_changed {
                    // A restart needs to know whether the fallback clock had started, or a fresh report suspended it.
                    held.has_to_write(if new.is_some() { Dirt::Now } else { Dirt::Lazy });
                }
            }
        }
    }

    fn end_what_is_over(&mut self) {
        let mut unanswered = Vec::new();
        let (world, turn) = (&self.world, &mut self.turn);
        for (id, held) in &mut self.held {
            if held.command.is_some() || held.begins.is_some() {
                continue;
            }
            match &mut held.stand {
                Stand::Gone { until, .. } => {
                    if turn.has_come(until.steady) {
                        held.stand = Stand::Over;
                        held.has_to_write(Dirt::Lazy);
                    }
                }
                Stand::Live(live) => match (&mut live.step, &live.trying) {
                    (Step::Taken(taken), _) => {
                        // Whoever still waits for the words has to get them.
                        if taken.open_wish().is_none()
                            && !taken.may_be_the_only_copy()
                            && turn.has_come(taken.until.steady)
                        {
                            held.frees_files(true);
                            held.stand = Stand::Over;
                            held.has_to_write(Dirt::Lazy);
                        }
                    }
                    (Step::Waiting(_), Trying::Asked { until, .. }) => {
                        if turn.is_overdue(*until) {
                            unanswered.push(id.clone());
                        }
                    }
                    (Step::Waiting(_), Trying::Rest) => {
                        if let Some(end) = reason_to_stop(live, world, turn) {
                            let needs_place = end == End::Because(Why::Moved)
                                && world.place_of(&live.to) == Some(&Place::OutOfReach);
                            match end {
                                End::Because(why) => live.stops_because(why, None, turn.now),
                                End::Refused(stop) => live.stops(stop, turn.now),
                            }
                            if needs_place && let Step::Stopped(stopped) = &mut live.step {
                                stopped.again = Again::AtPairedPlace;
                            }
                            held.has_to_write(Dirt::Now);
                        }
                    }
                    (Step::Waiting(_), Trying::Writing(_))
                    | (Step::Stopped(_) | Step::Retrying(_), _) => {}
                },
                Stand::Over => {}
            }
        }
        if unanswered.is_empty() {
            return;
        }
        for id in unanswered {
            self.answered(&id, &Outcome::Unknown);
        }
        // Now they aren't under way any more, and their time can be over, too.
        self.end_what_is_over();
    }

    /// A message whose files the computer refuses as a part of it goes on with other words, so it needs another id. The old
    /// one ends in the same write, and if that fails, the message is what it was.
    fn take_new_ids(&mut self) {
        if self.storage_at.is_some() {
            return;
        }
        let needs_one = |held: &mut Held| {
            let is_kept = held.begins.is_none();
            let live = held.free().filter(|_| is_kept);
            live.is_some_and(|live| live.files.needs_new_id && live.waiting().is_some())
        };
        let ids: Vec<_> = self
            .held
            .iter_mut()
            .filter_map(|(id, held)| needs_one(held).then(|| id.clone()))
            .collect();
        for id in ids {
            let mut new_id = id.next();
            while self.id_in_use(&new_id) {
                new_id = new_id.next();
            }
            let Some(live) = self.held.get_mut(&id).and_then(Held::free) else {
                continue;
            };
            // It keeps its place in line, and the time that it has.
            let mut anew = live.clone();
            anew.files.needs_new_id = false;
            anew.first_id.get_or_insert_with(|| id.clone());
            let gone = Stand::Gone {
                until: Ending::after(BARE_ID, self.turn.now),
                guarded: false,
            };
            self.open(&id, None, new_id.clone(), gone);
            self.begin(new_id, anew, Some(id));
        }
    }

    /// Says which files have to come now and which needn't.
    fn order_files(&mut self) {
        for (id, held) in &mut self.held {
            let Stand::Live(live) = &mut held.stand else {
                // While the end of a message is being stored, its files go on: it may fail.
                continue;
            };
            let wanted = live.files.wanted.take();
            if wanted == live.files.asked {
                continue;
            }
            live.files.asked.clone_from(&wanted);
            let id = id.clone();
            self.turn.act(Action::Files(match wanted {
                Some(wanted) => FileOrder::Bring { id, wanted },
                None => FileOrder::Rest { id },
            }));
        }
    }

    /// Sends the next message of each line, and finds out what the others wait for.
    fn let_go(&mut self) {
        let mut order: Vec<_> = self
            .held
            .iter()
            .filter_map(|(id, held)| {
                let live = held.in_line()?;
                live.waiting()?;
                Some((live.place, id.clone()))
            })
            .collect();
        order.sort();
        let flight = |held: &Held| {
            let live = held.in_line().filter(|live| !live.rests())?;
            Some(Flight {
                line: live.line.clone(),
                door: self.world.door_of(live),
                is_first: !live.is_in_doubt(),
            })
        };
        let mut flights: Vec<_> = self.held.values().filter_map(flight).collect();
        let mut heads: BTreeMap<(Line, Option<Door>), Head> = BTreeMap::new();
        let retries = self.retry_chats();

        for (_, id) in order {
            let Some(held) = self.held.get_mut(&id) else {
                continue;
            };
            let Some(live) = held.in_line() else {
                continue;
            };
            let door = self.world.door_of(live);
            let key = (live.line.clone(), door.clone());
            let is_kept = held.begins.is_none() && held.command.is_none();
            let Some(live) = held.leaving() else {
                // The person has just ended it, but that isn't stored yet. If it can't be, it's still the first.
                heads.entry(key).or_default();
                continue;
            };
            if let Trying::Writing(_) | Trying::Asked { .. } = live.trying {
                live.can_try = false;
                let waits = live.waits.clone();
                let can_try = false;
                heads.entry(key).or_insert(Head { waits, can_try });
                continue;
            }

            let in_doubt = live.is_in_doubt();
            if let Some(Door::Chat(chat)) = &door
                && retries.contains(chat)
            {
                live.immediate = false;
                live.can_try = false;
                live.waits_for(WaitsFor::Answer(chat.computer.clone()).into(), &self.turn);
                continue;
            }
            let mut has_home = false;
            if live.home.is_none()
                && let Some(door) = &door
            {
                live.home = Some(door.computer().clone());
                has_home = !self.world.follows;
            }
            let agreement = self.world.needs_agreement(live);
            let agreement = agreement.map(|computer| WaitsFor::Agreement(computer).into());
            // As long as nobody knows where a message in flight will end up, no other one may overtake it. But one that
            // may have arrived at an old address holds up only what goes there, too.
            let is_blocked = |flight: &Flight| {
                flight.line == live.line && (flight.door == door || flight.is_first && !in_doubt)
            };
            let before = match heads.get(&key) {
                Some(head) => Some(head.clone()),
                None if flights.iter().any(is_blocked) => Some(Head::default()),
                None => None,
            };
            if let Some(head) = before {
                live.immediate = false;
                live.can_try = head.can_try && agreement.is_none();
                if let Some(what) = agreement.or(head.waits) {
                    live.waits_for(what, &self.turn);
                }
                if has_home {
                    held.has_to_write(Dirt::Lazy);
                }
                continue;
            }

            let mut what = match agreement {
                Some(agreement) => Some(agreement),
                None => obstacle(
                    live,
                    door.as_ref(),
                    &self.world,
                    self.storage_at,
                    &mut self.turn,
                ),
            };
            if what.is_none()
                && let Some(Door::Chat(chat)) = &door
            {
                match live.files.carries(chat, &live.text, in_doubt) {
                    // Those that may have left stay as they are until the next ones really go.
                    Carries::Parts(parts) => live.files.given = parts,
                    Carries::Wants(wanted) => {
                        // Nothing may leave for a message that isn't stored yet.
                        live.files.wanted = is_kept.then_some(wanted);
                        what = Some(WaitsFor::Files.into());
                    }
                    Carries::Another => {
                        live.stops_because(Why::MayHaveArrived, None, self.turn.now);
                        held.has_to_write(Dirt::Now);
                        continue;
                    }
                }
            }
            live.can_try = match what.as_ref().map(|waits: &Waits| &waits.what) {
                None | Some(WaitsFor::Agreement(_) | WaitsFor::Files) => false,
                Some(_) => !has_to_respect_a_time(live, &self.turn),
            };
            match (what, door) {
                (None, Some(door)) => {
                    if in_doubt {
                        // The storage says already that it may have left, and through which door.
                        let wakes = self.world.wakes_sleeping.contains(door.computer());
                        tries::ask(&id, live, &door, wakes, &mut self.turn);
                    } else {
                        let until = Ending::after(REPEATS, self.turn.now);
                        if let Some(waiting) = live.waiting_mut() {
                            let door = door.clone();
                            waiting.left = Some(Left { door, until });
                        }
                        live.trying = Trying::Writing(None);
                    }
                    flights.push(Flight {
                        line: live.line.clone(),
                        door: Some(door),
                        is_first: !in_doubt,
                    });
                }
                (what, _) => {
                    live.immediate = false;
                    live.waits_for(what.unwrap_or_else(|| WaitsFor::Place.into()), &self.turn);
                }
            }
            let head = Head {
                waits: live.waits.clone(),
                can_try: live.can_try,
            };
            let is_leaving = matches!(live.trying, Trying::Writing(_));
            if is_leaving {
                held.has_to_write(Dirt::Now);
            } else if has_home {
                held.has_to_write(Dirt::Lazy);
            }
            heads.insert(key, head);
        }
    }

    /// Tells which messages have another look now.
    fn show(&mut self) {
        let (world, turn) = (&self.world, &mut self.turn);
        for (id, held) in &mut self.held {
            let shown = view(id, held, world, turn);
            // Leaving the device changes what could be lost at sign-out, but
            // not how the message looks. Update that fact without redrawing.
            if let (Some(before), Some(now)) = (&mut held.shown, &shown) {
                before.has_left_unanswered = now.has_left_unanswered;
            }
            if shown != held.shown {
                turn.act(Action::Changed(id.clone()));
                held.shown = shown;
            }
        }
    }
}

/// How the time of a message is over.
#[derive(PartialEq, Eq)]
enum End {
    Because(Why),
    /// Its computer has refused it for long enough.
    Refused(Stop),
}

/// Whether the time of a message is over. It isn't under way.
fn reason_to_stop(live: &mut Live, world: &World, turn: &mut Turn) -> Option<End> {
    let in_doubt = live.is_in_doubt();
    let door = world.door_of(live);
    let place = world.place_of(&live.to);
    let is_confirmed = place == Some(&Place::Moving);
    let is_moving = live.is_moving && !is_confirmed;
    let standing = door.as_ref().map(|door| world.standing(door.computer()));
    let waiting = live.waiting_mut()?;
    let is_not_moving_in_time = is_moving
        && waiting
            .moving
            .as_ref()
            .and_then(|moving| moving.until)
            .is_some_and(|until| turn.is_overdue(until.steady));
    if let Some(refused) = &mut waiting.refused {
        if door.is_some() && door.as_ref() != Some(&refused.door) {
            // Another computer said that. This one hasn't been asked yet.
            waiting.refused = None;
        } else if standing != Some(Standing::Here) {
            refused.is_old = true;
        }
    }

    if in_doubt {
        let is_forgotten = waiting
            .left
            .as_ref()
            .is_some_and(|left| turn.is_overdue(left.until.steady));
        let is_over = place == Some(&Place::OutOfReach)
            || standing == Some(Standing::NotPaired)
            || is_not_moving_in_time
            || is_forgotten;
        return is_over.then_some(End::Because(Why::MayHaveArrived));
    }
    if place == Some(&Place::OutOfReach) {
        return Some(End::Because(Why::Moved));
    }
    if standing == Some(Standing::NotPaired) {
        return Some(End::Because(Why::NotPaired));
    }
    if place == Some(&Place::Archived) {
        return Some(End::Because(Why::Archived));
    }
    if let Some(refused) = &waiting.refused
        && !is_confirmed
        && !refused.is_old
        && refused
            .ends
            .is_some_and(|ends| turn.is_overdue(ends.steady))
    {
        return Some(End::Refused(refused.stops(None)));
    }
    if is_not_moving_in_time {
        return Some(End::Because(Why::Moved));
    }
    let is_too_long = turn.is_overdue(waiting.until.steady);
    is_too_long.then_some(End::Because(Why::TooLong))
}

/// Why the first message of a line can't go now, or nothing.
fn obstacle(
    live: &mut Live,
    door: Option<&Door>,
    world: &World,
    storage_at: Option<Millis>,
    turn: &mut Turn,
) -> Option<Waits> {
    let in_doubt = live.is_in_doubt();
    let Some(door) = door else {
        let what = if live.is_moving {
            WaitsFor::Move
        } else {
            WaitsFor::Place
        };
        return Some(what.into());
    };
    if !in_doubt && world.is_refused_by(&live.to, door) {
        return Some(WaitsFor::Move.into());
    }
    let computer = || door.computer().clone();
    let is_here = world.standing(door.computer()) == Standing::Here;
    let (again_at, last) = (live.again_at, live.last.as_ref());
    let waiting = live.waiting()?;
    if let Some(refused) = &waiting.refused {
        // The last tick hasn't come yet that says that it's over. Until then no other try begins.
        let ends = refused.ends;
        let is_over =
            !in_doubt && !refused.is_old && ends.is_some_and(|ends| ends.is_over(turn.now));
        let has_to_wait = !turn.has_come(refused.next.steady);
        if has_to_wait || is_over {
            // A time past the end would promise a try that never comes.
            let is_before = |ends: Ending| refused.next.steady < ends.steady;
            let is_in_time = in_doubt || ends.is_none_or(is_before);
            let next = (refused.is_named && is_in_time).then_some(refused.next.real);
            let until = ends.filter(|_| !in_doubt).map(|ends| ends.real);
            let by = refused.by.clone();
            return Some(Waits {
                what: WaitsFor::Refusal { by, next, until },
                causes: refused.causes.clone(),
            });
        }
    }
    if !is_here {
        return Some(WaitsFor::Computer(computer()).into());
    }
    let is_over = if in_doubt {
        waiting.left.as_ref().map(|left| left.until)
    } else {
        Some(waiting.until)
    };
    let is_over = is_over.is_some_and(|until| until.is_over(turn.now))
        || live.is_moving
            && world.place_of(&live.to) != Some(&Place::Moving)
            && waiting
                .moving
                .as_ref()
                .and_then(|moving| moving.until)
                .is_some_and(|until| until.is_over(turn.now));
    if is_over || again_at.is_some_and(|at| !turn.has_come(at)) {
        let causes = match last {
            Some(Last::NotReady(causes)) => causes.clone(),
            _ => None,
        };
        let what = match last {
            Some(Last::Moving) => WaitsFor::Move,
            Some(Last::Lost) => WaitsFor::Answer(computer()),
            Some(Last::NotReady(_)) => WaitsFor::Service(computer()),
            Some(Last::Restoring) => WaitsFor::Restore(computer()),
            Some(Last::NoConnection) | None => WaitsFor::Computer(computer()),
        };
        return Some(Waits { what, causes });
    }
    // One that needs a new id gets it as soon as the storage works again.
    let storage_at = storage_at.filter(|_| !in_doubt)?;
    (!turn.has_come(storage_at)).then(|| WaitsFor::Storage.into())
}

/// The computer has named a time for the next try, and it's still to come.
fn has_to_respect_a_time(live: &Live, turn: &Turn) -> bool {
    let refused = live.waiting().and_then(|waiting| waiting.refused.as_ref());
    refused.is_some_and(|refused| refused.is_named && !refused.next.is_over(turn.now))
}

fn view(id: &MessageId, held: &Held, world: &World, turn: &mut Turn) -> Option<Message> {
    if held.begins.is_some() {
        return None;
    }
    // The words of another device's message are only in its chat, so there's nothing to show in the place of its entry.
    let live = held.seen().filter(|live| !live.is_listed_retry())?;
    let mut offers = Offers::default();
    let mut taking_back = None;
    let state = match &live.step {
        Step::Waiting(waiting) => match (&live.waits, live.mark) {
            (Some(Waits { what, causes }), Some(mark)) if turn.has_come(mark) => {
                if live.rests() {
                    offers = Offers {
                        try_now: live.can_try,
                        send_again: false,
                        // The person would write something that the Fonso may have already.
                        // Files on their way are the message on its way: that can only be ended.
                        edit: !live.is_in_doubt() && live.files.asked.is_none(),
                        delete: true,
                        agree: matches!(what, WaitsFor::Agreement(_)),
                    };
                }
                let account_reset_at_ms = match (what, &waiting.refused) {
                    // A wait inherited from the head of the line doesn't give this message a reset.
                    (WaitsFor::Refusal { by, .. }, Some(refused))
                        if by == &refused.by && !live.is_in_doubt() =>
                    {
                        refused.account_reset_at_ms
                    }
                    _ => None,
                };
                State::Waiting {
                    what: what.clone(),
                    since: waiting.since.unwrap_or(live.written),
                    may_have_arrived: live.is_in_doubt(),
                    // They are about the last try, and what the page has to say then is about the earlier one.
                    causes: causes.clone().filter(|_| !live.is_in_doubt()),
                    account_reset_at_ms,
                }
            }
            _ => State::OnItsWay,
        },
        Step::Taken(taken) => {
            let wish = taken.wish.as_ref().filter(|wish| !wish.is_over);
            if let Some(wish) = wish {
                // Before it's on the storage, the page shows the message as it was.
                let is_known = !matches!(wish.calling, Calling::Writing(_));
                taking_back = is_known.then_some(wish.what);
            } else if taken.is_in_line
                && matches!(&taken.door, Door::Chat(chat) if world.gives_back(&live.to, chat))
                && world.standing(taken.door.computer()) == Standing::Here
            {
                offers.edit = true;
                offers.delete = true;
            }
            if taken.is_anothers && taking_back.is_none() {
                // The entry says how it stands. Here are only its words, for the case that it was withdrawn after all.
                return None;
            }
            State::Taken {
                awaits: taken.awaits.clone(),
            }
        }
        Step::Stopped(stopped) => {
            let send_again = if stopped.requires_guarded_retry() {
                held.writing.is_none()
                    && held.dirt == Dirt::None
                    && world
                        .retry_selection(live, stopped, |at| turn.has_come(at))
                        .is_some()
            } else {
                let door = world.door(&live.to);
                let may_go = match stopped.again {
                    Again::No => false,
                    Again::SameId => true,
                    Again::AtPairedPlace => door.is_some(),
                    Again::NewId { not_before } => {
                        not_before.is_none_or(|not_before| turn.has_come(not_before.steady))
                    }
                };
                let is_paired = world.place_of(&live.to) != Some(&Place::OutOfReach)
                    && door
                        .is_none_or(|door| world.standing(door.computer()) != Standing::NotPaired);
                may_go && is_paired && !stopped.retry_lost
            };
            offers = Offers {
                send_again,
                edit: stopped.why != Why::MayHaveArrived,
                delete: true,
                ..offers
            };
            State::Stopped {
                why: stopped.why.clone(),
                code: stopped.code.clone(),
                since: stopped.since,
                causes: stopped.causes.clone(),
                account_reset_at_ms: stopped.account_reset_at_ms,
            }
        }
        Step::Retrying(retry) if retry.lets_go => {
            offers.delete = true;
            State::Stopped {
                why: Why::MayHaveArrived,
                code: None,
                since: retry.original.since,
                causes: None,
                account_reset_at_ms: None,
            }
        }
        Step::Retrying(retry) => State::Stopped {
            why: retry.original.why.clone(),
            code: retry.original.code.clone(),
            since: retry.original.since,
            causes: retry.original.causes.clone(),
            account_reset_at_ms: retry.original.account_reset_at_ms,
        },
    };
    if held.command.is_some() || held.wished.is_some() {
        offers = Offers::default();
    }
    let went_to = match &live.step {
        Step::Waiting(_) => None,
        Step::Taken(taken) => Some(&taken.door),
        Step::Stopped(stopped) => stopped.left.as_ref(),
        Step::Retrying(retry) => retry.original.left.as_ref(),
    };
    let refused_by = match &live.step {
        // What its chat's list says is about the chat that has it.
        Step::Stopped(stopped) => stopped.refused_by.as_ref().or_else(|| {
            let is_from_its_chat = stopped.is_final && stopped.why != Why::MayHaveArrived;
            stopped.left.as_ref().filter(|_| is_from_its_chat)
        }),
        Step::Retrying(retry) => retry.original.left.as_ref(),
        Step::Waiting(_) | Step::Taken(_) => None,
    };
    let chat = |door: Option<&Door>| match door {
        Some(Door::Chat(chat)) => Some(chat.clone()),
        Some(Door::Room(_)) | None => None,
    };
    Some(Message {
        went_to: chat(went_to),
        refused_by: chat(refused_by),
        id: id.clone(),
        first_id: live.first_id.as_ref().unwrap_or(id).clone(),
        to: live.to.clone(),
        text: live.text.clone(),
        files: live.files.ids.clone(),
        written: live.written,
        state,
        has_left_unanswered: live.has_left_unanswered(),
        taking_back,
        offers,
    })
}
