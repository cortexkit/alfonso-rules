//! How a chat stands: whether its Fonso works, what its last run came to, what
//! it waits for, and what this app may do in it.
//!
//! The chat's list has one entry about that, of the kind `chat`
//! ([`Held::chat`]). [`Now`] is that entry, read, with each fact under the name,
//! of the type and with the meaning it has in [`crate::transcript`]. From it
//! come the line at the chat's end with its countdown, Stop, "Send now", the
//! sentence of a chat whose history is still coming in, and what a file may
//! weigh.
//!
//! # The rules
//!
//! 1. **Each member is read by itself.** One that this version can't read hides
//!    none of the others. It counts as not sent, and is logged once.
//! 2. **What isn't sent is not said, and never "no".** Such a fact is `None`.
//!    Of the two that are only ever said when they are so, [`Facts::intake`] and
//!    [`Facts::host_unknown`], `false` means that nobody says it.
//! 3. **The line at the chat's end never contradicts the rows above it.** The
//!    entry comes in the same notice as the rows, so [`Now::take`] takes both
//!    from one [`Held`]. Should they disagree anyway, the rows count, because
//!    they are what the person sees happen: a call whose row has ended isn't
//!    named as running ([`Now::running`]), and a run doesn't read as over while
//!    a row of the newest turn goes on ([`Now::ending_run`]).
//! 4. **The waits are counted by the app's clock,** from when it first heard of
//!    them, because it need not agree with the clock of the chat's computer.
//!    The same wait told again doesn't begin anew.

use std::collections::BTreeSet;
use std::ops::Deref;

use model_change::{ModelChange, Turn};
use occipital_chat_list::{Entry, Held, Kind, Run, State};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::thing::{Outside, Setting, thing};
use crate::activity::Activity;
use crate::rows::items::Entry as RowEntry;
use crate::rows::steps::Thing;
use crate::transcript::{
    self, AttachmentLimits, CallFacts, FallbackRound, LastRun, NextModel, OlderUnavailable,
    Running, Sender, countdown, fallback, turn,
};

/// What the entry says, member by member.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// Whether the session is in a turn. Ask [`Now::in_turn`], which knows of
    /// the last run, too.
    pub activity: Option<Activity>,
    /// What the last run came to, or what it waits for. For the line at the
    /// chat's end, ask [`Now::ending_run`].
    pub last_run: Option<LastRun>,
    /// What this app may do in the chat. `None` permits nothing.
    pub sender: Option<Sender>,
    /// The model the next message would use.
    pub model: Option<NextModel>,
    /// The running turn uses another model than [`Self::model`]: from when the
    /// new one counts, or why it couldn't take over.
    pub model_change: Option<ModelChange>,
    /// Another model that answers for now in place of the chat's own.
    pub fallback: Option<FallbackRound>,
    /// The types of file a message may carry. Empty when it may carry none.
    pub accepts: Option<Vec<String>>,
    /// How many files a message may carry, and what they may weigh.
    pub attachments: Option<AttachmentLimits>,
    /// The tool the Fonso talks to the person with: `say`.
    pub message_tool: Option<String>,
    /// The chat's history is still being taken in, so what the list holds isn't
    /// the chat's newest yet.
    pub intake: bool,
    /// The runner can't tell whether the program that runs the chat is still
    /// alive. The run stays active, and nothing new comes until it is found.
    pub host_unknown: bool,
    /// The chat has older messages that can't be read now. The list says so in a
    /// row of its own ([`super::making::OLDER_UNAVAILABLE`]), once nothing older
    /// is left to load.
    pub older_unavailable: Option<OlderUnavailable>,
    runs: Option<Runs>,
}

/// The call that runs, the lowest one in the list if there are more.
#[derive(Clone, Debug, PartialEq)]
struct Runs {
    /// Its own entry in the list.
    id: Option<String>,
    call: Running,
    /// What its provider knew when it started, and what it said in the end.
    /// Views word a call from these.
    start: Option<Value>,
    record: Option<Value>,
}

impl Runs {
    /// The one place where the member `running` is read. It says what the call's
    /// own entry says, so the view goes by the name it has there.
    fn of(value: &Value) -> Result<Self, String> {
        let call = Running::with_pin(value, "schemaPin").ok_or("it has no key or no tool")?;
        let object = |name: &str| value.get(name).filter(|value| value.is_object()).cloned();
        Ok(Self {
            id: value.get("id").and_then(Value::as_str).map(str::to_owned),
            call,
            start: object("start"),
            record: object("record"),
        })
    }

