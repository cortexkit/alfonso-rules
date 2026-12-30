//! The page of a project: its folders, its Fonsos, its kind and its memory pack, and changing the last two.

use std::sync::Arc;

use approval_words::outside;
use phone_catalog::ComputerName;
use phone_project::{
    Choice, DefaultPack, Ending, Fact as Known, Folders, Kind, Mark, Meaning, Member, Origin,
    Outside, Pack, PackNow, PackStatus, Page, Question, Refusal, Step, Subject,
};
use sentences::Filling;

use crate::{
    App, By, Line, Sentence, catalog,
    names::{self, own, own_or},
    words::{install as i, project as w},
};

/// What the app knows besides the page.
pub struct Around<'a> {
    /// The language and the device.
    pub app: &'a App<'a>,
    /// The computer of the page with the mark that tells it from another one of the same name. Without it the page's own name is used.
    pub computer: Option<&'a Arc<ComputerName>>,
}

impl Around<'_> {
    fn called(&self, page: &Page) -> Filling {
        self.computer.map_or_else(
            || names::computer(&page.computer, None, None),
            |one| catalog::called(one),
        )
    }
}

/// The page of one project on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageSays {
    /// The project's name.
    pub title: Line,
    /// That the computer doesn't have it any more. Then nothing else counts.
    pub gone: Option<Sentence>,
    /// Its kind.
    pub kind: KindSays,
    /// Its memory pack.
    pub pack: PackSays,
    /// The words of the link beside something that can be changed.
    pub change: Sentence,
    /// That it can only be changed at the computer.
    pub only_there: Option<Sentence>,
    /// The button that undoes the last change. It asks first.
    pub back: Option<Sentence>,
    /// What a change whose sheet is closed needs, and the button that opens it.
    pub status: Option<(Sentence, Sentence)>,
    /// The heading over the folders, and what has to be said about them.
    pub folders: (Sentence, Option<Sentence>),
    /// The heading over the Fonsos, and what has to be said about them.
    pub fonsos: (Sentence, Option<Sentence>),
}

/// The kind of a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindSays {
    /// The label.
    pub label: Sentence,
    /// What it is, or what stands in its place.
    pub value: Line,
    /// That it may be another one by now.
    pub note: Option<Sentence>,
}

/// The memory pack of a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackSays {
    /// The label.
    pub label: Sentence,
    /// What it's called, or what stands in its place.
    pub value: Line,
    /// Who has published it.
    pub by: Option<By>,
    /// Its version, why it's this one, and what is wrong with it.
    pub notes: Vec<Sentence>,
}

/// The words of a project's page.
pub fn page(page: &Page, around: &Around<'_>) -> PageSays {
    let l = around.app.language;
    let (kind, is_old) = match &page.kind {
        Known::Reading => (Line::Ours(w::project_reading(l)), false),
        Known::Is { value } => (kind_name(value.as_ref(), around), false),
        Known::CantRead { last: Some(kind) } => (kind_name(kind.as_ref(), around), true),
        Known::CantRead { last: None } => (Line::Ours(w::project_kind_unread(l)), false),
    };
    PageSays {
        title: own_or(page.name.as_deref(), || w::project_title(l)),
        gone: page
            .is_gone
            .then(|| w::project_gone(l, around.called(page))),
        kind: KindSays {
            label: w::project_kind(l),
            value: kind,
            note: is_old.then(|| w::project_maybe_old(l)),
        },
        pack: pack_says(page, around),
        change: w::project_change_link(l),
        only_there: page.only_at_the_computer.then(|| w::project_only_there(l)),
        back: page.back.as_ref().map(|subject| back(subject, around)),
        status: page.step.as_ref().and_then(|step| {
            let words = match step {
                Step::Checking(_)
                | Step::Ask(_)
                | Step::Ended {
                    ending: Ending::Saved,
                    ..
                } => return None,
                Step::Sending(_)
                | Step::NotKnown {
                    is_looking: true, ..
                } => w::project_status_checking(l),
                Step::CantCheck(_)
                | Step::NoReplacement
                | Step::NotKnown { .. }
                | Step::Ended { .. } => w::project_status_ended(l),
            };
            Some((words, w::project_show(l)))
        }),
        folders: (w::project_folders(l), folders(page, around)),
        fonsos: (w::project_fonsos(l), fonsos(page, around)),
    }
}

