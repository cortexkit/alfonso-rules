use std::collections::{BTreeMap, BTreeSet};

use chat_outbox::{
    Address, Message, MessageId, Millis, Others, Outcome, Shows, State, TakingBack, TookBack, Why,
};
use occipital_chat_list::{Kind, calls};
use serde_json::json;

use crate::{Call, CallNumber, Deletes, Heard, List, Renamed, read};

const MOST: usize = 100;
const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;
const READ: &str = "session.chat_read";
const TAKE_BACK: &str = "session.chat_take_back";

struct Tracked {
    id: MessageId,
    first_id: MessageId,
    went: bool,
    stopped: bool,
    taken_back: bool,
    taking_back: Option<TakingBack>,
}

impl From<&Message> for Tracked {
    fn from(message: &Message) -> Self {
        Self {
            id: message.id.clone(),
            first_id: message.first_id.clone(),
            went: message.went_to.is_some(),
            stopped: matches!(message.state, State::Stopped { .. }),
            taken_back: matches!(
                message.state,
                State::Stopped {
                    why: Why::TakenBack,
                    ..
                }
            ),
            taking_back: message.taking_back,
        }
    }
}

struct Said {
    shows: Shows,
    log: String,
    as_of: u64,
}

impl Said {
    fn counts(&self, end: Option<(&str, u64)>) -> bool {
        self.shows != Shows::Arrived
            || end.is_some_and(|(log, as_of)| log == self.log && as_of >= self.as_of)
    }
}

enum What {
    Read(Vec<MessageId>),
    Retry([MessageId; 2]),
    TakeBack(Vec<MessageId>),
}

/// The person's own messages for one open chat.
pub struct Own {
    chat: Address,
    messages: Vec<Tracked>,
    retry_pairs: BTreeMap<MessageId, MessageId>,
    shown_under: BTreeMap<MessageId, MessageId>,
    settled: BTreeSet<MessageId>,
    told: BTreeMap<MessageId, Shows>,
    retry_reads: BTreeSet<[MessageId; 2]>,
    retry_news: Vec<(MessageId, Shows)>,
    said: BTreeMap<MessageId, Said>,
    asked: BTreeSet<MessageId>,
    given_up: BTreeSet<MessageId>,
    stays: BTreeSet<MessageId>,
    taken_back: BTreeSet<MessageId>,
    let_go: BTreeSet<MessageId>,
    without_entry: BTreeSet<MessageId>,
    others: Others,
    told_gives_back: Option<bool>,
    next_number: u64,
    call: Option<(CallNumber, What)>,
    others_call: Option<CallNumber>,
    again_at: Option<Millis>,
    pause: Millis,
}

impl Own {
    /// Begin reconciling one chat.
    pub fn new(chat: Address) -> Self {
        Self {
            chat,
            messages: Vec::new(),
            retry_pairs: BTreeMap::new(),
            shown_under: BTreeMap::new(),
            settled: BTreeSet::new(),
            told: BTreeMap::new(),
            retry_reads: BTreeSet::new(),
            retry_news: Vec::new(),
            said: BTreeMap::new(),
            asked: BTreeSet::new(),
            given_up: BTreeSet::new(),
            stays: BTreeSet::new(),
            taken_back: BTreeSet::new(),
            let_go: BTreeSet::new(),
            without_entry: BTreeSet::new(),
            others: Others::default(),
            told_gives_back: None,
            next_number: 0,
            call: None,
            others_call: None,
            again_at: None,
            pause: SECOND,
        }
    }

    /// The outbox now has these messages for the chat, in order, and sends nothing more under
    /// the settled ids. Returns the ids of rows that go on under a different message id.
    pub fn outbox_has<L: List>(
        &mut self,
        messages: &[Message],
        settled: &[MessageId],
        list: Option<&L>,
    ) -> Vec<Renamed> {
        let current: BTreeSet<_> = messages.iter().map(|message| &message.id).collect();
        let mut by_first = BTreeMap::new();
        for message in messages {
            by_first.entry(&message.first_id).or_insert(&message.id);
        }
        let mut renamed = Vec::new();
        for old in self
            .messages
            .iter()
            .filter(|old| !current.contains(&old.id))
        {
            let new = by_first.get(&old.first_id);
            if let Some(&to) = new {
                renamed.push(Renamed {
                    from: old.id.clone(),
                    to: to.clone(),
                });
            }
            if old.taking_back == Some(TakingBack::Delete) || old.taken_back {
                self.let_go.insert(old.id.clone());
            }
            if old.taken_back {
                self.taken_back.insert(old.id.clone());
            }
        }
        self.messages = messages.iter().map(Tracked::from).collect();
        self.settled = settled.iter().cloned().collect();
        self.told
            .retain(|id, _| current.contains(id) || self.retry_pairs.contains_key(id));
        self.shown_under.retain(|id, _| current.contains(id));
        self.said.retain(|id, _| current.contains(id));
        self.asked.retain(|id| current.contains(id));
        self.without_entry.retain(|id| current.contains(id));
        if let Some(list) = list {
            self.find_without_entry(list);
            self.find_settled(list);
        }
        renamed
    }

