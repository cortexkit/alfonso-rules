//! What becomes of a try.

use crate::answer::{self, Again, FilesMust, Stop, Verdict};
use crate::events::{Action, Outcome, RequestId};
use crate::files::{self, FilesSay};
use crate::limits::{ANSWER, FILES_ANEW, MOVE};
use crate::machine::Outbox;
use crate::message::{Dirt, Held, Last, Live, Moving, Step, Taken, Trying};
use crate::names::{Address, Door, Line, MessageId, To};
use crate::refused::{Passing, Refused};
use crate::request;
use crate::shown::{FileTrouble, Why};
use crate::turn::{Ending, Turn};

/// Sends the request. Whoever calls this knows that "it may have left" is on the storage.
pub(crate) fn ask(id: &MessageId, live: &mut Live, door: &Door, wakes: bool, turn: &mut Turn) {
    let is_first = !live.is_in_doubt();
    let number = turn.request_number();
    live.trying = Trying::Asked {
        number,
        until: turn.after(ANSWER),
        is_first,
    };
    let prepared = live.prepared_age.take();
    let age = (wakes && (!live.immediate || live.has_tried))
        .then(|| prepared.unwrap_or_else(|| live.age(turn.now)));
    let mut request = request::request(number, door, id, live, age);
    if !std::mem::replace(&mut live.has_tried, true) {
        request.first_try = Some(id.clone());
    }
    turn.act(Action::Send(request));
}

impl Outbox {
    /// A request has ended.
    pub(crate) fn ended(&mut self, number: RequestId, outcome: &Outcome) {
        if self.retry_answered(number, outcome) || self.wish_was_answered(number, outcome) {
            return;
        }
        let is_asked = |held: &mut Held| {
            let trying = held.free().map(|live| &live.trying);
            matches!(trying, Some(Trying::Asked { number: asked, .. }) if *asked == number)
        };
        let mut all = self.held.iter_mut();
        let id = all.find_map(|(id, held)| is_asked(held).then(|| id.clone()));
        if let Some(id) = id {
            self.answered(&id, outcome);
        }
    }

    /// The try of this message has ended like this.
    pub(crate) fn answered(&mut self, id: &MessageId, outcome: &Outcome) {
        let live = self.held.get_mut(id).and_then(Held::free);
        let left = live.and_then(|live| live.waiting()?.left.as_ref());
        let Some(door) = left.map(|left| left.door.clone()) else {
            return;
        };
        let verdict = answer::read(outcome, &door);
        let (_, operation) = request::operation(&door);
        self.is_told(id, verdict, door, operation);
    }

    /// Whoever brings the files of this message says what has become of them.
    pub(crate) fn files_say(&mut self, id: &MessageId, to: &Address, says: FilesSay) {
        let Some(held) = self.held.get_mut(id) else {
            return;
        };
        let is_free = held.command.is_none();
        let Some(live) = held.with_files() else {
            return;
        };
        let asked = live.files.asked.as_ref();
        if asked.is_none_or(|wanted| wanted.to != *to) || live.waiting().is_none() {
            return;
        }
        live.files.asked = None;
        let says = match says {
            FilesSay::Ready(parts) if parts.len() == live.files.ids.len() => {
                live.files.are_ready(to.clone(), parts);
                return;
            }
            // Without all of its files it's another message than the one that the person has written.
            FilesSay::Ready(_) => FilesSay::Stopped {
                why: FileTrouble::NotOnThisDevice,
                code: None,
            },
            other => other,
        };
        if !is_free {
            // The person has just ended it. If that can't be stored, the files are asked for once more.
            return;
        }
        let door = Door::Chat(to.clone());
        match says {
            FilesSay::Ready(_) => {}
            FilesSay::Stopped { why, code } => {
                let (_, operation) = request::operation(&door);
                self.is_told(id, Verdict::Stop(files::stop(why, code)), door, operation);
            }
            FilesSay::Refused { operation, outcome } => {
                let verdict = answer::read(&outcome, &door);
                self.is_told(id, verdict, door, operation);
            }
        }
    }

