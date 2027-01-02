//! Where a Fonso is.
//!
//! Each move of a Fonso raises its number, the epoch. What a computer answers about a Fonso is a statement with that
//! number. All statements are collected first, and then compared once: the highest number wins. Only when there is no
//! statement at all does it count who says that the Fonso runs there.

use std::collections::{HashMap, HashSet};

use crate::ids::{BoxId, ComputerKey, FonsoId};
use crate::known::{Carried, Computer, Place, PlaceStatus, RunRow};
use crate::memory::{Claim, Claims};
use crate::work::Work;

/// Where a Fonso is, as far as the phone can tell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    /// On this paired computer. Only what this computer says about the Fonso counts.
    On(ComputerKey),
    /// On this paired computer but inactive until someone ends the rest. The key is for display, not a holder or a
    /// destination: an app must not send anything to the Fonso while its location is `Resting`.
    Resting(ComputerKey),
    /// It has never moved and runs nowhere. No computer can be named, because each one has a copy of its name. With one
    /// paired computer this doesn't happen: the Fonso is on that one and has stopped.
    NotRunning,
    /// It rests in an archive and can be brought back.
    Archived,
    /// On a computer that doesn't answer to this phone.
    Elsewhere {
        /// The name that computer gave itself, if it's known. Only for showing.
        name: Option<String>,
        /// Whether it's certain that this phone isn't paired with that computer. It's `false` when the answer doesn't
        /// say precisely enough which computer it is.
        not_paired: bool,
    },
    /// The phone can't tell: not all have answered, or the answers contradict each other.
    Unknown,
}

/// One paired computer with its answers by Fonso, so that each is found at once. Should an answer list a Fonso twice,
/// its first row counts.
pub(crate) struct Indexed<'a, C: Carried> {
    pub computer: &'a Computer<C>,
    places: HashMap<&'a FonsoId, &'a Place<C::Place>>,
    running: HashMap<&'a FonsoId, &'a RunRow<C::Run>>,
}

impl<'a, C: Carried> Indexed<'a, C> {
    pub(crate) fn new(computer: &'a Computer<C>, work: &Work) -> Self {
        let mut places = HashMap::new();
        for place in work.each(computer.places.iter().flatten()) {
            places.entry(&place.fonso).or_insert(place);
        }
        let mut running = HashMap::new();
        for row in work.each(computer.running.iter().flatten()) {
            running.entry(&row.fonso).or_insert(row);
        }
        Self {
            computer,
            places,
            running,
        }
    }
}

/// The place of one Fonso, and what goes with it.
pub(crate) struct Found<'a, C: Carried> {
    pub location: Location,
    /// The computer it's on, as an index into the paired ones.
    pub holder: Option<usize>,
    /// The number of the move that brought it there. `None` when there was none, or when nobody has it.
    pub epoch: Option<i64>,
    /// What counts about its doings.
    pub run: Option<&'a RunRow<C::Run>>,
    /// The answer that says where it is.
    pub place: Option<&'a Place<C::Place>>,
    /// The claims about this Fonso that the next merge can rely on.
    pub claims: Claims,
}

