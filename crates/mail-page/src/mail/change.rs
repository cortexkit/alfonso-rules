//! One change, from what the person types to what became of it.

use super::{Asks, Mail};
use crate::{
    again::{CHECKED_ANSWER, ResultCheck},
    facts::{
        self, AccessLimit, Conflict, Direction, Draft, Outcome, Prepared, Refusal, Rule,
        SavedAssignment, Source, Target, WhyNot, Wish,
    },
    given::{Lost, Steady},
    orders::Do,
    wire,
};

/// What a review says beyond what the person has typed themselves. Each of it stands on the page before anything is committed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Says {
    pub limit: Option<AccessLimit>,
    /// Computers on which access changes, apart from the one of the mailbox, which stands on the page anyway.
    pub also_on: Vec<facts::Computer>,
    pub wider: bool,
    pub checks: bool,
}

impl Says {
    fn of(prepared: &Prepared, target: &Target) -> Self {
        Self {
            limit: prepared.limit.clone(),
            also_on: prepared
                .affected_computers
                .iter()
                .filter(|one| one.id != target.mailbox().computer.id)
                .cloned()
                .collect(),
            wider: prepared.direction == Direction::Wider,
            checks: prepared.verifies,
        }
    }

    /// Whether everything that the other one says is said here already.
    fn covers(&self, other: &Self) -> bool {
        let limits = |says: &Self| {
            says.limit
                .as_ref()
                .map(|limit| limit.to.clone())
                .unwrap_or_default()
        };
        let held = limits(self);
        limits(other).iter().all(|source| held.contains(source))
            && other
                .also_on
                .iter()
                .all(|one| self.also_on.iter().any(|held| held.id == one.id))
            && (self.wider || !other.wider)
            && (self.checks || !other.checks)
    }
}

/// How far one question about a change has got: the rule, or taking the address away.
#[derive(Default)]
pub(super) struct Asking {
    /// What the last review has said.
    pub says: Option<Says>,
    /// The review that stands on the page and waits for the second press.
    review: Option<Held>,
    press: Option<Pressed>,
    pub refusal: Option<Refusal>,
}

/// A review that wasn't committed yet.
struct Held {
    prepared: Prepared,
    asked: wire::Prepare,
    /// Where it was made. It counts nowhere else.
    computer: String,
    limit_revision: String,
}

/// A press whose review isn't there yet.
struct Pressed {
    number: u64,
    asked: wire::Prepare,
    /// What stood on the page when it was pressed.
    stood: Says,
}

/// The page of one address.
pub(super) struct Editor {
    pub target: Target,
    pub draft: Draft,
    pub rule: Asking,
    /// The question before the address is taken away.
    pub sheet: Option<Asking>,
    pub conflict: Option<Conflict>,
    /// The change under way is the one of this page.
    pub is_sent: bool,
    /// For which facts a review was asked before anybody has pressed.
    early: Option<(String, Option<wire::Prepare>)>,
    shown: Option<Boxes>,
    /// The boxes whose end was in sight.
    seen: Option<Boxes>,
}

/// What stands in the boxes above the rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Boxes {
    owner: Option<String>,
    limit: Vec<Source>,
}

impl Editor {
    pub fn new(target: Target) -> Self {
        let draft = match &target {
            Target::New(_) => Draft::default(),
            Target::Existing(row) => Draft::new(&row.rule),
        };
        Self {
            target,
            draft,
            rule: Asking::default(),
            sheet: None,
            conflict: None,
            is_sent: false,
            early: None,
            shown: None,
            seen: None,
        }
    }

    pub fn is_new(&self) -> bool {
        matches!(self.target, Target::New(_))
    }

    /// Whether there's something to lose or to save.
    pub fn is_dirty(&self) -> bool {
        match &self.target {
            Target::New(_) => self.draft.dirty(&Rule::default()),
            Target::Existing(row) => self.draft.dirty(&row.rule),
        }
    }

    pub fn is_waiting(&self) -> bool {
        self.sheet.as_ref().unwrap_or(&self.rule).press.is_some()
    }

