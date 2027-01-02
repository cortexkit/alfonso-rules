//! What waits for the person, and which computer gets the answer.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::changes::Keyed;
use crate::ids::{ApprovalKey, ComputerKey, FonsoId, QuestionId};
use crate::known::{Carried, Computer, Millis, Question};
use crate::memory::{Claim, Claims};
use crate::work::Work;

/// A question that waits for the person. It's in the list once, however many computers list it.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestionRow<C: Carried> {
    /// The question. A half-written answer is kept under this id, also when the question changes computers or goes.
    pub question: QuestionId,
    /// The computer whose copy this is, and which gets the answer.
    pub computer: ComputerKey,
    /// When that computer has answered last, if it's silent. The answer can't be sent then.
    pub silent_since: Option<Millis>,
    /// `false` while no computer lists it, because its Fonso is just moving. Its page stays open, but an answer has to
    /// wait until this is `true` again or the question is gone.
    pub listed: bool,
    /// The Fonso it counts for: the one who asks, or the one that a worker belongs to. `None` when the list has
    /// neither.
    pub fonso: Option<FonsoId>,
    /// Which version of the question this is.
    pub revision: i64,
    /// Whether the Fonso stands still until it's answered.
    pub stops: bool,
    /// `false` when this version of the app can't read it.
    pub readable: bool,
    /// Whether it counts as waiting. See [`Question::counts`].
    pub counts: bool,
    /// When it was asked. The list is in this order, and those without a moment come last.
    pub asked_at: Option<Millis>,
    /// The caller's value from that computer's copy.
    pub carry: C::Question,
}

impl<C: Carried> Keyed for QuestionRow<C> {
    type Key = QuestionId;
    fn key(&self) -> &QuestionId {
        &self.question
    }
}

/// An approval that waits for the person.
///
/// Approvals don't move with a Fonso and are never hidden, because what they allow would happen on the computer that
/// asked.
#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalRow<C: Carried> {
    /// The card: its computer, which gets the answer, and its id there.
    pub key: ApprovalKey,
    /// Which showing of the card this is. An answer has to name it.
    pub round: Option<i64>,
    /// When the computer has answered last, if it's silent. The answer can't be sent then.
    pub silent_since: Option<Millis>,
    /// The Fonso it counts for. `None` when the list doesn't have it.
    pub fonso: Option<FonsoId>,
    /// Whether the Fonso stands still until it's answered.
    pub stops: bool,
    /// `false` when this version of the app can't read it.
    pub readable: bool,
    /// Whether it counts as waiting. See [`Question::counts`].
    pub counts: bool,
    /// The caller's value.
    pub carry: C::Approval,
}

impl<C: Carried> Keyed for ApprovalRow<C> {
    type Key = ApprovalKey;
    fn key(&self) -> &ApprovalKey {
        &self.key
    }
}

/// How many questions and approvals wait for the person at one Fonso, from all computers together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Badge {
    /// All that wait, also what its workers ask and what this version of the app can't read, but not what the person has
    /// kept for later or what has ended.
    pub waiting: u32,
    /// Those among them that the Fonso stands still for.
    pub stopping: u32,
    /// `false` while its computer hasn't been read. Then there are at least as many, and 0 means "can't tell", never
    /// "none".
    pub exact: bool,
}

/// What the questions need to know about the place of a Fonso.
pub(crate) struct Standing {
    /// The computer it's on, as an index into the paired ones.
    pub holder: Option<usize>,
    /// The number of the move that brought it there.
    pub epoch: Option<i64>,
    /// What is remembered about the computers that have had it.
    pub claims: Claims,
}

