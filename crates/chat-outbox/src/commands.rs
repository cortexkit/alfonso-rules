//! What the person does.
//!
//! Every command that changes what is kept is stored before it's answered. Until then the page shows the message as it
//! was, and when it can't be stored, that is also what is true again.

use std::collections::BTreeSet;

use crate::brought::Brought;
use crate::events::{Action, Answer, Command};
use crate::files::{Files, is_for_the_project};
use crate::machine::{Forgetting, Outbox};
use crate::message::{Again, BeginFrom, Begins, Dirt, Held, Live, Open, Stand, Step, Taken};
use crate::names::{Address, ComputerId, Door, Letter, MessageId, To};
use crate::shown::{Offers, TakingBack, Why};

impl Outbox {
    pub(crate) fn reply(&mut self, id: &MessageId, command: Command, answer: Answer) {
        self.turn.act(Action::Reply {
            id: id.clone(),
            command,
            answer,
        });
    }

    pub(crate) fn send(&mut self, letter: Letter) {
        if let Some(answer) = self.cannot_take(&letter) {
            return self.reply(&letter.id, Command::Send, answer);
        }
        let Letter {
            id,
            to,
            text,
            files,
            written,
        } = letter;
        if let Some(held) = self.held.get_mut(&id) {
            match &mut held.begins {
                // The answer to the first command is the one to this, too.
                Some(begins) if begins.replaces().is_none() => begins.times += 1,
                // It came twice, and the words were taken over the first time.
                _ => self.reply(&id, Command::Send, Answer::Done(id.clone())),
            }
            return;
        }
        let mut live = Live::new(to, text, written, 0);
        live.files = Files::new(files);
        live.waits_anew(self.new_place(), self.turn.now);
        live.anchor_age(self.turn.now, self.turn.now.real.saturating_sub(written));
        live.immediate = true;
        live.home = self.home(&live);
        self.begin(id, live, None);
    }

    pub(crate) fn take_in(&mut self, mut brought: Brought) {
        let id = brought.id.clone();
        if let Some(known) = self.known_intake(&id).cloned() {
            let begins = self
                .held
                .get_mut(&known)
                .and_then(|held| held.begins.as_mut());
            if let Some(begins) = begins {
                begins.take_ins.push(id);
            } else {
                self.reply(&id, Command::TakeIn, Answer::Done(known));
            }
            return;
        }

        let mut stored_as = id.clone();
        while self.unreadable.contains_key(&stored_as)
            || self.held.contains_key(&stored_as)
            || self.retry_id_reserved(&stored_as)
            || self.known_intake(&stored_as).is_some()
        {
            stored_as = stored_as.next();
        }
        let keeps_its_id = stored_as == id;
        if !keeps_its_id {
            brought.first_id = None;
        }
        let can_go = keeps_its_id && brought.can_go();
        let now = self.turn.now;
        let mut live = brought.into_live(can_go, self.new_place(), now);
        live.anchor_age(now, live.age(now));
        live.has_tried = live.is_in_doubt();
        let mut held = Held::new(Stand::Live(Box::new(live)));
        held.intake_id = (!keeps_its_id).then(|| id.clone());
        held.begins = Some(Begins {
            from: BeginFrom::Outside,
            times: 0,
            take_ins: vec![id],
        });
        held.has_to_write(Dirt::Now);
        self.held.insert(stored_as, held);
    }

    fn known_intake(&self, id: &MessageId) -> Option<&MessageId> {
        // For another device's retry only the id is here. Words that come under it must not count as stored.
        let known = (self.held.get_key_value(id))
            .filter(|(_, held)| !held.seen().is_some_and(Live::is_listed_retry));
        known.map(|(key, _)| key).or_else(|| {
            self.held.iter().find_map(|(key, held)| {
                let first = held.seen().and_then(|live| live.first_id.as_ref());
                (held.intake_id.as_ref() == Some(id) || first == Some(id)).then_some(key)
            })
        })
    }