    /// A computer has said this to a message, or to one of its files.
    fn is_told(&mut self, id: &MessageId, verdict: Verdict, door: Door, operation: &'static str) {
        let now = self.turn.now;
        let Some(held) = self.held.get_mut(id) else {
            return;
        };
        let Some(live) = held.free() else {
            return;
        };
        // What has run has left, so the record goes on saying so.
        let in_doubt = live.is_in_doubt() || verdict == Verdict::Ran;
        let line = live.line.clone();
        let is_still_there = self.world.door(&live.to).as_ref() == Some(&door);
        let (service, _) = request::operation(&door);
        live.trying = Trying::Rest;
        live.last = None;
        live.again_at = None;
        let Some(waiting) = live.waiting_mut() else {
            return;
        };

        let mut dirt = Dirt::None;
        if verdict != Verdict::Unknown && !in_doubt {
            // It surely hasn't left. But one unknown try can never be unsaid by a later one.
            if waiting.left.take().is_some() {
                dirt = Dirt::Now;
            }
        }
        // Whoever answers like this isn't moving any more.
        let says_no_move = matches!(
            verdict,
            Verdict::Taken { .. }
                | Verdict::TakenBack
                | Verdict::Refused(_)
                | Verdict::Files { .. }
                | Verdict::Stop(_)
                | Verdict::Ran
        );
        // A try that gets lost begins a wait of its own, and that one is longer than a move.
        let is_lost_now = verdict == Verdict::Unknown && !in_doubt;
        let forgets_move = says_no_move && in_doubt || is_lost_now;
        if forgets_move {
            waiting.moving = None;
        }
        if !matches!(verdict, Verdict::Refused(_))
            && let Some(refused) = &mut waiting.refused
        {
            refused.is_old = true;
            if refused.account_reset_at_ms.take().is_some() {
                dirt = Dirt::Now;
            }
        }

        if forgets_move {
            live.is_moving = false;
        }

        match verdict {
            Verdict::Taken { event } => {
                live.take(Taken::new(door, event, now));
                dirt = Dirt::Now;
            }
            // As when the list says it: whoever has deleted it on another device wanted that.
            Verdict::TakenBack => {
                held.lose_words(Dirt::Now, now);
                if !in_doubt {
                    self.move_is_over(&line);
                }
                return;
            }
            Verdict::Stop(stop) => {
                if stop.why == Why::Unknown
                    && let Some(code) = &stop.code
                {
                    self.turn.act(Action::UnknownCode {
                        id: id.clone(),
                        service,
                        operation,
                        code: code.clone(),
                    });
                }
                if in_doubt && !stop.is_final {
                    live.stops_because(Why::MayHaveArrived, stop.code, now);
                } else {
                    let is_kept_there = stop.is_final;
                    live.stops(stop, now);
                    if let Step::Stopped(stopped) = &mut live.step {
                        if is_kept_there {
                            stopped.left = Some(door.clone());
                        }
                        stopped.refused_by = Some(door);
                    }
                }
                dirt = Dirt::Now;
            }
            Verdict::Files { must, code } => {
                if must == FilesMust::ComeAnewByOurMistake {
                    self.turn.act(Action::OurMistake {
                        id: id.clone(),
                        service,
                        operation,
                        code: code.clone(),
                    });
                }
                dirt = dirt.max(Dirt::Lazy);
                if let Err(stop) = come_otherwise(live, must, &door, code, in_doubt) {
                    if in_doubt {
                        live.stops_because(Why::MayHaveArrived, stop.code, now);
                    } else {
                        live.stops(*stop, now);
                    }
                    dirt = Dirt::Now;
                }
            }
            Verdict::Refused(passing) => {
                let model = match &live.to {
                    To::Fonso { fonso, .. } => self.world.model_of(fonso),
                    To::Chat { .. } | To::Room { .. } => None,
                };
                refuse(live, passing, door, in_doubt, model, &self.turn);
                dirt = Dirt::Now;
            }
            Verdict::DidNotRun(last) => {
                live.pauses(&self.turn);
                live.last = Some(last);
            }
            Verdict::Unknown => {
                live.pauses(&self.turn);
                live.last = Some(Last::Lost);
            }
            Verdict::Ran => {
                live.stops_because(Why::MayHaveArrived, None, now);
                dirt = Dirt::Now;
            }
            // The Fonso has got another address while the request was under way, so this is no news.
            Verdict::Moving | Verdict::HeldElsewhere if !in_doubt && !is_still_there => {}
            Verdict::Moving => {
                // A chat that a Fonso has left for another harness says the same for good. So the app looks for the current
                // chat before each next try, and doesn't rely on having heard of it.
                if let To::Fonso { fonso, .. } = &live.to {
                    self.turn.act(Action::PlaceIsOld(fonso.clone()));
                }
                live.pauses(&self.turn);
                live.last = Some(Last::Moving);
                live.is_moving = true;
                let until = Ending::after(MOVE, now);
                if let Some(waiting) = live.waiting_mut() {
                    let door = Some(door);
                    waiting.moving.get_or_insert(Moving {
                        door,
                        until: Some(until),
                    });
                }
            }
            Verdict::HeldElsewhere if in_doubt => {
                // That says nothing about the first try, and nobody else can say anything about it.
                live.stops_because(Why::MayHaveArrived, None, now);
                dirt = Dirt::Now;
            }
            Verdict::HeldElsewhere => match (&live.to, door) {
                (To::Fonso { fonso, .. }, Door::Chat(address)) => {
                    let fonso = fonso.clone();
                    self.turn.act(Action::PlaceIsOld(fonso.clone()));
                    self.world.fonsos.entry(fonso).or_default().refused = Some(address);
                }
                // This address never changes, so there's nothing to wait for.
                _ => live.stops(
                    Stop {
                        why: Why::Moved,
                        code: None,
                        causes: None,
                        account_reset_at_ms: None,
                        again: Again::No,
                        is_final: false,
                    },
                    now,
                ),
            },
        }
        held.has_to_write(dirt);
        if says_no_move && !in_doubt {
            self.move_is_over(&line);
        }
    }

