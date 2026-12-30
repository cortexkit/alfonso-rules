//! When something is stored, and what a write's success or failure changes.
//!
//! The caller learns about a request only from [`Outbox::stored`]. So "it may have left" is always on the storage before
//! the first byte leaves, and nothing outside has to see to that.

use crate::events::{Action, Answer, Change, Command, Standing, Write, WriteId};
use crate::files::FileOrder;
use crate::limits::{NEXT_TRY, TIDY};
use crate::machine::{Forgetting, Outbox};
use crate::message::{BeginFrom, Begins, Dirt, Held, Stand, Step, Trying};
use crate::names::MessageId;
use crate::record;
use crate::tries;
use crate::wishes::Calling;

impl Outbox {
    /// Puts everything that has to be stored now into one write, because each write costs a cheap phone up to 50 ms.
    /// What nobody would miss joins it, or goes alone after a while.
    ///
    /// A message is never in two open writes, so each answer says exactly what the storage has.
    pub(crate) fn store(&mut self) {
        self.forget_unreadable();
        let is_free = |held: &Held| held.writing.is_none();
        let can_write = self.storage_at.is_none();
        let is_new_wish = |held: &Held| {
            let step = held.seen().map(|live| &live.step);
            let wish = match step {
                Some(Step::Taken(taken)) => taken.wish.as_ref(),
                _ => None,
            };
            wish.is_some_and(|wish| wish.calling == Calling::Writing(None))
        };
        let is_new_retry = |held: &Held| {
            held.seen().is_some_and(
                |live| matches!(&live.step, Step::Retrying(retry) if retry.first_write),
            )
        };
        // The person has just pressed something. That tries the storage at once, also when it has failed before.
        let is_urgent = |held: &Held| {
            held.begins.is_some()
                || held.command.is_some()
                || is_new_wish(held)
                || is_new_retry(held)
        };
        let needs = |held: &Held, dirt| is_free(held) && held.dirt == dirt;
        let mut ids: Vec<MessageId> = Vec::new();
        let mut later: Vec<MessageId> = Vec::new();
        let mut has_to_wait = false;
        for (id, held) in &self.held {
            // A message that takes the place of another one goes into the same write as the end of that one.
            let replaces = held.begins.as_ref().and_then(Begins::replaces);
            let is_alone = replaces.is_some_and(|id| !self.held.get(id).is_some_and(is_free));
            if is_alone {
                continue;
            }
            if needs(held, Dirt::Now) {
                if can_write || is_urgent(held) {
                    ids.push(id.clone());
                } else {
                    has_to_wait = true;
                }
            } else if needs(held, Dirt::Lazy) {
                later.push(id.clone());
            }
        }
        if let Some(at) = self.storage_at.filter(|_| has_to_wait) {
            self.turn.has_come(at);
        }
        if later.is_empty() {
            self.tidy_at = None;
        } else if can_write {
            let tidy_at = *self.tidy_at.get_or_insert(self.turn.after(TIDY));
            if !ids.is_empty() || self.turn.has_come(tidy_at) {
                ids.append(&mut later);
                self.tidy_at = None;
            }
        } else if let Some(at) = self.storage_at {
            self.turn.has_come(at);
        }
        if ids.is_empty() {
            return;
        }

        let number = self.turn.write_number();
        let mut changes = Vec::with_capacity(ids.len());
        for id in ids {
            let Some(held) = self.held.get_mut(&id) else {
                continue;
            };
            held.writing = Some((number, held.dirt));
            held.dirt = Dirt::None;
            if let Some(open) = &mut held.command {
                open.write = Some(number);
            }
            if let Stand::Live(live) = &mut held.stand
                && live.trying == Trying::Writing(None)
            {
                live.trying = Trying::Writing(Some(number));
                live.prepared_age = Some(live.age(self.turn.now));
            }
            if let Stand::Live(live) = &mut held.stand
                && let Step::Taken(taken) = &mut live.step
                && let Some(wish) = &mut taken.wish
                && wish.calling == Calling::Writing(None)
            {
                wish.calling = Calling::Writing(Some(number));
            }
            let hands_back = held.command.as_ref();
            let hands_back = hands_back.filter(|open| open.command == Some(Command::Edit));
            let words = hands_back.map(|open| (open.undo.to.clone(), open.undo.text.clone()));
            // Then its files belong to that message, which begins in the same write.
            let goes_on = held.command.as_ref().is_some_and(|open| open.new_id != id);
            let record = record::write(&held.stand, self.turn.now, held.intake_id.as_ref());
            changes.push(match (record, words, &held.begins) {
                (None, ..) => Change::Forget { id },
                (Some(record), Some((to, text)), _) => Change::HandBack {
                    id,
                    record,
                    to,
                    text,
                },
                (Some(record), None, Some(begins)) => {
                    let files = held
                        .seen()
                        .map_or(Vec::new(), |live| live.files.ids.clone());
                    match begins.from {
                        BeginFrom::Outside => Change::TakeIn {
                            brought: held.intake_id.clone().unwrap_or_else(|| id.clone()),
                            id,
                            record,
                            files,
                        },
                        _ => Change::Begin {
                            from: begins.replaces().cloned(),
                            id,
                            record,
                            files,
                        },
                    }
                }
                (Some(record), None, None) => match held.stand {
                    Stand::Gone { .. } if !goes_on => Change::Bare { id, record },
                    _ => Change::Keep { id, record },
                },
            });
        }
        // Everything else can depend on it.
        let write = Action::Write(Write { number, changes });
        self.turn.actions.insert(0, write);
    }