    /// Whether the call's row in the list has ended. Without a row, such as in
    /// the Simple view, nothing contradicts it.
    fn has_ended<'a>(&self, mut rows: impl Iterator<Item = &'a Entry>) -> bool {
        let is_it = |row: &&Entry| match &self.id {
            Some(id) => row.id == *id,
            None => {
                let key = row.content.get("callKey").and_then(Value::as_str);
                key == Some(&*self.call.call_key)
            }
        };
        rows.find(|row| row.kind == Kind::Call && is_it(row))
            .is_some_and(|row| !matches!(row.state, State::Writing | State::Running | State::Other))
    }
}

/// How the chat stands. It begins with nothing said.
///
/// The facts are read as its fields.
#[derive(Clone, Debug, Default)]
pub struct Now {
    facts: Facts,
    retry_received_at: Option<i64>,
    idle_observed_at: Option<i64>,
    /// A row of the newest turn is being written, or is a call that runs.
    rows_go_on: bool,
    /// The row of the call that is said to run has ended.
    call_ended: bool,
    /// What the facts were read from, so that they are read only when it
    /// changed.
    content: Map<String, Value>,
    /// The members that couldn't be read so far.
    unread: BTreeSet<&'static str>,
}

impl Deref for Now {
    type Target = Facts;

    fn deref(&self) -> &Facts {
        &self.facts
    }
}

