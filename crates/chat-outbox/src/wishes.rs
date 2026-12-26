//! Taking back a message that waits at its computer: the person has seen a mistake in it, or has changed their mind, while the
//! Fonso still works on something else.
//!
//! The wish is on the storage before the computer is asked. From then on the computer may have let go of the message at any
//! moment, also when its answer is lost or the app ends. So the wish stays until somebody says what has become of it:
//!
//! | Somebody says | "Edit" | "Delete" |
//! |---|---|---|
//! | the computer: it's gone; the list: it was withdrawn | the message has stopped as [`TakenBack`](Why::TakenBack), with its words | it ends |
//! | the list: it was refused; the computer has never seen it | it has stopped, for that reason | it ends |
//! | the Fonso has it | the wish ends | the same |
//! | the list: nobody knows whether it ran; or the Fonso has moved, and its new place has never had the message | it has stopped as [`MayHaveArrived`](Why::MayHaveArrived), and as [`TakenBack`](Why::TakenBack) if the list says later that it was withdrawn | it ends |
//! | the computer: it surely still waits, or nobody can take it back | the wish ends, and the message waits as before | the same |
//! | nothing that settles it, or nothing at all | the same call again | the same |
//! | after half a minute in which surely no call has run | as if it still waited | the same |
//! | after 47 hours | nothing is asked any more, because the computer may have forgotten the message. Only the list settles it | the same |
//!
//! A message that another device has sent and that was refused is taken back here, too, see
//! [`Event::TakeOver`](crate::Event::TakeOver). Its entry says "refused" from the beginning, so that settles nothing. And when the
//! wish comes to nothing, the outbox lets go of the message, because its entry is still there.
//!
//! Only the last line leaves a trace: a wish for the words that is over. When the list says later that the message was
//! withdrawn, that may be its doing, and then the words must not go.

use serde::{Deserialize, Serialize};

use crate::answer::{self, Stop, TookBack};
use crate::events::{Action, Answer, Command, Millis, Now, Outcome, RequestId, Standing, WriteId};
use crate::limits::{ANSWER, BARE_ID, TAKE_BACK, WISH};
use crate::lists::Shows;
use crate::machine::Outbox;
use crate::message::{Dirt, Held, Stand, Step, Taken, pause_after};
use crate::names::{Door, MessageId};
use crate::request;
use crate::shown::{TakingBack, Why};
use crate::turn::{Ending, Turn};

/// What the person wants with a message that its computer has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Wish {
    pub what: TakingBack,
    /// Until then the computer surely remembers whether it has let go of the message.
    pub until: Ending,
    /// Nobody is asked any more, and the page says nothing of it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_over: bool,
    /// The id under which the words are to go again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_id: Option<MessageId>,

    // From here on nothing is kept.
    #[serde(skip)]
    pub calling: Calling,
    /// No call has run yet, for sure, and at this moment the person hears that it didn't work. `None` as soon as one may have
    /// run, and so after each start of the app.
    #[serde(skip)]
    pub sure_until: Option<Millis>,
    /// The next call isn't before this.
    #[serde(skip)]
    pub again_at: Option<Millis>,
    /// So many calls in a row led to nothing.
    #[serde(skip)]
    pub vain: u32,
    /// The computer has let go of the message, and its words can go again. Until that is stored, the next start asks once more.
    #[serde(skip)]
    pub has_come_true: bool,
}

/// How far a call is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Calling {
    #[default]
    Rest,
    /// The wish is on its way to the storage. Nothing is asked before it's there.
    Writing(Option<WriteId>),
    Asked {
        number: RequestId,
        until: Millis,
    },
}

/// A command that is answered at the end of a wish.
#[derive(Debug)]
pub(crate) struct Wished {
    pub command: Command,
    /// How often it has come.
    pub times: usize,
    /// The wish that this one has taken the place of. It counts again when this one can't be stored.
    before: Option<Wish>,
    /// What there is to say, as soon as the storage has it.
    pub answer: Option<Answer>,
}

impl Wish {
    fn new(what: TakingBack, turn: &Turn) -> Self {
        Self {
            what,
            until: Ending::after(WISH, turn.now),
            is_over: false,
            new_id: None,
            has_come_true: false,
            calling: Calling::Writing(None),
            sure_until: Some(turn.after(TAKE_BACK)),
            again_at: None,
            vain: 0,
        }
    }