    /// The computer has answered a message of this line as if nothing moved.
    fn move_is_over(&mut self, line: &Line) {
        for held in self.held.values_mut() {
            let Some(live) = held.free().filter(|live| live.line == *line) else {
                continue;
            };
            if live.is_in_doubt() {
                continue;
            }
            let waiting = live.waiting_mut();
            if waiting.is_some_and(|waiting| waiting.moving.take().is_some()) {
                held.has_to_write(Dirt::Lazy);
            }
        }
    }
}

/// Notes how the files have to come the next time, or says why there is none.
fn come_otherwise(
    live: &mut Live,
    must: FilesMust,
    door: &Door,
    code: String,
    in_doubt: bool,
) -> Result<(), Box<Stop>> {
    let files = &mut live.files;
    let chat = match door {
        // Without a file for the model there is nothing that could come in another way.
        Door::Chat(chat) if files.has_given_attachments() => chat,
        _ => return Err(no_way(code)),
    };
    match must {
        FilesMust::ComeAnew | FilesMust::ComeAnewByOurMistake => {
            files.given_is_spent();
            files.lost = files.lost.saturating_add(1);
            if files.lost > FILES_ANEW {
                return Err(Box::new(files::stop(FileTrouble::Lost, Some(code))));
            }
        }
        // With their paths in the text it's another message, and the first one may have arrived.
        FilesMust::GoIntoTheProject if in_doubt => return Err(no_way(code)),
        FilesMust::GoIntoTheProject => {
            files.into_project = Some(chat.clone());
            files.needs_new_id = true;
            files.given.clear();
            files.ready = None;
        }
    }
    Ok(())
}

fn no_way(code: String) -> Box<Stop> {
    Box::new(Stop {
        why: Why::Files,
        code: Some(code),
        causes: None,
        account_reset_at_ms: None,
        again: Again::No,
        is_final: false,
    })
}

fn refuse(
    live: &mut Live,
    passing: Passing,
    door: Door,
    in_doubt: bool,
    model: Option<&str>,
    turn: &Turn,
) {
    let now = turn.now;
    let Some(waiting) = live.waiting_mut() else {
        return;
    };
    let mut refused = match waiting.refused.take() {
        Some(mut refused) if refused.door == door => {
            refused.again(passing, now);
            refused
        }
        _ => Refused::first(passing, door, now),
    };
    refused.is_old = false;
    refused.model = (model.filter(|_| refused.by.is_about_an_account())).map(str::to_owned);
    // What has no end of its own is asked again long before the message's own time is over.
    let is_too_far = refused.ends.is_some() && refused.next.steady >= waiting.until.steady;
    let is_enough = refused.ends.is_some_and(|ends| ends.is_over(now));
    let stop = refused.stops(refused.is_named.then_some(refused.next.real));
    waiting.refused = Some(refused);
    // One that may have arrived goes on for as long as the computer recognizes it. "It wasn't sent" could be wrong.
    if !in_doubt && (is_too_far || is_enough) {
        live.stops(stop, now);
    }
}
