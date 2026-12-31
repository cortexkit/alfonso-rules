use approval_words::outside;
use phone_permissions::{
    AllowedState, ComputerKey, Effect, Elsewhere, Ends, EndsWith, HolderKey, Kept, Mail, MailTo,
    NotHere, NotRevoked, Offer, Place, PlaceState, RemovalState, Row, RowKey, Seen, SignedChange,
    SignedState, StoppedBy, Waiting,
};
use sentences::{Filling, Of};

use super::Around;
use crate::names::FillSentence;
use crate::{
    App, Language, Millis, Reading, Reason, Sentence, Timed, names, words::permissions as w,
};

/// App-written lines beside the computer's own description of a permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowSays {
    /// What the permission is about.
    pub title: Reading,
    /// The visible lines, in order.
    pub lines: Vec<Line>,
    /// The commands offered by the rules.
    pub buttons: Vec<Button>,
    /// When to ask for these words again, without polling the clock.
    pub changes_at: Option<Millis>,
}

/// How a line stands on the row, for styling rather than deciding whether to show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// What the permission covers.
    Scope,
    /// Who has it, whether it allows, or broad access.
    Status,
    /// The computers for which it can count.
    Places,
    /// Limits on request methods.
    Limits,
    /// When it ends by itself.
    Ends,
    /// What is going on with it.
    Stands,
    /// Something the person needs to know before acting.
    Warning,
    /// A problem given by a computer, or the name beside it.
    Problem,
}

/// One line on the row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What sort of line it is.
    pub role: Role,
    /// App words or what a computer said, kept apart.
    pub says: Reading,
    /// The row to open if the person wants to see the related refusal.
    pub leads_to: Option<RowKey>,
    /// Why it's so, by the word of the computers. Only beside what a revoke has ended with. There can be several, because one line can
    /// speak about several computers.
    pub reasons: Vec<Reason>,
}

impl Line {
    fn app(role: Role, says: Sentence) -> Self {
        Self {
            role,
            says: Reading::app(says),
            leads_to: None,
            reasons: Vec::new(),
        }
    }
    fn filed(role: Role, says: Reading) -> Self {
        Self {
            role,
            says,
            leads_to: None,
            reasons: Vec::new(),
        }
    }
    fn stopped(says: Sentence, by: Option<&StoppedBy>) -> Self {
        Self {
            leads_to: match by {
                Some(StoppedBy::Refusal(other)) => Some(other.row.clone()),
                _ => None,
            },
            ..Self::app(Role::Warning, says)
        }
    }
    fn because(self, reasons: Vec<Reason>) -> Self {
        Self { reasons, ..self }
    }
}

/// The action behind a row button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Ask about ending the permission.
    Revoke,
    /// Ask about removing the refusal.
    AllowAgain,
    /// Ask about confirming the permission for this computer.
    Confirm(ComputerKey),
}

/// A row button and whether its action is already under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// What a tap opens.
    pub command: Command,
    /// What stands on the button.
    pub words: Sentence,
    /// Whether the person has already acted and waits for the result.
    pub under_way: bool,
}

/// The lines about one copy of the permission. Its problem text stays in the original place.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PlaceWords {
    /// How old this computer's information is, naming it if it hasn't answered.
    pub seen: Option<Sentence>,
    /// A removal or confirmation status, unless it has nothing to add to the row.
    pub status: Option<Sentence>,
    /// The refusal that keeps this from counting, if any.
    pub stopped: Option<Sentence>,
    /// Why this doesn't count here yet.
    pub waiting: Option<Sentence>,
    /// A separate label for each computer tracked by a kept removal.
    pub removal: Vec<Sentence>,
    /// A heading beside the computer's own problem, not part of its wording.
    pub says: Option<Sentence>,
    /// The confirmation button, only when this computer offers it.
    pub confirm: Option<Sentence>,
}