/// What one computer says about a Fonso at one number of its moves.
struct Statement<'a, C: Carried> {
    epoch: i64,
    /// Who says it.
    by: usize,
    says: Says<'a>,
    answer: Option<&'a Place<C::Place>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Says<'a> {
    /// This paired computer has it.
    On(usize),
    /// It rests on the computer that answered.
    Resting,
    /// "I don't have it", without naming a paired computer beyond doubt: the answer may name none, one that this phone
    /// isn't paired with, or one whose box id two paired computers share.
    NotHere(Option<&'a BoxId>),
    Archived,
    /// A word that this version doesn't know.
    Unclear,
}

/// Finds the place of one Fonso from the latest answers and the claims remembered about it.
pub(crate) fn find<'a, C: Carried>(
    fonso: &FonsoId,
    paired: &[Indexed<'a, C>],
    remembered: Claims,
    work: &Work,
) -> Found<'a, C> {
    let answers: Vec<Option<&Place<C::Place>>> = work
        .each(paired)
        .map(|computer| computer.places.get(fonso).copied())
        .collect();
    let statements = collect(paired, &answers, &remembered, work);
    let claims = remember(paired, &answers, &statements, remembered, work);
    let highest = highest(&statements);
    let (location, holder, epoch) = match highest {
        Some(epoch) => {
            let top: Vec<_> = work
                .each(&statements)
                .filter(|statement| statement.epoch == epoch)
                .collect();
            let (location, holder) = compare(paired, &top);
            (location, holder, holder.is_some().then_some(epoch))
        }
        None => {
            let (location, holder) = without_statement(fonso, paired, &answers, work);
            (location, holder, None)
        }
    };
    let run = match (&location, holder) {
        (_, Some(holder)) => paired[holder].running.get(fonso).copied(),
        (Location::NotRunning, None) => paired
            .iter()
            .find_map(|computer| computer.running.get(fonso).copied()),
        _ => None,
    };
    let place = match (&location, holder) {
        (_, Some(holder)) => answers[holder]
            .filter(|answer| answer.status == PlaceStatus::HeldHere && !answer.is_resting()),
        (Location::Resting(key), None) => statements.iter().find_map(|statement| {
            (statement.says == Says::Resting
                && Some(statement.epoch) == highest
                && paired[statement.by].computer.key == *key)
                .then_some(statement.answer)
                .flatten()
        }),
        (Location::Archived | Location::Elsewhere { .. }, None) => {
            let mut top = statements
                .iter()
                .filter(|statement| Some(statement.epoch) == highest);
            top.find_map(|statement| statement.answer)
        }
        _ => None,
    };
    Found {
        location,
        holder,
        epoch,
        run,
        place,
        claims,
    }
}

/// All statements about one Fonso.
fn collect<'a, C: Carried>(
    paired: &[Indexed<'a, C>],
    answers: &[Option<&'a Place<C::Place>>],
    remembered: &Claims,
    work: &Work,
) -> Vec<Statement<'a, C>> {
    let mut statements = Vec::new();
    for (by, answer) in work.each(answers.iter().enumerate()) {
        let Some(answer) = answer.filter(|answer| !answer.stale) else {
            continue;
        };
        let says = if answer.is_resting() {
            Says::Resting
        } else if !answer.speaks_of_a_move() {
            continue;
        } else {
            match answer.status {
                PlaceStatus::HeldHere => Says::On(by),
                PlaceStatus::HeldElsewhere => {
                    match paired_with_box(paired, answer.holder_box.as_ref(), work) {
                        // It says that it doesn't have the Fonso, and names itself as the one that has it. That says nothing.
                        Some(holder) if holder == by => continue,
                        Some(holder) => Says::On(holder),
                        None => Says::NotHere(answer.holder_box.as_ref()),
                    }
                }
                PlaceStatus::Archived => Says::Archived,
                PlaceStatus::Other => Says::Unclear,
                PlaceStatus::Unclaimed => continue,
            }
        };
        statements.push(Statement {
            epoch: answer.epoch,
            by,
            says,
            answer: Some(answer),
        });
    }

    // What a computer that isn't sure says about itself counts only on the ground of what was certain before: by its
    // own word in the memory, or by the word of another one just now.
    let certain = statements.len();
    for (by, computer) in work.each(paired.iter().enumerate()) {
        let in_memory = remembered.get(&computer.computer.key).copied();
        let answer = answers[by];
        if answer.is_some_and(|answer| !answer.stale) {
            continue;
        }
        let claim = answer.and_then(|answer| {
            let told = work
                .each(&statements[..certain])
                .filter_map(|statement| (statement.says == Says::On(by)).then_some(statement.epoch))
                .max();
            let rest_could_have_ended = match in_memory {
                Some(Claim::Resting(epoch)) => told.is_some_and(|told| told > epoch),
                _ => true,
            };
            let claim = if answer.is_resting() {
                Claim::Resting(answer.epoch)
            } else if answer.status == PlaceStatus::HeldHere
                && answer.speaks_of_a_move()
                && rest_could_have_ended
            {
                Claim::Held(answer.epoch)
            } else {
                return None;
            };
            let confirmed = told.max(in_memory.map(Claim::epoch));
            stale_claim_counts(claim.epoch(), confirmed).then_some((claim, Some(answer)))
        });
        // A missing or unsure answer cannot end a known rest. In particular, an old "held here" read before the rest
        // must not supply a destination just because the resting computer has not caught up yet.
        let claim = claim.or_else(|| {
            in_memory
                .filter(|claim| {
                    matches!(claim, Claim::Resting(_))
                        || computer.computer.places.is_none()
                        || answer.is_some_and(has_just_started)
                })
                .map(|claim| (claim, None))
        });
        if let Some((claim, answer)) = claim {
            statements.push(Statement {
                epoch: claim.epoch(),
                by,
                says: match claim {
                    Claim::Held(_) => Says::On(by),
                    Claim::Resting(_) => Says::Resting,
                },
                answer,
            });
        }
    }
    statements
}

