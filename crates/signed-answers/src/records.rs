//! Signed records on their way to a computer: what the person has confirmed or allowed again in the list of their permissions.
//!
//! They count on all computers, and one of them passes them on to the others. So all that has to happen here is that this one
//! gets them. The person has signed once, and **the same bytes go until the computer has said something about them,** also after a
//! start of the app. A computer that has them already gives the same answer once more, so twice does no harm.
//!
//! **Nothing here makes a record anew, and nobody else may do it in the place of a repeat.** Meanwhile somebody can have revoked
//! the permission that is being confirmed. The computers then drop a confirmation that was given before the revoke, and they know that
//! by its date. The old bytes keep theirs. A new record would have a later one, and the permission would be back although nobody has
//! pressed for it. So a new record always needs a new press.
//!
//! Before the first byte leaves, the line is on the storage. It goes when it's known what the computer has made of the records, or
//! when no computer would take them in any more.
//!
//! **"Taken" doesn't mean that they count.** That is said by the lists of the computers alone.

use std::fmt;

use crate::CINGULATE;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::limits::{FIRST_PAUSE, LONGEST_REST, REPORT, STORING, VAULT_SEND, growing};
use crate::reading::{body, object};
use crate::turn::Turn;
use crate::{
    Action, Answer, Call, ChangeId, ComputerId, Key, Line, Millis, Outcome, StorageTrouble,
};

const OPERATION: &str = "fleet.record_publish";

/// Signed records for a computer.
#[derive(Clone, PartialEq, Eq)]
pub struct Records {
    /// The computer that gets them.
    pub computer: ComputerId,
    /// The ids of the records, in their order. A computer never gets the same ones twice at the same time.
    pub ids: Vec<String>,
    /// The parameters of the call with the records and their signature, as a finished text.
    pub params: String,
    /// What their page has to know of them after a start, in its own form. It isn't sent.
    pub about: String,
    /// The last moment at which they are of use, in Unix milliseconds.
    pub until: Millis,
}

/// Without the texts, which hold a signature and private words.
impl fmt::Debug for Records {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            computer,
            ids,
            until,
            ..
        } = self;
        write!(f, "Records({ids:?} for {computer:?}, until {until})")
    }
}

/// The line of such records in the store.
#[derive(Clone, PartialEq, Eq)]
pub struct RecordsLine {
    /// The computer that gets them.
    pub computer: ComputerId,
    /// It names the line. A computer has only one with this key.
    pub key: String,
    /// Everything else, as JSON. It holds a signature, so it has to be sealed. When the store can't open the seal of a line any
    /// more, this is empty.
    pub content: String,
}

/// Without the content, which holds a signature.
impl fmt::Debug for RecordsLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (computer, bytes) = (self.computer, self.content.len());
        write!(f, "RecordsLine({computer:?}, {bytes} bytes)")
    }
}

/// How far signed records are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordsState {
    /// They go to the computer as soon as it's there.
    UnderWay,
    /// A send may have arrived. The same bytes go again to find out.
    Unsure,
    /// The computer has them and passes them on.
    Taken,
    /// It has refused them with this code, and none of them counts.
    Refused(String),
    /// Surely nothing has reached the computer, and nothing will.
    NotSent,
    /// Nobody knows whether they have arrived, and they don't go again.
    MaybeSent,
}

/// What stands in the line.
#[derive(Serialize, Deserialize)]
struct Kept {
    ids: Vec<String>,
    params: String,
    about: String,
    until: Millis,
    /// When it was written, in Unix milliseconds.
    since: Millis,
}

/// Every signed record on its way to one computer.
#[derive(Debug, Default)]
pub(crate) struct Publishing {
    /// The oldest first.
    list: Vec<One>,
}

#[derive(Debug)]
struct One {
    records: Records,
    /// On the steady clock. Nothing is sent after it.
    until: Millis,
    stage: Stage,
    /// The end of one of the sends isn't known.
    doubt: bool,
    /// How often in a row it was sent for nothing.
    vain: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// Its line is being written. The storage has to say so before this moment.
    Storing(Millis),
    /// It waits for a session, and for this moment if there's one.
    Waits(Option<Millis>),
    /// It's out. After this moment it counts as lost, whatever is reported.
    Out(ChangeId, Millis),
    Over,
}

/// What an end of a send says about the records.
enum Heard {
    Taken,
    /// Surely nothing has happened, and it may work in a moment.
    NotNow,
    /// Nobody knows.
    Lost,
    /// It has answered, and nobody can read what. It would say the same once more.
    Unreadable,
    Refused(String),
}

/// Codes with which a computer says that it couldn't pass the call on, or that it can't write anything down at the moment.
const NOT_NOW: [&str; 7] = [
    "provider_unavailable",
    "module_warming",
    "module_reloading",
    "target_unavailable",
    "consent_unavailable",
    "elicitation_store_error",
    "cancelled",
];