impl Standing {
    /// Whether the questions of the computer that has the Fonso were read since it has it.
    pub(crate) fn questions_are_read<C: Carried>(
        &self,
        fonso: &FonsoId,
        computers: &[Computer<C>],
    ) -> bool {
        match (self.holder, self.epoch) {
            (Some(holder), None) => computers[holder].questions.is_some(),
            (Some(holder), Some(epoch)) => computers[holder]
                .questions
                .as_ref()
                .is_some_and(|questions| questions.is_after_move(fonso, epoch)),
            // Nobody in particular has it, so any computer may know more.
            (None, _) => computers
                .iter()
                .all(|computer| computer.questions.is_some()),
        }
    }

    /// Whether the approvals of the computer that has the Fonso were read.
    pub(crate) fn approvals_are_read<C: Carried>(&self, computers: &[Computer<C>]) -> bool {
        match self.holder {
            Some(holder) => computers[holder].approvals.is_some(),
            None => computers
                .iter()
                .all(|computer| computer.approvals.is_some()),
        }
    }
}

/// For each Fonso, the highest number of a move whose computer has delivered its questions since.
///
/// It takes the questions of a silent computer away, so a list counts only if its computer did have the Fonso. If it wasn't sure of
/// that when the list was read, the list counts from the moment at which the place of the Fonso goes by that word, too: a computer that
/// has just started is soon sure, and doesn't deliver its questions again for that.
pub(crate) fn how_far_read<C: Carried>(
    computers: &[Computer<C>],
    standings: &HashMap<&FonsoId, Standing>,
    remembered: &BTreeMap<FonsoId, i64>,
    work: &Work,
) -> BTreeMap<FonsoId, i64> {
    let mut read = remembered.clone();
    for computer in computers {
        let held = computer.questions.iter().flat_map(|list| &list.held);
        for (fonso, held) in work.each(held) {
            let is_known_to_have_it = || {
                let known = standings.get(fonso)?.claims.get(&computer.key)?;
                Some(known.held_epoch()? >= held.epoch)
            };
            if !held.is_sure && is_known_to_have_it() != Some(true) {
                continue;
            }
            let highest = read.entry(fonso.clone()).or_insert(held.epoch);
            *highest = (*highest).max(held.epoch);
        }
    }
    read
}

type Shown<C> = BTreeMap<QuestionId, (ComputerKey, Question<<C as Carried>::Question>)>;