/// All the app's lines for one permission or refusal.
pub fn row(row: &Row, around: &Around<'_>) -> RowSays {
    let app = around.app;
    let l = app.language;
    let name = match &row.holder {
        HolderKey::Fonso(id) | HolderKey::FonsoAndWorkers(id) => (app.fonso)(id.as_str()),
        _ => None,
    };
    let fonso = || names::fonso(l, name.as_deref(), None);
    // A row-wide "Revoked" is stronger than the status of any one copy. Require the
    // rules' revoked flag and a current removal status at every place, and never hide an outside copy.
    let all_gone = row.revoked
        && row.elsewhere.is_empty()
        && !row.places.is_empty()
        && row.places.iter().all(|p| {
            matches!(p.seen, Seen::WithTheList)
                && matches!(
                    p.state,
                    PlaceState::Revoked { .. } | PlaceState::Kept(Kept::Everywhere { .. })
                )
        });
    let status = all_gone.then(|| {
        if row.effect == Effect::Allowed
            && row
                .places
                .iter()
                .any(|p| matches!(p.state, PlaceState::Revoked { stopping: true, .. }))
        {
            if had_several(row) {
                w::perm_revoked_everywhere_stopping(l)
            } else {
                w::perm_revoked_stopping(l)
            }
        } else if !had_several(row) {
            removed(l, row.effect)
        } else if row.effect == Effect::Allowed {
            w::perm_revoked_everywhere(l)
        } else {
            w::perm_removed_everywhere(l)
        }
    });
    let alike = stopped_alike(row);
    let names = row
        .places
        .iter()
        .filter(|p| alike || is_plain(p))
        .map(|p| names::computer_alone(l, &p.computer));
    let where_ = if around.several_computers
        && row.everywhere
        && row.elsewhere.is_empty()
        && !row.places.is_empty()
        && row.places.iter().all(|p| {
            matches!(p.seen, Seen::WithTheList)
                && (alike || matches!(p.state, PlaceState::Allowed) && is_plain(p))
        }) {
        Some(w::perm_all_computers(l))
    } else {
        names::commas(l, names).map(|name| names::alone(l, name))
    };
    let read = row.read.as_ref();
    let title = Reading::filed(read.and_then(|r| r.subject.as_ref()), row.subject.as_str());
    let mut lines = Vec::new();
    if row.effect == Effect::Allowed && row.broad {
        lines.push(Line::app(Role::Status, w::perm_broad(l)));
    }
    if let Some(held) = &row.held_by {
        lines.push(Line::filed(Role::Status, Reading::own(held.as_str())));
    }
    if row.through_worker {
        lines.push(Line::app(Role::Status, w::one_worker(l, fonso())));
    }
    let scope = row
        .line
        .as_ref()
        .map(|one| (one, read.and_then(|r| r.line.as_ref())))
        .or_else(|| {
            if matches!(row.mail, Some(Mail::Rule(_))) {
                None
            } else {
                row.sentence
                    .as_ref()
                    .map(|one| (one, read.and_then(|r| r.scope.as_ref())))
            }
        });
    if let Some((one, paragraphs)) = scope {
        lines.push(Line::filed(
            Role::Scope,
            Reading::filed(paragraphs, one.as_str()),
        ));
    }
    if let Some(rule) = &row.mail {
        lines.extend(
            mail(rule, app, false)
                .into_iter()
                .map(|one| Line::app(Role::Scope, one)),
        );
    }
    lines.extend(
        outside::methods(l, row.methods.iter().map(AsRef::as_ref))
            .map(|one| Line::app(Role::Limits, one)),
    );
    match row.effect {
        Effect::Refused if !all_gone => lines.push(Line::app(Role::Status, w::perm_refused(l))),
        Effect::Unknown => lines.push(Line::app(Role::Status, w::perm_effect_unknown(l))),
        _ => {}
    }
    lines.extend(where_.map(|one| Line::app(Role::Places, one)));
    let end = ends(row.ends, around.now, l);
    let changes_at = end.as_ref().and_then(|end| end.changes_at);
    lines.extend(end.map(|one| Line::app(Role::Ends, one.words)));
    if let (Some(now), Some(old)) = (&row.fonso_is_on, row.places.first()) {
        lines.push(Line::app(
            Role::Places,
            w::perm_left(
                l,
                names::computer(l, &old.computer),
                fonso(),
                names::computer(l, now),
            ),
        ));
    }
    if !row.counts {
        lines.push(Line::app(Role::Warning, w::perm_doesnt_count(l)));
    }
    let places: Vec<_> = row
        .places
        .iter()
        .map(|p| place_words(p, row, all_gone, alike, around))
        .collect();
    let shared_status = shared_status(row, around);
    lines.extend(
        places
            .iter()
            .filter_map(|p| p.seen.clone())
            .map(|one| Line::app(Role::Warning, one)),
    );
    lines.extend(status.or_else(|| shared_status.clone()).map(|one| {
        let all = row.places.iter().flat_map(|place| reasons(place, row));
        Line::app(Role::Stands, one).because(all.collect())
    }));
    for (place, says) in row.places.iter().zip(&places) {
        let role = if matches!(
            place.state,
            PlaceState::NotKnown
                | PlaceState::NotReached
                | PlaceState::Kept(Kept::Failed { .. } | Kept::Unreadable)
        ) {
            Role::Warning
        } else {
            Role::Stands
        };
        if shared_status.is_none() {
            let line = |one| Line::app(role, one).because(reasons(place, row));
            lines.extend(says.status.clone().map(line));
        }
        lines.extend(says.removal.iter().cloned().map(|one| Line::app(role, one)));
    }
    let mut pending = Vec::new();
    for place in &row.places {
        if let PlaceState::Pending {
            message: Some(message),
            ..
        } = &place.state
            && !pending.contains(&message)
        {
            pending.push(message);
            lines.push(Line::filed(Role::Stands, Reading::own(message.as_str())));
        }
    }
    for (place, says) in row.places.iter().zip(&places) {
        if !place.can_confirm && !matches!(place.state, PlaceState::Signed { .. }) {
            lines.extend(says.waiting.clone().map(|one| Line::app(Role::Stands, one)));
        }
    }
    lines.extend(still_counts(row, l).map(|one| Line::app(Role::Warning, one)));
    lines.extend(
        row.elsewhere
            .iter()
            .map(|one| Line::app(Role::Places, elsewhere(one, row.effect, app, false))),
    );
    let mut buttons = Vec::new();
    match row.offer {
        Offer::Revoke => buttons.push(Button {
            command: Command::Revoke,
            words: w::perm_revoke(l),
            under_way: false,
        }),
        Offer::AllowAgain => buttons.push(Button {
            command: Command::AllowAgain,
            words: w::perm_again(l),
            under_way: false,
        }),
        Offer::OnComputer => lines.push(Line::app(Role::Stands, w::perm_on_computer(l))),
        Offer::Nothing => {}
    }
    if alike {
        if let Some(by) = row
            .places
            .first()
            .and_then(|first| first.stopped_by.as_ref())
        {
            lines.push(Line::stopped(stopped(by, l), Some(by)));
        }
    } else {
        for (place, says) in row.places.iter().zip(&places) {
            lines.extend(
                says.stopped
                    .clone()
                    .map(|one| Line::stopped(one, place.stopped_by.as_ref())),
            );
        }
    }
    for (place, says) in row.places.iter().zip(&places) {
        if let Some(words) = &says.confirm {
            lines.extend(says.waiting.clone().map(|one| Line::app(Role::Stands, one)));
            buttons.push(Button {
                command: Command::Confirm(place.computer.key.clone()),
                words: words.clone(),
                under_way: matches!(place.state, PlaceState::Signed { .. }),
            });
        }
    }
    for (place, says) in row.places.iter().zip(&places) {
        if let Some(problem) = &place.problem {
            lines.extend(says.says.clone().map(|one| Line::app(Role::Problem, one)));
            lines.push(Line::filed(
                Role::Problem,
                Reading::filed(place.read_problem.as_ref(), problem.as_str()),
            ));
        }
    }
    RowSays {
        title,
        lines,
        buttons,
        changes_at,
    }
}