impl Now {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes how the chat stands after something changed in `held`, and says
    /// whether anything is different. `runs` is what [`Held::runs`] gives, in
    /// either view. `received` is when the change came, in Unix milliseconds by
    /// the app's clock: `None` when it came from a kept copy or nothing did.
    pub fn take(&mut self, held: &Held, runs: &[Run<'_>], received: Option<i64>) -> bool {
        let nothing = Map::new();
        let content = held.chat().map_or(&nothing, |chat| &chat.content);
        let mut changed = false;
        if *content != self.content {
            let facts = self.read(content);
            self.retry_received_at = countdown::received_at(
                self.facts.last_run.as_ref(),
                self.retry_received_at,
                facts.last_run.as_ref(),
                received,
            );
            changed = facts != self.facts;
            self.facts = facts;
            self.content = content.clone();
        }
        self.hears(received);
        // Looked at only where it can matter: all other notices of a long turn
        // cost nothing here.
        let is_over = self.last_run.as_ref().is_some_and(|run| !run.is_open());
        let rows_go_on = is_over
            && newest_turn(runs).any(|row| matches!(row.state, State::Writing | State::Running));
        let named = self.runs.as_ref();
        let call_ended = named.is_some_and(|call| call.has_ended(from_the_end(runs)));
        changed |= (rows_go_on, call_ended) != (self.rows_go_on, self.call_ended);
        (self.rows_go_on, self.call_ended) = (rows_go_on, call_ended);
        changed
    }

    /// The chat told something at `received`, and nothing else is different than
    /// that there are more words of a text. [`Self::take`] does the same with it.
    pub(super) fn hears(&mut self, received: Option<i64>) {
        if received.is_some() && self.activity == Some(Activity::Idle) && !self.in_turn() {
            self.idle_observed_at = received;
        }
    }

    fn read(&mut self, content: &Map<String, Value>) -> Facts {
        #[derive(Deserialize)]
        struct Active {
            state: Activity,
        }
        let mut read = Members {
            content,
            unread: &mut self.unread,
        };
        let active: Option<Active> = read.member("activity");
        let tier = read.member("serviceTier");
        Facts {
            activity: active.map(|active| active.state),
            last_run: read.member("lastRun"),
            sender: read.member("sender"),
            model: transcript::with_tier(read.member("model"), tier),
            model_change: read.by("modelChange", |value| {
                let bytes = value.to_string();
                ModelChange::read(bytes.as_bytes()).ok_or_else(|| "not a change".to_owned())
            }),
            fallback: read.by("fallback", |value| {
                fallback::read(value).map_err(str::to_owned)
            }),
            accepts: transcript::accepts(
                read.member("acceptsAttachments"),
                read.member("acceptedMimeTypes"),
                read.member("acceptedModalities"),
            ),
            attachments: read.member("attachments"),
            message_tool: read.member("messageTool"),
            // These two are sent only while they are so, whatever they say.
            intake: read.sent("historyIntake").is_some(),
            host_unknown: read.sent("host").is_some(),
            // Any form of it says at least that there are such messages.
            older_unavailable: OlderUnavailable::of_chat(content),
            runs: read.by("running", Runs::of),
        }
    }

    /// Whether the chat is in a turn: busy, or its last run is still going.
    pub fn in_turn(&self) -> bool {
        turn::in_turn(self.activity.as_ref(), self.last_run.as_ref())
    }

    /// Whether the Fonso works right now: the chat is in a turn, and its run
    /// doesn't wait for something, which the line at its end says then.
    pub fn works(&self) -> bool {
        turn::works(self.activity.as_ref(), self.last_run.as_ref())
    }

    /// Whether a call that is shown running can still be running: the chat is in
    /// a turn and its run isn't paused.
    pub fn calls_run(&self) -> bool {
        turn::calls_run(self.activity.as_ref(), self.last_run.as_ref())
    }

    /// Whether the chat is in a turn that goes on or is paused.
    pub fn busy(&self) -> bool {
        turn::busy(self.activity.as_ref(), self.last_run.as_ref())
    }

    /// The running turn, for a person who picks another model: whether there is
    /// one, and whether it waits until its model's limit is over.
    pub fn turn_to_change(&self) -> Turn {
        if !self.busy() {
            return Turn::None;
        }
        // The chat can be busy before its new run is told. The last one's id
        // would then name a turn that is over.
        let run = self.last_run.as_ref().filter(|run| run.is_open());
        let run_id = run.map(|run| run.run_id.clone());
        let awaits = run.and_then(|run| run.awaits.as_ref());
        let is_limit = |reason: Option<&str>| reason == Some("account_limit");
        if is_limit(run.and_then(|run| run.reason.as_deref()))
            || is_limit(awaits.and_then(|awaits| awaits.reason.as_deref()))
        {
            return Turn::WaitingForLimit {
                run_id,
                // The picker would say when the model's limit resets. Neither
                // the next attempt to find an account nor the first reset in
                // the pool tells us that.
                resets_at_ms: None,
            };
        }
        Turn::Running { run_id }
    }

    /// Whether a message sent now can go into the running turn.
    pub fn steers(&self) -> bool {
        self.takes_steer() && self.busy()
    }

    /// Whether this app may send a message into a turn. It needs no running
    /// one, because Chat Views then starts one.
    pub fn takes_steer(&self) -> bool {
        self.sender.as_ref().is_some_and(Sender::steers)
    }

    /// The run that Stop would end, where this app may stop it. A run paused for
    /// an account's limit is none.
    pub fn stoppable(&self) -> Option<&str> {
        turn::stoppable(self.sender.as_ref()?, self.last_run.as_ref())
    }

    /// The newest run, and whether it still goes on or is paused.
    pub fn newest_run(&self) -> Option<(&str, bool)> {
        let run = self.last_run.as_ref()?;
        Some((&run.run_id, run.is_open()))
    }

    /// Taking a message back is independent of steering a turn. Chat Views
    /// may still hold a message when the runner reports that it is idle.
    pub fn can_take_back(&self, entry: &Entry) -> bool {
        entry.kind == Kind::Person
            && entry.state == State::Waiting
            && self.sender.as_ref().is_some_and(|sender| sender.take_back)
    }

    /// The names of the messages in `rows` that "Send now" may move into the
    /// running turn: those that wait with the runner, where this app may do it.
    /// A message that Chat Views still holds itself isn't there yet.
    pub fn promotable_ids<'a>(
        &self,
        rows: impl Iterator<Item = &'a Entry>,
    ) -> impl Iterator<Item = &'a str> {
        let may = self.takes_steer() && self.sender.as_ref().is_some_and(|sender| sender.promote);
        rows.filter(move |row| may && row.kind == Kind::Person && row.state == State::Waiting)
            .filter(|row| row.content.get("held").is_none_or(Value::is_null))
            .map(|row| &*row.id)
    }

    /// The run whose [`LastRun::ending`] stands at the chat's end. `None` also
    /// for a run that is over while rows above that line still go on.
    pub fn ending_run(&self) -> Option<&LastRun> {
        self.last_run
            .as_ref()
            .filter(|run| run.is_open() || !self.rows_go_on)
    }

    /// When the app first received the retry wait that is still on, by its own
    /// clock.
    pub fn retry_received_at(&self) -> Option<i64> {
        self.retry_received_at
    }

    /// When the app last heard that the chat is idle, by its own clock. A turn
    /// that runs now began later than that.
    pub fn idle_observed_at(&self) -> Option<i64> {
        self.idle_observed_at
    }

    /// Whether the Fonso is known to talk to the person with `say`.
    pub fn says(&self) -> bool {
        self.message_tool.as_deref() == Some("say")
    }

    /// The call that runs now. `None` when none is known to, which doesn't mean
    /// that the chat is idle.
    pub fn running(&self) -> Option<&Running> {
        let runs = self.runs.as_ref().filter(|_| !self.call_ended)?;
        Some(&runs.call)
    }

    /// What the running call does, in the words of its own row and without an
    /// ellipsis at the end. None while no call is known to run, and for a tool
    /// that its row can only name: the tool's view may say more
    /// ([`Self::call_facts`]). It needs no row, because the Simple view has none
    /// of a call.
    pub fn doing(&self, setting: &Setting, outside: &dyn Outside) -> Option<String> {
        self.running()?;
        let runs = self.content.get("running")?.as_object()?;
        let mut entry = Entry::new("running", Kind::Call);
        entry.state = State::Running;
        entry.content = runs.clone();
        let made = thing(&entry, None, setting, outside);
        let doing = made.things.iter().find_map(|thing| match thing {
            Thing::Entry(entry) => match &**entry {
                RowEntry::Call(call) => call.doing.as_ref(),
                _ => None,
            },
            Thing::Item(_) => None,
        });
        let doing = doing.filter(|doing| !doing.only_names)?;
        Some(
            doing
                .words
                .trim_end_matches('\u{2026}')
                .trim_end()
                .to_owned(),
        )
    }

    /// What words the running call ([`transcript::moving_words`]): its records
    /// as the chat says them, and everything else from `beside`, which is what
    /// the app holds beside the chat.
    pub fn call_facts<'a>(&'a self, beside: &'a dyn CallFacts) -> impl CallFacts + 'a {
        Told { now: self, beside }
    }
}