/// Whether a computer's unsure "here" counts: only when it's known to have had the Fonso, and only at the same number
/// or a higher one.
///
/// Among computers that share their Fonsos, the number of a Fonso's moves only rises. It begins again when a computer
/// joins others, and it's 0 when it stops sharing. So a lower number that isn't sure says nothing, while a sure one of the
/// same computer puts an end to what was remembered of it, however low it is; see [`remember`].
fn stale_claim_counts(epoch: i64, confirmed: Option<i64>) -> bool {
    confirmed.is_some_and(|confirmed| epoch >= confirmed)
}

/// Whether the computer answers from the first moments after its start, when it hasn't looked at its own records yet.
/// It then says "unclaimed" about every Fonso, also about those it has. That is no more than not having answered.
fn has_just_started<T>(answer: &Place<T>) -> bool {
    answer.stale && !answer.known && answer.status == PlaceStatus::Unclaimed && !answer.is_resting()
}

/// The paired computer with this box id, if there is exactly one.
fn paired_with_box<C: Carried>(
    paired: &[Indexed<C>],
    box_id: Option<&BoxId>,
    work: &Work,
) -> Option<usize> {
    let box_id = box_id?;
    let mut matching = work
        .each(paired.iter().enumerate())
        .filter(|(_, computer)| computer.computer.box_id.as_ref() == Some(box_id))
        .map(|(index, _)| index);
    let first = matching.next();
    if matching.next().is_some() {
        None
    } else {
        first
    }
}

/// The number that decides.
///
/// A sure answer with a higher number always ends an older claim, also an "elsewhere" against the "here" of a computer
/// that is silent.
fn highest<C: Carried>(statements: &[Statement<C>]) -> Option<i64> {
    statements.iter().map(|statement| statement.epoch).max()
}

/// The place that all statements at the highest number agree on.
fn compare<C: Carried>(paired: &[Indexed<C>], top: &[&Statement<C>]) -> (Location, Option<usize>) {
    if top.iter().any(|statement| statement.says == Says::Unclear) {
        return (Location::Unknown, None);
    }
    let archived = top
        .iter()
        .filter(|statement| statement.says == Says::Archived)
        .count();
    if archived > 0 {
        return (
            if archived == top.len() {
                Location::Archived
            } else {
                Location::Unknown
            },
            None,
        );
    }
    let resting: HashSet<_> = top
        .iter()
        .filter_map(|statement| (statement.says == Says::Resting).then_some(statement.by))
        .collect();
    // At the same epoch a sure "here" wins over a rest and over copies that only repeat where the resting Fonso was.
    // The usual agreement check still applies to every independent claim.
    let sure_here = |statement: &Statement<C>| {
        statement.says == Says::On(statement.by)
            && statement.answer.is_some_and(|answer| !answer.stale)
    };
    let live_wins = !resting.is_empty() && top.iter().any(|statement| sure_here(statement));
    let counts = |statement: &&Statement<C>| {
        !live_wins
            || match statement.says {
                Says::Resting => false,
                Says::On(holder) if !sure_here(statement) => !resting.contains(&holder),
                _ => true,
            }
    };
    let mut named =
        top.iter()
            .copied()
            .filter(counts)
            .filter_map(|statement| match statement.says {
                Says::On(holder) => Some(holder),
                Says::Resting => Some(statement.by),
                _ => None,
            });
    let Some(holder) = named.next() else {
        return (elsewhere(paired, top), None);
    };
    let could_be_holder = |statement: &Statement<C>| match statement.says {
        Says::On(other) => other == holder,
        Says::Resting => statement.by == holder,
        Says::NotHere(box_id) => {
            let its_box = paired[holder].computer.box_id.as_ref();
            statement.by != holder && (box_id.is_none() || its_box.is_none() || box_id == its_box)
        }
        Says::Archived | Says::Unclear => false,
    };
    if top.iter().copied().filter(counts).all(could_be_holder) {
        if !live_wins && resting.contains(&holder) {
            return (Location::Resting(paired[holder].computer.key.clone()), None);
        }
        (
            Location::On(paired[holder].computer.key.clone()),
            Some(holder),
        )
    } else {
        (Location::Unknown, None)
    }
}

