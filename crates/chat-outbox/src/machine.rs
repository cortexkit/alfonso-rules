//! The outbox: takes an event, applies it, and then looks at what is due.

use std::collections::{BTreeMap, BTreeSet};

use crate::events::{Action, Event, Kept, Millis, Now, Place, Standing, WriteId};
use crate::limits::CLOCK_WAS_SET;
use crate::message::{Dirt, Held, Live, Stand, Step};
use crate::names::{Address, ComputerId, Door, FonsoId, Line, MessageId, To};
use crate::record;
use crate::request::RetryModel;
use crate::shown::Message;
use crate::turn::Turn;

/// Everything that a person has sent and that hasn't arrived for sure. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Outbox {
    pub(crate) held: BTreeMap<MessageId, Held>,
    pub(crate) unreadable: BTreeMap<MessageId, Option<Forgetting>>,
    pub(crate) world: World,
    pub(crate) turn: Turn,
    /// How far the time of day is ahead of the steady clock.
    offset: Millis,
    pub(crate) next_place: u64,
    /// After a write that failed, the next one isn't before this, except for a command of the person.
    pub(crate) storage_at: Option<Millis>,
    /// Then even what nobody would miss is stored.
    pub(crate) tidy_at: Option<Millis>,
}

/// The person deletes a record that can't be read.
#[derive(Debug)]
pub(crate) struct Forgetting {
    pub write: Option<WriteId>,
    pub times: usize,
}

/// What the app says about Fonsos and computers.
#[derive(Debug, Default)]
pub(crate) struct World {
    /// Messages go to a Fonso's new computer without asking.
    pub follows: bool,
    pub fonsos: BTreeMap<FonsoId, Fonso>,
    pub computers: BTreeMap<ComputerId, Standing>,
    pub wakes_sleeping: BTreeSet<ComputerId>,
    /// The chats that give back a message that waits there.
    pub gives_back: BTreeSet<Address>,
    pub retry_offers: BTreeMap<Address, RetryModel>,
}

#[derive(Debug, Default)]
pub(crate) struct Fonso {
    pub place: Option<Place>,
    /// This address has said that the Fonso doesn't live there any more, so the app's list is old.
    pub refused: Option<Address>,
    /// What it answers with, as [`Event::AnswersWith`] has said it last.
    pub model: Option<String>,
}

/// What the app finds when it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Every record that is stored, in any order.
    pub kept: Vec<Kept>,
    /// Whether messages follow a Fonso to another computer by themselves. Otherwise each of them waits for
    /// [`Event::Agree`] when the Fonso lives on another computer than when it was written.
    pub follow: bool,
}

/// What should still go out. See [`Outbox::left_to_send`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeftToSend {
    /// The computers to connect to, each with the time from now until something can go there. Nought is now.
    pub computers: BTreeMap<ComputerId, Millis>,
    /// The Fonsos whose place has to be known first.
    pub fonsos: BTreeSet<FonsoId>,
}

fn can_withdraw(held: &Held) -> bool {
    // Disabling a button also reports a changed row. Until the command's write
    // succeeds, the message can come back and the chat must keep its copy.
    held.command.is_none() && matches!(held.stand, Stand::Gone { guarded: false, .. })
}

impl World {
    /// Whether a message to this Fonso or chat that waits in `chat` can be taken back from there.
    ///
    /// When the Fonso has moved since, the messages have gone along, and the old chat doesn't answer any more. So whatever it has said
    /// before doesn't count.
    pub fn gives_back(&self, to: &To, chat: &Address) -> bool {
        let is_still_there = match to {
            To::Fonso { fonso, .. } => match self.place(fonso) {
                Some(Place::At(home)) => home == chat,
                Some(Place::Moving | Place::OutOfReach | Place::Archived) => false,
                Some(Place::Unknown) | None => true,
            },
            To::Chat { .. } | To::Room { .. } => true,
        };
        is_still_there && self.gives_back.contains(chat)
    }

    pub fn standing(&self, computer: &ComputerId) -> Standing {
        let standing = self.computers.get(computer);
        standing.copied().unwrap_or(Standing::Away)
    }

    pub fn place(&self, fonso: &FonsoId) -> Option<&Place> {
        self.fonsos.get(fonso)?.place.as_ref()
    }

    pub fn model_of(&self, fonso: &FonsoId) -> Option<&str> {
        self.fonsos.get(fonso)?.model.as_deref()
    }

    pub fn place_of(&self, to: &To) -> Option<&Place> {
        match to {
            To::Fonso { fonso, .. } => self.place(fonso),
            To::Chat { .. } | To::Room { .. } => None,
        }
    }