struct Told<'a> {
    now: &'a Now,
    beside: &'a dyn CallFacts,
}

impl Told<'_> {
    fn runs(&self, call_key: &str) -> Option<&Runs> {
        let runs = self.now.runs.as_ref();
        runs.filter(|runs| runs.call.call_key == call_key)
    }
}

impl CallFacts for Told<'_> {
    fn summary(&self, pin: &str) -> Option<&Value> {
        self.beside.summary(pin)
    }

    fn record(&self, call_key: &str) -> Option<&Value> {
        let own = self.runs(call_key).and_then(|runs| runs.record.as_ref());
        own.or_else(|| self.beside.record(call_key))
    }

    fn start(&self, call_key: &str) -> Option<&Value> {
        let own = self.runs(call_key).and_then(|runs| runs.start.as_ref());
        own.or_else(|| self.beside.start(call_key))
    }
}

/// The members of the entry, each read by itself.
struct Members<'a> {
    content: &'a Map<String, Value>,
    unread: &'a mut BTreeSet<&'static str>,
}

impl<'a> Members<'a> {
    fn sent(&self, name: &str) -> Option<&'a Value> {
        self.content.get(name).filter(|value| !value.is_null())
    }

    fn member<T: DeserializeOwned>(&mut self, name: &'static str) -> Option<T> {
        self.by(name, |value| {
            serde_json::from_value(value.clone()).map_err(|error| error.to_string())
        })
    }

    fn by<T>(
        &mut self,
        name: &'static str,
        read: impl FnOnce(&Value) -> Result<T, String>,
    ) -> Option<T> {
        match read(self.sent(name)?) {
            Ok(value) => Some(value),
            Err(why) => {
                if self.unread.insert(name) {
                    crate::log_line!("chat list: how a chat stands: `{name}` can't be read: {why}");
                }
                None
            }
        }
    }
}

/// The rows right above the chat's end, from the last one up. None when `runs`
/// don't reach the chat's end.
fn from_the_end<'r, 'a>(runs: &'r [Run<'a>]) -> impl Iterator<Item = &'a Entry> + use<'r, 'a> {
    let end = runs.last().filter(|run| run.stretch.before.is_none());
    let rows: &'r [&'a Entry] = end.map_or(&[], |run| &run.entries);
    rows.iter().rev().copied()
}

/// Those of them that belong to the newest turn.
fn newest_turn<'r, 'a>(runs: &'r [Run<'a>]) -> impl Iterator<Item = &'a Entry> + use<'r, 'a> {
    let newest = from_the_end(runs).find_map(|row| row.turn.as_deref());
    from_the_end(runs).take_while(move |row| row.turn.is_none() || row.turn.as_deref() == newest)
}

#[cfg(test)]
#[path = "../../tests/unit/list/now/tests.rs"]
mod tests;