/// That a Fonso leads the project.
pub fn role(member: &Member, app: &App<'_>) -> Option<Sentence> {
    member.leads.then(|| w::project_head(app.language))
}

fn folders(page: &Page, around: &Around<'_>) -> Option<Sentence> {
    let l = around.app.language;
    let has_some = |folders: &Folders| !folders.paths.is_empty();
    match &page.folders {
        Known::Reading => Some(w::project_reading_folders(l)),
        Known::Is { value } if has_some(value) => None,
        Known::Is { value } if value.never_has_any => Some(w::project_no_folders(l)),
        Known::Is { .. } => Some(w::project_no_folders_here(l, around.called(page))),
        Known::CantRead { last } if last.as_ref().is_some_and(has_some) => {
            Some(w::project_folders_old(l))
        }
        Known::CantRead { .. } => Some(w::project_folders_not_read(l)),
    }
}

fn fonsos(page: &Page, around: &Around<'_>) -> Option<Sentence> {
    let l = around.app.language;
    match &page.members {
        Known::Reading => Some(w::project_reading(l)),
        Known::Is { value } => value.is_empty().then(|| w::project_no_fonsos(l)),
        Known::CantRead { last } if last.as_ref().is_some_and(|its| !its.is_empty()) => {
            Some(w::project_fonsos_old(l))
        }
        Known::CantRead { .. } => Some(w::project_fonsos_not_read(l)),
    }
}

/// A kind without a title has only its id, and that is what tells it from the others.
fn kind_text(kind: &Kind) -> &str {
    let title = kind.title.as_deref();
    let title = title.filter(|title| sentences::outside(title).is_some());
    title.unwrap_or(&kind.id)
}

fn kind_name(kind: Option<&Kind>, around: &Around<'_>) -> Line {
    let not_set = || w::project_not_set(around.app.language);
    own_or(kind.map(kind_text), not_set)
}

/// Without a title, a memory pack is called by the name of its package.
fn pack_text(pack: &Pack) -> &str {
    let title = pack.title.as_deref();
    let title = title.filter(|title| sentences::outside(title).is_some());
    title.unwrap_or(&pack.id.name)
}

fn pack_name(pack: &Pack, around: &Around<'_>) -> Line {
    own_or(Some(pack_text(pack)), || {
        w::project_pack(around.app.language)
    })
}

/// It stands beside every title, because anybody can call a package anything. Only the certificate makes it CortexKit's.
fn publisher(pack: &Pack, around: &Around<'_>) -> Option<By> {
    let l = around.app.language;
    match (pack.mark, &pack.publisher) {
        (Mark::Certified, None) => Some(By {
            certified: Some(w::project_certified(l)),
            ..names::cortexkit(l)
        }),
        (_, Some(name)) => Some(By {
            name: own(name)?,
            certified: None,
        }),
        (Mark::NotCertified | Mark::NotKnown, None) => None,
    }
}

fn version(pack: &Pack, around: &Around<'_>) -> Sentence {
    w::project_version(around.app.language, names::version(&pack.id.version))
}

fn status(status: PackStatus, page: &Page, around: &Around<'_>) -> Option<Sentence> {
    let l = around.app.language;
    match status {
        PackStatus::Ready => None,
        PackStatus::Blocked => Some(w::project_pack_unavailable(l, around.called(page))),
        PackStatus::NotHere => Some(w::project_pack_not_there(l, around.called(page))),
        PackStatus::NotKnown => Some(w::project_pack_unknown(l)),
    }
}

fn origin(origin: Origin, around: &Around<'_>) -> Sentence {
    let l = around.app.language;
    match origin {
        Origin::Chosen => w::project_default_chosen(l),
        Origin::KindDefault => w::project_default_kind(l),
        Origin::BuiltIn => w::project_default_built_in(l),
    }
}

