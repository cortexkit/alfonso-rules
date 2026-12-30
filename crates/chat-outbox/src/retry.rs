//! A guarded replacement keeps the refused row until a receipt for its own new id is on storage.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::answer;
use crate::events::{
    Action, Answer, Command, Millis, NotRun, Now, Outcome, Request, RequestId, Standing,
};
use crate::limits::{ANSWER, RETRY_HOLDS, RETRY_LEAVES};
use crate::lists::{Shows, Unsent};
use crate::machine::{Outbox, World};
use crate::message::{
    Again, BeginFrom, Begins, Dirt, Held, ListedRetry, Live, Stand, Step, Stopped, Taken, Trying,
};
use crate::names::{Address, Door, Line, MessageId, To};
use crate::request::{self, RETRY_UNSENT, RetryModel};
use crate::shown::{ForNow, Why};
use crate::turn::Ending;

const ACCOUNT_LIMIT: &str = "account_limit_exhausted";

/// Whether the storage already allows a request to leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Dispatch {
    /// The press is stored, but no request may leave yet.
    NotYet,
    /// Once this is durable, a request may have left. After a restart only its receipt can say otherwise.
    MayHaveLeft,
}

/// The refused message's own id is the key of its record. Together with `new_id` and `chat` it makes up the whole
/// request, so every repeat is made from what is stored here. A record without `dispatch`, or with other fields, isn't
/// from this protocol: it's reported as unreadable, and nothing is sent for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Retry {
    pub new_id: MessageId,
    pub chat: Address,
    /// The order of manual presses, independent of the refused messages' places and of the clocks.
    pub place: u64,
    /// The selection offered when the person pressed. The first request may leave only while it's still offered. It's
    /// never sent.
    model: RetryModel,
    pub original: Stopped,
    dispatch: Dispatch,
    /// Until then the first request can still leave. It doesn't count for one that may have left: the computer keeps the
    /// receipt without a limit.
    pub until: Ending,
    /// Another device sent the refused message, and only the chat has its words and files. This record reserves the two
    /// ids. It never becomes a message here: not on the page, not for "Edit", and not when the retry comes to nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub listed: bool,

    #[serde(skip)]
    pub first_write: bool,
    #[serde(skip)]
    pub ambiguous: bool,
    #[serde(skip)]
    pub presses: usize,
    /// The chat has shown since that the entry isn't there with this refusal any more. That forbids the first request, but
    /// says nothing about one that may have left.
    #[serde(skip)]
    pub is_outdated: bool,
    /// Nobody can look for the receipt at the moment, and from then on the later messages of the chat don't wait for it.
    #[serde(skip)]
    holds_until: Option<Millis>,
    /// That moment has come. The person sees that the message may have arrived, and can delete it.
    #[serde(skip)]
    pub lets_go: bool,
    #[serde(skip)]
    pub result: Option<Resolution>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resolution {
    Accepted,
    Lost,
    Unavailable,
    /// The computer doesn't have the whole original any more.
    Incomplete,
    /// It may have been accepted, and nobody can find out any more.
    Unknown,
}

impl Retry {
    fn new(
        new_id: MessageId,
        chat: Address,
        model: RetryModel,
        original: Stopped,
        place: u64,
        now: Now,
    ) -> Self {
        Self {
            new_id,
            chat,
            place,
            model,
            original,
            dispatch: Dispatch::NotYet,
            until: Ending::after(RETRY_LEAVES, now),
            listed: false,
            first_write: true,
            ambiguous: false,
            presses: 1,
            is_outdated: false,
            holds_until: None,
            lets_go: false,
            result: None,
        }
    }

    /// Whether the record lets a request leave, so that one may have left already.
    pub fn may_have_left(&self) -> bool {
        self.dispatch == Dispatch::MayHaveLeft
    }

