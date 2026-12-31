//! Words beside the computer's own account of an answer.

use approval_words::outside;
use phone_history::{
    Answer, By, Deleting, Deletion, Device as AnsweredOn, DeviceKind, Effect, Empty, EntryWording,
    Given, Missing, More, Named, Note, Page, Question, Row, What, Who, Whose,
};
use sentences::{Filling, Of};

use crate::{App, Heading, Language, Reading, Reason, Sentence, names, words::history as w};

/// Words around the list of answers, not the answers themselves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageSays {
    /// The page title.
    pub title: Sentence,
    /// The label and choices for who answered, in menu order.
    pub answered_by: (Sentence, Vec<(Whose, Sentence)>),
    /// Which Fonso is selected (or all Fonsos).
    pub fonso: Sentence,
    /// "All Fonsos", the first choice of that menu, also while one is chosen.
    pub all_fonsos: Sentence,
    /// The empty-list message, with the reset button only if it applies.
    pub empty: Option<(Sentence, Option<Sentence>)>,
    /// That older answers are on their way, when the rules say they are.
    pub older: Option<Sentence>,
    /// What is missing from the list.
    pub notes: Vec<Heading>,
    /// The menu label for each computer on which deletion is offered.
    pub delete: Vec<Sentence>,
}

/// The labels, empty state and notes around the list, including its offered actions.
pub fn page(page: &Page, app: &App<'_>) -> PageSays {
    let l = app.language;
    let empty = page.rows.is_empty().then(|| {
        if page.is_reading {
            return (w::history_reading(l), None);
        }
        match page.empty {
            Some(Empty::NothingYet) => (w::history_nothing(l), None),
            Some(Empty::NoneOfThese) => (w::history_none(l), Some(w::history_show_all(l))),
            None => (w::history_not_whole(l), None),
        }
    });
    PageSays {
        title: w::history_title(l),
        answered_by: (
            w::history_answered_by(l),
            vec![
                (Whose::You, w::history_you(l)),
                (Whose::YourFonsos, w::history_your_fonsos(l)),
                (Whose::Everybody, w::history_everybody(l)),
            ],
        ),
        fonso: page.choices.fonso.as_ref().map_or_else(
            || w::history_all_fonsos(l),
            |id| {
                let name = page
                    .fonsos
                    .iter()
                    .find(|one| &one.id == id)
                    .and_then(|one| one.name.as_deref());
                names::fonso_alone(l, name, id.as_str())
            },
        ),
        all_fonsos: w::history_all_fonsos(l),
        empty,
        older: match page.more {
            More::None | More::Can => None,
            More::Loading => Some(w::history_older(l)),
        },
        notes: notes(&page.notes, l),
        delete: page
            .can_delete
            .iter()
            .map(|one| w::history_delete_on(l, names::computer(l, one)))
            .collect(),
    }
}

/// What one line of the history shows, in separate reading fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowSays {
    /// The day used for the list's grouping. The app supplies its date words.
    pub day: Sentence,
    /// The moment used in the row, formatted by the app.
    pub time: Sentence,
    /// What was asked for.
    pub title: Reading,
    /// Who asked, and whom the action was for when that is different.
    pub asker: Vec<Reading>,
    /// What was answered, without a guess if the effect is unknown.
    pub answer: Reading,
    /// Who answered, or from where, followed by the computer where needed to tell rows apart.
    pub by: Sentence,
}

/// The entry's words, choosing the filed reading before the app's fallback.
pub fn row(row: &Row, app: &App<'_>) -> RowSays {
    let l = app.language;
    let read = row.wording.as_ref();
    let mut asker = Vec::new();
    match row.what {
        What::PermissionGiven | What::DenialLifted => {
            asker.push(Reading::app(got(l, &row.for_whom)))
        }
        What::HistoryDeleted => asker.extend(who(&row.who, read, l)),
        What::Request(_) | What::PermissionRemoved => {
            let who = who(&row.who, read, l).unwrap_or_else(|| Reading::app(w::history_nobody(l)));
            let for_whom = for_whom(l, &row.for_whom);
            if let (card_words::Text::Ours(paragraphs), Some(for_whom)) = (&who.text, &for_whom)
                && let [paragraph] = paragraphs.as_slice()
                && let [line] = paragraph.lines.as_slice()
            {
                asker.push(Reading::app(names::join(l, line.clone(), for_whom.clone())));
            }
            if asker.is_empty() {
                asker.push(who);
                asker.extend(for_whom.map(Reading::app));
            }
        }
    }
    let by = author(&row.by, false, app);
    let by = row
        .computer
        .as_ref()
        .map(|on| on_computer(l, on))
        .map_or_else(|| by.clone(), |on| names::join(l, by.clone(), on));
    RowSays {
        day: w::history_day(l, row.at),
        time: w::history_time(l, Filling::time(row.at)),
        title: asked(row.asked.as_ref(), "summary", &row.what, read, l),
        asker,
        answer: given(&row.given, read, l),
        by,
    }
}