/// The computer has passed the call on, and nobody has answered in time.
const NO_ANSWER: &str = "module_timeout";

/// The codes that are about the records themselves. If an earlier send had been taken, its answer would have come back instead.
const ABOUT_THE_RECORDS: [&str; 2] = [
    "elicitation_request_conflict",
    "elicitation_invalid_request",
];

impl Records {
    pub(crate) fn key(&self) -> String {
        self.ids.join(" ")
    }

    fn says(&self, state: RecordsState, turn: &mut Turn) {
        turn.act(Action::Records {
            computer: self.computer,
            key: self.key(),
            about: self.about.clone(),
            state,
        });
    }
}

impl Heard {
    fn of(records: &Records, outcome: &Outcome) -> Self {
        #[derive(Deserialize)]
        struct Failed {
            error: Failure,
        }
        #[derive(Deserialize)]
        struct Failure {
            code: String,
        }
        let code = match outcome {
            Outcome::DidNotRun { .. } => return Self::NotNow,
            Outcome::Unknown | Outcome::LeftOut => return Self::Lost,
            Outcome::Ran(Answer::Refused { code, .. }) => code.clone(),
            Outcome::Ran(Answer::Body(bytes)) => {
                let raw = body(bytes);
                let failed = raw.and_then(object::<Failed>).map(|it| it.error.code);
                match failed.or_else(|| raw.and_then(Answer::refusal_in_the_body)) {
                    Some(code) => code,
                    None if raw.is_some_and(|raw| names_all(raw, &records.ids)) => {
                        return Self::Taken;
                    }
                    None => return Self::Unreadable,
                }
            }
        };
        match code.as_str() {
            NO_ANSWER => Self::Lost,
            passing if NOT_NOW.contains(&passing) => Self::NotNow,
            _ => Self::Refused(code),
        }
    }
}

/// Whether the computer says of each record that it has it, and of no other one.
fn names_all(raw: &RawValue, ids: &[String]) -> bool {
    #[derive(Deserialize)]
    struct Said {
        records: Vec<Record>,
    }
    #[derive(Deserialize)]
    struct Record {
        id: String,
    }
    object::<Said>(raw).is_some_and(|said| said.records.iter().map(|one| &one.id).eq(ids))
}

impl Publishing {
    pub fn owns(&self, change: ChangeId) -> bool {
        self.list
            .iter()
            .any(|one| matches!(one.stage, Stage::Out(id, _) if id == change))
    }

    /// Takes what the person has signed. It goes out when its line is on the storage.
    pub fn begin(&mut self, records: Records, turn: &mut Turn) {
        let key = records.key();
        if let Some(there) = self.list.iter().find(|one| one.records.key() == key) {
            // The same ones are on their way, and their end is the end of these.
            let state = match there.doubt {
                true => RecordsState::Unsure,
                false => RecordsState::UnderWay,
            };
            return records.says(state, turn);
        }
        let kept = Kept {
            ids: records.ids.clone(),
            params: records.params.clone(),
            about: records.about.clone(),
            until: records.until,
            since: turn.now.real,
        };
        turn.act(Action::Store(
            Key::Records(records.computer, key.clone()),
            Line::Records(RecordsLine {
                computer: records.computer,
                key,
                // It has only texts and numbers, so it can always be written.
                content: serde_json::to_string(&kept).unwrap_or_default(),
            }),
        ));
        self.list.push(One {
            until: turn.after(records.until.saturating_sub(turn.now.real)),
            records,
            stage: Stage::Storing(turn.after(STORING)),
            doubt: false,
            vain: 0,
        });
    }

    /// Takes over a line from before the start. It may have gone out.
    pub fn found(&mut self, line: RecordsLine, turn: &mut Turn) {
        let Ok(kept) = serde_json::from_str::<Kept>(&line.content) else {
            // Without the bytes nobody can send them. The lists say what has become of them.
            return turn.act(Action::Delete(Key::Records(line.computer, line.key)));
        };
        // Somebody may have set the clock back meanwhile. So what is left is never more than there was at first.
        let now = turn.now.real.max(kept.since);
        let one = One {
            until: turn.after(kept.until.saturating_sub(now)),
            records: Records {
                computer: line.computer,
                ids: kept.ids,
                params: kept.params,
                about: kept.about,
                until: kept.until,
            },
            stage: Stage::Waits(None),
            doubt: true,
            vain: 0,
        };
        one.records.says(RecordsState::Unsure, turn);
        self.list.push(one);
    }

    fn being_stored(&mut self, key: &str) -> Option<&mut One> {
        let is_storing = |one: &&mut One| matches!(one.stage, Stage::Storing(_));
        let mut all = self.list.iter_mut().filter(is_storing);
        all.find(|one| one.records.key() == key)
    }

