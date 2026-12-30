//! Deleting the history of one computer: from the question to what became of it.

use std::sync::Arc;

use phone_approval::{CHECK_COUNTS_FOR, Checked};
use phone_merge::{ComputerKey, Millis};
use phone_permissions::{Came, ComputerName, Why};
use serde_json::Value;

use crate::{
    entry::Part,
    history::{AskId, CallId, History, Order, read},
    json::{Unexpected, answer},
    lane::Lane,
    limits::LOOKS,
    rows::{Choices, Deleting, Deletion, Question, QuestionId, What, Whose},
    words::is_code,
};

/// How a delete has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code. Beside it stands the reason in the `detail` of the refusal, if there's one that can be
    /// read, see [`Why::of_detail`]. The page only shows it.
    Refused(&'a str, Option<&'a Why>),
    /// The computer wasn't there in time, and surely nothing was sent.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// A delete that the person has said yes to.
#[derive(Clone, Debug)]
pub(crate) struct Tap {
    call: CallId,
    state: Deleting,
    /// Dismissing an unknown result hides the notice, not the unresolved deletion.
    dismissed: bool,
    /// When it was sent, by the computer's clock, or a little earlier. Whatever stands in its list from before that is proof that
    /// nothing was deleted.
    before: Millis,
    /// The reading that finds out what became of it, and how many more there may be.
    look: Option<(AskId, u32)>,
}

impl Tap {
    pub fn looks_as(&self, id: AskId) -> bool {
        self.look.is_some_and(|(look, _)| look == id)
    }

    fn is_open(&self) -> bool {
        matches!(
            self.state,
            Deleting::Verifying | Deleting::Sending | Deleting::Checking
        )
    }

    /// What is remembered of it when the page is closed. The person has read all other ends.
    pub fn after_the_page(mut self) -> Option<Self> {
        self.look = None;
        match self.state {
            Deleting::Sending => {}
            Deleting::Checking | Deleting::NotKnown => self.state = Deleting::NotKnown,
            _ => return None,
        }
        Some(self)
    }
}

/// What a list says about a delete whose answer was lost.
enum Seen {
    Deleted,
    StillThere,
    /// Everything in this part is newer than the tap. The answer stands further down.
    Further(Arc<str>),
    /// Nothing from before the tap is there, and no entry of a delete either: there may have been nothing before, it may have been
    /// deleted between two parts, or the entry is one that this version doesn't know. "Still there" would need a proof.
    Unclear,
}

fn look_at(part: &Part, before: Millis) -> Seen {
    let is_new = |at: Millis| at >= before;
    let mut entries = part.entries.iter();
    // Also one from another device: the history was deleted after the tap, and that was wanted.
    if entries.any(|entry| entry.what == What::HistoryDeleted && is_new(entry.at)) {
        return Seen::Deleted;
    }
    if part.entries.iter().any(|entry| !is_new(entry.at)) {
        return Seen::StillThere;
    }
    match &part.next {
        Some(next) => Seen::Further(next.clone()),
        None => Seen::Unclear,
    }
}

impl History {
    fn can_delete_on(lane: &Lane) -> bool {
        let is_free = lane.deletion.as_ref().is_none_or(|tap| !tap.is_open());
        lane.keeps_history()
            && lane.reading.is_read
            && lane.reading.trouble.is_none()
            && lane.ahead.is_some()
            && is_free
    }

    pub(crate) fn can_delete(&self) -> Vec<Arc<ComputerName>> {
        let lanes = self.lanes.iter().filter(|lane| Self::can_delete_on(lane));
        lanes.map(|lane| lane.name.clone()).collect()
    }

    pub(crate) fn deletions(&self) -> Vec<Deletion> {
        let one = |lane: &Lane| {
            let tap = lane.deletion.as_ref().filter(|tap| !tap.dismissed)?;
            Some(Deletion {
                computer: lane.name.clone(),
                state: tap.state.clone(),
                is_over: !tap.is_open(),
            })
        };
        self.lanes.iter().filter_map(one).collect()
    }

