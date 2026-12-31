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
//! 5. **The line that says what the Fonso does keeps the last step.** A turn is
//!    mostly thinking, so "Thinking" stands only until its first call begins.
//!    From then on [`Now::newest_step`] is that call, also after it has ended,
//!    until the next one begins or the run is over. [`Now::running`] stays the
//!    call that really runs.

use std::collections::BTreeSet;
use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use model_change::{ModelChange, Turn};
use occipital_chat_list::{Entry, Held, Kind, Run, State, View};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::thing::{self, Outside, Setting};
use crate::activity::Activity;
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
    /// The call that runs, the lowest one in the list if there are more.
    runs: Option<Arc<Step>>,
}

/// The members of a call that its words are made from, by the names they have
/// in `running` and on the call's own entry alike.
const WORDED: [&str; 8] = [
    "callKey",
    "tool",
    "schemaPin",
    "startedAtMs",
    "input",
    "arguments",
    "start",
    "record",
];

/// A call, with everything that its words are made from.
#[derive(Clone, Debug, PartialEq)]
struct Step {
    /// Its own entry in the list.
    id: Option<String>,
    call: Running,
    /// Those of its members that are [`WORDED`], as they came.
    given: Map<String, Value>,
}

impl Step {
    fn read(id: Option<&str>, mut given: Map<String, Value>) -> Option<Self> {
        // The arguments are the input as text, for a call without one.
        if given.get("input").is_some_and(Value::is_object) {
            given.remove("arguments");
        }
        let value = Value::Object(given);
        let call = Running::with_pin(&value, "schemaPin")?;
        let Value::Object(given) = value else {
            return None;
        };
        Some(Self {
            id: id.map(str::to_owned),
            call,
            given,
        })
    }

    /// The call that the member `running` names. It says what the call's own
    /// entry says, so the view goes by the name it has there.
    fn of_running(value: &Value) -> Result<Self, String> {
        let content = value.as_object().ok_or("it is no object")?;
        let id = content.get("id").and_then(Value::as_str);
        Self::read(id, worded(content)).ok_or_else(|| "it has no key or no tool".to_owned())
    }

    /// The call that the member `lastCall` names: the last one of the open turn, told
    /// while none runs. It is read as `running` is, but comes without the input.
    /// None when the chat doesn't know its tool, because then it has no words.
    fn of_last(value: &Value) -> Result<Option<Self>, String> {
        let is_known = |value: &Value| value.get("tool").is_some_and(|tool| !tool.is_null());
        if value.is_object() && !is_known(value) {
            return Ok(None);
        }
        Self::of_running(value).map(Some)
    }

    /// The call of a row. One without a key goes by the row's name, because its
    /// words don't need the key.
    fn of_row(row: &Entry) -> Option<Self> {
        let mut given = worded(&row.content);
        let has_key = given.get("callKey").is_some_and(Value::is_string);
        if !has_key {
            given.insert("callKey".into(), row.id.clone().into());
        }
        Self::read(Some(&row.id), given)
    }

    /// The same call with what the chat says of it by now, such as its record.
    /// What it no longer says stays.
    fn with(&self, news: Map<String, Value>) -> Option<Self> {
        let mut given = self.given.clone();
        given.extend(news);
        Self::read(self.id.as_deref(), given)
    }

    fn is_same_call(&self, other: &Self) -> bool {
        self.call.call_key == other.call.call_key
    }

    /// What its provider knew when it started (`start`), or what it said in the
    /// end (`record`).
    fn object(&self, name: &str) -> Option<&Value> {
        self.given.get(name).filter(|value| value.is_object())
    }

    /// Its row in the list. None in the Simple view, which has none of most
    /// calls.
    fn row<'a>(&self, mut rows: impl Iterator<Item = &'a Entry>) -> Option<&'a Entry> {
        let is_it = |row: &&Entry| match &self.id {
            Some(id) => row.id == *id,
            None => {
                let key = row.content.get("callKey").and_then(Value::as_str);
                key == Some(&*self.call.call_key)
            }
        };
        rows.find(|row| row.kind == Kind::Call && is_it(row))
    }

    /// Whether the call's row in the list has ended. Without a row nothing
    /// contradicts that it runs.
    fn has_ended<'a>(&self, rows: impl Iterator<Item = &'a Entry>) -> bool {
        self.row(rows)
            .is_some_and(|row| !matches!(row.state, State::Writing | State::Running | State::Other))
    }
}