    pub fn stored(&mut self, key: &str, turn: &mut Turn) {
        if let Some(one) = self.being_stored(key) {
            one.stage = Stage::Waits(None);
            one.records.says(RecordsState::UnderWay, turn);
        }
    }

    pub fn not_stored(&mut self, key: &str, _: StorageTrouble, turn: &mut Turn) {
        if let Some(one) = self.being_stored(key) {
            one.stage = Stage::Over;
            one.records.says(RecordsState::NotSent, turn);
        }
    }

    pub fn session_up(&mut self) {
        for one in &mut self.list {
            if let Stage::Waits(pause) = &mut one.stage {
                *pause = None;
                one.vain = 0;
            }
        }
    }

    pub fn unpaired(&mut self, turn: &mut Turn) {
        for mut one in std::mem::take(&mut self.list) {
            one.doubt |= matches!(one.stage, Stage::Out(..));
            one.gives_up(turn);
        }
    }

    /// A send has ended. Nothing happens if it wasn't one of these.
    pub fn ended(&mut self, change: ChangeId, outcome: &Outcome, turn: &mut Turn) -> bool {
        let is_it = |one: &&mut One| matches!(one.stage, Stage::Out(number, _) if number == change);
        if let Some(one) = self.list.iter_mut().find(is_it) {
            one.ended(outcome, turn);
            true
        } else {
            false
        }
    }

    /// Whether something of it still has to go.
    pub fn is_busy(&self) -> bool {
        !self.list.is_empty()
    }

    /// Does everything that can be done now. A second call at the same moment finds nothing.
    pub fn go_on(&mut self, is_here: bool, turn: &mut Turn) {
        for one in &mut self.list {
            if let Stage::Out(_, until) = one.stage
                && turn.is_overdue(until)
            {
                one.ended(&Outcome::Unknown, turn);
            }
            one.go_on(is_here, turn);
        }
        self.list.retain(|one| one.stage != Stage::Over);
    }
}

impl One {
    fn ended(&mut self, outcome: &Outcome, turn: &mut Turn) {
        match Heard::of(&self.records, outcome) {
            Heard::Taken => self.over(RecordsState::Taken, turn),
            Heard::NotNow => self.again(turn),
            Heard::Lost => {
                if !self.doubt {
                    self.doubt = true;
                    self.records.says(RecordsState::Unsure, turn);
                }
                self.again(turn);
            }
            Heard::Unreadable => self.over(RecordsState::MaybeSent, turn),
            Heard::Refused(code) if self.doubt && !ABOUT_THE_RECORDS.contains(&&*code) => {
                self.over(RecordsState::MaybeSent, turn);
            }
            Heard::Refused(code) => self.over(RecordsState::Refused(code), turn),
        }
    }

    /// The same bytes once more. Whether there's still a point in it is looked at before they go.
    fn again(&mut self, turn: &mut Turn) {
        self.vain += 1;
        let pause = growing(FIRST_PAUSE, LONGEST_REST, self.vain);
        self.stage = Stage::Waits(Some(turn.after(pause)));
    }

    fn over(&mut self, state: RecordsState, turn: &mut Turn) {
        // If the app ends before the line is gone, they go once more, and the computer says the same.
        turn.act(Action::Delete(Key::Records(
            self.records.computer,
            self.records.key(),
        )));
        self.records.says(state, turn);
        self.stage = Stage::Over;
    }

    fn gives_up(&mut self, turn: &mut Turn) {
        let state = match self.doubt {
            true => RecordsState::MaybeSent,
            false => RecordsState::NotSent,
        };
        self.over(state, turn);
    }

    fn go_on(&mut self, is_here: bool, turn: &mut Turn) {
        match self.stage {
            Stage::Storing(until) if turn.is_overdue(until) => {
                // It may still be written, and it's deleted after that. If the app ends in between, the next start finds the line
                // and sends it.
                self.over(RecordsState::MaybeSent, turn);
            }
            Stage::Waits(pause) => {
                if turn.has_come(self.until) {
                    self.gives_up(turn);
                } else if is_here && pause.is_none_or(|at| turn.has_come(at)) {
                    self.send(turn);
                }
            }
            Stage::Storing(_) | Stage::Out(..) | Stage::Over => {}
        }
    }

    /// Gives it to the library, which sends it when there's a free place.
    fn send(&mut self, turn: &mut Turn) {
        let Some(change) = turn.change_number() else {
            return;
        };
        self.stage = Stage::Out(change, turn.after(VAULT_SEND + REPORT));
        turn.act(Action::Send {
            change,
            computer: self.records.computer,
            call: Call {
                service: CINGULATE,
                operation: OPERATION,
                params: self.records.params.clone(),
            },
            time: VAULT_SEND,
        });
    }
}