    /// See [`Event::SendTogether`](crate::Event::SendTogether).
    pub(crate) fn send_together(&mut self, letters: Vec<Letter>) {
        let mut ids = BTreeSet::new();
        let refusal = letters.iter().find_map(|letter| {
            if ids.insert(&letter.id) {
                self.cannot_take(letter)
            } else {
                Some(Answer::IdInUse)
            }
        });
        for letter in letters {
            match &refusal {
                Some(answer) => self.reply(&letter.id, Command::Send, answer.clone()),
                // All that has never been stored goes into the one write that ends this event.
                None => self.send(letter),
            }
        }
    }

    /// Why nothing of this letter can be taken over, whatever the storage says.
    fn cannot_take(&self, letter: &Letter) -> Option<Answer> {
        let Letter {
            id,
            to,
            text,
            files,
            ..
        } = letter;
        if !id.is_good() {
            return Some(Answer::BadId);
        }
        if !files.is_empty() && matches!(to, To::Room { .. }) {
            return Some(Answer::NoFilesHere);
        }
        let known = self.held.get(id).and_then(Held::seen);
        let is_another = known.is_some_and(|live| {
            live.is_listed_retry()
                || live.to != *to
                || live.text != *text
                || live.files.ids != *files
        });
        (is_another || self.unreadable.contains_key(id) || self.retry_id_reserved(id))
            .then_some(Answer::IdInUse)
    }

    /// It goes as if the person had written it now, so it's for the place where the Fonso is now.
    pub(crate) fn goes_to_the_end(&mut self, live: &mut Live) {
        live.waits_anew(self.new_place(), self.turn.now);
        live.anchor_age(self.turn.now, 0);
        live.has_tried = false;
        live.home = self.home(live);
    }

    pub(crate) fn begin(&mut self, id: MessageId, live: Live, replaces: Option<MessageId>) {
        let mut held = Held::new(Stand::Live(Box::new(live)));
        held.begins = Some(Begins {
            from: replaces.map_or(BeginFrom::Draft, BeginFrom::Replaces),
            times: 1,
            take_ins: Vec::new(),
        });
        held.has_to_write(Dirt::Now);
        self.held.insert(id, held);
    }

    fn new_place(&mut self) -> u64 {
        let place = self.next_place;
        self.next_place = place.saturating_add(1);
        place
    }

    /// The computer on which its Fonso lives now.
    fn home(&self, live: &Live) -> Option<ComputerId> {
        let door = self.world.door(&live.to)?;
        Some(door.computer().clone())
    }

    pub(crate) fn try_now(&mut self, id: &MessageId) {
        let answer = self.is_offered(id, |offers| offers.try_now);
        if answer == Answer::Done(id.clone()) {
            // Behind another message, it's that one that has to go first.
            let line = self.held.get(id).and_then(Held::seen).map(|it| &it.line);
            let line = line.cloned();
            for held in self.held.values_mut() {
                let Some(live) = held.free().filter(|live| Some(&live.line) == line.as_ref())
                else {
                    continue;
                };
                live.again_at = None;
                let refused = live.waiting_mut().and_then(|it| it.refused.as_mut());
                if let Some(refused) = refused.filter(|refused| !refused.is_named) {
                    refused.next.steady = self.turn.now.steady;
                }
            }
        }
        self.reply(id, Command::TryNow, answer);
    }

    pub(crate) fn agree(&mut self, id: &MessageId) {
        let answer = self.is_offered(id, |offers| offers.agree);
        if answer == Answer::Done(id.clone()) {
            let home = self.held.get(id).and_then(Held::seen);
            let home = home.and_then(|live| self.home(live));
            if let Some(held) = self.held.get_mut(id)
                && let Some(live) = held.free()
            {
                live.home = home;
                held.has_to_write(Dirt::Lazy);
            }
        }
        self.reply(id, Command::Agree, answer);
    }