    fn resolution(&self, outcome: &Outcome) -> Option<Resolution> {
        match outcome {
            Outcome::Answered(body) if accepted(body, &self.new_id) => Some(Resolution::Accepted),
            // A refusal applies to this request. It cannot rule out a
            // previous acceptance whose receipt never reached the app.
            _ if self.ambiguous => None,
            Outcome::Refused { code, .. }
                if matches!(code.as_str(), "retry_claimed" | "retry_stale") =>
            {
                Some(Resolution::Lost)
            }
            Outcome::Refused { code, .. } if code == "retry_incomplete" => {
                Some(Resolution::Incomplete)
            }
            Outcome::Refused { code, .. }
                if matches!(
                    code.as_str(),
                    "invalid_request"
                        | "invalid_client_message_id"
                        | "invalid_send_id"
                        | "operator_carrier_required"
                        | "carrier_op_not_permitted"
                        | "enqueue_not_authorized"
                        | "unsupported"
                        | "client_message_id_conflict"
                ) =>
            {
                Some(Resolution::Unavailable)
            }
            Outcome::DidNotRun(NotRun::NotOffered | NotRun::TooLarge) => {
                Some(Resolution::Unavailable)
            }
            _ => None,
        }
    }
}

fn accepted(body: &str, id: &MessageId) -> bool {
    let Ok(value) = serde_json::from_str::<Value>(body) else {
        return false;
    };
    let body = value.get("result").unwrap_or(&value);
    body.get("ok").and_then(Value::as_bool) == Some(true)
        && body.get("clientMessageId").and_then(Value::as_str) == Some(id.as_str())
        && match body.get("duplicate").and_then(Value::as_bool) {
            Some(true) => true,
            Some(false) => body.get("held").and_then(Value::as_bool) == Some(true),
            None => false,
        }
}

pub(crate) fn account_stop(stopped: &Stopped) -> bool {
    stopped.is_final
        && stopped.code.as_deref() == Some(ACCOUNT_LIMIT)
        && matches!(
            stopped.why,
            Why::Refused {
                by: ForNow::AccountLimit,
                ..
            }
        )
}

pub(crate) fn retryable_refusal(refusal: &Unsent, stop: &answer::Stop) -> bool {
    matches!(stop.again, answer::Again::NewId { .. })
        && service_answers::allows_listed_retry(
            refusal.reason.as_deref(),
            refusal.runner_code.as_deref(),
            refusal.cause.as_deref(),
        )
}

impl Live {
    pub(crate) fn retry(&self) -> Option<&Retry> {
        match &self.step {
            Step::Retrying(retry) => Some(retry),
            _ => None,
        }
    }

    /// Whether only the ids of another device's message are here, for its retry.
    pub(crate) fn is_listed_retry(&self) -> bool {
        self.retry().is_some_and(|retry| retry.listed)
    }
}

impl Retry {
    /// Whether this is still the refusal that the person wanted to answer with the retry, and one that allows it.
    fn is_for(&self, refusal: &Unsent) -> bool {
        let stop = answer::unsent(refusal);
        retryable_refusal(refusal, &stop)
            && self.original.why == stop.why
            && self.original.code == stop.code
    }
}

impl Held {
    /// The chat behind this door says how the message stands. Before the first request of a retry, anything but the same
    /// refusal ends it. Afterwards only the answer to the request counts.
    pub(crate) fn listed_retry_is_shown(&mut self, shows: &Shows, door: &Door) {
        if let Some((_, retry)) = self.listed_retry()
            && *door == Door::Chat(retry.chat.clone())
        {
            retry.is_outdated |= !matches!(shows, Shows::Refused(refusal) if retry.is_for(refusal));
        }
    }

    /// The retry of another device's message, also while its first record or its end is being stored.
    fn listed_retry(&mut self) -> Option<(&Line, &mut Retry)> {
        let live = match (&mut self.command, &mut self.stand) {
            (Some(open), _) => &mut open.undo,
            (None, Stand::Live(live)) => live,
            _ => return None,
        };
        match &mut live.step {
            Step::Retrying(retry) if retry.listed => Some((&live.line, retry)),
            _ => None,
        }
    }
}