    /// All pending replacements in this chat, keyed by original id. Neither id may be withdrawn.
    pub fn set_retry_pairs(&mut self, pairs: BTreeMap<MessageId, MessageId>) {
        self.told
            .retain(|id, _| self.retry_pairs.get(id) == pairs.get(id));
        self.shown_under
            .retain(|id, new| pairs.get(id) == Some(new));
        self.retry_pairs = pairs;
    }

    /// The watch already shows the replacement but the outbox still holds the original. Use this row
    /// instead of adding a second local bubble. Only a receipt can retire the original on storage.
    pub fn shown_under(&self, id: &MessageId) -> Option<&MessageId> {
        self.shown_under.get(id)
    }

    fn reserved(&self, id: &MessageId) -> bool {
        self.retry_pairs.contains_key(id) || self.retry_pairs.values().any(|new| new == id)
    }

    /// The list has changed, and it is what the computer itself said. Returns only news.
    pub fn list_shows<L: List>(&mut self, list: &L) -> Heard {
        let gives_back = list.gives_back();
        let mut heard = Heard::default();
        if self.told_gives_back != Some(gives_back) {
            self.told_gives_back = Some(gives_back);
            self.others.chat_says_anew();
            heard.gives_back = Some(gives_back);
        }

        self.find_without_entry(list);
        let end = list.end();
        for id in self.messages.iter().map(|message| &message.id).chain(
            self.retry_pairs
                .keys()
                .filter(|id| !self.messages.iter().any(|msg| msg.id == **id)),
        ) {
            let entry = list.shows(id);
            if entry.is_some() {
                // Once the list has had an entry, an older answer never takes its place.
                self.said.remove(id);
            }
            let shows = entry.or_else(|| {
                self.said
                    .get(id)
                    .filter(|said| said.counts(end))
                    .map(|said| said.shows.clone())
            });
            if let Some(shows) = shows
                && self.told.get(id) != Some(&shows)
            {
                self.told.insert(id.clone(), shows.clone());
                heard.news.push((id.clone(), shows));
            }
        }

        // A retry can already have replaced the old entry while the watch
        // still shows its refusal. Pass both facts on, not just tracked ids.
        heard.news.append(&mut self.retry_news);
        self.given_up.retain(|id| can_clean_up(list.shows(id)));
        self.find_settled(list);
        let shows: BTreeMap<_, _> = self
            .others
            .rows()
            .filter_map(|(id, _)| Some((id.clone(), list.shows(id)?)))
            .collect();
        self.given_up
            .extend(self.others.list_shows(|id| shows.get(id)));
        heard
    }

    /// The person deletes a message that isn't in this outbox.
    pub fn deletes_other<L: List>(&mut self, id: &MessageId, list: &L, now: Millis) {
        if self.reserved(id) || self.messages.iter().any(|message| message.id == *id) {
            return;
        }
        match list.shows(id) {
            Some(Shows::Refused(_) | Shows::Unknown) => {
                self.given_up.insert(id.clone());
                self.stays.remove(id);
                self.taken_back.remove(id);
            }
            Some(Shows::Waits { .. }) if list.gives_back() && !self.others.is_refused() => {
                self.others.takes_back(id.clone(), now);
            }
            _ => {}
        }
    }

    /// The chat's watch has opened anew. Its next news is sent to the outbox again.
    pub fn is_opened(&mut self) {
        self.told.clear();
        self.asked.clear();
        self.taken_back.clear();
        self.told_gives_back = None;
        self.reset_pause();
    }

    /// The connection to this chat's computer was lost or replaced. Ignore old calls' endings.
    pub fn is_new_session(&mut self) {
        self.retry_news.clear();
        if let Some((_, What::Read(ids))) = self.call.take() {
            self.unask(ids);
        }
        self.others_call = None;
        self.others.is_new_session();
        self.reset_pause();
    }

    /// The outbox still has words for this stopped or taken-back message but there is no entry
    /// to draw. A list that never draws a withdrawn id again needs a different row name for it.
    ///
    /// It stays so until an entry comes, also when the message goes again under the same id. While
    /// no list is known, nothing changes: that says nothing about its entries.
    ///
    /// A new `Own` has seen no list, so its `false` says nothing before the first one. When the
    /// same chat goes on at another computer, and the app still draws the old list, keep the names
    /// that the rows have until the new list is there.
    pub fn without_entry(&self, id: &MessageId) -> bool {
        self.without_entry.contains(id)
    }