    pub(crate) fn delete(&mut self, id: &MessageId) {
        if let Some(forgetting) = self.unreadable.get_mut(id) {
            let new = Forgetting {
                write: None,
                times: 0,
            };
            forgetting.get_or_insert(new).times += 1;
            return;
        }
        // Whoever deletes something that is gone already has what they want.
        match self.held.get(id).map(|held| &held.stand) {
            None | Some(Stand::Gone { .. } | Stand::Over) if !self.has_command(id) => {
                self.reply(id, Command::Delete, Answer::Done(id.clone()));
            }
            _ => {
                if !self.takes_back(id, Command::Delete, TakingBack::Delete) {
                    self.end(id, Command::Delete, |offers| offers.delete);
                }
            }
        }
    }

    pub(crate) fn edit(&mut self, id: &MessageId) {
        if !self.takes_back(id, Command::Edit, TakingBack::Edit) {
            self.end(id, Command::Edit, |offers| offers.edit);
        }
    }

    /// See [`Event::TakeOver`](crate::Event::TakeOver).
    pub(crate) fn take_over(&mut self, letter: Letter, chat: Address) {
        let id = letter.id.clone();
        if let Some(held) = self.held.get_mut(&id) {
            if let Some(taken) = held.taken().filter(|taken| taken.is_anothers)
                && taken.open_wish().is_none()
            {
                // An earlier wish has led to nothing, and its words are still here.
                return held.wishes_once_more(&self.turn);
            }
            // The command has come twice, or the person has done something else with it since.
            return self.edit(&id);
        }
        let answer = if letter.files.is_empty() {
            self.cannot_take(&letter)
        } else {
            Some(Answer::NoFilesHere)
        };
        if let Some(answer) = answer {
            return self.reply(&id, Command::Edit, answer);
        }
        let place = self.new_place();
        let mut live = Live::new(letter.to, letter.text, letter.written, place);
        live.home = self.home(&live);
        let mut taken = Taken::new(Door::Chat(chat), None, self.turn.now);
        taken.is_anothers = true;
        live.step = Step::Taken(taken);
        self.begin(id.clone(), live, None);
        if let Some(held) = self.held.get_mut(&id) {
            // Nobody has sent it here, so nobody waits for an answer to that.
            if let Some(begins) = &mut held.begins {
                begins.times = 0;
            }
            held.wishes_once_more(&self.turn);
        }
    }

    /// Ends the message, for whatever reason.
    fn end(&mut self, id: &MessageId, command: Command, offer: impl Fn(&Offers) -> bool) {
        if self.comes_again(id, command, id) {
            return;
        }
        let answer = self.is_offered(id, offer);
        if answer != Answer::Done(id.clone()) {
            return self.reply(id, command, answer);
        }
        if let Some(held) = self.held.get_mut(id) {
            // Nothing is sure about the uploads once the message may have left.
            let may_be_used = held.seen().is_some_and(|live| match &live.step {
                Step::Waiting(_) => live.is_in_doubt(),
                Step::Taken(_) => true,
                Step::Stopped(stopped) => {
                    stopped.why == Why::MayHaveArrived
                        || matches!(stopped.again, Again::NewId { .. })
                }
                Step::Retrying(_) => true,
            });
            // One that was sent again under a new id can still have the uploads that the computer has given to the first one.
            let are_spent = held.seen().is_some_and(|live| !live.files.spent.is_empty());
            held.frees_files(may_be_used || are_spent);
        }
        let Some(gone) =
            (self.held.get(id).and_then(Held::seen)).map(|it| it.is_gone(self.turn.now))
        else {
            return;
        };
        self.open(id, Some(command), id.clone(), gone);
    }