fn asked(
    text: Option<&phone_history::CardText>,
    path: &str,
    what: &What,
    read: Option<&EntryWording>,
    l: Language,
) -> Reading {
    text.filter(|one| !one.text.trim().is_empty()).map_or_else(
        || {
            Reading::app(match what {
                What::Request(_) => w::history_a_request(l),
                What::PermissionGiven | What::DenialLifted | What::PermissionRemoved => {
                    w::history_a_permission(l)
                }
                What::HistoryDeleted => w::history_was_deleted(l),
            })
        },
        |one| filed(&one.text, path, read),
    )
}

fn filed(text: &str, path: &str, read: Option<&EntryWording>) -> Reading {
    Reading::filed(
        read.and_then(|read| read.texts.iter().find(|(key, _)| key == path))
            .and_then(|(_, words)| words.as_ref()),
        text,
    )
}

fn given(given: &Given, read: Option<&EntryWording>, l: Language) -> Reading {
    if let Some(text) = given
        .answer
        .as_ref()
        .filter(|one| !one.text.trim().is_empty())
    {
        return filed(&text.text, "choice/answer", read);
    }
    Reading::app(match given.effect {
        Effect::Allowed => w::history_allowed(l),
        Effect::NotAllowed => w::history_not_allowed(l),
        Effect::AllowedAgain => w::history_allowed_again(l),
        Effect::Revoked => w::history_revoked(l),
        Effect::Removed => w::history_removed(l),
        Effect::Deleted => w::history_deleted(l),
        Effect::NotKnown => w::history_answer_unknown(l),
    })
}

fn who(who: &Who, read: Option<&EntryWording>, l: Language) -> Option<Reading> {
    match who {
        Who::Fonso(named) => Some(Reading::app(name_alone(l, named))),
        Who::Worker { of, .. } => Some(Reading::app(w::history_worker(l, name(l, of)))),
        Who::Other(text) => Some(filed(&text.text, "subject/label", read)),
        Who::Part(id) => Some(Reading::app(w::history_part(l, part(id)))),
        Who::NotNamed => None,
    }
}

/// One that this version doesn't know is still a part of CortexKit.
fn part(id: &str) -> w::HistoryPartModule {
    match id {
        "aft" => w::HistoryPartModule::Aft,
        "astrocyte" => w::HistoryPartModule::Astrocyte,
        "basal" => w::HistoryPartModule::Basal,
        "broca" => w::HistoryPartModule::Broca,
        "callosum" => w::HistoryPartModule::Callosum,
        "cerebellum" => w::HistoryPartModule::Cerebellum,
        "cingulate" => w::HistoryPartModule::Cingulate,
        "claustrum" => w::HistoryPartModule::Claustrum,
        "colliculus" => w::HistoryPartModule::Colliculus,
        "engram" => w::HistoryPartModule::Engram,
        "entorhinal" => w::HistoryPartModule::Entorhinal,
        "fusiform" => w::HistoryPartModule::Fusiform,
        "insula" => w::HistoryPartModule::Insula,
        "magic-context" => w::HistoryPartModule::MagicContext,
        "motor" => w::HistoryPartModule::Motor,
        "occipital" => w::HistoryPartModule::Occipital,
        "plexus" => w::HistoryPartModule::Plexus,
        "prefrontal" | "prefrontal-core" => w::HistoryPartModule::Prefrontal,
        "striatum" => w::HistoryPartModule::Striatum,
        "synapse" => w::HistoryPartModule::Synapse,
        "thalamus" => w::HistoryPartModule::Thalamus,
        _ => w::HistoryPartModule::Other,
    }
}

fn name(l: Language, named: &Named) -> Filling {
    names::fonso(l, named.name.as_deref(), Some(named.id.as_str()))
}

fn name_alone(l: Language, named: &Named) -> Sentence {
    names::fonso_alone(l, named.name.as_deref(), named.id.as_str())
}