/// The reason that a computer gave with what became of a revoke.
fn reasons(place: &Place, row: &Row) -> Vec<Reason> {
    let why = match &place.state {
        PlaceState::Revoked { why, .. }
        | PlaceState::Pending { why, .. }
        | PlaceState::NotRevoked(_, why) => why.as_ref(),
        PlaceState::Allowed
        | PlaceState::Revoking { .. }
        | PlaceState::NotKnown
        | PlaceState::NotReached
        | PlaceState::Kept(_)
        | PlaceState::Signed { .. } => None,
    };
    Reason::list(why, &place.computer, Some(&row.module.id))
}

fn ends(ends: Ends, now: Millis, lang: Language) -> Option<Timed> {
    if ends.over || ends.at.is_some_and(|at| at <= now) {
        return Some(w::perm_time_over(lang).into());
    }
    let with = ends.with.map(|with| match with {
        EndsWith::Worker => w::perm_until_worker(lang),
        EndsWith::FlowVersion => outside::while_installed(lang),
        EndsWith::Itself => w::perm_by_itself(lang),
    });
    let Some(at) = ends.at else {
        return with.map(Into::into);
    };
    let words = match with {
        None => outside::until(lang, at),
        Some(with) => names::join(lang, with, w::perm_latest(lang, Filling::time(at))),
    };
    Some(Timed {
        words,
        changes_at: Some(at),
    })
}