    fn forget_unreadable(&mut self) {
        let waiting = |it: &Option<Forgetting>| {
            let forgetting = it.as_ref();
            forgetting.is_some_and(|forgetting| forgetting.write.is_none())
        };
        let ids: Vec<_> = self
            .unreadable
            .iter()
            .filter(|(_, forgetting)| waiting(forgetting))
            .map(|(id, _)| id.clone())
            .collect();
        if ids.is_empty() {
            return;
        }
        let number = self.turn.write_number();
        for id in &ids {
            if let Some(Some(forgetting)) = self.unreadable.get_mut(id) {
                forgetting.write = Some(number);
            }
        }
        let forget = |id| Change::Forget { id };
        let changes = ids.into_iter().map(forget).collect();
        self.turn.act(Action::Write(Write { number, changes }));
    }

    pub(crate) fn stored(&mut self, number: WriteId) {
        self.has_answered(number, true);
    }

    pub(crate) fn not_stored(&mut self, number: WriteId) {
        self.has_answered(number, false);
    }

    fn has_answered(&mut self, number: WriteId, is_stored: bool) {
        let is_in_it = |held: &Held| held.writing.is_some_and(|(write, _)| write == number);
        let ids: Vec<_> = self
            .held
            .iter()
            .filter(|(_, held)| is_in_it(held))
            .map(|(id, _)| id.clone())
            .collect();
        let forgotten = self.has_forgotten(number, is_stored);
        if ids.is_empty() && !forgotten {
            return;
        }
        self.storage_at = (!is_stored).then(|| self.turn.after(NEXT_TRY));
        for id in &ids {
            self.wish_was_written(id, number, is_stored);
            if is_stored {
                self.is_stored(id, number);
            } else {
                self.is_not_stored(id, number);
            }
        }
        // The answers come first, so that a page knows the message before anything else is said about it.
        for id in &ids {
            if is_stored {
                self.leaves(id, number);
            }
        }
    }

    fn has_forgotten(&mut self, number: WriteId, is_stored: bool) -> bool {
        let is_it = |it: &Option<Forgetting>| {
            let forgetting = it.as_ref();
            forgetting.is_some_and(|forgetting| forgetting.write == Some(number))
        };
        let ids: Vec<_> = self
            .unreadable
            .iter()
            .filter(|(_, forgetting)| is_it(forgetting))
            .map(|(id, _)| id.clone())
            .collect();
        for id in &ids {
            let times = self.unreadable.get_mut(id).and_then(Option::take);
            let times = times.map_or(0, |forgetting| forgetting.times);
            let answer = if is_stored {
                self.unreadable.remove(id);
                Answer::Done(id.clone())
            } else {
                Answer::NotStored
            };
            for _ in 0..times {
                self.reply(id, Command::Delete, answer.clone());
            }
        }
        !ids.is_empty()
    }