    /// Whether the words are lost for the person if the message goes by it and nothing comes of them.
    pub fn is_for_the_words(&self) -> bool {
        self.what != TakingBack::Delete
    }

    /// Something has changed, so the next call goes at once.
    pub fn tries_afresh(&mut self) {
        self.vain = 0;
        self.again_at = None;
    }

    fn pauses(&mut self, turn: &Turn) {
        self.vain = self.vain.saturating_add(1);
        self.again_at = Some(turn.after(pause_after(self.vain)));
    }
}

impl Taken {
    /// The wish, as long as somebody is asked for it.
    pub fn open_wish(&mut self) -> Option<&mut Wish> {
        self.wish.as_mut().filter(|wish| !wish.is_over)
    }

    /// Nobody is asked any more. Whoever wanted the words has to get them all the same if the message has gone by it.
    pub fn wish_is_over(&mut self) {
        self.wish.take_if(|wish| !wish.is_for_the_words());
        if let Some(wish) = &mut self.wish {
            wish.is_over = true;
            wish.calling = Calling::Rest;
        }
    }

    /// Another computer has the message now, so whatever the last one still says doesn't count.
    pub fn moves_to(&mut self, door: Door) {
        self.door = door;
        if let Some(wish) = self.open_wish() {
            if let Calling::Asked { .. } = wish.calling {
                wish.calling = Calling::Rest;
                wish.sure_until = None;
            }
            wish.tries_afresh();
        }
    }
}

impl Held {
    pub(crate) fn taken(&mut self) -> Option<&mut Taken> {
        match &mut self.free()?.step {
            Step::Taken(taken) => Some(taken),
            _ => None,
        }
    }

    /// The person wants a message of another device, for the first time or after an earlier wish has led to nothing.
    pub(crate) fn wishes_once_more(
        &mut self,
        what: TakingBack,
        new_id: Option<MessageId>,
        turn: &Turn,
    ) {
        let Some(taken) = self.taken() else {
            return;
        };
        let before = taken.wish.replace(Wish {
            new_id,
            ..Wish::new(what, turn)
        });
        self.wished = Some(Wished {
            command: match what {
                TakingBack::Edit => Command::Edit,
                TakingBack::Delete => Command::Delete,
                TakingBack::SendAgain => Command::SendAgain,
            },
            times: 1,
            before,
            answer: None,
        });
        self.has_to_write(Dirt::Now);
    }

    /// The person hears this, if they have asked in this run of the app.
    fn answers_the_wish(&mut self, answer: Answer) {
        if let Some(wished) = &mut self.wished {
            wished.answer.get_or_insert(answer);
        }
    }
}

impl Outbox {
    /// The person wants to have a message back that its computer has. Says whether it's one like that.
    pub(crate) fn takes_back(
        &mut self,
        id: &MessageId,
        command: Command,
        what: TakingBack,
    ) -> bool {
        let is_offered = self.is_offered(id, |offers| match what {
            TakingBack::Edit => offers.edit,
            TakingBack::Delete => offers.delete,
            // Only for a message of another device, which offers nothing here.
            TakingBack::SendAgain => false,
        });
        let turn = &self.turn;
        let Some(held) = self.held.get_mut(id) else {
            return false;
        };
        if let Some(wished) = &mut held.wished {
            if wished.command == command && wished.answer.is_none() {
                wished.times += 1;
            } else {
                self.reply(id, command, Answer::NotNow);
            }
            return true;
        }
        let Some(taken) = held.taken() else {
            return false;
        };
        let mut before = None;
        if let Some(wish) = taken.open_wish() {
            // It's from before the last start, and the command comes once more. One of the other kind isn't offered.
            if wish.what != what {
                self.reply(id, command, Answer::NotNow);
                return true;
            }
        } else if matches!(is_offered, Answer::Done(_)) {
            before = taken.wish.replace(Wish::new(what, turn));
            held.has_to_write(Dirt::Now);
        } else {
            self.reply(id, command, is_offered);
            return true;
        }
        held.wished = Some(Wished {
            command,
            times: 1,
            before,
            answer: None,
        });
        true
    }