fn pack_says(page: &Page, around: &Around<'_>) -> PackSays {
    let l = around.app.language;
    let says = |value, by, notes| PackSays {
        label: w::project_pack(l),
        value,
        by,
        notes,
    };
    let reading = || says(Line::Ours(w::project_reading(l)), None, Vec::new());
    let unread = || says(Line::Ours(w::project_pack_unread(l)), None, Vec::new());
    let (now, mut is_old) = match &page.pack {
        Known::Reading => return reading(),
        Known::Is { value } => (value, false),
        Known::CantRead { last: Some(last) } => (last, true),
        Known::CantRead { last: None } => return unread(),
    };
    let mut its = match now {
        PackNow::Chosen { pack, status: its } => says(
            pack_name(pack, around),
            publisher(pack, around),
            std::iter::once(version(pack, around))
                .chain(status(*its, page, around))
                .collect(),
        ),
        PackNow::Default(default) => {
            let default = match default {
                Known::Reading => return reading(),
                Known::Is { value } => value,
                Known::CantRead { last: Some(last) } => {
                    is_old = true;
                    last
                }
                Known::CantRead { last: None } => return unread(),
            };
            match default {
                DefaultPack::Pack { pack, from } => says(
                    pack_name(pack, around),
                    publisher(pack, around),
                    vec![version(pack, around), origin(*from, around)],
                ),
                DefaultPack::Nothing => says(
                    Line::Ours(w::project_not_set(l)),
                    None,
                    vec![w::project_no_default(l)],
                ),
            }
        }
    };
    if is_old {
        its.notes.push(w::project_maybe_old(l));
    }
    its
}

fn back(subject: &Subject, around: &Around<'_>) -> Sentence {
    let l = around.app.language;
    match subject {
        Subject::Kind(None) => w::project_back_none(l),
        Subject::Kind(Some(kind)) => {
            w::project_return_to_kind(l, names::marked(l, kind_text(kind)))
        }
        Subject::Pack(pack) => w::project_return_to(l, names::marked(l, pack_text(pack))),
        Subject::DefaultPack => w::project_return_to_default(l),
    }
}

// ---- Choosing another one ----

/// The list of the kinds or of the memory packs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListSays {
    /// The heading.
    pub title: Sentence,
    /// That a tap changes nothing yet.
    pub note: Sentence,
    /// Each line of the list, in its order.
    pub choices: Vec<ChoiceSays>,
    /// The button that closes it.
    pub cancel: Sentence,
}

/// One line of a list to choose from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceSays {
    /// What it's called.
    pub title: Line,
    /// The exact name of a memory pack.
    pub name: Option<Line>,
    /// Who has published a memory pack.
    pub by: Option<By>,
    /// What a kind is about.
    pub summary: Option<Line>,
    /// Its version, what it means, and that it's the one in use.
    pub notes: Vec<Sentence>,
}

/// The list of the kinds.
pub fn kinds(choices: &[Choice], around: &Around<'_>) -> ListSays {
    list(w::project_kind(around.app.language), choices, around)
}

/// The list of the memory packs.
pub fn packs(choices: &[Choice], around: &Around<'_>) -> ListSays {
    list(w::project_packs(around.app.language), choices, around)
}

fn list(title: Sentence, choices: &[Choice], around: &Around<'_>) -> ListSays {
    let l = around.app.language;
    ListSays {
        title,
        note: w::project_pick(l),
        choices: choices.iter().map(|one| choice(one, around)).collect(),
        cancel: i::pkg_cancel(l),
    }
}