impl World {
    fn offered_retry(&self, chat: &Address) -> Option<&RetryModel> {
        if self.standing(&chat.computer) != Standing::Here {
            return None;
        }
        self.retry_offers.get(chat)
    }

    /// What can be frozen for a new manual retry. The page asks to wake at the deadline; a press just compares it.
    pub(crate) fn retry_selection<'a>(
        &self,
        live: &Live,
        stopped: &'a Stopped,
        is_due: impl FnOnce(Millis) -> bool,
    ) -> Option<(&'a Address, &RetryModel)> {
        let Some(door @ Door::Chat(chat)) = &stopped.left else {
            return None;
        };
        let Again::NewId { not_before } = stopped.again else {
            return None;
        };
        if stopped.listed_retry != ListedRetry::Proved
            || stopped.retry_lost
            || self.door(&live.to).as_ref() != Some(door)
            || self.is_refused_by(&live.to, door)
            || (live.text.is_empty() && live.files.is_empty())
        {
            return None;
        }
        let model = self.offered_retry(chat)?;
        not_before
            .is_none_or(|at| is_due(at.steady))
            .then_some((chat, model))
    }

    fn allows_retry(&self, live: &Live, retry: &Retry) -> bool {
        let Some(model) = self.offered_retry(&retry.chat) else {
            return false;
        };
        let door = Door::Chat(retry.chat.clone());
        retry.ambiguous
            || (!retry.is_outdated
                && retry.original.listed_retry == ListedRetry::Proved
                && model == &retry.model
                && self.door(&live.to).as_ref() == Some(&door)
                && !self.is_refused_by(&live.to, &door))
    }
}

impl Outbox {
    /// Chat, original and replacement ids, including while the first or last write is pending.
    /// The watch can show the replacement before the receipt arrives. Draw only one row for the pair,
    /// without retiring the original or treating the watch as a receipt.
    pub fn retry_pairs(&self) -> impl Iterator<Item = (&Address, &MessageId, &MessageId)> {
        self.held.iter().filter_map(|(id, held)| {
            let retry = held.seen()?.retry()?;
            Some((&retry.chat, id, &retry.new_id))
        })
    }

    pub(crate) fn retry_offer(&mut self, chat: Address, model: Option<RetryModel>) {
        if let Some(model) = model.filter(|_| self.world.standing(&chat.computer) == Standing::Here)
        {
            self.world.retry_offers.insert(chat, model);
        } else {
            self.world.retry_offers.remove(&chat);
        }
    }

    /// Just before handing a queued retry request to the connection, pass the time now, not the time it was queued.
    /// The deadline can pass without an outbox event. A new connection or a stale watch can also revoke permission.
    /// If false, do not send it; report `DidNotRun(NotOffered)` via `Ended`.
    /// A possibly dispatched retry still needs a fresh positive offer on its original chat, but the model can differ:
    /// the computer looks for the receipt before it compares selections.
    pub fn may_dispatch_retry(&self, request: &Request, now: Now) -> bool {
        request.service == "occipital"
            && request.operation == RETRY_UNSENT
            && self.held.iter().any(|(id, held)| {
                let Some(live) = held.seen() else {
                    return false;
                };
                let Some(retry) = live.retry() else {
                    return false;
                };
                matches!(live.trying, Trying::Asked { number, until, .. }
                    if number == request.number && until > now.steady)
                    && request.door == Door::Chat(retry.chat.clone())
                    && request.computer == retry.chat.computer
                    && request::retry_unsent(&retry.chat, id, &retry.new_id) == request.params
                    && self.world.allows_retry(live, retry)
            })
    }

    pub(crate) fn retry_id_reserved(&self, id: &MessageId) -> bool {
        self.held.values().any(|held| {
            held.seen()
                .and_then(Live::retry)
                .is_some_and(|retry| retry.new_id == *id)
        })
    }