    pub fn boxes(&self) -> Option<Boxes> {
        let boxes = Boxes {
            owner: self.target.owner().map(|owner| owner.fonso.id.clone()),
            limit: self
                .rule
                .says
                .as_ref()
                .and_then(|says| says.limit.as_ref())
                .map(|limit| limit.to.clone())
                .unwrap_or_default(),
        };
        (boxes.owner.is_some() || !boxes.limit.is_empty()).then_some(boxes)
    }

    /// Whether other boxes stand there than before.
    pub fn note_boxes(&mut self, boxes: Option<Boxes>) -> bool {
        let is_other = boxes != self.shown;
        self.shown = boxes;
        is_other
    }

    pub fn saw_end(&mut self) {
        self.seen.clone_from(&self.shown);
    }

    /// Whether nothing stands there that hasn't been in sight.
    pub fn is_seen(&self) -> bool {
        self.boxes().is_none_or(|boxes| self.seen == Some(boxes))
    }

    fn asking(&mut self) -> &mut Asking {
        self.sheet.as_mut().unwrap_or(&mut self.rule)
    }

    /// The facts are others, so no review and no press from before counts any more.
    fn facts_changed(&mut self) {
        self.early = None;
        for asking in std::iter::once(&mut self.rule).chain(&mut self.sheet) {
            asking.review = None;
            asking.press = None;
            asking.says = None;
        }
    }
}

/// The change under way.
pub(super) struct Sent {
    number: u64,
    computer: String,
    request_id: String,
    stage: Stage,
    /// Its computer doesn't answer any more since the order with this number.
    left: Option<u64>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
    /// The commit is on its way.
    Sending,
    /// Its answer was lost.
    Checking(ResultCheck),
    /// Nobody could say what became of it.
    Unknown,
    /// It's done, and the list is being read after the order with this number.
    Reading(u64),
}

impl Mail {
    pub(super) fn stage(&self) -> Option<Stage> {
        self.sent.as_ref().map(|sent| sent.stage)
    }

    /// Whether the computer that could say what became of the change answers.
    pub(super) fn can_check_again(&self) -> bool {
        self.sent
            .as_ref()
            .is_some_and(|sent| self.answers(&sent.computer))
    }

    /// Why a yes of this device wouldn't count.
    pub(super) fn standing(&self) -> Option<approval_standing::Note> {
        let computer = self.registry.computer.as_ref()?;
        match self.standing.get(computer)? {
            approval_standing::Standing::Waits => Some(approval_standing::Note::Waits),
            approval_standing::Standing::NotListed => Some(approval_standing::Note::NotListed),
            _ => None,
        }
    }

    /// Whether the address of the open page is still there, and can be taken if it's a new one. `Err` says what stands in the way.
    pub(super) fn is_there(&self, editor: &Editor) -> Result<(), Option<WhyNot>> {
        match &editor.target {
            Target::New(address) => {
                let all = self.addresses();
                let Some(now) = all.get(&address.id) else {
                    return Err(None);
                };
                match all.why_not(now, &self.fonso.id, self.home().as_ref()) {
                    None => Ok(()),
                    why => Err(why),
                }
            }
            Target::Existing(row) => self
                .current()
                .and_then(|own| own.all.get(&row.key.assignment_id))
                .filter(|now| now.key == row.key)
                .map(|_| ())
                .ok_or(None),
        }
    }

    /// The change that stands on the page, if its button can be pressed now.
    pub(super) fn wish(&self) -> Option<wire::Prepare> {
        let editor = self.editor.as_ref()?;
        if self.current().is_none()
            || self.sent.is_some()
            || editor.is_waiting()
            || self.is_there(editor).is_err()
        {
            return None;
        }
        let asking = editor.sheet.as_ref().unwrap_or(&editor.rule);
        let needs_check = match &asking.says {
            Some(says) => says.checks,
            None => editor.is_new(),
        };
        if needs_check && self.standing().is_some() {
            return None;
        }
        let wish = if editor.sheet.is_some() {
            Wish::Unassign
        } else {
            if !editor.is_seen() || (editor.is_new() && self.is_full()) {
                return None;
            }
            Wish::Rule(editor.draft.rule(facts::LIMITS)?)
        };
        facts::request(&self.fonso.id, &editor.target, &wish)
    }