    /// The ids of list rows that should not be drawn. Use `is_sure: false` for a kept copy.
    pub fn hidden<L: List>(&self, list: Option<&L>, is_sure: bool) -> BTreeSet<MessageId> {
        let mut hidden: BTreeSet<_> = self
            .given_up
            .iter()
            .filter(|id| list.is_none_or(|list| can_clean_up(list.shows(id))))
            .cloned()
            .collect();
        if let Some(list) = list {
            // A partial watch may briefly have both entries. This affects drawing only, never cleanup.
            for (old, new) in &self.retry_pairs {
                if matches!(
                    list.shows(new),
                    Some(Shows::Waits { .. } | Shows::Arrived | Shows::Refused(_) | Shows::Unknown)
                ) {
                    hidden.insert(old.clone());
                }
            }
            hidden.extend(
                self.let_go
                    .iter()
                    .filter(|id| matches!(list.shows(id), Some(Shows::Waits { .. })))
                    .cloned(),
            );
            if !is_sure {
                hidden.extend(
                    self.settled
                        .iter()
                        .filter(|id| list.shows(id).is_some_and(|shows| shows != Shows::Arrived))
                        .cloned(),
                );
            }
        }
        hidden
    }

    /// Whether "Delete" is offered on waiting messages of other devices, and what those
    /// messages say after a tap. Use `is_sure: false` for a kept copy or if disconnected.
    pub fn deletes<L: List>(&self, list: Option<&L>, is_sure: bool) -> Deletes {
        Deletes {
            is_offered: is_sure && !self.others.is_refused() && list.is_some_and(List::gives_back),
            wanted: self
                .others
                .rows()
                .map(|(id, stays)| (id.clone(), stays))
                .collect(),
        }
    }

    /// Ask about both ids when another device may have replaced or withdrawn the message.
    /// Their states come back in [`Heard::news`]. They are not a receipt:
    /// the old entry disappears both on withdrawal and on replacement.
    pub fn read_retry(&mut self, previous: MessageId, replacement: MessageId) {
        if previous != replacement {
            self.retry_reads.insert([previous, replacement]);
        }
    }

    /// The next calls, allowed only while the computer is there. A delete of a message waiting
    /// on another device can run alongside one read or one cleanup of refused messages.
    pub fn asks<L: List>(&mut self, list: &L, now: Millis) -> Vec<Call> {
        let mut calls = Vec::new();
        if self.others_call.is_none()
            && let Some(call) = self.others.asks(&self.chat)
        {
            let call = self.numbered(call.operation, call.params);
            self.others_call = Some(call.number);
            calls.push(call);
        }

        if self.call.is_some() || self.again_at.is_some_and(|at| now < at) {
            return calls;
        }
        let ids: Vec<_> = self
            .given_up
            .difference(&self.taken_back)
            .filter(|id| !self.reserved(id))
            .filter(|id| can_clean_up(list.shows(id)))
            .take(MOST)
            .cloned()
            .collect();
        let (operation, what) = if let Some(pair) = self.retry_reads.first() {
            (READ, What::Retry(pair.clone()))
        } else if !ids.is_empty() {
            (TAKE_BACK, What::TakeBack(ids))
        } else if list.end().is_some() {
            let ids: Vec<_> = self
                .messages
                .iter()
                .filter(|message| {
                    message.went
                        && !self.asked.contains(&message.id)
                        && list.shows(&message.id).is_none()
                })
                .take(MOST)
                .map(|message| message.id.clone())
                .collect();
            if ids.is_empty() {
                return calls;
            }
            self.asked.extend(ids.iter().cloned());
            (READ, What::Read(ids))
        } else {
            return calls;
        };

        let ids = match &what {
            What::Read(ids) | What::TakeBack(ids) => ids.as_slice(),
            What::Retry(pair) => pair.as_slice(),
        };
        let ids: Vec<_> = ids.iter().map(MessageId::as_str).collect();
        let params =
            json!({"harness": self.chat.harness, "session": self.chat.session, "ids": ids});
        let call = self.numbered(operation, params.to_string());
        self.call = Some((call.number, what));
        calls.push(call);
        calls
    }