fn got(l: Language, all: &[Named]) -> Sentence {
    match all {
        [] => w::history_on_the_page(l),
        [one] => name_alone(l, one),
        [one, two] => names::listed(l, [name(l, one), name(l, two)]).map_or_else(
            || names::alone(l, name(l, one)),
            |names| names::alone(l, names),
        ),
        [one, others @ ..] => w::history_and_others(l, others.len() as u64, name(l, one)),
    }
}

fn for_whom(l: Language, all: &[Named]) -> Option<Sentence> {
    names::listed(l, all.iter().map(|one| name(l, one))).map(|ones| w::history_for(l, ones))
}

fn on_computer(l: Language, one: &phone_permissions::ComputerName) -> Sentence {
    outside::on(l, names::computer(l, one))
}

fn author(by: &By, first: bool, app: &App<'_>) -> Sentence {
    let l = app.language;
    match by {
        By::You(one) => device(one, first, app),
        By::Fonso(one) if first => name_alone(l, one),
        By::Fonso(one) => w::history_by(l, name(l, one)),
        By::NotKnown if first => w::history_by_unknown_first(l),
        By::NotKnown => w::history_by_unknown(l),
    }
}

fn device(one: &AnsweredOn, first: bool, app: &App<'_>) -> Sentence {
    let l = app.language;
    let unknown = || {
        if first {
            w::history_device_unknown_first(l)
        } else {
            w::history_device_unknown(l)
        }
    };
    match one {
        AnsweredOn::ThisPhone if first => w::history_this_device_first(l, app.device.into()),
        AnsweredOn::ThisPhone => w::history_this_device(l, app.device.into()),
        AnsweredOn::Other {
            name,
            kind: DeviceKind::Computer,
        }
        | AnsweredOn::AlfonsoOn(name) => Filling::name(name, Of::Computer, None)
            .map_or_else(unknown, |name| w::history_alfonso_on(l, name)),
        AnsweredOn::Other {
            name,
            kind: DeviceKind::NotKnown | DeviceKind::Phone,
        } => {
            Filling::name(name, Of::Other, None).map_or_else(unknown, |name| names::alone(l, name))
        }
        AnsweredOn::NoLongerPaired { name, kind } => {
            let labelled = name
                .as_deref()
                .and_then(|name| Filling::name(name, Of::Other, None));
            match (labelled, kind, first) {
                (Some(name), DeviceKind::Computer, _) => w::history_unpaired_alfonso_on(l, name),
                (Some(name), _, _) => w::history_unpaired_named(l, name),
                (None, _, true) => w::history_unpaired_first(l),
                (None, _, false) => w::history_unpaired(l),
            }
        }
        AnsweredOn::NotKnown => unknown(),
    }
}

/// A note that names the computer whose answers are missing and says how far back it goes.
pub fn note(note: &Note, l: Language) -> Heading {
    let c = names::computer(l, &note.computer);
    let title = match &note.why {
        Missing::Unreached => w::history_not_read(l, c),
        Missing::NeedsUpdate => w::history_needs_update(l, c),
        Missing::Refused { .. } | Missing::Unreadable => w::history_not_shown(l, c),
        Missing::Reading => w::history_still_reading(l, c),
        Missing::Entries(n) => {
            return Heading::new(w::history_unreadable(l, c, u64::from(*n)), None);
        }
    };
    Heading::new(
        title,
        note.down_to
            .filter(|_| note.why != Missing::Reading)
            .map(|at| w::history_missing_before(l, Filling::time(at))),
    )
    .because(match &note.why {
        Missing::Refused { why, .. } => Reason::list(why.as_ref(), &note.computer, None),
        _ => Vec::new(),
    })
}

/// What isn't known about each computer's history, with one final retry instruction.
pub fn notes(notes: &[Note], l: Language) -> Vec<Heading> {
    let mut says: Vec<_> = notes.iter().map(|one| note(one, l)).collect();
    if notes.iter().any(|one| !matches!(one.why, Missing::Reading)) {
        says.push(Heading::new(w::history_pull(l), None));
    }
    says
}