    pub(crate) fn id_in_use(&self, id: &MessageId) -> bool {
        self.held.contains_key(id) || self.unreadable.contains_key(id) || self.retry_id_reserved(id)
    }

    fn retry_heads(&self) -> BTreeMap<Address, (u64, MessageId)> {
        let mut heads = BTreeMap::new();
        for (id, held) in &self.held {
            let Some(live) = held.seen() else {
                continue;
            };
            let Some(retry) = live.retry() else {
                continue;
            };
            let at = (retry.place, id.clone());
            let head = heads
                .entry(retry.chat.clone())
                .or_insert_with(|| at.clone());
            if at < *head {
                *head = at;
            }
        }
        heads
    }

    pub(crate) fn retry_chats(&self) -> BTreeSet<Address> {
        self.held
            .values()
            .filter_map(|held| held.seen()?.retry())
            .filter(|retry| !retry.lets_go)
            .map(|retry| retry.chat.clone())
            .collect()
    }

    pub(crate) fn retry_blocks(&self, door: &Door) -> bool {
        matches!(door, Door::Chat(chat) if self.held.values().any(|held|
            held.seen().and_then(Live::retry).is_some_and(|retry| retry.chat == *chat && !retry.lets_go)))
    }

    /// Handles a remote refusal's press even without an offer, so it cannot fall back to ordinary enqueue.
    pub(crate) fn retry_own(&mut self, id: &MessageId, new_id: &MessageId) -> bool {
        if let Some(live) = self.held.get_mut(id).and_then(Held::free)
            && let Step::Retrying(retry) = &mut live.step
        {
            if retry.new_id == *new_id {
                retry.presses += 1;
            } else {
                self.reply(id, Command::SendAgain, Answer::NotNow);
            }
            return true;
        }
        let Some(held) = self.held.get(id) else {
            return false;
        };
        let Some(live) = held.seen() else {
            return false;
        };
        if live.retry().is_some() {
            // A response is being stored under the original id. Don't take an action on the old row meanwhile.
            self.reply(id, Command::SendAgain, Answer::NotNow);
            return true;
        }
        let Step::Stopped(stopped) = &live.step else {
            return false;
        };
        if !stopped.requires_guarded_retry() {
            return false;
        }
        let result = if held.begins.is_some()
            || held.writing.is_some()
            || held.dirt != Dirt::None
            || held.command.is_some()
        {
            Err(Answer::NotNow)
        } else {
            self.retry_for(live, stopped, new_id)
        };
        match result {
            Ok(retry) => {
                self.next_place = self.next_place.saturating_add(1);
                if let Some(held) = self.held.get_mut(id)
                    && let Some(live) = held.free()
                {
                    live.step = Step::Retrying(Box::new(retry));
                    held.has_to_write(Dirt::Now);
                }
            }
            Err(answer) => self.reply(id, Command::SendAgain, answer),
        }
        true
    }

    fn retry_for(
        &self,
        live: &Live,
        stopped: &Stopped,
        new_id: &MessageId,
    ) -> Result<Retry, Answer> {
        if !new_id.is_good() {
            return Err(Answer::BadId);
        }
        if self.id_in_use(new_id) {
            return Err(Answer::IdInUse);
        }
        let (chat, model) = self
            .world
            .retry_selection(live, stopped, |at| at <= self.turn.now.steady)
            .ok_or(Answer::NotNow)?;
        Ok(Retry::new(
            new_id.clone(),
            chat.clone(),
            model.clone(),
            stopped.clone(),
            self.next_place,
            self.turn.now,
        ))
    }