    /// End a call, also on timeout as [`Outcome::Unknown`]. Endings of abandoned calls do nothing.
    pub fn has_ended(&mut self, number: CallNumber, outcome: &Outcome, now: Millis) {
        if self.others_call == Some(number) {
            self.others_call = None;
            self.let_go.extend(self.others.has_ended(outcome, now));
            return;
        }
        let Some((_, what)) = self.call.take_if(|(active, _)| *active == number) else {
            return;
        };
        match what {
            What::Retry(pair) => {
                if let Outcome::Answered(body) = outcome
                    && let Ok(answer) = calls::answer(body.as_bytes())
                {
                    let entries = answer.entries.iter().filter(|e| e.kind == Kind::Person);
                    let shows = entries.map(|e| (MessageId::new(&e.id), read(e.state, &e.content)));
                    let absent = answer
                        .never_seen
                        .into_iter()
                        .map(|id| (MessageId::new(id), Shows::NeverSeen));
                    let mut found = BTreeMap::new();
                    for (id, state) in shows.chain(absent) {
                        if !pair.contains(&id) || found.insert(id, state).is_some() {
                            self.retry_later(now);
                            return;
                        }
                    }
                    if found.len() == pair.len() {
                        self.retry_reads.remove(&pair);
                        for id in pair {
                            if let Some(state) = found.remove(&id) {
                                self.retry_news.push((id, state));
                            }
                        }
                        self.reset_pause();
                        return;
                    }
                }
                self.retry_later(now);
            }
            What::Read(ids) => {
                if let Outcome::Answered(body) = outcome
                    && let Ok(answer) = calls::answer(body.as_bytes())
                {
                    let say = |shows| Said {
                        shows,
                        log: answer.log.clone(),
                        as_of: answer.as_of,
                    };
                    for entry in answer.entries {
                        self.said.insert(
                            MessageId::new(entry.id),
                            say(read(entry.state, &entry.content)),
                        );
                    }
                    for id in answer.never_seen {
                        self.said.insert(MessageId::new(id), say(Shows::NeverSeen));
                    }
                    self.reset_pause();
                } else {
                    self.unask(ids);
                    self.retry_later(now);
                }
            }
            What::TakeBack(ids) => {
                let mut failed = false;
                for id in ids {
                    if matches!(outcome, Outcome::Refused { .. }) {
                        self.keep_entry(id);
                        failed = true;
                        continue;
                    }
                    match TookBack::read(outcome, &id) {
                        TookBack::Gone => {
                            self.let_go.insert(id.clone());
                            self.taken_back.insert(id);
                        }
                        TookBack::HasArrived => self.keep_entry(id),
                        TookBack::StillWaits | TookBack::CannotBe => {
                            self.keep_entry(id);
                            failed = true;
                        }
                        TookBack::DidNotRun | TookBack::Unknown => failed = true,
                    }
                }
                if failed {
                    self.retry_later(now);
                } else {
                    self.reset_pause();
                }
            }
        }
    }

    /// When a retry or the end of a delete wish next needs attention. The app times out calls.
    pub fn wake_at(&self) -> Option<Millis> {
        self.again_at.into_iter().chain(self.others.wake_at()).min()
    }

    /// Advances retry and delete timers. Says whether a row says something else now.
    pub fn tick(&mut self, now: Millis) -> bool {
        self.again_at.take_if(|at| *at <= now);
        self.others.tick(now)
    }

    fn numbered(&mut self, operation: &'static str, params: String) -> Call {
        let number = CallNumber(self.next_number);
        self.next_number += 1;
        Call {
            number,
            service: "occipital",
            operation,
            params,
        }
    }

    fn keep_entry(&mut self, id: MessageId) {
        self.given_up.remove(&id);
        self.stays.insert(id);
    }

    fn unask(&mut self, ids: Vec<MessageId>) {
        for id in ids {
            self.asked.remove(&id);
        }
    }

    fn reset_pause(&mut self) {
        self.again_at = None;
        self.pause = SECOND;
    }

    fn retry_later(&mut self, now: Millis) {
        self.again_at = Some(now.saturating_add(self.pause));
        self.pause = (self.pause * 2).min(MINUTE);
    }

    fn find_without_entry<L: List>(&mut self, list: &L) {
        for message in &self.messages {
            if let Some(new) = self.retry_pairs.get(&message.id)
                && matches!(
                    list.shows(new),
                    Some(Shows::Waits { .. } | Shows::Arrived | Shows::Refused(_) | Shows::Unknown)
                )
            {
                self.shown_under.insert(message.id.clone(), new.clone());
                self.without_entry.remove(&message.id);
                continue;
            }
            self.shown_under.remove(&message.id);
            let has_entry = !matches!(list.shows(&message.id), None | Some(Shows::TakenBack));
            if has_entry {
                self.without_entry.remove(&message.id);
            } else if message.stopped || message.taking_back.is_some() {
                self.without_entry.insert(message.id.clone());
            }
        }
    }

    fn find_settled<L: List>(&mut self, list: &L) {
        self.given_up.extend(
            self.settled
                .iter()
                .filter(|id| {
                    !self.stays.contains(*id)
                        && matches!(list.shows(id), Some(Shows::Refused(_) | Shows::Unknown))
                })
                .cloned(),
        );
    }
}

fn can_clean_up(shows: Option<Shows>) -> bool {
    matches!(
        shows,
        Some(Shows::Refused(_) | Shows::Unknown | Shows::Other)
    )
}