    /// Asks where it's time to ask, and ends what has lasted for too long.
    pub(crate) fn look_after_the_wishes(&mut self) {
        let (world, turn) = (&self.world, &mut self.turn);
        for (id, held) in &mut self.held {
            let Some(taken) = held.taken() else {
                continue;
            };
            let door = taken.door.clone();
            let standing = world.standing(door.computer());
            let Some(wish) = taken.open_wish().filter(|wish| !wish.has_come_true) else {
                continue;
            };
            match wish.calling {
                Calling::Writing(_) => continue,
                Calling::Asked { until, .. } if !turn.is_overdue(until) => continue,
                Calling::Asked { .. } => {
                    wish.calling = Calling::Rest;
                    wish.sure_until = None;
                }
                Calling::Rest => {}
            }
            let is_unpaired = standing == Standing::NotPaired;
            if let Some(at) = wish.sure_until {
                if turn.is_overdue(at) || is_unpaired {
                    still_waits(held);
                    continue;
                }
            } else if turn.is_overdue(wish.until.steady) || is_unpaired {
                taken.wish_is_over();
                held.has_to_write(Dirt::Now);
                held.answers_the_wish(Answer::NotTakenBack);
                continue;
            }
            let is_over = wish.until.is_over(turn.now)
                || wish.sure_until.is_some_and(|at| at <= turn.now.steady);
            let has_to_wait = wish.again_at.is_some_and(|at| !turn.has_come(at));
            let Door::Chat(chat) = &door else {
                continue;
            };
            if standing != Standing::Here || has_to_wait || is_over {
                continue;
            }
            let number = turn.request_number();
            wish.calling = Calling::Asked {
                number,
                until: turn.after(ANSWER),
            };
            turn.act(Action::Send(request::take_back(number, chat, id)));
        }
    }

    /// Says what has become of a wish, once the storage has it. That the Fonso has the message is said at once: nothing depends on
    /// it, and what it leaves behind may be stored much later.
    pub(crate) fn answer_the_wishes(&mut self) {
        for (id, held) in &mut self.held {
            let is_stored = held.writing.is_none() && held.dirt != Dirt::Now;
            let is_due = |wished: &mut Wished| match &wished.answer {
                None => false,
                Some(Answer::HasArrived) => true,
                Some(_) => is_stored,
            };
            let Some(mut wished) = held.wished.take_if(is_due) else {
                continue;
            };
            let is_deleted = matches!(held.stand, Stand::Gone { .. });
            if wished.answer == Some(Answer::NotTakenBack) && is_deleted {
                // While that was being stored, somebody has deleted it on another device.
                wished.answer = Some(Answer::Gone);
            }
            for answer in std::iter::repeat_n(wished.answer, wished.times).flatten() {
                self.turn.act(Action::Reply {
                    id: id.clone(),
                    command: wished.command,
                    answer,
                });
            }
        }
    }

    /// The storage has let go of a message, and somebody still waits to hear what became of their wish for it.
    pub(crate) fn says_what_became_of(&mut self, id: &MessageId, wished: Wished) {
        for answer in std::iter::repeat_n(wished.answer, wished.times).flatten() {
            self.reply(id, wished.command, answer);
        }
    }

    /// The words of another device's message go as a new one, now that its entry is gone. Both are in one write. If it fails, the
    /// message is what it was, and this is done once more.
    pub(crate) fn send_what_was_taken_over(&mut self) {
        if self.storage_at.is_some() {
            return;
        }
        let new_id = |held: &mut Held| {
            let wish = held.taken()?.open_wish()?;
            let id = wish.new_id.clone().filter(|_| wish.has_come_true)?;
            Some((id, wish.until.steady.saturating_sub(wish.until.given)))
        };
        let ids: Vec<_> = (self.held.iter_mut())
            .filter_map(|(id, held)| Some((id.clone(), new_id(held)?)))
            .collect();
        for (id, (mut new_id, pressed_at)) in ids {
            while self.held.contains_key(&new_id) || self.unreadable.contains_key(&new_id) {
                new_id = new_id.next();
            }
            let Some(live) = self.held.get_mut(&id).and_then(Held::free) else {
                continue;
            };
            let mut anew = live.clone();
            self.goes_to_the_end(&mut anew);
            // The new send includes the time spent taking it back from the other device.
            let now = self.turn.now;
            anew.anchor_age(now, now.steady.saturating_sub(pressed_at));
            anew.first_id.get_or_insert_with(|| id.clone());
            let gone = Stand::Gone {
                until: Ending::after(BARE_ID, self.turn.now),
            };
            self.open(&id, None, new_id.clone(), gone);
            if let Some(held) = self.held.get_mut(&id)
                && let Some(wished) = &mut held.wished
            {
                wished.answer = Some(Answer::Done(new_id.clone()));
            }
            self.begin(new_id, anew, Some(id));
        }
    }