    /// The button that changes something was pressed. If the review that stands on the page still counts, this is the press that commits it. Otherwise
    /// a new one is asked for, with exactly what stands there.
    pub(super) fn change(&mut self, out: &mut Vec<Do>) {
        let Some(asked) = self.wish() else { return };
        let (Some(computer), Some(limit_revision)) = (
            self.registry.computer.clone(),
            self.current().map(|own| own.all.limit.revision.clone()),
        ) else {
            return;
        };
        let wall = self.now.wall;
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        editor.conflict = None;
        let asking = editor.asking();
        asking.refusal = None;
        let stood = asking.says.clone().unwrap_or_default();
        let held = asking.review.take().filter(|held| {
            held.asked == asked
                && held.computer == computer
                && held.limit_revision == limit_revision
                && wall < held.prepared.expires_ms
        });
        if let Some(held) = held {
            self.commit(&held.prepared, computer, out);
            return;
        }
        // The early review can still be on its way. It has nothing to say any more that this one doesn't.
        let number = self.send(&computer, asked.request(), Asks::Review, out);
        if let Some(editor) = &mut self.editor {
            editor.asking().press = Some(Pressed {
                number,
                asked,
                stood,
            });
        }
    }

    /// The only place that commits. It's reached once for each press.
    fn commit(&mut self, prepared: &Prepared, computer: String, out: &mut Vec<Do>) {
        // Each review is committed once at most, so its own id names the commit, and no randomness is needed here.
        let request_id = format!("mail-{}", prepared.key.id);
        let request = wire::Commit {
            review_id: prepared.key.id.clone(),
            digest: prepared.key.digest.clone(),
            request_id: request_id.clone(),
        };
        let time = if prepared.verifies {
            CHECKED_ANSWER
        } else {
            crate::again::ANSWER
        };
        let number = self.send_for(
            &computer,
            request.request(),
            Asks::Commit,
            time,
            prepared.verifies,
            out,
        );
        self.refused = None;
        self.sent = Some(Sent {
            number,
            computer,
            request_id,
            stage: Stage::Sending,
            left: None,
        });
        if let Some(editor) = &mut self.editor {
            editor.is_sent = true;
        }
    }

    fn read_review(
        &self,
        computer: &str,
        asked: &wire::Prepare,
        target: &Target,
        answer: Result<Vec<u8>, Lost>,
    ) -> Result<Prepared, Refusal> {
        let names = self.called();
        let on = facts::Names::computer(&names, computer);
        let Ok(body) = answer else {
            return Err(if self.answers(computer) {
                Refusal::Other
            } else {
                Refusal::Unreachable(on)
            });
        };
        wire::decode(&body)
            .map_err(|error| facts::refusal(&error, &on, &names))
            .and_then(|answer| facts::review(asked, target, answer, &names))
    }

    /// What the person wanted to change is different there.
    fn read_if_changed(&mut self, refusal: &Refusal) {
        if matches!(refusal, Refusal::Changed | Refusal::AddressTaken { .. }) {
            self.ask_own_again();
            self.read_lists_again(|_| true);
        }
    }

