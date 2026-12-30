//! Puts everything together.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::changes::Keyed;
use crate::dock::{DockView, Need};
use crate::ids::{ApprovalKey, ComputerKey, FonsoId, QuestionId};
use crate::known::{BoardState, Carried, Known, Millis, NameRow, RunRow};
use crate::memory::{Memory, without_unpaired};
use crate::place::{Found, Indexed, Location, find};
use crate::rooms::{RoomRow, merge_rooms};
use crate::waiting::{
    ApprovalRow, Badge, QuestionRow, Standing, how_far_read, merge_approvals, merge_questions,
};
use crate::work::Work;

/// One list from several computers.
#[derive(Clone, Debug, PartialEq)]
pub struct Merged<C: Carried> {
    /// Every Fonso that any computer knows by name, once. Those of the directory with the newest names come first, in
    /// its order.
    pub fonsos: Vec<FonsoRow<C>>,
    /// The questions that wait, in the order they were asked.
    pub questions: Vec<QuestionRow<C>>,
    /// The approvals that wait.
    pub approvals: Vec<ApprovalRow<C>>,
    /// The rooms.
    pub rooms: Vec<RoomRow<C>>,
    /// What the bell needs to know beside that.
    pub bell: Bell,
    /// A Fonso is on a computer whose questions weren't read since it came there, or nobody knows where it is and not all
    /// computers' questions were read. So a question that is in no list may wait all the same.
    ///
    /// It's for what stands outside of this list and knows only the computer and the question, as an alert does. A question
    /// that was in the list before stays in it by itself while its Fonso moves.
    pub questions_may_be_missing: bool,
    /// Whether any computer's names were read yet. While they weren't, an empty list of Fonsos means nothing.
    pub names_read: bool,
}

/// One Fonso in the common list.
#[derive(Clone, Debug, PartialEq)]
pub struct FonsoRow<C: Carried> {
    /// The Fonso.
    pub fonso: FonsoId,
    /// The caller's value beside its name, from the computer with the newest names.
    pub name: C::Name,
    /// That computer. The Fonso's picture is read there, too.
    pub name_from: ComputerKey,
    /// Where it is.
    pub location: Location,
    /// How often it had moved when it came there, as the computers count it. `None` if none of them says so. With the same
    /// number it has been there all the while.
    pub epoch: Option<i64>,
    /// What its computer says it's doing. `None` when that isn't known, which doesn't mean that it isn't running. For
    /// [`Location::NotRunning`] it's the row of a computer where it has stopped.
    pub run: Option<RunRow<C::Run>>,
    /// The caller's value beside the answer that says where it is, for example how far a move is. `None` when another
    /// computer's word or the memory has decided.
    pub place: Option<C::Place>,
    /// When its computer has answered last, if that one is silent. Everything in this row is from then.
    pub silent_since: Option<Millis>,
    /// What waits at it.
    pub badge: Badge,
}

impl<C: Carried> Keyed for FonsoRow<C> {
    type Key = FonsoId;
    fn key(&self) -> &FonsoId {
        &self.fonso
    }
}

/// What the bell says beside the questions and approvals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bell {
    /// The computers that don't answer, in the order of pairing.
    pub silent: Vec<SilentComputer>,
    /// Whether the bell may say that nothing waits for the person. It may only when nothing does, every computer
    /// answers, and the questions and approvals of each have been read.
    pub nothing_waits: bool,
}

/// A computer that doesn't answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SilentComputer {
    /// The computer.
    pub computer: ComputerKey,
    /// When it has answered last.
    pub since: Millis,
}

impl<C: Carried> Merged<C> {
    /// The question with this id.
    pub fn question(&self, id: &QuestionId) -> Option<&QuestionRow<C>> {
        self.questions.iter().find(|row| row.question == *id)
    }