    /// The door for a message that surely hasn't left, if it's known.
    pub fn door(&self, to: &To) -> Option<Door> {
        match to {
            To::Fonso { fonso, .. } => match self.place(fonso)? {
                Place::At(address) => Some(Door::Chat(address.clone())),
                Place::Moving | Place::OutOfReach | Place::Archived | Place::Unknown => None,
            },
            To::Chat { chat, .. } => Some(Door::Chat(chat.clone())),
            To::Room { room, .. } => Some(Door::Room(room.clone())),
        }
    }

    /// The door for this message now. As long as it may have left through one, that is the only one.
    pub fn door_of(&self, live: &Live) -> Option<Door> {
        let left = live.waiting().and_then(|waiting| waiting.left.as_ref());
        left.map_or_else(|| self.door(&live.to), |left| Some(left.door.clone()))
    }

    /// Whether the Fonso isn't at the place that the app's list says.
    pub fn is_refused_by(&self, to: &To, door: &Door) -> bool {
        let To::Fonso { fonso, .. } = to else {
            return false;
        };
        let refused = self.fonsos.get(fonso).and_then(|it| it.refused.as_ref());
        matches!(door, Door::Chat(chat) if refused == Some(chat))
    }

    /// The computer that the app has to agree to first.
    pub fn needs_agreement(&self, live: &Live) -> Option<ComputerId> {
        if self.follows || live.is_in_doubt() {
            return None;
        }
        let To::Fonso { .. } = live.to else {
            return None;
        };
        let door = self.door(&live.to)?;
        let home = live.home.as_ref()?;
        (home != door.computer()).then(|| door.computer().clone())
    }
}