/// The complete wording of one answer. Structured values such as the path stay with the original answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerSays {
    /// The page title.
    pub page: Sentence,
    /// What was requested.
    pub title: Reading,
    /// Who asked and on which computer.
    pub head: Vec<Reading>,
    /// Whom it was for, if different from the asker.
    pub for_whom: Option<Sentence>,
    /// The filed prompt when no replacement was supplied. It retains special character markings.
    pub prompt: Vec<phone_history::Paragraph>,
    /// A complete prompt reading that replaces `prompt` when present.
    pub prompt_reading: Option<Reading>,
    /// What the answer was about, when the computer supplied a separate label.
    pub target: Option<Reading>,
    /// The facts, details, and parts refused, as separate groups in rules order.
    pub facts: Vec<DetailSays>,
    /// The details that were kept with the answer.
    pub details: Vec<DetailSays>,
    /// What was refused, if the record specifies individual parts.
    pub refused: Vec<DetailSays>,
    /// "Allowed", above the details of an answer that also refused something.
    pub allowed_heading: Option<Sentence>,
    /// "Not allowed", above what was refused.
    pub refused_heading: Option<Sentence>,
    /// The items picked as part of the answer, set apart when displayed as filed.
    pub picked: Vec<Reading>,
    /// The heading above the answer.
    pub heading: Sentence,
    /// What was answered.
    pub answer: Reading,
    /// The label and moment of the answer.
    pub when: (Sentence, Sentence),
    /// The label and place or person the answer is from.
    pub from: (Sentence, Sentence),
    /// When verified, the label and result of the identity check.
    pub verified: Option<(Sentence, Sentence)>,
    /// About parts of the answer we can't show.
    pub notes: Vec<Sentence>,
    /// Labels that lead to the relevant Fonsos' permissions.
    pub permissions: Vec<Sentence>,
    /// The worker's own task title, kept apart from the asker label.
    pub worker_title: Option<Reading>,
}

/// A label and body from the recorded answer, keeping command formatting intact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailSays {
    /// The label beside the detail, if there is one.
    pub label: Option<Reading>,
    /// The detail as filed, with the rules' own markings for invisible characters.
    pub filed: Vec<phone_history::Paragraph>,
    /// The complete reading in place of `filed`, if there is one.
    pub reading: Option<Reading>,
    /// Whether the original detail is a command.
    pub is_command: bool,
}

fn detail_says(
    details: &[phone_history::Detail],
    section: &str,
    read: Option<&EntryWording>,
) -> Vec<DetailSays> {
    details
        .iter()
        .enumerate()
        .map(|(i, detail)| {
            let label = detail
                .label
                .as_ref()
                .map(|one| filed(&one.text, &format!("{section}/{i}/label"), read));
            let reading = (!detail.is_command)
                .then(|| replacement(&format!("{section}/{i}/value"), read))
                .flatten();
            DetailSays {
                label,
                filed: if reading.is_none() {
                    detail.text.clone()
                } else {
                    Vec::new()
                },
                reading,
                is_command: detail.is_command,
            }
        })
        .collect()
}

fn replacement(path: &str, read: Option<&EntryWording>) -> Option<Reading> {
    let (_, paragraphs) = read?.texts.iter().find(|(key, _)| key == path)?;
    paragraphs
        .as_ref()
        .map(|words| Reading::filed(Some(words), ""))
}