/// Whether more than one computer is known to have had it. Only then "on all computers" says something.
fn had_several(row: &Row) -> bool {
    let in_its_record =
        |p: &Place| matches!(&p.state, PlaceState::Kept(Kept::Everywhere { on }) if on.len() > 1);
    row.places.len() > 1 || row.places.iter().any(in_its_record)
}

fn place_words(
    place: &Place,
    row: &Row,
    all_gone: bool,
    alike: bool,
    around: &Around<'_>,
) -> PlaceWords {
    let l = around.app.language;
    let computer = || names::computer(l, &place.computer);
    let prefix = |words| w::perm_state_on(l, computer(), words);
    let seen = match place.seen {
        Seen::WithTheList => None,
        // A computer that didn't answer always gets its own name, even if it is the only one.
        Seen::NotSince(Some(at)) => Some(prefix(w::perm_not_since(l, Filling::time(at)).fill())),
        Seen::NotSince(None) => Some(prefix(w::perm_not_checked(l).fill())),
    };
    // The row has said it for all of them.
    let status = if all_gone {
        None
    } else {
        status(place, row, around)
            .map(|(words, named)| if named { words } else { prefix(words.fill()) })
    };
    let stopped = (!alike)
        .then(|| {
            place.stopped_by.as_ref().map(|by| {
                let line = stopped(by, l);
                if row.places.len() == 1 && row.elsewhere.is_empty() && is_plain(place) {
                    line
                } else {
                    prefix(line.fill())
                }
            })
        })
        .flatten();
    PlaceWords {
        seen,
        status,
        stopped,
        waiting: place.waiting.map(|waiting| match waiting {
            Waiting::NeedsCheck => w::perm_needs_confirm(l, computer()),
            Waiting::Other => w::perm_not_counting_yet(l, computer()),
        }),
        removal: removals(place, row.effect, l),
        says: ((place.problem.is_some()
            || place.read_problem.is_some()
            || matches!(
                &place.state,
                PlaceState::Pending {
                    message: Some(_),
                    ..
                }
            ))
            && (row.places.len() > 1 || !is_plain(place)))
        .then(|| w::perm_says(l, computer())),
        confirm: place.can_confirm.then(|| w::perm_confirm(l)),
    }
}

fn stopped(by: &StoppedBy, lang: Language) -> Sentence {
    match by {
        StoppedBy::Refusal(other) => {
            let words = other.words.as_str();
            let said = names::actions(lang, words, other.names_actions)
                .map_or_else(|| words.to_owned(), |said| sentences::text(&said));
            Filling::quote(lang, &said, None).map_or_else(
                || w::perm_stopped_by_other(lang),
                |quote| w::perm_stopped_by(lang, quote),
            )
        }
        StoppedBy::Another => w::perm_stopped_by_other(lang),
    }
}

fn shared_status(row: &Row, around: &Around<'_>) -> Option<Sentence> {
    if row.places.len() < 2 || !row.elsewhere.is_empty() {
        return None;
    }
    let mut places = row.places.iter();
    let first = places.next()?;
    let line = |place: &Place| {
        if place.seen != Seen::WithTheList
            || matches!(
                place.state,
                PlaceState::Revoked { .. } | PlaceState::Kept(_)
            )
        {
            return None;
        }
        status(place, row, around).and_then(|(words, named)| (!named).then_some(words))
    };
    // Omit the names only when the very same status is known for every computer.
    let same = line(first)?;
    places
        .all(|place| line(place).as_ref() == Some(&same))
        .then_some(same)
}

/// Whether the permission surely lets something happen on this computer now, by the computer's own newest list.
fn is_still_allowed(place: &Place, row: &Row, now: Millis) -> bool {
    row.effect == Effect::Allowed
        && place.seen == Seen::WithTheList
        && !is_held_back(place)
        && !is_over(row, now)
}

/// Whether the permission can still let something happen on this computer, unless it was revoked. What held it back in an old list needn't
/// do so any more.
fn may_be_allowed(place: &Place, row: &Row, now: Millis) -> bool {
    !(place.seen == Seen::WithTheList && is_held_back(place)) && !is_over(row, now)
}