    /// The review for a press is there.
    pub(super) fn reviewed(
        &mut self,
        number: u64,
        computer: &str,
        answer: Result<Vec<u8>, Lost>,
        out: &mut Vec<Do>,
    ) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let asking = editor.asking();
        let Some(press) = asking.press.take_if(|press| press.number == number) else {
            return;
        };
        let target = editor.target.clone();
        let read = self.read_review(computer, &press.asked, &target, answer);
        let is_here = self.registry.computer.as_deref() == Some(computer);
        let prepared = match read {
            Ok(prepared) if is_here => prepared,
            read => {
                let refusal = read.err().unwrap_or(Refusal::Changed);
                self.read_if_changed(&refusal);
                if let Some(editor) = &mut self.editor {
                    editor.asking().refusal = Some(refusal);
                }
                return;
            }
        };
        let says = Says::of(&prepared, &target);
        if press.stood.covers(&says) && (!says.checks || self.standing().is_none()) {
            self.commit(&prepared, computer.to_owned(), out);
            return;
        }
        let limit_revision = self
            .current()
            .map(|own| own.all.limit.revision.clone())
            .unwrap_or_default();
        if let Some(editor) = &mut self.editor {
            let asking = editor.asking();
            asking.says = Some(says);
            asking.review = Some(Held {
                prepared,
                asked: press.asked,
                computer: computer.to_owned(),
                limit_revision,
            });
        }
    }

    /// Asks for a review before anybody has pressed, so that the page can say early whose access ends and who has the address. Only for a new address,
    /// and with the rule that it begins with. It's never committed.
    pub(super) fn review_early(&mut self, out: &mut Vec<Do>) {
        let Some(editor) = self.editor.as_ref().filter(|editor| {
            editor.is_new() && editor.sheet.is_none() && !editor.is_sent && !editor.is_waiting()
        }) else {
            return;
        };
        if self.current().is_none()
            || self.sent.is_some()
            || self.standing().is_some()
            || self.is_there(editor).is_err()
        {
            return;
        }
        let Some(computer) = self.registry.computer.clone() else {
            return;
        };
        let asked = facts::request(&self.fonso.id, &editor.target, &Wish::Rule(Rule::default()));
        let early = (computer, asked);
        if editor.early.as_ref() == Some(&early) {
            return;
        }
        self.flights
            .retain(|_, flight| !matches!(flight.asks, Asks::Early));
        if let (computer, Some(asked)) = &early {
            self.send(computer, asked.request(), Asks::Early, out);
        }
        if let Some(editor) = &mut self.editor {
            editor.early = Some(early);
        }
    }

    pub(super) fn reviewed_early(
        &mut self,
        _number: u64,
        computer: &str,
        answer: Result<Vec<u8>, Lost>,
    ) {
        let Some((target, asked)) = self.editor.as_ref().and_then(|editor| {
            let (_, asked) = editor.early.as_ref()?;
            Some((editor.target.clone(), asked.clone()?))
        }) else {
            return;
        };
        let was_lost = answer.is_err();
        let read = self.read_review(computer, &asked, &target, answer);
        if let Err(refusal) = &read {
            self.read_if_changed(refusal);
        }
        let Some(editor) = self.editor.as_mut().filter(|editor| !editor.is_sent) else {
            return;
        };
        match read {
            Ok(prepared) if editor.rule.review.is_none() => {
                editor.rule.says = Some(Says::of(&prepared, &target));
            }
            Ok(_) => {}
            // Nobody has pressed anything, so a failure that says nothing isn't shown.
            Err(Refusal::Other | Refusal::Changed) => {}
            Err(_) if was_lost || editor.rule.press.is_some() => {}
            Err(refusal) => editor.rule.refusal = Some(refusal),
        }
    }

    /// Something in the fields of the rule is different. It orders nothing, and it ends the review.
    pub(super) fn edit(&mut self, change: impl FnOnce(&mut Draft)) {
        let Some(editor) = self
            .editor
            .as_mut()
            .filter(|editor| !editor.is_sent && editor.sheet.is_none())
        else {
            return;
        };
        let before = editor.draft.clone();
        change(&mut editor.draft);
        // The same rule in other words, above all a sender that became complete because the field was left. A press that waits for its review
        // still means exactly this.
        let rule = editor.draft.rule(facts::LIMITS);
        if editor.draft == before || rule.is_some() && rule == before.rule(facts::LIMITS) {
            return;
        }
        editor.conflict = None;
        editor.rule.refusal = None;
        editor.rule.review = None;
        editor.rule.press = None;
        // Whose access ends and who has a new address doesn't depend on the rule. Whether a saved rule gets wider does.
        if !editor.is_new() {
            editor.rule.says = None;
        }
        self.flights
            .retain(|_, flight| !matches!(flight.asks, Asks::Review));
    }

    /// The facts below the open page are others now. What was typed stays.
    pub(super) fn settle_target(&mut self) {
        if self.editor.as_ref().is_none_or(|editor| editor.is_sent) {
            return;
        }
        let all = self.addresses();
        let own: Option<Vec<SavedAssignment>> = self.current().map(|own| own.all.rows.clone());
        let Some(editor) = &mut self.editor else {
            return;
        };
        let is_dirty = editor.is_dirty();
        match &mut editor.target {
            Target::New(held) => {
                let Some(now) = all.get(&held.id) else {
                    return;
                };
                let owner = |one: &facts::Address| {
                    one.owner
                        .as_ref()
                        .map(|owner| (owner.fonso.id.clone(), owner.assignment.clone()))
                };
                let is_other = owner(held) != owner(now)
                    || held.availability != now.availability
                    || held.mailbox.address != now.mailbox.address;
                *held = now.clone();
                if is_other {
                    editor.facts_changed();
                    editor.conflict = Some(Conflict::AddressChanged);
                }
            }
            Target::Existing(held) => {
                let Some(own) = own else { return };
                let now = own
                    .into_iter()
                    .find(|row| row.key.assignment_id == held.key.assignment_id);
                let Some(now) = now else {
                    if is_dirty {
                        if editor.conflict != Some(Conflict::Ended) {
                            editor.facts_changed();
                            editor.sheet = None;
                            editor.conflict = Some(Conflict::Ended);
                        }
                    } else {
                        self.editor = None;
                    }
                    return;
                };
                let is_other = held.key != now.key
                    || held.rule != now.rule
                    || held.mailbox.address != now.mailbox.address
                    || held.mailbox.computer.id != now.mailbox.computer.id;
                let draft = (!is_dirty).then(|| Draft::new(&now.rule));
                *held = now;
                if is_other {
                    editor.facts_changed();
                    if let Some(draft) = draft {
                        editor.draft = draft;
                    }
                    // Somebody who only looks at it sees the new state and needs no sentence about it.
                    editor.conflict =
                        (is_dirty || editor.sheet.is_some()).then_some(Conflict::AssignmentChanged);
                }
            }
        }
    }

    /// Another computer is asked from now on, and a review of the old one counts for nothing there.
    pub(super) fn registry_changed(&mut self) {
        if let Some(editor) = self.editor.as_mut().filter(|editor| !editor.is_sent) {
            for asking in std::iter::once(&mut editor.rule).chain(&mut editor.sheet) {
                asking.review = None;
            }
        }
    }

    /// The commit has an answer, or none will come.
    pub(super) fn committed(&mut self, answer: Result<Vec<u8>, Lost>) {
        let outcome = self.outcome(answer);
        self.conclude(outcome);
    }

    /// An answer to the commit after the crate has given up waiting. It still says what became of it.
    pub(super) fn late_commit(&mut self, number: u64, answer: Result<Vec<u8>, Lost>) {
        if self.sent.as_ref().is_some_and(|sent| {
            sent.number == number && matches!(sent.stage, Stage::Checking(_) | Stage::Unknown)
        }) {
            let outcome = self.outcome(answer);
            if outcome != Outcome::Unknown {
                self.conclude(outcome);
            }
        }
    }

    fn outcome(&self, answer: Result<Vec<u8>, Lost>) -> Outcome {
        let Some(sent) = &self.sent else {
            return Outcome::Unknown;
        };
        let names = self.called();
        let asked = facts::Names::computer(&names, &sent.computer);
        match answer {
            Ok(body) => facts::outcome(wire::decode(&body), &asked, &names),
            Err(Lost::NotSent) => Outcome::NotDone(None),
            Err(Lost::MayHaveArrived) => Outcome::Unknown,
        }
    }

    /// The answer to the question what became of the commit. If that question itself is refused, nobody knows.
    pub(super) fn result(&mut self, answer: Result<Vec<u8>, Lost>) {
        let is_answer = answer
            .as_ref()
            .is_ok_and(|body| wire::decode::<wire::Outcome>(body).is_ok());
        let outcome = if is_answer {
            self.outcome(answer)
        } else {
            Outcome::Unknown
        };
        self.conclude(outcome);
    }

    fn conclude(&mut self, outcome: Outcome) {
        let now = self.now.steady;
        let number = self.number;
        let Some(sent) = &mut self.sent else { return };
        match outcome {
            Outcome::Unknown => match sent.stage {
                Stage::Sending => sent.stage = Stage::Checking(ResultCheck::automatic(now)),
                Stage::Checking(check) => match check.unanswered(now) {
                    Some(check) => sent.stage = Stage::Checking(check),
                    None => self.give_up(),
                },
                Stage::Unknown | Stage::Reading(_) => {}
            },
            Outcome::Done => {
                sent.stage = Stage::Reading(number);
                self.ask_own_again();
            }
            Outcome::NotDone(refusal) => {
                let refusal = refusal.unwrap_or(Refusal::Other);
                self.sent = None;
                self.ask_own_again();
                self.read_lists_again(|_| true);
                match self.editor.as_mut().filter(|editor| editor.is_sent) {
                    Some(editor) => {
                        editor.is_sent = false;
                        editor.asking().refusal = Some(refusal);
                    }
                    None => self.refused = Some(refusal),
                }
            }
        }
        if !matches!(self.stage(), Some(Stage::Checking(_))) {
            self.flights
                .retain(|_, flight| !matches!(flight.asks, Asks::Result));
        }
    }

    /// Nobody could say it in time. The list is read, because that can show it.
    fn give_up(&mut self) {
        if let Some(sent) = &mut self.sent {
            sent.stage = Stage::Unknown;
        }
        self.ask_own_again();
    }

    pub(super) fn check_again(&mut self) {
        let now = self.now.steady;
        if let Some(sent) = &mut self.sent
            && sent.stage == Stage::Unknown
        {
            sent.stage = Stage::Checking(ResultCheck::once(now));
        }
    }

    /// The computer that has the commit doesn't answer any more. Another one can't say what became of it, but its list shows what is true.
    pub(super) fn left(&mut self, key: &str) {
        let number = self.number;
        if let Some(sent) = self.sent.as_mut().filter(|sent| sent.computer == key) {
            sent.left = Some(number);
            self.ask_own_again();
        }
    }

    pub(super) fn returned(&mut self, key: &str) {
        let now = self.now.steady;
        if let Some(sent) = self.sent.as_mut().filter(|sent| sent.computer == key) {
            sent.left = None;
            if let Stage::Checking(check) = &mut sent.stage {
                check.at_once(now);
            }
        }
    }

    /// Mail is opened anew. A change whose end nobody knows mustn't block it for ever: the list is read now and shows what is true.
    pub(super) fn forget_settled(&mut self) {
        if self.stage() == Some(Stage::Unknown) {
            self.sent = None;
        }
    }

    /// Asks what became of the change, and ends it once the list was read after it.
    pub(super) fn settle_sent(&mut self, out: &mut Vec<Do>) {
        let now = self.now.steady;
        let Some(sent) = &self.sent else { return };
        let read_after = |number: u64| self.current().is_some_and(|own| own.number > number);
        let is_over = match (sent.stage, sent.left) {
            (Stage::Reading(number), _) => read_after(number) || self.registry.computer.is_none(),
            (Stage::Checking(_) | Stage::Unknown, Some(number)) => read_after(number),
            _ => false,
        };
        if is_over {
            self.sent = None;
            self.flights
                .retain(|_, flight| !matches!(flight.asks, Asks::Result));
            if self.editor.as_ref().is_some_and(|editor| editor.is_sent) {
                self.editor = None;
                self.leave_picker();
            }
            return;
        }
        let Stage::Checking(check) = sent.stage else {
            return;
        };
        if now >= check.until {
            self.flights
                .retain(|_, flight| !matches!(flight.asks, Asks::Result));
            self.give_up();
            return;
        }
        let is_asked = self
            .flights
            .values()
            .any(|flight| flight.asks == Asks::Result);
        if !is_asked && self.answers(&sent.computer) && now >= check.next() {
            let request = wire::ResultRequest {
                request_id: sent.request_id.clone(),
            };
            let computer = sent.computer.clone();
            self.send(&computer, request.request(), Asks::Result, out);
        }
    }

    pub(super) fn sent_wakes_at(&self) -> Option<Steady> {
        let sent = self.sent.as_ref()?;
        let Stage::Checking(check) = sent.stage else {
            return None;
        };
        let is_asked = self
            .flights
            .values()
            .any(|flight| flight.asks == Asks::Result);
        Some(if is_asked || !self.answers(&sent.computer) {
            check.until
        } else {
            check.next()
        })
    }

    /// The Fonso has as many addresses as it can have.
    pub(super) fn is_full(&self) -> bool {
        self.own
            .as_ref()
            .is_some_and(|own| own.all.rows.len() >= facts::LIMITS.assignments)
    }

    /// Whether another address can be assigned now.
    pub(super) fn can_change(&self) -> bool {
        self.current().is_some() && self.sent.is_none() && !self.is_full()
    }
}