fn choice(choice: &Choice, around: &Around<'_>) -> ChoiceSays {
    let l = around.app.language;
    let in_use = choice.is_current.then(|| w::project_in_use(l));
    let says = |title, its: Option<&Pack>, summary, note: Option<Sentence>| ChoiceSays {
        title,
        name: its.and_then(|pack| own(&pack.id.name)),
        by: its.and_then(|pack| publisher(pack, around)),
        summary,
        notes: note.into_iter().chain(in_use.clone()).collect(),
    };
    match &choice.subject {
        Subject::Kind(kind) => {
            let summary = kind.as_ref().and_then(|kind| own(kind.summary.as_deref()?));
            says(kind_name(kind.as_ref(), around), None, summary, None)
        }
        Subject::Pack(pack) => says(
            pack_name(pack, around),
            Some(pack),
            None,
            Some(version(pack, around)),
        ),
        Subject::DefaultPack => {
            let note = if choice.is_current {
                w::project_follows(l)
            } else {
                w::project_follow(l)
            };
            let title = Line::Ours(w::project_use_default(l));
            says(title, None, None, Some(note))
        }
    }
}

/// The sheet of a change: what it means, the yes, and what became of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetSays {
    /// What the person has chosen.
    pub title: Sentence,
    /// The memory pack that looks after the project afterwards.
    pub pack: Option<PackSays>,
    /// Its exact name.
    pub name: Option<Line>,
    /// What the change means for the memories, one sentence for each thing.
    pub meaning: Vec<Sentence>,
    /// How far it is, or how it has ended.
    pub state: Option<Sentence>,
    /// Something is under way.
    pub is_busy: bool,
    /// The yes. The computer asks afterwards who is there, so the button doesn't name a way of this device.
    pub yes: Option<Sentence>,
    /// The button that asks the computer once more.
    pub check: Option<Sentence>,
    /// The button that closes the sheet.
    pub close: Sentence,
}

/// The words for a change of the project.
pub fn sheet(step: &Step, page: &Page, around: &Around<'_>) -> SheetSays {
    let l = around.app.language;
    let question = match step {
        Step::Ask(question) | Step::Sending(question) | Step::NotKnown { question, .. } => {
            Some(question)
        }
        _ => None,
    };
    let subject = match step {
        Step::Checking(subject) | Step::CantCheck(subject) | Step::Ended { subject, .. } => {
            Some(subject)
        }
        // Only the default can't be replaced by anything.
        Step::NoReplacement => None,
        Step::Ask(its) | Step::Sending(its) | Step::NotKnown { question: its, .. } => {
            Some(&its.subject)
        }
    };
    let pack = pack_of(subject, question.map(|its| &its.meaning));
    SheetSays {
        title: subject.map_or_else(|| w::project_ask_default(l), |its| ask(its, around)),
        name: pack.and_then(|pack| own(&pack.id.name)),
        pack: pack.map(|pack| PackSays {
            label: w::project_pack(l),
            value: pack_name(pack, around),
            by: publisher(pack, around),
            notes: vec![version(pack, around)],
        }),
        meaning: question.map_or_else(Vec::new, |its| meaning(its, page, around)),
        state: match step {
            Step::Ask(_) => None,
            Step::Checking(_) => Some(w::project_checking(l)),
            Step::CantCheck(_) => Some(w::project_cant_check(l)),
            Step::NoReplacement => Some(w::project_no_replacement(l)),
            Step::Sending(_) => Some(w::project_waiting(l, around.called(page))),
            Step::NotKnown {
                is_looking: true, ..
            } => Some(w::project_looking(l)),
            Step::NotKnown { .. } => Some(w::project_reply_lost(l)),
            Step::Ended { ending, .. } => Some(ended(ending, page, around)),
        },
        is_busy: matches!(
            step,
            Step::Checking(_)
                | Step::Sending(_)
                | Step::NotKnown {
                    is_looking: true,
                    ..
                }
        ),
        yes: match step {
            Step::Ask(its) | Step::Sending(its) => Some(yes(&its.subject, around)),
            _ => None,
        },
        check: match step {
            Step::CantCheck(_) => Some(i::pkg_check_again(l)),
            Step::NotKnown { .. } => Some(i::pkg_check_status(l)),
            _ => None,
        },
        close: match step {
            Step::Ask(_) | Step::Checking(_) => i::pkg_cancel(l),
            _ => i::pkg_close(l),
        },
    }
}