    /// See [`Event::RetryListed`](crate::Event::RetryListed).
    pub(crate) fn retry_listed(
        &mut self,
        to: To,
        chat: Address,
        id: &MessageId,
        new_id: MessageId,
        refusal: &Unsent,
    ) {
        if let Some(held) = self.held.get_mut(id) {
            let is_settled = held.command.is_none() && matches!(held.stand, Stand::Gone { .. });
            if let Some((line, retry)) = held.listed_retry()
                && *line == to.line()
                && retry.chat == chat
                && retry.new_id == new_id
                && retry.is_for(refusal)
            {
                // The same command once more. Both get the answer of the one attempt.
                retry.presses += 1;
                return;
            }
            let answer = if is_settled {
                Answer::Gone
            } else {
                Answer::NotNow
            };
            return self.reply(id, Command::SendAgain, answer);
        }
        match self.listed_retry_for(to, chat, id, new_id, refusal) {
            Ok(live) => {
                self.next_place = self.next_place.saturating_add(1);
                let mut held = Held::new(Stand::Live(Box::new(live)));
                // It doesn't come from the field here, so storing it must not end a draft.
                held.begins = Some(Begins {
                    from: BeginFrom::Outside,
                    times: 0,
                    take_ins: Vec::new(),
                });
                held.has_to_write(Dirt::Now);
                self.held.insert(id.clone(), held);
            }
            Err(answer) => self.reply(id, Command::SendAgain, answer),
        }
    }

    /// The two ids and the refusal, as they are kept until it's settled. The words and files stay in the chat.
    fn listed_retry_for(
        &self,
        to: To,
        chat: Address,
        id: &MessageId,
        new_id: MessageId,
        refusal: &Unsent,
    ) -> Result<Live, Answer> {
        if !id.is_good() || !new_id.is_good() {
            return Err(Answer::BadId);
        }
        if *id == new_id || self.id_in_use(id) || self.id_in_use(&new_id) {
            return Err(Answer::IdInUse);
        }
        let stop = answer::unsent(refusal);
        if !retryable_refusal(refusal, &stop) {
            return Err(Answer::NotNow);
        }
        let now = self.turn.now;
        let door = Door::Chat(chat.clone());
        if self.world.door(&to).as_ref() != Some(&door) || self.world.is_refused_by(&to, &door) {
            return Err(Answer::NotNow);
        }
        let model = self.world.offered_retry(&chat).ok_or(Answer::NotNow)?;
        let mut live = Live::new(to, "".into(), now.real, self.next_place);
        live.home = Some(chat.computer.clone());
        live.stops(stop, now);
        let Step::Stopped(mut original) = live.step else {
            return Err(Answer::NotNow);
        };
        if let Again::NewId {
            not_before: Some(at),
        } = original.again
            && !at.is_over(now)
        {
            return Err(Answer::NotNow);
        }
        original.left = Some(door);
        original.listed_retry = ListedRetry::Proved;
        let mut retry = Retry::new(new_id, chat, model.clone(), original, self.next_place, now);
        retry.listed = true;
        live.step = Step::Retrying(Box::new(retry));
        Ok(live)
    }

    /// Just before handing a queued request to the connection. iOS and Android can stop an app between the two, for days.
    /// Then its moment has passed: the computer may have forgotten the id, and a repeat would arrive twice.
    ///
    /// If false, don't send it. Report [`NotRun::NotOffered`] for [`RETRY_UNSENT`], and [`NotRun::NoConnection`] otherwise.
    pub fn may_dispatch(&self, request: &Request, now: Now) -> bool {
        if request.operation == RETRY_UNSENT {
            return self.may_dispatch_retry(request, now);
        }
        if request::operation(&request.door).1 != request.operation {
            // What is done with a message that the computer has is safe at any time.
            return true;
        }
        self.held.values().any(|held| {
            held.in_line().is_some_and(|live| {
                matches!(live.trying, Trying::Asked { number, until, .. }
                    if number == request.number && until > now.steady)
                    && (live.waiting().and_then(|waiting| waiting.left.as_ref()))
                        .is_some_and(|left| !left.until.is_over(now))
            })
        })
    }