fn is_held_back(place: &Place) -> bool {
    place.stopped_by.is_some() || place.waiting.is_some()
}

fn is_over(row: &Row, now: Millis) -> bool {
    row.ends.over || row.ends.at.is_some_and(|at| at <= now)
}

fn status(place: &Place, row: &Row, around: &Around<'_>) -> Option<(Sentence, bool)> {
    let (l, effect) = (around.app.language, row.effect);
    let computer = || names::computer(l, &place.computer);
    let only_here = row.removed_only_on.as_ref() == Some(&place.computer.key);
    let revoked_here = || {
        if only_here {
            w::perm_revoked_only_here(l, computer())
        } else {
            w::perm_revoked_here(l, computer())
        }
    };
    let removed_here = || {
        if only_here {
            w::perm_removed_only_here(l, computer())
        } else {
            w::perm_removed_here(l, computer())
        }
    };
    let refusal = effect == Effect::Refused;
    let line = match &place.state {
        PlaceState::Allowed => return None,
        PlaceState::Revoking {
            asks_the_person: true,
        } => outside::verifying(l),
        PlaceState::Revoking {
            asks_the_person: false,
        } if refusal => outside::sending(l),
        PlaceState::Revoking { .. } => w::perm_revoking(l),
        PlaceState::Revoked { stopping, .. } if effect == Effect::Allowed => {
            return Some((
                if *stopping && only_here {
                    w::perm_revoked_stopping_only_on(l, computer())
                } else if *stopping {
                    w::perm_revoked_stopping_on(l, computer())
                } else {
                    revoked_here()
                },
                true,
            ));
        }
        PlaceState::Revoked { .. } => return Some((removed_here(), true)),
        PlaceState::Pending { .. } if refusal => {
            return Some((w::perm_again_pending(l, computer()), true));
        }
        PlaceState::Pending { .. } => w::perm_pending(l),
        PlaceState::NotKnown if refusal => w::perm_again_not_known(l),
        PlaceState::NotKnown if may_be_allowed(place, row, around.now) => w::perm_not_known(l),
        PlaceState::NotKnown => w::perm_not_known_only(l),
        PlaceState::NotReached => {
            return Some((
                if refusal {
                    w::perm_again_not_reached(l, computer())
                } else {
                    w::perm_not_reached(l, computer())
                },
                true,
            ));
        }
        PlaceState::NotRevoked(why, _) => match why {
            NotRevoked::NotVerified => w::perm_not_verified(l),
            NotRevoked::RowChanged => w::perm_changed(l),
            NotRevoked::Unavailable => return Some((w::perm_unavailable(l, computer()), true)),
            NotRevoked::Refused { .. } if refusal => w::perm_again_not(l),
            NotRevoked::Refused { .. } if is_still_allowed(place, row, around.now) => {
                w::perm_not_revoked(l)
            }
            NotRevoked::Refused { .. } => w::perm_not_revoked_only(l),
        },
        PlaceState::Kept(kept) => {
            // The kept record reports on its own scope, not necessarily every place on the merged row.
            let words = match kept {
                Kept::Here | Kept::Everywhere { .. } => {
                    if effect == Effect::Allowed {
                        revoked_here()
                    } else {
                        removed_here()
                    }
                }
                Kept::Removing { .. } => {
                    if effect == Effect::Allowed {
                        w::perm_revoking_elsewhere(l, computer())
                    } else {
                        w::perm_removing(l, computer())
                    }
                }
                Kept::Failed { on } => {
                    // The computers of this list stand right below the sentence, each with its state.
                    let is_left = on.iter().any(|one| !one.state.is_over());
                    match (effect == Effect::Allowed, is_left) {
                        (true, true) => w::perm_revoked_failed(l, computer()),
                        (true, false) => w::perm_revoked_not_confirmed(l, computer()),
                        (false, true) => w::perm_removed_failed(l, computer()),
                        (false, false) => w::perm_removed_not_confirmed(l, computer()),
                    }
                }
                Kept::Unreadable => {
                    return Some((
                        if refusal {
                            w::perm_removal_unreadable(l)
                        } else {
                            w::perm_revoke_unreadable(l)
                        },
                        false,
                    ));
                }
            };
            return Some((words, true));
        }
        PlaceState::Signed { change, state } => match (change, state) {
            (_, SignedState::UnderWay) => outside::sending(l),
            (SignedChange::Confirm, SignedState::Telling) => {
                return Some((w::perm_signed_confirmed(l, computer()), true));
            }
            (SignedChange::AllowAgain, SignedState::Telling) => w::perm_signed_again(l),
            (_, SignedState::Unsure) => w::perm_signed_unsure(l),
            (_, SignedState::NotKnown) => w::perm_signed_not_known(l),
            (SignedChange::Confirm, SignedState::Refused) => {
                return Some((w::perm_signed_not_confirmed(l, computer()), true));
            }
            (SignedChange::AllowAgain, SignedState::Refused) => w::perm_again_not(l),
            // It never arrived and doesn't go again, so everything is as before.
            (_, SignedState::NotReached) => {
                return Some((w::perm_ask_no_answer(l, computer()), true));
            }
        },
    };
    Some((line, false))
}