fn pack_of<'a>(subject: Option<&'a Subject>, meaning: Option<&'a Meaning>) -> Option<&'a Pack> {
    if let Some(Subject::Pack(pack)) = subject {
        return Some(pack);
    }
    match meaning? {
        Meaning::Uses { pack, .. } | Meaning::PackStays { pack, .. } => Some(pack),
        Meaning::StopsSaving { .. } | Meaning::NotKnown => None,
    }
}

fn ask(subject: &Subject, around: &Around<'_>) -> Sentence {
    let l = around.app.language;
    match subject {
        Subject::Kind(None) => w::project_ask_clear(l),
        Subject::Kind(Some(kind)) => w::project_question_kind(l, names::marked(l, kind_text(kind))),
        Subject::Pack(_) => w::project_ask_pack(l),
        Subject::DefaultPack => w::project_ask_default(l),
    }
}

fn yes(subject: &Subject, around: &Around<'_>) -> Sentence {
    let l = around.app.language;
    match subject {
        Subject::Kind(None) => w::project_yes_clear(l),
        Subject::Kind(Some(_)) => w::project_yes_kind(l),
        Subject::Pack(pack) => w::project_yes_pack(l, names::marked(l, pack_text(pack))),
        Subject::DefaultPack => w::project_yes_default(l),
    }
}

fn meaning(question: &Question, page: &Page, around: &Around<'_>) -> Vec<Sentence> {
    let l = around.app.language;
    let changes_kind = matches!(question.subject, Subject::Kind(_));
    match &question.meaning {
        Meaning::PackStays { status: its, .. } => std::iter::once(w::project_pack_stays(l))
            .chain(status(*its, page, around))
            .collect(),
        Meaning::Uses { from, outside, .. } => {
            let from = match question.subject {
                Subject::Kind(_) if *from == Origin::KindDefault => Some(w::project_new_default(l)),
                Subject::Kind(_) => Some(w::project_new_pack(l)),
                Subject::Pack(_) => None,
                Subject::DefaultPack => Some(origin(*from, around)),
            };
            let outside = match outside {
                Outside::None => (!changes_kind).then(|| w::project_none_outside(l)),
                Outside::Memories(count) => Some(w::project_left_behind(l, *count)),
                Outside::CantRead => Some(w::project_left_uncounted(l)),
            };
            from.into_iter().chain(outside).collect()
        }
        Meaning::StopsSaving { memories } => std::iter::once(w::project_stops_saving(l))
            .chain((*memories > 0).then(|| w::project_stops_skips(l, *memories)))
            .collect(),
        Meaning::NotKnown => vec![w::project_not_checked_kind(l)],
    }
}

fn ended(ending: &Ending, page: &Page, around: &Around<'_>) -> Sentence {
    let l = around.app.language;
    let computer = || around.called(page);
    match ending {
        Ending::Saved => w::project_saved(l),
        Ending::Declined => w::project_declined(l),
        Ending::Changed => w::project_changed_there(l),
        Ending::NotSent => w::project_not_sent(l),
        Ending::Refused { why, .. } => match why {
            Refusal::ProjectGone => w::project_gone(l, computer()),
            Refusal::NotInstalled => w::project_no_pack(l, computer()),
            Refusal::VersionBlocked => w::project_version_blocked(l, computer()),
            Refusal::NotForProjects => w::project_not_for_projects(l),
            Refusal::PublisherNotTrusted => w::project_not_trusted(l, computer()),
            Refusal::CantVerify => w::project_cant_verify(l, computer()),
            Refusal::VerifyingAnother => w::project_verifying_another(l, computer()),
            Refusal::NotAllowed => w::project_not_allowed(l, computer(), around.app.device.into()),
            Refusal::Other => w::project_refused(l),
        },
    }
}

/// The button for another reading of something that couldn't be read.
pub fn try_again(app: &App<'_>) -> Sentence {
    outside::try_again(app.language)
}