    /// The approval of this computer with this id. A notification names both.
    pub fn approval(&self, key: &ApprovalKey) -> Option<&ApprovalRow<C>> {
        self.approvals.iter().find(|row| row.key == *key)
    }

    /// The Fonsos for the dock: those that `shown` lets through, without the ones that rest in the archive.
    pub fn dock_view(&self, shown: impl Fn(&FonsoRow<C>) -> bool) -> DockView {
        let rows = self
            .fonsos
            .iter()
            .filter(|row| row.location != Location::Archived && shown(row));
        let needs = rows
            .map(|row| {
                let board = row.run.as_ref().and_then(|run| run.board);
                Need {
                    fonso: row.fonso.clone(),
                    stopping: row.badge.stopping,
                    others: row.badge.waiting - row.badge.stopping,
                    blocked: board == Some(BoardState::Blocked),
                    working: board == Some(BoardState::Working),
                    latest_activity: row.run.as_ref().and_then(|run| run.latest_activity),
                }
            })
            .collect();
        DockView {
            needs,
            names_read: self.names_read,
        }
    }
}

/// Makes one list out of what all computers said, and the memory for the next call.
///
/// It's the whole list each time. Most answers change nothing, and then [`crate::changes`] finds nothing. The order in
/// which the answers came doesn't matter for where a Fonso is and what waits.
pub fn merge<C: Carried>(known: &Known<C>, memory: &Memory<C>) -> (Merged<C>, Memory<C>) {
    let (merged, memory, _) = merge_counting_work(known, memory);
    (merged, memory)
}