    fn deletable(&mut self, computer: &ComputerKey) -> Option<usize> {
        (self.lanes.iter())
            .position(|lane| lane.computer.key == *computer && Self::can_delete_on(lane))
    }

    pub(crate) fn question_about(&mut self, computer: Arc<ComputerName>) -> Question {
        Question {
            id: QuestionId(self.next_number()),
            computer,
        }
    }

    /// "Delete history…", for this computer. Then there's a [question](Self::question), unless the page doesn't offer it any more.
    pub fn press_delete(&mut self, computer: &ComputerKey) {
        self.question = None;
        if let Some(index) = self.deletable(computer) {
            // A second delete could erase answers that arrived since the first
            // one. Check the original tap before asking for a new decision.
            if self.lanes[index]
                .deletion
                .as_ref()
                .is_some_and(|tap| tap.state == Deleting::NotKnown)
            {
                self.look_if_in_doubt(index);
                return;
            }
            let name = self.lanes[index].name.clone();
            self.question = Some(self.question_about(name));
        }
    }

    /// "Delete the history on studio?", or `None` if nothing is asked.
    pub fn question(&self) -> Option<&Question> {
        self.question.as_ref()
    }

    /// The person doesn't want to.
    pub fn dismiss(&mut self) {
        self.question = None;
    }

    /// The person has said yes. A [check](Order::Check) of the person is among the [orders](Self::orders) then. `false` if the
    /// question isn't the one that is asked any more, or if the computer can't be asked now.
    pub fn confirm(&mut self, question: QuestionId) -> bool {
        let Some(question) = self.question.take_if(|asked| asked.id == question) else {
            return false;
        };
        let Some(index) = self.deletable(&question.computer.key) else {
            return false;
        };
        let call = CallId(self.next_number());
        let lane = &mut self.lanes[index];
        lane.deletion = Some(Tap {
            call,
            state: Deleting::Verifying,
            dismissed: false,
            before: Millis::MIN,
            look: None,
        });
        let computer = lane.name.clone();
        self.order(Order::Check { id: call, computer });
        true
    }

    fn tap(&self, call: CallId, state: &Deleting) -> Option<usize> {
        self.lanes.iter().position(|lane| {
            let tap = lane.deletion.as_ref();
            tap.is_some_and(|tap| tap.call == call && tap.state == *state)
        })
    }

    /// How the check of the person has ended. If it's them, the delete is among the [orders](Self::orders) then, once. If the page
    /// was closed or the computer unpaired meanwhile, nothing follows.
    pub fn checked(&mut self, call: CallId, end: Checked, now: Millis) {
        let Some(index) = self.tap(call, &Deleting::Verifying) else {
            return;
        };
        match end {
            Checked::Cancelled => self.says(index, Deleting::NotVerified),
            Checked::NotPossible(why) => self.says(index, Deleting::NoCheck(why)),
            Checked::Verified => {
                self.says(index, Deleting::Sending);
                let lane = &mut self.lanes[index];
                let ahead = lane.ahead;
                if let Some(tap) = &mut lane.deletion {
                    tap.before = ahead.map_or(Millis::MIN, |ahead| ahead.saturating_add(now));
                }
                let computer = lane.computer.key.clone();
                self.order(Order::Delete {
                    id: call,
                    computer,
                    params: r#"{"userPresence":"verified"}"#.to_owned(),
                    until: now.saturating_add(CHECK_COUNTS_FOR),
                });
            }
        }
    }