impl Outbox {
    /// Goes on where the app was when it ended, and says what to do first.
    ///
    /// Until the app says otherwise, every computer is away and no Fonso has a place.
    pub fn start(found: Found, now: Now) -> (Self, Vec<Action>) {
        let mut outbox = Self {
            held: BTreeMap::new(),
            unreadable: BTreeMap::new(),
            world: World {
                follows: found.follow,
                ..World::default()
            },
            turn: Turn::new(now),
            offset: now.real.saturating_sub(now.steady),
            next_place: 0,
            storage_at: None,
            tidy_at: None,
        };
        for Kept { id, record } in found.kept {
            match record::read(&record, now) {
                Some((stand, was_set_back, intake_id)) => {
                    if let Stand::Live(live) = &stand {
                        outbox.next_place = outbox.next_place.max(live.place.saturating_add(1));
                        if let Some(retry) = live.retry() {
                            outbox.next_place =
                                outbox.next_place.max(retry.place.saturating_add(1));
                        }
                    }
                    let mut held = Held::new(stand);
                    held.intake_id = intake_id;
                    if was_set_back {
                        // Otherwise each start would begin the same wait anew.
                        held.has_to_write(Dirt::Now);
                    }
                    outbox.held.insert(id, held);
                }
                None => {
                    outbox.unreadable.insert(id.clone(), None);
                    outbox.turn.act(Action::Unreadable(id));
                }
            }
        }
        let mut actions = outbox.finish();
        // Nobody has seen anything yet.
        actions.retain(|action| !matches!(action, Action::Changed(_)));
        (outbox, actions)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.is_tick = matches!(event, Event::Tick);
        self.look_at_the_clock();
        match event {
            Event::Send(letter) => self.send(letter),
            Event::SendTogether(letters) => self.send_together(letters),
            Event::TakeIn(brought) => self.take_in(brought),
            Event::TryNow(id) => self.try_now(&id),
            Event::SendAgain { id, new_id } => self.send_again(&id, new_id),
            Event::Edit(id) => self.edit(&id),
            Event::Delete(id) => self.delete(&id),
            Event::TakeOver { letter, chat } => self.take_over(letter, chat),
            Event::RetryListed {
                to,
                chat,
                id,
                new_id,
                refusal,
            } => self.retry_listed(to, chat, &id, new_id, &refusal),
            Event::Agree(id) => self.agree(&id),
            Event::Ended(number, outcome) => self.ended(number, &outcome),
            Event::Stored(number) => self.stored(number),
            Event::NotStored(number) => self.not_stored(number),
            Event::Files { id, to, says } => self.files_say(&id, &to, says),
            Event::Fonso(fonso, place) => self.fonso(fonso, place),
            Event::AnswersWith { fonso, model } => self.answers_with(fonso, model),
            Event::Opened => self.is_opened(),
            Event::Computer(computer, standing) => self.computer(computer, standing),
            Event::WakesSleeping(computer, wakes) => {
                if wakes {
                    self.world.wakes_sleeping.insert(computer);
                } else {
                    self.world.wakes_sleeping.remove(&computer);
                }
            }
            Event::ChatShows(shows) => self.chat_shows(&shows),
            Event::RoomShows(shows) => self.room_shows(&shows),
            Event::ChatTakesBack { chat, is_offered } => {
                if is_offered {
                    self.world.gives_back.insert(chat);
                } else {
                    self.world.gives_back.remove(&chat);
                }
            }
            Event::RetryOffer { chat, model } => self.retry_offer(chat, model),
            Event::Tick => {}
        }
        self.finish()
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait for.
    /// Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// What the page shows of this message. `None` when it has arrived, was deleted, or isn't stored yet.
    pub fn message(&self, id: &MessageId) -> Option<&Message> {
        self.held.get(id)?.shown.as_ref()
    }

    /// The messages for one Fonso, chat or room, in their order.
    pub fn messages(&self, line: &Line) -> Vec<&Message> {
        self.in_order(|live| live.line == *line)
    }

    /// All messages, in their order.
    pub fn all_messages(&self) -> Vec<&Message> {
        self.in_order(|_| true)
    }

    /// Whether this message has left for a computer and nobody knows whether it has arrived. Unlike `may_have_arrived` in
    /// [`State::Waiting`](crate::State::Waiting), a try that is still without an answer counts, too. The app asks this when it's about to throw the
    /// messages away, and then it never hears that answer.
    pub fn is_unsure(&self, id: &MessageId) -> bool {
        let live = self
            .held
            .get(id)
            .filter(|held| !held.is_taking_in())
            .and_then(Held::seen);
        live.is_some_and(Live::has_left_unanswered)
    }

    /// Ids that can be reconciled by ordinary withdrawal if their chat still lists a refused entry. Use this at startup;
    /// for a single changed row use [`Self::is_settled`]. Disappearing from [`messages`](Self::messages) does not suffice:
    /// an id retired by a guarded retry is not listed here.
    pub fn settled_ids(&self) -> Vec<MessageId> {
        self.held
            .iter()
            .filter(|(_, held)| can_withdraw(held))
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Whether this id is in [`Self::settled_ids`], without collecting the entire list.
    pub fn is_settled(&self, id: &MessageId) -> bool {
        self.held.get(id).is_some_and(can_withdraw)
    }

    fn in_order(&self, is_meant: impl Fn(&Live) -> bool) -> Vec<&Message> {
        let mut messages: Vec<_> = self
            .held
            .values()
            .filter_map(|held| {
                let shown = held.shown.as_ref()?;
                let live = held.seen()?;
                is_meant(live).then_some((live.place, shown))
            })
            .collect();
        messages.sort_by_key(|(place, _)| *place);
        messages.into_iter().map(|(_, message)| message).collect()
    }

    /// The Fonsos with messages that haven't left, or that their chat has refused: such a one can go again as a whole only while its Fonso
    /// is still in that chat. The app has to say with [`Event::Fonso`] where they are.
    pub fn fonsos(&self) -> BTreeSet<FonsoId> {
        let waiting = |held: &Held| match &held.stand {
            Stand::Live(live) => {
                let needs_place = match &live.step {
                    Step::Waiting(_) | Step::Retrying(_) => true,
                    Step::Stopped(stopped) => stopped.requires_guarded_retry(),
                    Step::Taken(_) => false,
                };
                match &live.to {
                    To::Fonso { fonso, .. } if needs_place => Some(fonso.clone()),
                    _ => None,
                }
            }
            _ => None,
        };
        self.held
            .values()
            .filter(|held| !held.is_taking_in())
            .filter_map(waiting)
            .collect()
    }

    /// What should go out while the app isn't in front, and to which computers. The app keeps these connections open, or
    /// starts a job for them later. `None` when nothing is left that could go by itself.
    pub fn left_to_send(&self) -> Option<LeftToSend> {
        let mut left = LeftToSend::default();
        let now = self.turn.now;
        let mut waiting: Vec<_> = self
            .held
            .values()
            .filter(|held| !held.is_taking_in())
            .filter_map(|held| match &held.stand {
                Stand::Live(live) => Some((live, live.waiting()?)),
                Stand::Gone { .. } | Stand::Over => None,
            })
            .collect();
        waiting.sort_by_key(|(live, _)| live.place);
        // Behind the first one of a line, nothing can go anyway.
        let mut seen = BTreeSet::new();
        let retries = self.retry_chats();
        for (live, waiting) in waiting {
            let door = self.world.door_of(live);
            if matches!(&door, Some(Door::Chat(chat)) if retries.contains(chat))
                || !seen.insert((&live.line, door.clone()))
                || self.world.needs_agreement(live).is_some()
            {
                continue;
            }
            match (door, &live.to) {
                (Some(door), _) if !self.world.is_refused_by(&live.to, &door) => {
                    let refused = waiting.refused.as_ref();
                    let refused = refused.filter(|refused| refused.door == door && live.rests());
                    let after = refused.map_or(0, |refused| {
                        refused.next.steady.saturating_sub(now.steady).max(0)
                    });
                    let computer = door.computer().clone();
                    let least = left.computers.entry(computer).or_insert(after);
                    *least = after.min(*least);
                }
                (_, To::Fonso { fonso, .. }) => {
                    left.fonsos.insert(fonso.clone());
                }
                _ => {}
            }
        }
        (left != LeftToSend::default()).then_some(left)
    }

    /// Somebody may have set the time of day. While the app runs, that changes nothing, because all waits run on the
    /// other clock. But the records would say something wrong after the next start.
    fn look_at_the_clock(&mut self) {
        let now = self.turn.now;
        let offset = now.real.saturating_sub(now.steady);
        let by = offset.saturating_sub(self.offset);
        if by.saturating_abs() <= CLOCK_WAS_SET {
            return;
        }
        self.offset = offset;
        for held in self.held.values_mut() {
            held.stand.shift(by);
            if let Some(open) = &mut held.command {
                open.undo.shift(by);
            }
            held.has_to_write(Dirt::Now);
        }
    }

    fn fonso(&mut self, id: FonsoId, place: Place) {
        let fonso = self.world.fonsos.entry(id.clone()).or_default();
        // An unchanged address leaves the retry offer from the chat watch valid. A new computer connection does not.
        if fonso.place.as_ref() == Some(&place) {
            return;
        }
        // After a start, the first place says where the Fonso is, but not that it has moved.
        let is_first =
            matches!(fonso.place, None | Some(Place::Unknown)) && fonso.refused.is_none();
        let is_there = matches!(place, Place::At(_));
        if let Some(Place::At(before)) = &fonso.place {
            self.world.retry_offers.remove(before);
        }
        fonso.place = Some(place);
        if is_there {
            fonso.refused = None;
        }
        let line = Line::Fonso(id);
        for held in self.held.values_mut() {
            let Some(live) = held.free().filter(|live| live.line == line) else {
                continue;
            };
            if live.is_in_doubt() || !live.rests() {
                continue;
            }
            live.tries_afresh();
            live.last = None;
            let Some(waiting) = live.waiting_mut() else {
                continue;
            };
            if is_there && !is_first && waiting.moving.take().is_some() {
                held.has_to_write(Dirt::Lazy);
            }
        }
    }

    /// The time that a refusal has named belongs to the accounts of the model that it was about.
    fn answers_with(&mut self, fonso: FonsoId, model: String) {
        let line = Line::Fonso(fonso.clone());
        for held in self.held.values_mut() {
            let Some(waiting) =
                (held.free().filter(|live| live.line == line)).and_then(Live::waiting_mut)
            else {
                continue;
            };
            let refused = waiting.refused.as_mut();
            let Some(refused) = refused.filter(|its| its.by.is_about_an_account()) else {
                continue;
            };
            match &refused.model {
                Some(before) if *before == model => continue,
                // Nobody has said until now which one it was, so this one counts as that.
                None => refused.model = Some(model.clone()),
                // It goes at once. If it's refused again, that's the first refusal of the new one.
                Some(_) => waiting.refused = None,
            }
            held.has_to_write(Dirt::Lazy);
        }
        self.world.fonsos.entry(fonso).or_default().model = Some(model);
    }

    fn is_opened(&mut self) {
        let now = self.turn.now;
        for held in self.held.values_mut() {
            let waiting = held.free().and_then(Live::waiting_mut);
            if let Some(refused) = waiting.and_then(|waiting| waiting.refused.as_mut()) {
                refused.may_be_over(now);
            }
        }
    }

    fn computer(&mut self, computer: ComputerId, standing: Standing) {
        self.world.computers.insert(computer.clone(), standing);
        self.world
            .retry_offers
            .retain(|chat, _| chat.computer != computer);
        if standing != Standing::Here {
            self.world.wakes_sleeping.remove(&computer);
            return;
        }
        // A new session is the best moment for another try. Only a refusal keeps its pause, unless it lasts until somebody does
        // something: that can have happened meanwhile.
        let now = self.turn.now;
        for held in self.held.values_mut() {
            let Stand::Live(live) = &mut held.stand else {
                continue;
            };
            if let Step::Taken(taken) = &mut live.step
                && *taken.door.computer() == computer
                && let Some(wish) = taken.open_wish()
            {
                wish.tries_afresh();
            }
            if let Some(door) = self.world.door_of(live)
                && *door.computer() == computer
            {
                live.tries_afresh();
                let refused = live.waiting_mut().and_then(|it| it.refused.as_mut());
                if let Some(refused) = refused {
                    refused.may_be_over(now);
                }
            }
        }
    }
}