    /// Ends what can't leave in time any more, and what nobody can find out any more because its computer isn't paired.
    /// A retry can only go on while its computer offers it, so without this it would stand there for good.
    fn end_retries(&mut self) {
        let (world, turn) = (&self.world, &mut self.turn);
        let mut over = Vec::new();
        for (id, held) in &mut self.held {
            if held.writing.is_some() || held.dirt != Dirt::None {
                continue;
            }
            let Some(live) = held.free().filter(|live| live.rests()) else {
                continue;
            };
            let Step::Retrying(retry) = &mut live.step else {
                continue;
            };
            if retry.result.is_none() {
                let is_over = world.standing(&retry.chat.computer) == Standing::NotPaired
                    || !retry.ambiguous && turn.has_come(retry.until.steady);
                if is_over {
                    retry.result = Some(if retry.ambiguous {
                        Resolution::Unknown
                    } else {
                        Resolution::Unavailable
                    });
                }
            }
            if let Some(Resolution::Unknown | Resolution::Unavailable) = retry.result {
                over.push(id.clone());
            }
        }
        if self.storage_at.is_none() {
            for id in over {
                self.finish_retry(&id);
            }
        }
    }

    pub(crate) fn progress_retries(&mut self) {
        self.end_retries();
        let heads = self.retry_heads();
        for (_, id) in heads.into_values() {
            let Some(held) = self.held.get_mut(&id) else {
                continue;
            };
            let durable = held.writing.is_none() && held.dirt == Dirt::None;
            let Some(live) = held.free() else {
                continue;
            };
            let Some(retry) = live.retry() else {
                continue;
            };
            if retry.result.is_some() {
                if held.writing.is_none() && self.storage_at.is_none() {
                    self.finish_retry(&id);
                }
                continue;
            }
            if !durable {
                continue;
            }
            if let Trying::Asked { until, .. } = live.trying {
                if !self.turn.is_overdue(until) {
                    continue;
                }
                live.trying = Trying::Rest;
                if let Step::Retrying(retry) = &mut live.step {
                    retry.ambiguous = true;
                }
                live.pauses(&self.turn);
            }
            let Some(retry) = live.retry() else {
                continue;
            };
            let offered = self.world.allows_retry(live, retry);
            let changed = self
                .world
                .offered_retry(&retry.chat)
                .is_some_and(|model| model != &retry.model);
            let Step::Retrying(retry) = &mut live.step else {
                continue;
            };
            if !offered && retry.ambiguous {
                let holds_until = self.turn.after(RETRY_HOLDS);
                let holds_until = *retry.holds_until.get_or_insert(holds_until);
                retry.lets_go = self.turn.has_come(holds_until);
            } else {
                retry.holds_until = None;
                retry.lets_go = false;
            }
            if !offered {
                if !retry.ambiguous
                    && (retry.presses != 0
                        || changed
                        || retry.is_outdated
                        || retry.original.listed_retry != ListedRetry::Proved)
                {
                    retry.result = Some(Resolution::Unavailable);
                    self.finish_retry(&id);
                }
                continue;
            }
            if retry.may_have_left() {
                if live.again_at.is_some_and(|at| !self.turn.has_come(at)) {
                    continue;
                }
                let number = self.turn.request_number();
                let until = self.turn.after(ANSWER);
                self.turn.has_come(until);
                live.trying = Trying::Asked {
                    number,
                    until,
                    is_first: !retry.ambiguous,
                };
                self.turn.act(Action::Send(Request {
                    number,
                    computer: retry.chat.computer.clone(),
                    door: Door::Chat(retry.chat.clone()),
                    service: "occipital",
                    operation: RETRY_UNSENT,
                    params: request::retry_unsent(&retry.chat, &id, &retry.new_id),
                    first_try: None,
                }));
            } else {
                retry.dispatch = Dispatch::MayHaveLeft;
                held.has_to_write(Dirt::Now);
            }
        }
    }