fn worded(content: &Map<String, Value>) -> Map<String, Value> {
    let members = WORDED.iter().filter_map(|name| {
        let value = content.get(*name).filter(|value| !value.is_null())?;
        Some(((*name).to_owned(), value.clone()))
    });
    members.collect()
}

/// The newest step of a run, kept beyond its end for the line at the chat's end.
#[derive(Clone, Debug)]
struct Last {
    /// The run it belongs to. None while the chat works and doesn't say yet
    /// which run it is in.
    run: Option<String>,
    step: Arc<Step>,
    /// The chat itself said that this is the last one (`lastCall`), and nothing
    /// of it was seen here before. Then the chat can also name a newer one.
    is_told: bool,
    /// The lowest call that had begun by then, if there was one. Only one below
    /// it is a newer step: of several calls at once, the one that was named last
    /// stays, wherever it stands among them.
    lowest: Option<Lowest>,
}

/// A call of the list, with its place at that time. A call that begins before the
/// person's message is stored gets another place together with it.
#[derive(Clone, Debug)]
struct Lowest {
    id: String,
    place: String,
}

impl Lowest {
    fn of(row: &Entry) -> Self {
        Self {
            id: row.id.clone(),
            place: row.place.clone(),
        }
    }

    fn is_above(&self, row: &Entry, held: &Held) -> bool {
        let now = held.entry(&self.id).map_or(&self.place, |it| &it.place);
        row.place > *now
    }
}

/// Up to where the list's calls were looked at. That is nothing of how the chat
/// stands, so it doesn't show where a [`Now`] is printed: two that took a chat in
/// different steps read the same.
#[derive(Clone, Default, PartialEq)]
struct Looked {
    /// The number of the last change that was seen ([`Held::changes`]).
    changes: u64,
    /// How many rows there were at the chat's end.
    rows: usize,
}