fn removed(l: Language, effect: Effect) -> Sentence {
    match effect {
        Effect::Allowed => w::perm_revoked(l),
        Effect::Refused | Effect::Unknown => w::perm_state_removed(l),
    }
}

fn removals(place: &Place, effect: Effect, l: Language) -> Vec<Sentence> {
    let at = |computer, line: Sentence| {
        w::perm_state_on(l, names::which(l, computer, false), line.fill())
    };
    match &place.state {
        PlaceState::Kept(Kept::Removing { on } | Kept::Everywhere { on }) => on
            .iter()
            .map(|one| {
                let line = match one.state {
                    RemovalState::Removed => removed(l, effect),
                    RemovalState::Queued => w::perm_state_queued(l),
                    RemovalState::Pending if effect == Effect::Allowed => w::perm_state_revoking(l),
                    RemovalState::Pending => w::perm_state_pending(l),
                    RemovalState::NotConfirmed => w::perm_state_not_confirmed(l),
                    RemovalState::Other => w::perm_state_other(l),
                };
                at(&one.computer, line)
            })
            .collect(),
        PlaceState::Kept(Kept::Failed { on }) => on
            .iter()
            .map(|one| {
                let line = match one.state {
                    AllowedState::Active => w::perm_state_active(l),
                    AllowedState::Removed => removed(l, effect),
                    AllowedState::Expired => w::perm_state_expired(l),
                    AllowedState::Replaced => w::perm_state_replaced(l),
                    AllowedState::Queued => w::perm_state_queued(l),
                    AllowedState::Pending if effect == Effect::Allowed => w::perm_state_revoking(l),
                    AllowedState::Pending => w::perm_state_changing(l),
                    AllowedState::NotConfirmed => w::perm_state_not_confirmed(l),
                    AllowedState::Refused => w::perm_state_refused(l),
                    AllowedState::Other => w::perm_state_other(l),
                };
                at(&one.computer, line)
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub(super) fn elsewhere(one: &Elsewhere, effect: Effect, app: &App<'_>, asked: bool) -> Sentence {
    let l = app.language;
    let place = names::which(l, &one.computer, asked);
    if one.why == NotHere::NotThereYet {
        return w::perm_state_on(l, place, w::perm_state_not_there_yet(l).fill());
    }
    let status = match (effect, one.state) {
        (Effect::Allowed, AllowedState::Active) => w::perm_also_allowed(l),
        (Effect::Refused, AllowedState::Active) => w::perm_also_denied(l),
        // A report from another computer that a change is pending is not permission.
        _ => w::perm_state_other(l),
    };
    let reason = match one.why {
        NotHere::NotPaired if (effect, one.state) == (Effect::Allowed, AllowedState::Active) => {
            w::perm_elsewhere_not_paired_allowed(l, app.device.into())
        }
        NotHere::NotPaired if (effect, one.state) == (Effect::Refused, AllowedState::Active) => {
            w::perm_elsewhere_not_paired_refused(l, app.device.into())
        }
        NotHere::NotPaired => w::perm_elsewhere_not_paired(l, app.device.into()),
        NotHere::NotRead => w::perm_elsewhere_not_read(l, app.device.into()),
        NotHere::NotKnown => w::perm_elsewhere_not_known(l, app.device.into()),
        NotHere::NotThereYet => return status,
    };
    w::state_with_reason(
        l,
        reason.fill(),
        w::perm_state_on(l, place, status.fill()).fill(),
    )
}

pub(super) fn mail(mail: &Mail, app: &App<'_>, asked: bool) -> Vec<Sentence> {
    let l = app.language;
    let address = |text| Filling::name(text, Of::Address, None);
    match mail {
        Mail::Unreadable { id } => {
            let mut lines = vec![w::perm_mail_unreadable(l)];
            lines.extend(address(id).map(|id| w::perm_mail_rule_id(l, id)));
            lines
        }
        Mail::Rule(rule) => {
            let mut lines = Vec::new();
            lines.extend(address(&rule.account).map(|one| w::perm_mail_account(l, one)));
            lines.extend(
                rule.from
                    .iter()
                    .filter_map(|one| Filling::name(one, Of::Address, None))
                    .map(|one| w::perm_mail_from(l, one)),
            );
            let recipient = match &rule.to {
                MailTo::Address(one) => {
                    Filling::name(one, Of::Address, None).map(|one| w::perm_mail_to(l, one))
                }
                MailTo::AnyoneAt(domain) => Filling::name(domain, Of::Address, None)
                    .map(|one| w::perm_mail_to(l, w::perm_mail_anyone_at(l, one).fill())),
                MailTo::Anyone => Some(w::perm_mail_to(l, w::perm_mail_anyone(l).fill())),
                MailTo::RepliesTo(one) => {
                    Filling::name(one, Of::Address, None).map(|one| w::perm_mail_replies(l, one))
                }
            };
            lines.push(recipient.unwrap_or_else(|| w::perm_mail_unreadable(l)));
            if let Some(from) = &rule.sent_from {
                let named = names::known(l, from, asked);
                let id = (asked && named.is_none())
                    .then(|| Filling::name(&from.short_id, Of::Address, None))
                    .flatten();
                lines.push(match (named, id) {
                    (Some(name), _) => w::perm_mail_sent_from(l, name),
                    (_, Some(id)) => w::perm_mail_sent_from_unknown_with_id(l, id),
                    _ => w::perm_mail_sent_from_unknown(l),
                });
            }
            if rule.reads_like_another {
                lines.push(w::perm_mail_same(l));
            }
            lines
        }
    }
}

fn is_plain(place: &Place) -> bool {
    !matches!(
        place.state,
        PlaceState::Revoked { .. } | PlaceState::Kept(_)
    ) && place.waiting.is_none()
        && place.stopped_by.is_none()
}

fn stopped_alike(row: &Row) -> bool {
    let Some(by) = row.places.first().and_then(|p| p.stopped_by.as_ref()) else {
        return false;
    };
    // Outside computers or an old list must not be included in a shared statement about a stop.
    row.elsewhere.is_empty()
        && row.places.iter().all(|p| {
            p.stopped_by.as_ref() == Some(by)
                && p.seen == Seen::WithTheList
                && p.waiting.is_none()
                && !matches!(p.state, PlaceState::Revoked { .. } | PlaceState::Kept(_))
        })
}

fn still_counts(row: &Row, lang: Language) -> Option<Sentence> {
    let mut list = Vec::new();
    let mut another = false;
    for place in &row.places {
        // A pending refusal says this itself; don't repeat it in the summary. Where nobody knows whether the change has arrived, nobody
        // knows either that it still counts.
        if is_plain(place)
            && match place.state {
                PlaceState::Revoking { .. } => true,
                PlaceState::Pending { .. } => row.effect != Effect::Refused,
                PlaceState::Signed {
                    change: SignedChange::AllowAgain,
                    state,
                } => matches!(
                    state,
                    SignedState::UnderWay | SignedState::Telling | SignedState::Unsure
                ),
                _ => false,
            }
        {
            list.push(names::computer(lang, &place.computer));
        }
        if let PlaceState::Kept(Kept::Removing { on }) = &place.state {
            for other in on.iter().filter(|one| one.state != RemovalState::Removed) {
                if let Some(name) = names::known(lang, &other.computer, false) {
                    if !list.contains(&name) {
                        list.push(name);
                    }
                } else {
                    another = true;
                }
            }
        }
    }
    if another && list.iter().any(Filling::is_unnamed) {
        list.push(names::another_computer(lang));
        another = false;
    }
    if another {
        Some(names::commas(lang, list).map_or_else(
            || w::perm_still_counts_another(lang),
            |one| w::perm_still_counts_and_another(lang, one),
        ))
    } else {
        names::listed(lang, list).map(|one| w::perm_still_counts(lang, one))
    }
}