/// The place when everybody only says "not here".
///
/// `holder_name` is only for showing: names change, and two computers can have the same.
fn elsewhere<C: Carried>(paired: &[Indexed<C>], top: &[&Statement<C>]) -> Location {
    let mut boxes = top.iter().filter_map(|statement| match statement.says {
        Says::NotHere(box_id) => box_id,
        _ => None,
    });
    let box_id = boxes.next();
    if boxes.any(|other| Some(other) != box_id) {
        return Location::Unknown;
    }
    let is_another = |computer: &Indexed<C>| {
        let its_box = computer.computer.box_id.as_ref();
        its_box.is_some_and(|its| Some(its) != box_id)
    };
    Location::Elsewhere {
        name: top
            .iter()
            .find_map(|statement| statement.answer?.holder_name.clone()),
        not_paired: box_id.is_some() && paired.iter().all(is_another),
    }
}

/// The place of a Fonso that nobody makes a statement about.
fn without_statement<C: Carried>(
    fonso: &FonsoId,
    paired: &[Indexed<C>],
    answers: &[Option<&Place<C::Place>>],
    work: &Work,
) -> (Location, Option<usize>) {
    let on = |index: usize| {
        (
            Location::On(paired[index].computer.key.clone()),
            Some(index),
        )
    };
    // With one paired computer there is no other place to think of, as long as that one doesn't say anything else. It
    // counts for a Fonso that has stopped as well: its page and its chat are read from there.
    if let [only] = paired
        && (hasnt_said_where(only.computer)
            || answers
                .iter()
                .flatten()
                .all(|answer| answer.status == PlaceStatus::Unclaimed && !answer.is_resting()))
    {
        return on(0);
    }
    // It has never moved when all who know it say so. A single other answer means that a move has touched it.
    let mut known = work.each(answers).flatten().peekable();
    if known.peek().is_none()
        || !known.all(|answer| answer.status == PlaceStatus::Unclaimed && !answer.is_resting())
    {
        return (Location::Unknown, None);
    }
    let rows = || paired.iter().map(|computer| computer.running.get(fonso));
    let mut running = work
        .each(rows().enumerate())
        .filter(|(_, row)| row.is_some_and(|row| row.running));
    match (running.next(), running.next()) {
        (Some((index, _)), None) => on(index),
        (Some(_), Some(_)) => (Location::Unknown, None),
        (None, _) => {
            let all_read = paired.iter().all(|computer| {
                computer.computer.places.is_some() && computer.computer.running.is_some()
            });
            let stopped = all_read && rows().flatten().next().is_some();
            (
                if stopped {
                    Location::NotRunning
                } else {
                    Location::Unknown
                },
                None,
            )
        }
    }
}

/// Whether the only paired computer hasn't answered yet where its Fonsos are. Until then it has every Fonso it lists.
///
/// It's asked also when it's the only one, because a Fonso can have moved to a computer that this phone isn't paired with.
fn hasnt_said_where<C: Carried>(only: &Computer<C>) -> bool {
    only.places.is_none()
}

/// Keeps each computer's evidence separately. A rest and a live claim at the same epoch aren't interchangeable.
fn remember<C: Carried>(
    paired: &[Indexed<C>],
    answers: &[Option<&Place<C::Place>>],
    statements: &[Statement<C>],
    mut claims: Claims,
    work: &Work,
) -> Claims {
    for (index, computer) in work.each(paired.iter().enumerate()) {
        let sure = answers[index].filter(|answer| !answer.stale);
        let told = work
            .each(statements)
            // A computer knows best about itself, unless the other one speaks about a later move.
            .filter(|statement| {
                statement.by == index || sure.is_none_or(|sure| statement.epoch > sure.epoch)
            })
            .filter_map(|statement| match statement.says {
                Says::On(holder) if holder == index => Some(Claim::Held(statement.epoch)),
                Says::Resting if statement.by == index => Some(Claim::Resting(statement.epoch)),
                _ => None,
            });
        // A sure answer of its own puts an end to what was remembered. Without one, the number only rises: another
        // computer may still speak about an earlier move.
        let before = claims
            .remove(&computer.computer.key)
            .filter(|_| sure.is_none());
        let newest = told
            .chain(before)
            .max_by_key(|claim| (claim.epoch(), matches!(claim, Claim::Resting(_))));
        if let Some(claim) = newest {
            claims.insert(computer.computer.key.clone(), claim);
        }
    }
    claims
}