/// Words around a whole answer, without turning a filed answer into one of the app's sentences.
pub fn answer(answer: &Answer, app: &App<'_>) -> AnswerSays {
    let l = app.language;
    let read = answer.wording.as_ref();
    let on = || names::computer(l, &answer.computer);
    // The person did the others themselves. Whom they were about is no asker.
    let was_asked = matches!(answer.what, What::Request(_));
    let head = match &answer.who {
        Who::Fonso(one) if !was_asked => {
            vec![Reading::app(w::history_for_on(l, on(), name(l, one)))]
        }
        Who::Worker { of, .. } if !was_asked => {
            vec![Reading::app(w::history_for_worker_on(l, on(), name(l, of)))]
        }
        Who::Fonso(one) => vec![Reading::app(w::history_asked_on(l, on(), name(l, one)))],
        Who::Worker { of, .. } => vec![Reading::app(w::history_worker_asked_on(
            l,
            on(),
            name(l, of),
        ))],
        Who::Other(text) => vec![
            filed(&text.text, "subject/label", read),
            Reading::app(on_computer(l, &answer.computer)),
        ],
        Who::Part(id) => vec![
            Reading::app(w::history_part(l, part(id))),
            Reading::app(on_computer(l, &answer.computer)),
        ],
        Who::NotNamed => vec![Reading::app(on_computer(l, &answer.computer))],
    };
    let title_path = if answer.title.is_some() {
        "title"
    } else {
        "summary"
    };
    let prompt_reading = replacement("prompt", read);
    AnswerSays {
        page: w::history_page(l),
        title: asked(
            answer.title.as_ref().or(answer.summary.as_ref()),
            title_path,
            &answer.what,
            read,
            l,
        ),
        head,
        for_whom: for_whom(l, &answer.for_whom),
        prompt: if prompt_reading.is_some() {
            Vec::new()
        } else {
            answer.prompt.clone()
        },
        prompt_reading,
        target: answer
            .target
            .as_ref()
            .map(|target| filed(&target.label.text, "target/label", read)),
        facts: detail_says(&answer.facts, "facts", read),
        details: detail_says(&answer.details, "details", read),
        refused: detail_says(&answer.refused, "refused", read),
        allowed_heading: (!answer.refused.is_empty() && !answer.details.is_empty())
            .then(|| w::history_allowed(l)),
        refused_heading: (!answer.refused.is_empty()).then(|| w::history_not_allowed(l)),
        picked: answer
            .picked
            .iter()
            .enumerate()
            .map(|(i, item)| filed(&item.text, &format!("picked/{i}"), read))
            .collect(),
        heading: match &answer.by {
            By::You(_) => w::history_your_answer(l),
            By::Fonso(one) => w::history_its_answer(l, name(l, one)),
            By::NotKnown => w::history_answer(l),
        },
        answer: given(&answer.given, read, l),
        when: (
            w::history_when(l),
            w::history_time(l, Filling::time(answer.at)),
        ),
        from: (w::history_from(l), author(&answer.by, true, app)),
        verified: answer
            .is_verified
            .then(|| (w::history_verify(l), w::history_verified(l))),
        notes: [
            answer.is_shortened.then(|| w::history_shortened(l)),
            answer.is_incomplete.then(|| w::history_incomplete(l)),
        ]
        .into_iter()
        .flatten()
        .collect(),
        permissions: answer
            .permissions_of
            .iter()
            .map(|one| w::history_permissions(l, name(l, one)))
            .collect(),
        worker_title: match &answer.who {
            Who::Worker {
                title: Some(text), ..
            } => Some(filed(&text.text, "subject/workerTitle", read)),
            _ => None,
        },
    }
}

/// The deletion question and the action that starts its system check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionSays {
    /// What the person is about to delete.
    pub title: Sentence,
    /// What is deleted and what stays.
    pub paragraphs: Vec<Sentence>,
    /// The action with the system's identity check.
    pub button: Sentence,
    /// What the identity check is for.
    pub reason: Sentence,
}

/// The question before deleting one computer's history.
pub fn question(q: &Question, app: &App<'_>) -> QuestionSays {
    let l = app.language;
    let name = || names::computer(l, &q.computer);
    QuestionSays {
        title: w::history_delete_ask(l, name()),
        paragraphs: vec![
            w::history_delete_what(l, name()),
            w::history_delete_permissions(l),
            w::history_delete_backups(l),
        ],
        button: w::history_delete_yes(l, app.check.into()),
        reason: w::history_delete_reason(l, name()),
    }
}

/// One status or outcome for a deletion, without claiming success after a lost reply.
pub fn deletion(deletion: &Deletion, app: &App<'_>) -> Heading {
    let l = app.language;
    let name = || names::computer(l, &deletion.computer);
    let title = match &deletion.state {
        Deleting::Verifying => outside::verifying(l),
        Deleting::Sending => w::history_deleting(l, name()),
        Deleting::Checking => w::history_checking(l, name()),
        Deleting::Done => w::history_done(l, name()),
        Deleting::NotVerified => w::history_not_verified(l, name()),
        Deleting::NoCheck(why) => {
            return Heading::new(
                w::history_no_check(l, app.device.into()),
                outside::no_check_for_delete(l, *why, app.device),
            );
        }
        Deleting::NotReached => w::history_not_reached(l, name()),
        Deleting::StillThere => w::history_still_there(l, name()),
        Deleting::NotKnown => w::history_not_known(l, name()),
        Deleting::Refused { .. } => w::history_refused(l, name()),
    };
    Heading::new(title, None).because(match &deletion.state {
        Deleting::Refused { why, .. } => Reason::list(why.as_ref(), &deletion.computer, None),
        _ => Vec::new(),
    })
}