impl fmt::Debug for Looked {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Looked")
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
    /// The last call of the open turn, as the chat says it.
    told_last: Option<Arc<Step>>,
    /// The step that the line at the chat's end names when no call runs.
    last: Option<Last>,
    looked: Looked,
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
    /// whether anything is different, the line that names the newest step
    /// included. `runs` is what [`Held::runs`] gives, in
    /// either view. `received` is when the change came, in Unix milliseconds by
    /// the app's clock: `None` when it came from a kept copy or nothing did.
    pub fn take(&mut self, held: &Held, runs: &[Run<'_>], received: Option<i64>) -> bool {
        let nothing = Map::new();
        let content = held.chat().map_or(&nothing, |chat| &chat.content);
        let is_other = *content != self.content;
        let mut changed = false;
        if is_other {
            let facts = self.read(content);
            self.retry_received_at = countdown::received_at(
                self.facts.last_run.as_ref(),
                self.retry_received_at,
                facts.last_run.as_ref(),
                received,
            );
            changed = facts != self.facts;
            self.facts = facts;
            self.told_last = self.read_last(content);
            self.content = content.clone();
        }
        self.hears(received);
        // Looked at only where it can matter: all other notices of a long turn
        // cost nothing here.
        let is_over = self.last_run.as_ref().is_some_and(|run| !run.is_open());
        let rows_go_on = is_over
            && newest_turn(runs).any(|row| matches!(row.state, State::Writing | State::Running));
        let named = self.runs.as_ref();
        let call_ended = named.is_some_and(|step| step.has_ended(from_the_end(runs)));
        changed |= (rows_go_on, call_ended) != (self.rows_go_on, self.call_ended);
        (self.rows_go_on, self.call_ended) = (rows_go_on, call_ended);
        // A notice that carries only more words changes no call.
        if self.calls_changed(held, runs) || is_other {
            changed |= self.keep_step(held, runs);
        }
        changed
    }

    /// Whether a call came, went or looks different since this was asked last, or
    /// the list has other rows at its end.
    fn calls_changed(&mut self, held: &Held, runs: &[Run<'_>]) -> bool {
        let now = Looked {
            changes: held.changes(),
            rows: runs.last().map_or(0, |run| run.entries.len()),
        };
        if self.looked == now {
            return false;
        }
        let before = std::mem::replace(&mut self.looked, now);
        let is_call = |id: &&str| {
            let entry = held.entry(id);
            entry.is_none_or(|entry| entry.kind == Kind::Call)
        };
        let changed = held.changed_since(before.changes);
        self.looked.rows != before.rows || changed.is_none_or(|names| names.iter().any(is_call))
    }

    /// Keeps the newest step of the open run, and says whether the line at the
    /// chat's end can look different by that.
    fn keep_step(&mut self, held: &Held, runs: &[Run<'_>]) -> bool {
        let runs_now = self.facts.runs.clone();
        let told_last = self.told_last.clone();
        let open = self.open_run().map(str::to_owned);
        let was = self.last.take();
        let before = was.as_ref().map(|last| last.step.clone());
        // A new run and the end of a run forget it. But a chat can still name a
        // call of the run before, and that one mustn't pass for a step of the new
        // run. So it stays, with the run that it belongs to.
        let still_named = |step: &Step| {
            let mut named = runs_now.iter().chain(&told_last);
            named.any(|named| named.is_same_call(step))
        };
        let mut last = was.filter(|last| match (&last.run, &open) {
            (Some(run), Some(open)) if run == open => true,
            (None, Some(_)) => true,
            (None, None) => self.in_turn(),
            _ => still_named(&last.step),
        });
        if let Some(last) = &mut last
            && last.run.is_none()
        {
            last.run.clone_from(&open);
        }
        // The Simple view leaves out most calls, so the newest one that it has
        // needn't be the newest step.
        let has_rows = held.resume(View::Full).is_some();
        let run = open.as_deref().filter(|_| has_rows);
        let newest = run.and_then(|run| newest_call(runs, run));
        let lowest_now = newest.map(Lowest::of);
        self.last = if let Some(step) = runs_now.filter(|_| !self.call_ended) {
            let same = last.as_ref().filter(|last| step.is_same_call(&last.step));
            let run = same.map_or(open, |last| last.run.clone());
            let lowest = lowest_now.or(last.and_then(|last| last.lowest));
            Some(Last {
                run,
                step,
                is_told: false,
                lowest,
            })
        } else if let Some(step) = told_last.clone().filter(|step| {
            let other = last.as_ref();
            other.is_none_or(|last| last.is_told && !step.is_same_call(&last.step))
        }) {
            Some(Last {
                run: open,
                step,
                is_told: true,
                lowest: lowest_now,
            })
        } else {
            let lowest = last.as_ref().and_then(|last| last.lowest.as_ref());
            let is_newer = |row: &&Entry| lowest.is_none_or(|it| it.is_above(row, held));
            let begun = newest.filter(is_newer);
            let begun = begun.and_then(|row| Some((Step::of_row(row)?, Lowest::of(row))));
            match begun {
                Some((step, lowest)) => Some(Last {
                    run: open,
                    step: Arc::new(step),
                    is_told: false,
                    lowest: Some(lowest),
                }),
                None => last,
            }
        };
        if let Some(last) = &mut self.last
            && (self.call_ended || self.facts.runs.is_none())
        {
            last.hears(told_last.as_deref(), held, runs);
        }
        let after = self.last.as_ref().map(|last| &last.step);
        before.as_ref() != after && self.running().is_none() && self.works()
    }

    /// The chat told something at `received`, and nothing else is different than
    /// that there are more words of a text. [`Self::take`] does the same with it.
    pub(super) fn hears(&mut self, received: Option<i64>) {
        if received.is_some() && self.activity == Some(Activity::Idle) && !self.in_turn() {
            self.idle_observed_at = received;
        }
    }

    /// It is no fact of its own: it only stands in for what wasn't seen here.
    fn read_last(&mut self, content: &Map<String, Value>) -> Option<Arc<Step>> {
        let mut read = Members {
            content,
            unread: &mut self.unread,
        };
        read.by("lastCall", Step::of_last).flatten().map(Arc::new)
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
            runs: read.by("running", Step::of_running).map(Arc::new),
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

    fn open_run(&self) -> Option<&str> {
        let run = self.last_run.as_ref().filter(|run| run.is_open())?;
        Some(&run.run_id)
    }

    fn runs_now(&self) -> Option<&Arc<Step>> {
        self.runs.as_ref().filter(|_| !self.call_ended)
    }

    /// The call that runs now. `None` when none is known to, which doesn't mean
    /// that the chat is idle.
    ///
    /// The line at the chat's end isn't worded from it, but from
    /// [`Self::newest_step`].
    pub fn running(&self) -> Option<&Running> {
        self.runs_now().map(|step| &step.call)
    }

    fn step(&self) -> Option<&Step> {
        let last = || {
            let last = self.last.as_ref().filter(|_| self.works())?;
            (last.run.as_deref() == self.open_run()).then_some(&last.step)
        };
        self.runs_now().or_else(last).map(|step| &**step)
    }

    /// The call that the line at the chat's end names: the one that runs, or else
    /// the last one of this run, also while the Fonso thinks again or writes.
    /// `None` until the first call of a run begins, and for a run that is over or
    /// waits: the line then says "Thinking", or there is none.
    ///
    /// This is the call to hand to [`transcript::moving_words`]. Whether a call
    /// goes on, and since when, only [`Self::running`] says.
    pub fn newest_step(&self) -> Option<&Running> {
        self.step().map(|step| &step.call)
    }

    /// What the newest step ([`Self::newest_step`]) does, without an ellipsis at
    /// the end, and in the running form also once it has ended. None while there
    /// is none, and for a call that names nothing but its tool: the tool's view
    /// may say more, and else there are words for our own tools
    /// ([`transcript::moving_words`] with [`Self::call_facts`]). It needs no row,
    /// because the Simple view has none of most calls.
    pub fn doing(&self, setting: &Setting, outside: &dyn Outside) -> Option<String> {
        let step = self.step()?;
        let mut entry = Entry::new("running", Kind::Call);
        entry.state = State::Running;
        entry.content = step.given.clone();
        let words = thing::doing(&entry, setting, outside)?;
        Some(words.trim_end_matches('\u{2026}').trim_end().to_owned())
    }

    /// What words the newest step ([`transcript::moving_words`]): its records
    /// as the chat says them, and everything else from `beside`, which is what
    /// the app holds beside the chat.
    pub fn call_facts<'a>(&'a self, beside: &'a dyn CallFacts) -> impl CallFacts + 'a {
        Told { now: self, beside }
    }
}

impl Last {
    /// Takes what is said of the call by now. It has ended, and its record may name
    /// what it was about.
    fn hears(&mut self, told: Option<&Step>, held: &Held, runs: &[Run<'_>]) {
        let row = match &self.step.id {
            Some(id) => held.entry(id).filter(|row| row.kind == Kind::Call),
            None => self.step.row(from_the_end(runs)),
        };
        let told = told.filter(|told| told.is_same_call(&self.step));
        let told = told.map(|told| told.given.clone());
        let mut news = told.unwrap_or_default();
        news.extend(row.map(|row| worded(&row.content)).unwrap_or_default());
        if let Some(step) = self.step.with(news) {
            self.step = Arc::new(step);
        }
    }
}

struct Told<'a> {
    now: &'a Now,
    beside: &'a dyn CallFacts,
}

impl Told<'_> {
    fn object(&self, call_key: &str, name: &str) -> Option<&Value> {
        let named = self.now.runs.as_deref();
        let mut steps = self.now.step().into_iter().chain(named);
        steps
            .find(|step| step.call.call_key == call_key)?
            .object(name)
    }
}

impl CallFacts for Told<'_> {
    fn summary(&self, pin: &str) -> Option<&Value> {
        self.beside.summary(pin)
    }

    fn record(&self, call_key: &str) -> Option<&Value> {
        let own = self.object(call_key, "record");
        own.or_else(|| self.beside.record(call_key))
    }

    fn start(&self, call_key: &str) -> Option<&Value> {
        let own = self.object(call_key, "start");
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

/// The newest call of `run` that has begun, among the rows right above the chat's
/// end. A row needn't name its turn. Then the turn begins below what the Fonso was
/// given last.
fn newest_call<'a>(runs: &[Run<'a>], run: &str) -> Option<&'a Entry> {
    let waits = |row: &&Entry| {
        matches!(
            row.state,
            State::Waiting | State::Unknown | State::Refused | State::Withdrawn
        )
    };
    let is_given = |row: &Entry| {
        matches!(
            row.kind,
            Kind::Person | Kind::HandOff | Kind::VoiceCall | Kind::AskAnswer | Kind::Arrival
        )
    };
    let has_begun = |row: &&Entry| {
        row.kind == Kind::Call && !matches!(row.state, State::Writing | State::Other)
    };
    from_the_end(runs)
        .filter(|row| !waits(row))
        .take_while(|row| match &row.turn {
            Some(turn) => turn == run,
            None => !is_given(row),
        })
        .find(has_begun)
}

#[cfg(test)]
#[path = "../../tests/unit/list/now/tests.rs"]
mod tests;