    pub(crate) fn retry_answered(&mut self, number: RequestId, outcome: &Outcome) -> bool {
        for held in self.held.values_mut() {
            let Some(live) = held.free() else {
                continue;
            };
            let Step::Retrying(retry) = &mut live.step else {
                continue;
            };
            if !matches!(live.trying, Trying::Asked { number: asked, .. } if asked == number) {
                continue;
            }
            live.trying = Trying::Rest;
            retry.result = retry.resolution(outcome);
            if retry.result.is_none() {
                retry.ambiguous |= !matches!(outcome, Outcome::DidNotRun(_));
                live.pauses(&self.turn);
            }
            return true;
        }
        false
    }

    fn finish_retry(&mut self, id: &MessageId) {
        let Some(live) = self.held.get(id).and_then(Held::seen) else {
            return;
        };
        let Some(retry) = live.retry() else {
            return;
        };
        let Some(result) = retry.result else {
            return;
        };
        if retry.listed {
            // There are no words here to give back or to move to the new id. When the refusal is settled in the chat, by this
            // retry or by somebody else, the old id is remembered, so that no late list or press uses it again. Otherwise
            // the entry in the chat is all there is.
            let stand = match result {
                Resolution::Accepted | Resolution::Lost | Resolution::Unknown => {
                    live.is_gone(self.turn.now)
                }
                Resolution::Unavailable | Resolution::Incomplete => Stand::Over,
            };
            return self.open(id, None, id.clone(), stand);
        }
        let new_id = retry.new_id.clone();
        let mut next = live.clone();
        if result == Resolution::Accepted {
            let gone = live.is_gone(self.turn.now);
            // The computer brings the original files along itself. The uploads of the refused try stay with that one, and
            // nothing was uploaded for the new id.
            next.files.given_is_spent();
            next.files.given.clear();
            next.files.into_project = None;
            next.files.needs_new_id = false;
            next.first_id.get_or_insert_with(|| id.clone());
            next.home = Some(retry.chat.computer.clone());
            next.has_tried = true;
            let mut taken = Taken::new(Door::Chat(retry.chat.clone()), None, self.turn.now);
            taken.is_in_line = true;
            next.take(taken);
            self.open(id, None, new_id.clone(), gone);
            self.begin(new_id, next, Some(id.clone()));
        } else {
            let mut original = retry.original.clone();
            original.retry_lost = result == Resolution::Lost;
            if result == Resolution::Unknown {
                // Its chat can still say what has become of it. Until then nobody may give its words out again.
                original = Stopped {
                    why: Why::MayHaveArrived,
                    code: None,
                    causes: None,
                    account_reset_at_ms: None,
                    again: Again::No,
                    since: self.turn.now.real,
                    is_final: false,
                    left: Some(Door::Chat(retry.chat.clone())),
                    refused_before_turn: false,
                    listed_retry: ListedRetry::Unproved,
                    ..original
                };
            }
            next.step = Step::Stopped(original);
            next.trying = Trying::Rest;
            self.open(id, None, id.clone(), Stand::Live(Box::new(next)));
        }
    }

    pub(crate) fn report_retry(&mut self, id: &MessageId, retry: &Retry) {
        let answer = match retry.result {
            Some(Resolution::Accepted) => Answer::Done(retry.new_id.clone()),
            Some(Resolution::Lost) => Answer::NotTakenBack,
            Some(Resolution::Incomplete) => Answer::RetryIncomplete,
            Some(Resolution::Unavailable | Resolution::Unknown) => Answer::NotNow,
            None => return,
        };
        for _ in 0..retry.presses {
            self.reply(id, Command::SendAgain, answer.clone());
        }
        if matches!(retry.result, Some(Resolution::Accepted | Resolution::Lost)) {
            self.turn.act(Action::ReadRetry {
                chat: retry.chat.clone(),
                previous_id: id.clone(),
                new_id: retry.new_id.clone(),
            });
        }
    }
}