    /// The storage has the wish, or couldn't take it. Then there is none, and the message is as it was.
    pub(crate) fn wish_was_written(&mut self, id: &MessageId, number: WriteId, is_stored: bool) {
        let Some(held) = self.held.get_mut(id) else {
            return;
        };
        let Some(taken) = held.taken() else {
            return;
        };
        let is_it = |wish: &mut Wish| wish.calling == Calling::Writing(Some(number));
        if is_stored {
            if let Some(wish) = &mut taken.wish
                && is_it(wish)
            {
                wish.calling = Calling::Rest;
            }
        } else if taken.wish.take_if(is_it).is_some()
            && let Some(wished) = held.wished.take()
        {
            if let Some(taken) = held.taken() {
                taken.wish = wished.before;
            }
            for _ in 0..wished.times {
                self.reply(id, wished.command, Answer::NotStored);
            }
        }
    }

    /// Whether this was a call for a wish.
    pub(crate) fn wish_was_answered(&mut self, number: RequestId, outcome: &Outcome) -> bool {
        let is_asked = |held: &mut Held| {
            let wish = held.taken().and_then(|taken| taken.wish.as_ref());
            wish.is_some_and(
                |wish| matches!(wish.calling, Calling::Asked { number: asked, .. } if asked == number),
            )
        };
        let mut all = self.held.iter_mut();
        let Some((id, held)) = all.find_map(|(id, held)| is_asked(held).then_some((id, held)))
        else {
            return false;
        };
        let Some(taken) = held.taken() else {
            return true;
        };
        let door = taken.door.clone();
        let Some(wish) = &mut taken.wish else {
            return true;
        };
        wish.calling = Calling::Rest;
        match TookBack::read(outcome, id) {
            TookBack::Gone => comes_true(held, id, self.turn.now),
            TookBack::HasArrived if taken.is_anothers => lets_go(held, Answer::HasArrived),
            TookBack::HasArrived => {
                taken.wish = None;
                // The list will say it, too, and until then nothing is offered.
                taken.is_in_line = false;
                held.has_to_write(Dirt::Now);
                held.answers_the_wish(Answer::HasArrived);
            }
            TookBack::StillWaits => still_waits(held),
            TookBack::CannotBe => {
                still_waits(held);
                if let Door::Chat(chat) = &door {
                    self.world.gives_back.remove(chat);
                }
            }
            TookBack::DidNotRun => wish.pauses(&self.turn),
            TookBack::Unknown => {
                wish.sure_until = None;
                wish.pauses(&self.turn);
            }
        }
        true
    }
}

/// The message goes on waiting as if nothing had been wanted.
fn still_waits(held: &mut Held) {
    if let Some(taken) = held.taken() {
        if taken.is_anothers {
            return lets_go(held, Answer::NotTakenBack);
        }
        taken.wish = None;
    }
    held.has_to_write(Dirt::Now);
    held.answers_the_wish(Answer::NotTakenBack);
}

/// The entry of another device's message stands there as before, so nothing of it is needed here.
fn lets_go(held: &mut Held, answer: Answer) {
    held.stand = Stand::Over;
    held.has_to_write(Dirt::Now);
    held.answers_the_wish(answer);
}