    /// How a delete has ended. What comes back is why the answer couldn't be read, for the record. It quotes nothing.
    pub fn ended(&mut self, call: CallId, end: End<'_>, now: Millis) -> Option<Unexpected> {
        let index = self.tap(call, &Deleting::Sending)?;
        let mut unexpected = None;
        let state = match end {
            End::NotSent => Deleting::NotReached,
            End::NotKnown => Deleting::NotKnown,
            End::Refused(code, why) => refusal(code, why),
            End::Answer(body) => match answer(body) {
                // The number of entries that have gone. The person sees what remains.
                Ok(members) if members.get("deleted").is_some_and(Value::is_u64) => Deleting::Done,
                Ok(_) => {
                    unexpected = Some(Unexpected::new("`deleted` isn't a number"));
                    Deleting::NotKnown
                }
                Err(why) => {
                    unexpected = Some(why);
                    Deleting::NotKnown
                }
            },
        };
        if state == Deleting::Done {
            self.is_deleted(index, now);
        } else {
            self.says(index, state);
            self.look_if_in_doubt(index);
        }
        unexpected
    }

    /// The person has read what became of it.
    pub fn put_away(&mut self, computer: &ComputerKey) {
        for lane in &mut self.lanes {
            if lane.computer.key == *computer {
                if let Some(tap) = &mut lane.deletion
                    && tap.state == Deleting::NotKnown
                {
                    tap.dismissed = true;
                } else {
                    lane.deletion.take_if(|tap| !tap.is_open());
                }
            }
        }
    }

    fn says(&mut self, index: usize, state: Deleting) {
        if let Some(tap) = &mut self.lanes[index].deletion {
            tap.state = state;
            tap.look = None;
        }
    }

    /// Nothing that was read before counts any more, and neither does what is on its way: it may have been read before the delete.
    fn is_deleted(&mut self, index: usize, now: Millis) {
        self.says(index, Deleting::Done);
        self.drop_reading(index);
        let computer = self.lanes[index].computer.key.clone();
        self.close_answer_of(&computer);
        self.read_first(index, now);
        self.arrange();
    }

    /// Asks the computer for its list if nobody knows whether it has deleted it. While the page is closed, that waits.
    pub(crate) fn look_if_in_doubt(&mut self, index: usize) {
        let is_in_doubt = |tap: &Tap| tap.state == Deleting::NotKnown;
        if self.opened.is_some() && self.lanes[index].deletion.as_ref().is_some_and(is_in_doubt) {
            self.look(index, None, LOOKS);
        }
    }

    fn look(&mut self, index: usize, before: Option<&str>, times: u32) {
        // The entry that a delete leaves is one of the person's, whatever is chosen above the list.
        let choices = Choices {
            by: Whose::You,
            fonso: None,
        };
        let id = self.ask(index, &choices, before);
        if let Some(tap) = &mut self.lanes[index].deletion {
            tap.state = Deleting::Checking;
            tap.dismissed = false;
            tap.look = Some((id, times - 1));
        }
    }

    pub(crate) fn has_looked(
        &mut self,
        index: usize,
        came: Came<'_>,
        now: Millis,
    ) -> Option<Unexpected> {
        let tap = self.lanes[index].deletion.as_mut()?;
        let (_, times) = tap.look.take()?;
        let before = tap.before;
        match read(came).map(|part| look_at(&part, before)) {
            Ok(Seen::Deleted) => self.is_deleted(index, now),
            Ok(Seen::StillThere) => self.says(index, Deleting::StillThere),
            Ok(Seen::Further(next)) if times > 0 => self.look(index, Some(&next), times),
            Ok(Seen::Further(_) | Seen::Unclear) => self.says(index, Deleting::NotKnown),
            Err((_, why)) => {
                self.says(index, Deleting::NotKnown);
                return why;
            }
        }
        None
    }
}

fn refusal(code: &str, why: Option<&Why>) -> Deleting {
    match code {
        // That the check wasn't enough is the reason already, and the page says it itself.
        "elicitation_presence_required" => Deleting::NotVerified,
        code => Deleting::Refused {
            code: is_code(code).then(|| code.into()),
            why: why.cloned(),
        },
    }
}