    pub(crate) fn send_again(&mut self, id: &MessageId, new_id: MessageId) {
        if self.retry_own(id, &new_id) {
            return;
        }
        let taken = self.held.get_mut(id).and_then(Held::taken);
        if taken.is_some_and(|taken| taken.is_anothers) {
            // It's here only to be edited. Another device's message is sent again from its entry in the chat.
            return self.reply(id, Command::SendAgain, Answer::NotNow);
        }
        if self.comes_again(id, Command::SendAgain, &new_id) {
            return;
        }
        let answer = match self.held.get(id).map(|held| (&held.stand, &held.begins)) {
            Some((Stand::Live(live), None)) if !matches!(live.step, Step::Stopped(_)) => {
                // It goes already, perhaps because of this very command.
                Answer::Done(id.clone())
            }
            Some((Stand::Gone { .. } | Stand::Over, _)) | None
                if self.held.contains_key(&new_id) =>
            {
                Answer::Done(new_id.clone())
            }
            _ => self.is_offered(id, |offers| offers.send_again),
        };
        let stopped = self.held.get_mut(id).and_then(Held::free);
        let Some(live) = stopped.filter(|live| matches!(live.step, Step::Stopped(_))) else {
            return self.reply(id, Command::SendAgain, answer);
        };
        if answer != Answer::Done(id.clone()) {
            return self.reply(id, Command::SendAgain, answer);
        }
        let takes_new_id = matches!(
            &live.step,
            Step::Stopped(stopped) if matches!(stopped.again, Again::NewId { .. })
        );
        let gone = live.is_gone(self.turn.now);
        let mut anew = live.clone();
        if takes_new_id && !anew.files.is_empty() {
            let is_for_the_project = matches!(
                &live.step,
                Step::Stopped(stopped) if matches!(
                    &stopped.why,
                    Why::NotDelivered(Some(reason)) if is_for_the_project(reason)
                )
            );
            if is_for_the_project {
                // The computer has kept these uploads, and they can still be put into the project.
                anew.files.into_project = match self.world.door(&anew.to) {
                    Some(Door::Chat(chat)) => Some(chat),
                    _ => None,
                };
            } else {
                // It has given them to the first message.
                anew.files.given_is_spent();
            }
        }
        self.goes_to_the_end(&mut anew);
        anew.immediate = true;
        if !takes_new_id {
            return self.open(
                id,
                Some(Command::SendAgain),
                id.clone(),
                Stand::Live(Box::new(anew)),
            );
        }
        if !new_id.is_good() {
            return self.reply(id, Command::SendAgain, Answer::BadId);
        }
        if self.id_in_use(&new_id) {
            return self.reply(id, Command::SendAgain, Answer::IdInUse);
        }
        // Both are in one write. Otherwise an end of the app in between would lose the words or double them.
        anew.first_id.get_or_insert_with(|| id.clone());
        self.open(id, Some(Command::SendAgain), new_id.clone(), gone);
        self.begin(new_id, anew, Some(id.clone()));
    }

    pub(crate) fn open(
        &mut self,
        id: &MessageId,
        command: Option<Command>,
        new_id: MessageId,
        stand: Stand,
    ) {
        let Some(held) = self.held.get_mut(id) else {
            return;
        };
        if let Stand::Live(undo) = std::mem::replace(&mut held.stand, stand) {
            held.command = Some(Open {
                command,
                times: 1,
                write: None,
                new_id,
                undo,
            });
        }
        held.has_to_write(Dirt::Now);
    }

    fn has_command(&self, id: &MessageId) -> bool {
        self.held.get(id).is_some_and(|held| held.command.is_some())
    }

    /// The same command once more, while the first one is being stored. Both get the same answer.
    fn comes_again(&mut self, id: &MessageId, command: Command, new_id: &MessageId) -> bool {
        let open = self.held.get_mut(id).and_then(|held| held.command.as_mut());
        let is_same = |open: &&mut Open| {
            let has_same_id = open.new_id == *new_id || open.new_id == *id;
            open.command == Some(command) && has_same_id
        };
        let Some(open) = open.filter(is_same) else {
            return false;
        };
        open.times += 1;
        true
    }

    /// Whether the page offers this, which is the only rule for whether it may be done.
    pub(crate) fn is_offered(&self, id: &MessageId, offer: impl Fn(&Offers) -> bool) -> Answer {
        let Some(held) = self.held.get(id) else {
            return if self.unreadable.contains_key(id) {
                Answer::NotNow
            } else {
                Answer::Gone
            };
        };
        if held.seen().is_none() {
            return Answer::Gone;
        }
        let shown = held.shown.as_ref();
        if shown.is_some_and(|shown| offer(&shown.offers)) {
            Answer::Done(id.clone())
        } else {
            Answer::NotNow
        }
    }
}