/// The computer has let go of the message, and the Fonso never gets it.
fn comes_true(held: &mut Held, id: &MessageId, now: Now) {
    let Some(wish) = held.taken().and_then(|taken| taken.wish.as_mut()) else {
        return;
    };
    match wish.what {
        // It goes in the same turn, see `send_what_was_taken_over`.
        TakingBack::SendAgain if !wish.is_over => {
            wish.has_come_true = true;
            wish.calling = Calling::Rest;
            return;
        }
        // Nobody expects any more that something is sent, so that is the person's to decide.
        TakingBack::Edit | TakingBack::SendAgain => stops(held, Why::TakenBack, now),
        TakingBack::Delete => held.lose_words(Dirt::Now, now),
    }
    held.answers_the_wish(Answer::Done(id.clone()));
}

/// The person wanted the words, and here they are. If they are sent once more, that's under a new id: the computer refuses
/// everything that comes under the old one.
fn stops(held: &mut Held, why: Why, now: Now) {
    if let Some(live) = held.free() {
        let stop = Stop {
            why,
            code: None,
            again: answer::NEW_ID,
            is_final: true,
        };
        live.stops(stop, now);
    }
    held.has_to_write(Dirt::Now);
}

/// The person wanted the words of a message that has stopped since, and now the list says that it was withdrawn. If nobody knew
/// until now whether the Fonso has it, that's settled: it never gets it, and the words can come into the field.
pub(crate) fn has_let_go_after_all(held: &mut Held, now: Now) {
    let step = held.free().map(|live| &live.step);
    if matches!(step, Some(Step::Stopped(stopped)) if stopped.why == Why::MayHaveArrived) {
        stops(held, Why::TakenBack, now);
    }
}

/// The list of the chat behind this door says how the message stands. Settles a wish by it, and says whether that was all that
/// there is to do.
pub(crate) fn settled_by_the_list(
    held: &mut Held,
    id: &MessageId,
    shows: &Shows,
    door: &Door,
    now: Now,
) -> bool {
    if *shows == Shows::Arrived
        && let Some(wished) = &mut held.wished
    {
        // Whatever the person was to hear a moment ago.
        wished.answer = Some(Answer::HasArrived);
    }
    let Some(taken) = held.taken() else {
        return false;
    };
    if taken.is_anothers {
        return settles_anothers(held, id, shows, door, now);
    }
    let is_its_chat = taken.door == *door;
    let Some(wants_words) = taken.wish.as_ref().map(Wish::is_for_the_words) else {
        return false;
    };
    match shows {
        Shows::Arrived | Shows::Waits { .. } | Shows::Other => return false,
        Shows::NeverSeen if !is_its_chat => return false,
        Shows::TakenBack => comes_true(held, id, now),
        // It has ended there. The person wanted that, whatever the reason.
        Shows::Refused(_) | Shows::NeverSeen | Shows::Unknown if !wants_words => {
            comes_true(held, id, now);
            if *shows != Shows::NeverSeen {
                held.stays_listed(now);
            }
        }
        Shows::NeverSeen => {
            stops(held, Why::NotDelivered(None), now);
            held.answers_the_wish(Answer::Done(id.clone()));
        }
        Shows::Refused(_) => {
            held.answers_the_wish(Answer::Done(id.clone()));
            return false;
        }
        // The Fonso may have it, so the words mustn't come into the field.
        Shows::Unknown => {
            held.answers_the_wish(Answer::NotTakenBack);
            return false;
        }
    }
    true
}

/// The same for a message of another device, which is here only for the wish. Its entry says "refused" until somebody takes it back.
fn settles_anothers(held: &mut Held, id: &MessageId, shows: &Shows, door: &Door, now: Now) -> bool {
    let Some(taken) = held.taken() else {
        return false;
    };
    match shows {
        Shows::Arrived => return false,
        // Whoever has sent it doesn't say so, but nothing else can lead to these.
        Shows::Waits { .. } | Shows::Other => {}
        Shows::Refused(_) if taken.open_wish().is_none() => lets_go(held, Answer::NotTakenBack),
        Shows::Refused(_) if taken.door != *door => {
            // Its entry has gone along with the Fonso.
            taken.moves_to(door.clone());
            held.has_to_write(Dirt::Lazy);
        }
        Shows::Refused(_) => {}
        Shows::TakenBack | Shows::NeverSeen => comes_true(held, id, now),
        // The Fonso may have it by now, so its words mustn't go anywhere.
        Shows::Unknown => lets_go(held, Answer::NotTakenBack),
    }
    true
}