/// Makes one list of all questions, and the memory of it for the next merge.
///
/// `standings` has every Fonso of the list, and `read` is the result of [`how_far_read`].
pub(crate) fn merge_questions<C: Carried>(
    computers: &[Computer<C>],
    standings: &HashMap<&FonsoId, Standing>,
    read: &BTreeMap<FonsoId, i64>,
    shown_before: &Shown<C>,
    work: &Work,
) -> (Vec<QuestionRow<C>>, Shown<C>) {
    let owner = |question: &Question<C::Question>| {
        let named = [question.asker.as_ref(), question.head.as_ref()];
        named
            .into_iter()
            .flatten()
            .find(|fonso| standings.contains_key(*fonso))
            .cloned()
    };
    // This also hides what a worker of the Fonso has asked. A worker doesn't move, so its question stays on the old computer and
    // could still be answered there. But while that computer is silent nobody can answer it, and nobody can tell it from
    // one that was answered long ago. When the computer is back, its list counts again, and the question with it.
    //
    // A silent computer goes on listing questions that were answered after its Fonso had moved on. Once a later
    // computer of the Fonso has delivered its questions, that list was the last word, and what the silent one still
    // lists is out of date. This stays so when the later computer falls silent itself.
    let is_out_of_date = |index: usize, question: &Question<C::Question>| {
        let Some(fonso) = owner(question).filter(|_| computers[index].silent_since.is_some())
        else {
            return false;
        };
        let standing = &standings[&fonso];
        let read = read.get(&fonso).copied();
        let had_it = standing
            .claims
            .get(&computers[index].key)
            .copied()
            .and_then(Claim::held_epoch);
        match (had_it, standing.epoch) {
            (Some(had_it), _) => read.is_some_and(|read| read > had_it),
            // When it isn't known which move had brought the Fonso to the silent computer, only the list of the
            // computer that has it now is certain to be a later one.
            (None, Some(now)) => read.is_some_and(|read| read >= now),
            (None, None) => false,
        }
    };

    let mut listed: HashSet<(usize, &QuestionId)> = HashSet::new();
    let mut best: BTreeMap<&QuestionId, (usize, &Question<C::Question>)> = BTreeMap::new();
    for (index, computer) in computers.iter().enumerate() {
        for question in work.each(
            computer
                .questions
                .iter()
                .flat_map(|questions| &questions.rows),
        ) {
            listed.insert((index, &question.id));
            if is_out_of_date(index, question) {
                continue;
            }
            // The newer version counts, and between two equal ones that of the computer which has the Fonso. The
            // computers come in the order of pairing, so what is left goes to the one that was paired first.
            let strength = |index: usize, question: &Question<C::Question>| {
                let holder = owner(question).and_then(|fonso| standings[&fonso].holder);
                (question.revision, holder == Some(index))
            };
            let copy = best.entry(&question.id).or_insert((index, question));
            if strength(index, question) > strength(copy.0, copy.1) {
                *copy = (index, question);
            }
        }
    }
    let mut copies: Vec<(usize, &Question<C::Question>, bool)> = best
        .values()
        .map(|(index, question)| (*index, *question, true))
        .collect();

    // While a Fonso moves, its questions can be in neither list for a moment. One that has just gone from its computer
    // stays until the Fonso's new computer has delivered its questions, or its page would close under the finger.
    for (id, (from, question)) in work.each(shown_before) {
        let Some(index) = computers.iter().position(|computer| computer.key == *from) else {
            continue;
        };
        // If its computer still lists it and it isn't among the best copies, it's out of date and doesn't stay.
        if best.contains_key(id) || listed.contains(&(index, id)) {
            continue;
        }
        let Some(fonso) = owner(question) else {
            continue;
        };
        let standing = &standings[&fonso];
        let has_moved =
            standing.epoch.is_some() && standing.holder.is_some_and(|holder| holder != index);
        if has_moved && !standing.questions_are_read(&fonso, computers) {
            copies.push((index, question, false));
        }
    }

    copies.sort_by_key(|(_, question, _)| {
        (question.asked_at.is_none(), question.asked_at, &question.id)
    });
    let shown = copies
        .iter()
        .map(|(index, question, _)| {
            (
                question.id.clone(),
                (computers[*index].key.clone(), (*question).clone()),
            )
        })
        .collect();
    let rows = copies
        .into_iter()
        .map(|(index, question, listed)| QuestionRow {
            question: question.id.clone(),
            computer: computers[index].key.clone(),
            silent_since: computers[index].silent_since,
            listed,
            fonso: owner(question),
            revision: question.revision,
            stops: question.stops,
            readable: question.readable,
            counts: question.counts,
            asked_at: question.asked_at,
            carry: question.carry.clone(),
        })
        .collect();
    (rows, shown)
}

/// All approvals: the computers in the order of pairing, each with its cards in its own order.
pub(crate) fn merge_approvals<C: Carried>(
    computers: &[Computer<C>],
    standings: &HashMap<&FonsoId, Standing>,
    work: &Work,
) -> Vec<ApprovalRow<C>> {
    let mut rows = Vec::new();
    for computer in computers {
        for approval in work.each(computer.approvals.iter().flatten()) {
            rows.push(ApprovalRow {
                key: ApprovalKey {
                    computer: computer.key.clone(),
                    id: approval.id.clone(),
                },
                round: approval.round,
                silent_since: computer.silent_since,
                fonso: approval
                    .fonso
                    .clone()
                    .filter(|fonso| standings.contains_key(fonso)),
                stops: approval.stops,
                readable: approval.readable,
                counts: approval.counts,
                carry: approval.carry.clone(),
            });
        }
    }
    rows
}