    fn is_stored(&mut self, id: &MessageId, number: WriteId) {
        let Some(held) = self.held.get_mut(id) else {
            return;
        };
        held.writing = None;
        if let Stand::Live(live) = &mut held.stand
            && let Step::Retrying(retry) = &mut live.step
        {
            retry.first_write = false;
        }
        // An older write can be stored while the end of the message still waits for its own.
        let has_its_end = !matches!(held.stand, Stand::Live(_)) && held.dirt == Dirt::None;
        if has_its_end && let Some(may_be_used) = held.leaves_files.take() {
            let id = id.clone();
            let free = FileOrder::Free { id, may_be_used };
            self.turn.act(Action::Files(free));
        }
        let has_files = held.with_files().is_some();
        if let Some(begins) = held.begins.take() {
            for intake in begins.take_ins {
                self.turn.act(Action::Reply {
                    id: intake,
                    command: Command::TakeIn,
                    answer: Answer::Done(id.clone()),
                });
            }
            match begins.from {
                BeginFrom::Replaces(old) if has_files => {
                    let new = id.clone();
                    let renamed = FileOrder::Renamed { old, new };
                    self.turn.act(Action::Files(renamed));
                }
                BeginFrom::Replaces(_) => {}
                BeginFrom::Draft | BeginFrom::Outside => {
                    for _ in 0..begins.times {
                        self.reply(id, Command::Send, Answer::Done(id.clone()));
                    }
                    return;
                }
            }
        }
        if held.command.as_ref().and_then(|open| open.write) == Some(number)
            && let Some(open) = held.command.take()
        {
            if let Some(retry) = open.undo.retry()
                && open.command.is_none()
            {
                let is_over = matches!(held.stand, Stand::Over);
                self.report_retry(id, retry);
                if is_over {
                    self.held.remove(id);
                }
                return;
            }
            // Whoever still waits for a retry that the person has just deleted hears that it didn't come to an end.
            for _ in 0..open.undo.retry().map_or(0, |retry| retry.presses) {
                self.reply(id, Command::SendAgain, Answer::NotNow);
            }
            for command in open.answers() {
                self.reply(id, command, Answer::Done(open.new_id.clone()));
            }
            return;
        }
        if matches!(held.stand, Stand::Over) && held.dirt == Dirt::None {
            let wished = self.held.remove(id).and_then(|held| held.wished);
            if let Some(wished) = wished {
                self.says_what_became_of(id, wished);
            }
        }
    }

    fn is_not_stored(&mut self, id: &MessageId, number: WriteId) {
        let Some(held) = self.held.get_mut(id) else {
            return;
        };
        let dirt = held.writing.take().map_or(Dirt::None, |(_, dirt)| dirt);
        let failed_retry = if let Stand::Live(live) = &mut held.stand
            && let Step::Retrying(retry) = &live.step
            && retry.first_write
        {
            let presses = retry.presses;
            live.step = Step::Stopped(retry.original.clone());
            presses
        } else {
            held.has_to_write(dirt);
            0
        };
        if let Some(begins) = held.begins.take() {
            // The words are still in the field, the other store, or the message that this one was to replace.
            self.held.remove(id);
            if begins.replaces().is_none() {
                for _ in 0..begins.times {
                    self.reply(id, Command::Send, Answer::NotStored);
                }
            }
            for intake in begins.take_ins {
                self.reply(&intake, Command::TakeIn, Answer::NotStored);
            }
            for _ in 0..failed_retry {
                self.reply(id, Command::SendAgain, Answer::NotStored);
            }
            return;
        }
        if held.command.as_ref().and_then(|open| open.write) == Some(number)
            && let Some(open) = held.command.take()
        {
            let commands = open.answers();
            held.stand = Stand::Live(open.undo);
            held.leaves_files = None;
            for command in commands {
                self.reply(id, command, Answer::NotStored);
            }
            return;
        }
        if let Some(live) = held.free()
            && live.trying == Trying::Writing(Some(number))
        {
            live.trying = Trying::Rest;
            live.immediate = false;
            live.prepared_age = None;
            if let Some(waiting) = live.waiting_mut() {
                waiting.left = None;
            }
        }
        for _ in 0..failed_retry {
            self.reply(id, Command::SendAgain, Answer::NotStored);
        }
    }

    /// "It may have left" is on the storage, so now it does.
    fn leaves(&mut self, id: &MessageId, number: WriteId) {
        let blocked = self
            .held
            .get(id)
            .and_then(Held::seen)
            .and_then(|live| live.waiting()?.left.as_ref())
            .is_some_and(|left| self.retry_blocks(&left.door));
        let Some(held) = self.held.get_mut(id) else {
            return;
        };
        let now = self.turn.now;
        let Some(live) = held.free() else {
            return;
        };
        if live.trying != Trying::Writing(Some(number)) {
            return;
        }
        let Some(waiting) = live.waiting() else {
            return;
        };
        let is_over = waiting.until.is_over(now);
        let Some(door) = waiting.left.as_ref().map(|left| left.door.clone()) else {
            return;
        };
        let is_here = self.world.standing(door.computer()) == Standing::Here;
        let is_the_door = self.world.door(&live.to).as_ref() == Some(&door)
            && !self.world.is_refused_by(&live.to, &door)
            && self.world.needs_agreement(live).is_none();
        if is_here && is_the_door && !is_over && !blocked {
            let wakes = self.world.wakes_sleeping.contains(door.computer());
            tries::ask(id, live, &door, wakes, &mut self.turn);
            return;
        }
        // While it was being written, the Fonso has moved or the computer has gone. Nothing has left.
        live.trying = Trying::Rest;
        live.immediate = false;
        live.prepared_age = None;
        if let Some(waiting) = live.waiting_mut() {
            waiting.left = None;
        }
        held.has_to_write(Dirt::Now);
    }
}