/// [`merge`], together with the number of entries it looked at. Only for the test that counts them.
#[doc(hidden)]
pub fn merge_counting_work<C: Carried>(
    known: &Known<C>,
    memory: &Memory<C>,
) -> (Merged<C>, Memory<C>, u64) {
    let work = Work::default();
    let computers = &known.computers[..];
    let paired: Vec<Indexed<C>> = computers
        .iter()
        .map(|computer| Indexed::new(computer, &work))
        .collect();
    let keys: HashSet<&ComputerKey> = computers.iter().map(|computer| &computer.key).collect();
    let is_paired = |key: &ComputerKey| keys.contains(key);

    let mut standings: HashMap<&FonsoId, Standing> = HashMap::new();
    let mut found = Vec::new();
    for (index, name) in names(known, &work) {
        let remembered = without_unpaired(memory.holders.get(&name.fonso), is_paired);
        let Found {
            location,
            holder,
            epoch,
            run,
            place,
            holders,
        } = find(&name.fonso, &paired, remembered, &work);
        standings.insert(
            &name.fonso,
            Standing {
                holder,
                epoch,
                holders,
            },
        );
        found.push((index, name, location, run, place));
    }

    let mut questions_read = how_far_read(computers, &standings, &memory.questions_read, &work);
    let (questions, shown) =
        merge_questions(computers, &standings, &questions_read, &memory.shown, &work);
    let approvals = merge_approvals(computers, &standings, &work);

    let mut counted: HashMap<&FonsoId, (u32, u32, u32)> = HashMap::new();
    for row in work.each(&questions).filter(|row| row.counts) {
        if let Some(fonso) = &row.fonso {
            let count = counted.entry(fonso).or_default();
            count.0 += 1;
            count.2 += u32::from(row.stops);
        }
    }
    for row in work.each(&approvals).filter(|row| row.counts) {
        if let Some(fonso) = &row.fonso {
            let count = counted.entry(fonso).or_default();
            count.1 += 1;
            count.2 += u32::from(row.stops);
        }
    }
    let badge = |fonso: &FonsoId, run: Option<&RunRow<C::Run>>| {
        let (mut asked, approvals, stopping) = counted.get(fonso).copied().unwrap_or_default();
        let standing = &standings[fonso];
        let mut questions_counted = standing.questions_are_read(fonso, computers);
        // Until the questions themselves are read, the number that the computer counts stands in for them.
        if !questions_counted && let Some(count) = run.and_then(|run| run.pending_ask_count) {
            asked = asked.max(count);
            questions_counted = true;
        }
        let exact = questions_counted && standing.approvals_are_read(computers);
        Badge {
            waiting: asked.saturating_add(approvals),
            stopping,
            exact,
        }
    };

    let questions_may_be_missing = standings.iter().any(|(fonso, standing)| {
        let has_no_move = standing.holder.is_some() && standing.epoch.is_none();
        !has_no_move && !standing.questions_are_read(fonso, computers)
    });
    let fonsos: Vec<FonsoRow<C>> = found
        .into_iter()
        .map(|(index, name, location, run, place)| FonsoRow {
            fonso: name.fonso.clone(),
            name: name.carry.clone(),
            name_from: computers[index].key.clone(),
            location,
            epoch: standings[&name.fonso].epoch,
            run: run.cloned(),
            place: place.map(|place| place.carry.clone()),
            silent_since: standings[&name.fonso]
                .holder
                .and_then(|holder| computers[holder].silent_since),
            badge: badge(&name.fonso, run),
        })
        .collect();

    // A Fonso that no directory lists any more needs no memory. While one directory is unread, it may still come.
    let all_names_read = computers
        .iter()
        .all(|computer| computer.directory.is_some());
    let is_gone = |fonso: &FonsoId| all_names_read && !standings.contains_key(fonso);
    questions_read.retain(|fonso, _| !is_gone(fonso));
    let mut holders: BTreeMap<FonsoId, BTreeMap<ComputerKey, i64>> = memory
        .holders
        .iter()
        .filter(|(fonso, _)| !standings.contains_key(fonso) && !is_gone(fonso))
        .map(|(fonso, computers)| (fonso.clone(), without_unpaired(Some(computers), is_paired)))
        .collect();
    holders.extend(
        standings
            .into_iter()
            .map(|(fonso, standing)| (fonso.clone(), standing.holders)),
    );
    holders.retain(|_, computers| !computers.is_empty());

    let (rooms, serving) = merge_rooms(computers, &memory.rooms, &work);
    let bell = Bell {
        silent: computers
            .iter()
            .filter_map(|computer| {
                let since = computer.silent_since?;
                Some(SilentComputer {
                    computer: computer.key.clone(),
                    since,
                })
            })
            .collect(),
        nothing_waits: questions.is_empty()
            && approvals.is_empty()
            && !computers.is_empty()
            && computers.iter().all(|computer| {
                computer.silent_since.is_none()
                    && computer.questions.is_some()
                    && computer.approvals.is_some()
            }),
    };
    let names_read = computers
        .iter()
        .any(|computer| computer.directory.is_some());
    let merged = Merged {
        fonsos,
        questions,
        approvals,
        rooms,
        bell,
        questions_may_be_missing,
        names_read,
    };
    (
        merged,
        Memory {
            holders,
            questions_read,
            rooms: serving,
            shown,
        },
        work.total(),
    )
}

/// Each Fonso once, with the row that has its newest name and the computer that it's from.
///
/// All computers share one log of names, and the one that has read the most of it has the newest. Between two that have
/// read equally much, the one that was paired first counts.
fn names<'a, C: Carried>(known: &'a Known<C>, work: &Work) -> Vec<(usize, &'a NameRow<C::Name>)> {
    let mut directories: Vec<_> = known
        .computers
        .iter()
        .enumerate()
        .filter_map(|(index, computer)| Some((index, computer.directory.as_ref()?)))
        .collect();
    directories.sort_by_key(|(_, directory)| std::cmp::Reverse(directory.log_position));
    let mut listed = HashSet::new();
    let mut names = Vec::new();
    for (index, directory) in directories {
        for row in work.each(&directory.rows) {
            if listed.insert(&row.fonso) {
                names.push((index, row));
            }
        }
    }
    names
}
