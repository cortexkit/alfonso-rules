//! Words beside the ordinary parts of an approval page, including its state and system prompt.

use phone_approval::{
    AtVault, By, CardText, Change, Check, CheckAbout, Choosing, Comparison, End, Ending, Field,
    FieldState, Fonso, ForGood, Gone, Kind, Line, Media, NoCheck, NoDoes, Offer, OnlyDecline,
    Outcome, Page, Pale, Place, Programs, ProgramsAre, Section, Settled, Silence, State, TextIs,
    Thing, Ticked, TicksAllow, ToRead, What, Who, Without,
};
use phone_signed::{Facts, Lasts, VaultChange};

use crate::{
    App, Device, Key, Language, Moment, Part, Sentence, Whose,
    en::{count, line_key_gone_key, say, say_many, words},
    media,
    parts::{
        Filling, computer, device_words, listed, lock_words, moment, name, number,
        plain_address_or_marked, quoted, settings_words,
    },
    signed,
};

/// The words that go beside the facts and card text in an approval page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The requester and the scope of the answer.
    pub head: Head,
    /// How the request stands, when there's something to say.
    pub state: Option<Heading>,
    /// What accompanies the final state, when the request is settled.
    pub settled: Option<SettledWords>,
    /// What just happened. Not repeated if it's already the state title.
    pub line: Option<Sentence>,
    /// The app's question and warning, if the card's own don't stand there.
    pub question: Option<Heading>,
    /// When the request ends, if the page says that it can end by itself.
    pub end: Option<Sentence>,
    /// How long the requester waits to continue at once.
    pub continue_until: Option<Sentence>,
    /// What an unanswered card does. The card's own wording, if any, stays in `Page::silence`.
    pub silence: Option<Sentence>,
    /// The text above or beside an ordinary card's notes, command, source, and trial.
    pub details: Details,
    /// Everything about a request to spend on generated media, but its question and its buttons.
    pub media: Option<media::MediaWords>,
    /// For whom an ordinary spending limit would be crossed, right below the question. Empty when the app knows none of the names.
    pub spends_for: Vec<media::SpendsFor>,
    /// What the underlined characters of a command are. It stands below the command and names the buttons that are there.
    pub lookalikes: Option<Sentence>,
    /// The words around the field for a text to type.
    pub field: Option<FieldWords>,
    /// How much to choose and what is missing, in the order of the sections.
    pub sections: Vec<SectionWords>,
    /// The permissions behind the selected items or why the app can't say what they are.
    pub ticks: Option<TicksWords>,
    /// The words around the text that must be read before a yes.
    pub to_read: Option<TextWords>,
    /// What the program options mean.
    pub programs: Option<ProgramWords>,
    /// Each option's app text, in the same order as `Page::options`.
    pub options: Vec<OptionWords>,
    /// Why an ordinary card offers only a no.
    pub only_decline: Option<Sentence>,
    /// The words above options that reach much further than the request.
    pub danger: Option<Heading>,
    /// The signed part of the card, if there is one.
    pub signed: Option<signed::SignedWords>,
    /// What to put on a button to read the card again, when there's such a button.
    pub try_again: Option<Sentence>,
    /// What to put on a button that brings a yes to the card's computer again, after the vault has allowed it and that computer
    /// couldn't be told. Only on a computer, because a phone does it by itself.
    pub send_again: Option<Sentence>,
    /// What to put on a button going to Permissions, if the app offers one.
    pub open_permissions: Option<Sentence>,
}

/// The app's title and any lines or accessibility override that go with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// The main line.
    pub title: Sentence,
    /// The line immediately below it.
    pub line: Option<Sentence>,
    /// An alternative to the title for a screen reader, only when different.
    pub spoken: Option<Sentence>,
}

impl Heading {
    pub(crate) fn new(title: Sentence, line: Option<Sentence>) -> Self {
        Self {
            title,
            line,
            spoken: None,
        }
    }
}

/// The sentences at the top of the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    /// Who asks.
    pub title: Sentence,
    /// What a worker works on or the project of a quick session.
    pub work: Option<Sentence>,
    /// Where the answer counts.
    pub place: Sentence,
    /// Where the card was asked, when that isn't the scope of the answer.
    pub asked_on: Option<Sentence>,
    /// A warning that the request gives itself another name than the one in the [`title`](Self::title).
    pub calls_itself: Option<Sentence>,
    /// The part of CortexKit that has filed a Fonso's request.
    pub filed_by: Option<Sentence>,
}

/// Words around a settled request. The permissions themselves stay in `State::Settled`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettledWords {
    /// When the computer says it ended.
    pub at: Option<Sentence>,
    /// Heading over permissions granted for good, if any.
    pub always_allowed: Option<Sentence>,
    /// That this card has been replaced.
    pub replaced: Option<Sentence>,
    /// The button for the replacement the page names, if there is one.
    pub open_newer: Option<Sentence>,
}

/// App words beside an ordinary card's own details.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Details {
    /// A heading above a Fonso's own command reason or note.
    pub in_their_words: Option<Sentence>,
    /// That a command continues after the answer.
    pub keeps_running: Option<Sentence>,
    /// The heading above the program source.
    pub source: Option<Sentence>,
    /// The heading above the results of a trial.
    pub trial: Option<Sentence>,
    /// The button to sign in on the computer, and the line that says where that button is. The computer takes the button away when the
    /// request ends, so an ended one has no such words.
    pub sign_in: Option<Heading>,
    /// The words around what an automation could do until now and what is different.
    pub comparison: Option<ComparisonWords>,
    /// The heading above what an automation can do.
    pub capabilities: Option<Sentence>,
}

/// App words around the changes in a new version of an automation. The changes themselves are the service's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonWords {
    /// The heading above the changes.
    pub title: Sentence,
    /// What has happened to each thing, in the order of `Comparison::rows`. `None` for a sort of change that this version doesn't
    /// know. Then only the texts themselves stand there.
    pub rows: Vec<Option<Sentence>>,
    /// That nothing else is different, and from what. Below the changes.
    pub rest: Sentence,
}

/// App words around the field for a text to type. Its label is the card's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldWords {
    /// What stands in the field as long as it's empty.
    pub hint: Sentence,
    /// Who can open what is typed. Below the field.
    pub sealed: Sentence,
    /// Why the text can't go as it is, or that it has to be typed once more. Below the field, too.
    pub note: Option<Sentence>,
}

/// The words on an ordinary selection section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionWords {
    /// How much can be chosen.
    pub limit: Sentence,
    /// What must be chosen first, when the current selection doesn't fit.
    pub missing: Option<Sentence>,
    /// Why some rows can't be ticked now: the list allows no more.
    pub full: Option<Sentence>,
    /// What stands in each row below its name and its own second line, in the order of the section's things.
    pub rows: Vec<RowWords>,
}

/// The words in one row of a selection section. Every one of them can be missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowWords {
    /// A tick on the thing that it lies in doesn't mean this one. It stands there with and without a tick, so that a tap doesn't
    /// change how high the row is.
    pub stays_out: Option<Sentence>,
    /// How many things in it aren't in the list.
    pub more: Option<Sentence>,
    /// That it no longer stands for everything in it, after one thing was taken out.
    pub no_longer_follows: Option<Sentence>,
}

/// How the permissions behind the selected items stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicksWords {
    /// The heading above the permissions, when they could be read.
    pub title: Option<Sentence>,
    /// Why the permissions aren't shown, if they aren't.
    pub reason: Option<Sentence>,
    /// App words beside each permission. Its lines are still in `Page::ticks_allow`.
    pub permissions: Vec<PermissionWords>,
}

/// App words accompanying a permission that an option or selected items give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionWords {
    /// Where the permission counts.
    pub computers: Option<Sentence>,
    /// That this permission replaces earlier ones.
    pub replaces: Option<Sentence>,
}

/// App words around a text the person must read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextWords {
    /// The heading above the text.
    pub label: Sentence,
    /// What stands in its place or in the button until it is read.
    pub status: Option<Sentence>,
}

/// App words around the project and programs on a command card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramWords {
    /// Heading over the whole section.
    pub title: Sentence,
    /// Label beside the project name.
    pub project: Sentence,
    /// Label beside the programs.
    pub programs: Sentence,
    /// Label beside a choice about worktrees.
    pub worktrees: Option<Sentence>,
    /// What an answer means or why this answer can't be given.
    pub note: Option<Sentence>,
}

/// App words around one answer numbered by its position in `Page::options`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OptionWords {
    /// The button label, if it isn't the card's own.
    pub title: Option<Sentence>,
    /// What a press does or that there is a check.
    pub hint: Option<Sentence>,
    /// Why the option can't be tapped, if the words stand with the option itself.
    pub pale: Option<Sentence>,
    /// The line about later yeses needing only a tap.
    pub then_a_tap: Option<Sentence>,
    /// What to do before this answer can be tapped, when only that is missing: read a text or the permissions to the end, or type
    /// something. It takes the place of the button's own words or stands above it.
    pub waits: Option<Sentence>,
    /// The app's words beside what stands behind the option.
    pub permission: Option<PermissionWords>,
}

/// The two lines of the system prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckWords {
    /// The card's question or the app's own title.
    pub title: CheckTitle,
    /// Who asks, what was chosen, and where it counts.
    pub line: Sentence,
}

/// Where the title of a check came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckTitle {
    /// The card's own question, unchanged.
    Card(CardText),
    /// The app's explanation of what is being confirmed.
    App(Sentence),
}

/// Translate the approval page without changing what the page offers or says has happened.
pub fn page(page: &Page, app: &App<'_>) -> Shown {
    match app.language {
        Language::English => {}
    }
    let head = head(page);
    let state = state(page, app.device);
    let line = page
        .line
        .as_ref()
        .map(|one| line(one, page, app.device))
        .filter(|one| state.as_ref().is_none_or(|heading| heading.title != *one));
    let danger = page
        .options
        .iter()
        .any(|option| option.is_dangerous)
        .then(|| {
            Heading::new(
                words(Key::OfferDanger),
                Some(words(Key::OfferDangerExplained)),
            )
        });
    Shown {
        head,
        state,
        line,
        settled: if let State::Settled(settled) = &page.state {
            Some(settled_words(settled))
        } else {
            None
        },
        question: question(page, app),
        end: end(page.end, app.device),
        continue_until: page
            .continue_until
            .map(|until| say(Key::ApprovalContinue, [moment(Moment::Left { until })])),
        silence: match &page.silence {
            Silence::Option(choice) => {
                quoted(Some(&choice.0)).map(|choice| say(Key::ApprovalSilence, [choice]))
            }
            Silence::NotSaid | Silence::Words(_) => None,
        },
        details: details(page),
        media: media_of(page).map(|one| media::show(one, page.who.as_ref(), &page.options, app)),
        spends_for: (page.what.as_ref())
            .and_then(|what| what.spending.as_ref())
            .map(|one| media::spends_for(one, page.who.as_ref(), app))
            .unwrap_or_default(),
        lookalikes: lookalikes(page),
        field: field(page, app.device),
        sections: page.sections.iter().map(section).collect(),
        ticks: page.ticks_allow.as_ref().map(|one| ticks(one, app.device)),
        to_read: page.text.as_ref().map(to_read),
        programs: page.programs.as_ref().map(|one| programs(one, app.device)),
        options: page
            .options
            .iter()
            .map(|one| option(one, page, app.device))
            .collect(),
        only_decline: page
            .only_decline
            .and_then(|one| only_decline(one, page, app.device)),
        danger,
        signed: page.signed.as_ref().map(|one| signed::show(one, page, app)),
        try_again: (matches!(page.state, State::Away | State::NotKnown)
            || page
                .text
                .as_ref()
                .is_some_and(|text| text.is == TextIs::Failed)
            || page.ticks_allow == Some(TicksAllow::NotRead))
        .then(|| words(Key::TryAgain)),
        send_again: (app.device == Device::Computer
            && page.state == State::AtTheVault(AtVault::NotHeard))
        .then(|| words(Key::SendAnswerAgain)),
        open_permissions: (matches!(
            page.state,
            State::AtTheVault(AtVault::NotHeard | AtVault::MayBeAllowed)
        ) || matches!(&page.state, State::Settled(settled) if !settled.lasting.is_empty()))
        .then(|| words(Key::ApprovalOpenPermissions)),
    }
}

/// Translate the system prompt for a check the approval rules have already asked for.
///
/// `about` is what the page says when the check is asked for: [`Page::what`](phone_approval::Page::what). A media spending card has no
/// words of its own in the [`Check`], so its prompt is made from [`What::media`](phone_approval::What::media).
pub fn check(check: &Check, about: Option<&What>, app: &App<'_>) -> CheckWords {
    match app.language {
        Language::English => {}
    }
    let place = match &check.place {
        Place::On(name) => say(Key::CheckOn, [computer(Some(name), None, false)]),
        Place::EveryComputer { .. } => words(Key::CheckEverywhere),
    }
    .parts;
    let media = about.and_then(|what| what.media.as_deref());
    if let Some(media) = media.filter(|_| check.about == CheckAbout::TheCard) {
        // A prompt that is cut loses its end, so the cost stands before the place.
        let cost = media::cost_line(media.estimate_nanos, media.reservation_nanos());
        return CheckWords {
            title: CheckTitle::App(media::question(media, Some(&check.who), app)),
            line: say(Key::Parts, [cost.parts, place]),
        };
    }
    let who = match &check.who {
        Who::Fonso(fonso) => Some(a_fonso(fonso)),
        Who::Worker { of, .. } => Some(say(Key::BellWorker, [a_fonso(of)]).parts),
        Who::Program(program) => name(Some(&program.0), Whose::Program),
        Who::QuickSession { .. } => Some(words(Key::WhoQuickName).parts),
        Who::NotNamed => None,
    };
    let line = match (who, quoted(Some(&check.option.0))) {
        (Some(who), Some(choice)) => say(Key::CheckLine, [who, choice, place]),
        (None, Some(choice)) => say(Key::CheckLineNobody, [choice, place]),
        (Some(who), None) => say(Key::Parts, [who, place]),
        (None, None) => say(Key::NameAlone, [place]),
    };
    let title = match check.about {
        CheckAbout::TheCard if !check.question.0.trim().is_empty() => {
            CheckTitle::Card(check.question.clone())
        }
        CheckAbout::TheCard => CheckTitle::App(words(Key::CheckTitle)),
        CheckAbout::Programs { with_worktrees } => CheckTitle::App(words(if with_worktrees {
            Key::ProgramsAskWorktrees
        } else {
            Key::ProgramsAsk
        })),
    };
    CheckWords { title, line }
}

pub(crate) fn computer_of(place: &Place) -> &str {
    // The rules have already resolved the display name for the card's computer. This is not a computer id.
    match place {
        Place::On(name) | Place::EveryComputer { asked_on: name } => name,
    }
}

pub(crate) fn fonso_name(fonso: &Fonso) -> Option<Filling> {
    name(fonso.name.as_deref(), Whose::Fonso(Some(fonso.id.clone())))
}

pub(crate) fn a_fonso(fonso: &Fonso) -> Filling {
    fonso_name(fonso).unwrap_or_else(|| words(Key::AFonso).parts)
}

fn name_in(who: Option<&Who>) -> Option<Filling> {
    match who {
        Some(Who::Fonso(fonso)) => Some(a_fonso(fonso)),
        Some(Who::Worker { of, .. }) => Some(say(Key::WorkerInside, [a_fonso(of)]).parts),
        Some(Who::Program(program)) => name(Some(&program.0), Whose::Program),
        Some(Who::QuickSession { .. }) => Some(words(Key::WhoQuickInside).parts),
        Some(Who::NotNamed) | None => None,
    }
}

/// Who asks, as the title of the page and above a line in a list.
pub(crate) fn who_asks(who: Option<&Who>) -> Sentence {
    match who {
        Some(Who::Fonso(fonso)) => fonso_name(fonso)
            .map_or_else(|| words(Key::WhoAFonsoAsks), |who| say(Key::WhoAsks, [who])),
        Some(Who::Worker { of, .. }) => fonso_name(of).map_or_else(
            || words(Key::WhoAWorkerAsks),
            |who| say(Key::WhoWorkerAsks, [who]),
        ),
        Some(Who::Program(program)) => name(Some(&program.0), Whose::Program).map_or_else(
            || words(Key::ApprovalNeeded),
            |who| say(Key::WhoAsks, [who]),
        ),
        Some(Who::QuickSession { .. }) => words(Key::WhoQuick),
        Some(Who::NotNamed) | None => words(Key::ApprovalNeeded),
    }
}

/// Where a yes counts, and the computer that asks if that isn't the same.
pub(crate) fn place_words(place: &Place) -> (Sentence, Option<Sentence>) {
    match place {
        Place::On(name) => (
            say(Key::ApprovalOn, [computer(Some(name), None, false)]),
            None,
        ),
        Place::EveryComputer { asked_on } => (
            words(Key::ApprovalEverywhere),
            Some(say(
                Key::ApprovalAskedOn,
                [computer(Some(asked_on), None, false)],
            )),
        ),
    }
}

fn head(page: &Page) -> Head {
    let work = match page.who.as_ref() {
        Some(Who::Worker { title, .. }) => quoted(title.as_ref().map(|text| text.0.as_str()))
            .map(|what| say(Key::ApprovalWorkerTitle, [what])),
        Some(Who::QuickSession { project }) => quoted(project.as_ref().map(|text| text.0.as_str()))
            .map(|what| say(Key::QuickProject, [what])),
        Some(Who::Fonso(_) | Who::Program(_) | Who::NotNamed) | None => None,
    };
    let (place, asked_on) = place_words(&page.place);
    Head {
        title: who_asks(page.who.as_ref()),
        work,
        place,
        asked_on,
        calls_itself: quoted(
            page.request_calls_itself
                .as_ref()
                .map(|text| text.0.as_str()),
        )
        .map(|name| say(Key::RequestCallsItself, [name])),
        filed_by: name(
            page.filed_by.as_ref().map(|text| text.0.as_str()),
            Whose::Program,
        )
        .map(|part| say(Key::ApprovalFiledBy, [part])),
    }
}

fn state(page: &Page, device: Device) -> Option<Heading> {
    let computer_name = Some(computer_of(&page.place));
    let inside = || computer(computer_name, None, false);
    let single = |key| Some(Heading::new(words(key), None));
    match &page.state {
        State::Looking => single(Key::ApprovalOpening),
        // A refusal is an answer from the computer; it doesn't mean the computer is unreachable.
        State::Away if page.line == Some(Line::PhoneNotAccepted) => Some(Heading::new(
            line(&Line::PhoneNotAccepted, page, device),
            None,
        )),
        State::Away => Some(Heading::new(
            say(Key::CantReach, [inside()]),
            Some(say(Key::ApprovalAway, [inside()])),
        )),
        State::Open { without } => match without {
            None => None,
            Some(Without::OnlyInforms) => single(Key::ApprovalInforms),
            Some(Without::Elsewhere) => single(Key::ApprovalElsewhere),
        },
        State::Checking { .. } | State::Signing { .. } => single(Key::ApprovalVerifying),
        State::Sending { .. } => single(Key::ApprovalSending),
        State::AtTheVault(step) => Some(at_the_vault(*step, page)),
        State::Unsure => single(Key::ApprovalUnsure),
        State::NotKnown => Some(Heading::new(say(Key::ApprovalNotKnown, [inside()]), None)),
        State::Over => single(Key::ApprovalExpired),
        State::Settled(settled) => {
            // Pending changes can arrive on another card until somebody undoes them.
            if settled.how == Ending::Expired
                && page
                    .what
                    .as_ref()
                    .is_some_and(|what| what.kind == Kind::Settings)
            {
                Some(Heading::new(
                    words(Key::SettingsExpired),
                    Some(words(Key::SettingsStillWait)),
                ))
            } else {
                let kind = page.what.as_deref().map(|what| &what.kind);
                let facts = page.signed.as_ref().and_then(|one| one.facts.as_deref());
                Some(Heading::new(
                    ending(settled, kind),
                    outcome(settled, kind, facts),
                ))
            }
        }
        State::Unreadable => single(Key::ApprovalElsewhere),
        State::Gone(gone) => match gone {
            Gone::NotThere => Some(Heading::new(
                words(Key::ApprovalGone),
                Some(say(
                    Key::ApprovalGoneFrom,
                    [computer(computer_name, None, true)],
                )),
            )),
            Gone::FonsoDecides => single(Key::ApprovalFonsoDecides),
        },
        State::GivesWay | State::HasItsOwnPage => None,
    }
}

fn vault_of(page: &Page) -> (Option<&str>, Option<&str>) {
    let vault = page
        .signed
        .as_ref()
        .and_then(|signed| signed.vault.as_ref());
    match vault.and_then(|vault| {
        vault
            .name
            .as_deref()
            .map(|name| (Some(name), vault.id.as_deref()))
    }) {
        Some(named) => named,
        None => (Some(computer_of(&page.place)), None),
    }
}

fn at_the_vault(step: AtVault, page: &Page) -> Heading {
    let (vault, id) = vault_of(page);
    let asks = || name_in(page.who.as_ref()).unwrap_or_else(|| words(Key::TheFonso).parts);
    match step {
        AtVault::Asking => Heading::new(
            say(Key::VaultAsking, [computer(vault, id, false)]),
            Some(words(Key::VaultCanClose)),
        ),
        AtVault::Unsure => Heading::new(
            words(Key::ApprovalUnsure),
            Some(say(Key::VaultUnsure, [computer(vault, id, true)])),
        ),
        AtVault::Telling => Heading::new(say(Key::VaultTelling, [asks()]), None),
        AtVault::NotHeard => Heading::new(say(Key::VaultNotHeard, [asks()]), None),
        AtVault::MayBeAllowed => Heading::new(say(Key::VaultMaybe, [asks()]), None),
    }
}

fn settled_words(settled: &Settled) -> SettledWords {
    SettledWords {
        at: settled
            .at
            .map(|at| say(Key::NameAlone, [moment(Moment::At { at })])),
        always_allowed: (!settled.lasting.is_empty()).then(|| words(Key::ApprovalAlwaysAllowed)),
        replaced: settled
            .replaced_by
            .as_ref()
            .map(|_| words(Key::ApprovalReplaced)),
        open_newer: settled
            .replaced_by
            .as_ref()
            .map(|_| words(Key::ApprovalOpenNewer)),
    }
}

fn ending(settled: &Settled, kind: Option<&Kind>) -> Sentence {
    let who = |you, device, fonso, other| match settled.by {
        By::ThisPhone => you,
        By::AnotherDevice => device,
        By::Fonso => fonso,
        By::Somebody | By::Nobody => other,
    };
    let answered = |choice: &Option<CardText>| {
        // The word of a choice about settings could sound as if something had changed. Whether anything has, the card doesn't say.
        if kind == Some(&Kind::Settings) {
            return None;
        }
        let choice = quoted(choice.as_ref().map(|choice| choice.0.as_str()))?;
        Some(say(
            who(
                Key::ApprovalYouChose,
                Key::ApprovalOtherDevice,
                Key::ApprovalByFonso,
                Key::ApprovalAlready,
            ),
            [choice],
        ))
    };
    match &settled.how {
        Ending::Allowed(choice) => answered(choice).unwrap_or_else(|| {
            words(who(
                Key::ApprovalYouAllowed,
                Key::ApprovalOtherDeviceAllowed,
                Key::ApprovalFonsoAllowed,
                Key::ApprovalAllowed,
            ))
        }),
        Ending::Declined(choice) => answered(choice).unwrap_or_else(|| {
            words(who(
                Key::ApprovalYouDeclined,
                Key::ApprovalOtherDeviceDeclined,
                Key::ApprovalFonsoDeclined,
                Key::ApprovalDeclined,
            ))
        }),
        Ending::Unclear(choice) => answered(choice).unwrap_or_else(|| words(Key::ApprovalUnclear)),
        Ending::Expired => words(Key::ApprovalExpiredUnanswered),
        Ending::Withdrawn => words(Key::ApprovalWithdrawn),
        Ending::AccessAdded => words(Key::ApprovalAccessAdded),
    }
}

fn outcome(settled: &Settled, kind: Option<&Kind>, facts: Option<&Facts>) -> Option<Sentence> {
    match settled.how {
        Ending::Allowed(_) => {}
        Ending::Declined(_)
        | Ending::Unclear(_)
        | Ending::Expired
        | Ending::Withdrawn
        | Ending::AccessAdded => return None,
    }
    // Settings and vault access have no Fonso acting on the result. Replace only the waiting
    // sentence there; when the computer reports a concrete outcome, its sentence still stands.
    if settled.outcome.is_none() {
        if kind == Some(&Kind::Settings) {
            return Some(words(Key::OutcomeSettingsAllowed));
        }
        if kind == Some(&Kind::VaultAccess) {
            let new_plugin = matches!(
                facts,
                Some(Facts::VaultAccess(access))
                    if matches!(&access.change, VaultChange::TakesIn { .. })
            );
            return Some(words(if new_plugin {
                Key::OutcomeVaultAccessNewPlugin
            } else {
                Key::OutcomeVaultAccessAllowed
            }));
        }
    }
    Some(words(match &settled.outcome {
        None => Key::OutcomeWaiting,
        Some(Outcome::Done) => Key::OutcomeDone,
        Some(Outcome::NotDone(reason)) => match reason.as_deref() {
            Some("session_ended") => Key::OutcomeChatEnded,
            Some("target_gone") => Key::OutcomeTargetGone,
            Some("grant_store_unavailable") => Key::OutcomeNotRecorded,
            Some("refused_at_dispatch") => Key::OutcomeRefused,
            Some(_) | None => Key::OutcomeNotDone,
        },
        Some(Outcome::NotKnown) => Key::OutcomeUnknown,
        Some(Outcome::Other(_)) => Key::OutcomeNewer,
    }))
}

fn end(end: End, device: Device) -> Option<Sentence> {
    match end {
        End::Never => None,
        End::At(until) => Some(say(
            Key::ApprovalExpiresIn,
            [moment(Moment::Left { until })],
        )),
        End::NotKnown => Some(say(Key::ApprovalEndUnknown, [device_words(device, true)])),
    }
}

fn only_decline(why: OnlyDecline, page: &Page, device: Device) -> Option<Sentence> {
    let who = page.who.as_ref();
    if page.state
        == (State::Open {
            without: Some(Without::Elsewhere),
        })
    {
        // Not even a no can be given here, so no sentence may offer one. The state says where to answer.
        return match why {
            OnlyDecline::UnknownKind | OnlyDecline::UnknownChoice | OnlyDecline::NotReadable => {
                Some(words(Key::OnlyUnanswerable))
            }
            OnlyDecline::NotBuilt
            | OnlyDecline::HiddenCharacters
            | OnlyDecline::Input
            | OnlyDecline::NoDecline
            | OnlyDecline::NoComputerName
            | OnlyDecline::AppNotProven => None,
        };
    }
    Some(match why {
        OnlyDecline::NotBuilt => words(Key::ApprovalNotBuilt),
        OnlyDecline::UnknownKind | OnlyDecline::UnknownChoice | OnlyDecline::NotReadable => {
            name_in(who).map_or_else(
                || words(Key::OnlyUnreadableNobody),
                |who| say(Key::OnlyUnreadable, [who]),
            )
        }
        OnlyDecline::HiddenCharacters => say(Key::OnlyHidden, [device_words(device, false)]),
        OnlyDecline::Input => words(Key::OnlyInput),
        OnlyDecline::NoDecline => words(Key::ApprovalElsewhere),
        OnlyDecline::NoComputerName => say(Key::OnlyNoComputer, [device_words(device, true)]),
        OnlyDecline::AppNotProven => say(Key::OnlyAppNotProven, [device_words(device, true)]),
    })
}

fn line(line: &Line, page: &Page, device: Device) -> Sentence {
    let name = Some(computer_of(&page.place));
    match line {
        Line::Changed => words(Key::LineChanged),
        Line::ChoicesGone { names, more } => choices_gone(names, *more),
        Line::Replaced => words(Key::LineReplaced),
        Line::TextChanged => words(Key::TextChanged),
        Line::WrongChoices { .. } => words(Key::LineWrongChoices),
        Line::NothingApproved => words(Key::LineNothingApproved),
        Line::ConfirmationNowNeeded => words(Key::LineConfirmationNowNeeded),
        Line::NoCheck(NoCheck::NoScreenLock) => say(
            Key::LineNoScreenLock,
            [
                device_words(device, true),
                lock_words(device),
                settings_words(device),
            ],
        ),
        Line::NoCheck(NoCheck::NoFinger) => say(
            Key::LineNoFinger,
            [
                device_words(device, true),
                lock_words(device),
                settings_words(device),
            ],
        ),
        Line::NoCheck(NoCheck::NoSensor) => say(Key::LineNoSensor, [device_words(device, true)]),
        Line::NoCheck(NoCheck::KeyGone) => {
            let key = line_key_gone_key(device);
            if key == Key::LineKeyGone {
                say(key, [device_words(device, false)])
            } else {
                say(key, [device_words(device, true)])
            }
        }
        Line::NoCheck(NoCheck::Other) => say(Key::LineNoCheck, [device_words(device, true)]),
        Line::NotOffered => words(Key::LineNotOffered),
        Line::PhoneNotAccepted => say(
            Key::LinePhoneNotAccepted,
            [device_words(device, true), computer(name, None, false)],
        ),
        Line::NotAnswered => words(Key::LineNotAnswered),
        Line::NotSent => say(Key::LineNotSent, [computer(name, None, true)]),
        Line::Signed(one) => signed::line(one, name, vault_of(page), device),
    }
}

/// Which choices fell away while the person was choosing. A choice without a name that can be shown is only counted.
fn choices_gone(names: &[CardText], more: usize) -> Sentence {
    let mut quotes: Vec<Filling> = names
        .iter()
        .filter_map(|one| quoted(Some(&one.0)))
        .collect();
    let unnamed = names.len() - quotes.len() + more;
    if quotes.is_empty() {
        return count(Key::LineChoicesGoneUnnamed, unnamed);
    }
    if unnamed == 0
        && quotes.len() == 1
        && let Some(only) = quotes.pop()
    {
        return say(Key::LineChoiceGone, [only]);
    }
    let marked = quotes.into_iter().map(|one| say(Key::Quoted, [one]).parts);
    let choices = if unnamed == 0 {
        listed(marked.collect()).unwrap_or_default()
    } else {
        let named = marked
            .reduce(|left, right| say(Key::ListComma, [left, right]).parts)
            .unwrap_or_default();
        say(Key::ListAndMore, [named, number(unnamed)]).parts
    };
    say(Key::LineChoicesGone, [choices])
}

fn media_of(page: &Page) -> Option<&Media> {
    page.what.as_ref()?.media.as_deref()
}

/// What the underlined characters are, and before which buttons somebody should look at them. It names only buttons that stand there.
fn lookalikes(page: &Page) -> Option<Sentence> {
    let offers = |id: &str| {
        matches!(page.state, State::Open { .. } | State::GivesWay)
            && page.options.iter().any(|one| one.allows && one.id == id)
    };
    page.has_lookalikes.then(|| {
        words(match (offers("run_once"), offers("always_programs")) {
            (true, true) => Key::EscapeLookalikesAlways,
            (true, false) => Key::EscapeLookalikes,
            (false, _) => Key::EscapeLookalikesOnly,
        })
    })
}

fn field_of(page: &Page) -> Option<&Field> {
    page.what.as_ref()?.field.as_ref()
}

fn field(page: &Page, device: Device) -> Option<FieldWords> {
    let field = field_of(page)?;
    let here = || computer(Some(computer_of(&page.place)), None, false);
    let requester = field.requester.as_ref().map(|name| name.0.as_str());
    Some(FieldWords {
        hint: words(Key::FieldTypeHere),
        sealed: name(requester, Whose::Program).map_or_else(
            || {
                say(
                    Key::FieldSealedNobody,
                    [device_words(device, false), here()],
                )
            },
            |who| say(Key::FieldSealed, [device_words(device, false), who, here()]),
        ),
        note: match field.state {
            FieldState::TooLong => Some(words(Key::FieldTooLong)),
            // While an answer is on its way the field is empty, too, and nobody has to type anything.
            FieldState::Empty if field.cleared && matches!(page.state, State::Open { .. }) => {
                Some(words(Key::FieldCleared))
            }
            FieldState::Empty | FieldState::Ready => None,
        },
    })
}

pub(crate) fn compared(comparison: &Comparison) -> ComparisonWords {
    ComparisonWords {
        title: words(Key::ComparisonTitle),
        rows: comparison
            .rows
            .iter()
            .map(|row| match &row.change {
                Change::Changed { .. } => Some(words(Key::EntryChanged)),
                Change::Added(_) => Some(words(Key::EntryAdded)),
                Change::Removed(_) => Some(words(Key::EntryRemoved)),
                Change::Other(_) => None,
            })
            .collect(),
        rest: say(
            Key::ComparisonRest,
            [plain_address_or_marked(&comparison.against.0)],
        ),
    }
}

fn question(page: &Page, app: &App<'_>) -> Option<Heading> {
    let what = page.what.as_ref()?;
    if let Some(media) = &what.media {
        return Some(Heading::new(
            media::question(media, page.who.as_ref(), app),
            None,
        ));
    }
    match &what.kind {
        Kind::SandboxEscape => Some(Heading::new(
            words(Key::EscapeTitle),
            Some(words(Key::EscapeWarning)),
        )),
        Kind::Consent
        | Kind::ToolPermission
        | Kind::MacosPermission
        | Kind::Install
        | Kind::FlowDecision
        | Kind::Permission
        | Kind::Settings
        | Kind::SecretUse
        | Kind::VaultAccess
        | Kind::RecoveryFile
        | Kind::Other(_) => None,
    }
}

fn details(page: &Page) -> Details {
    let Some(what) = &page.what else {
        return Details::default();
    };
    let reason = what
        .command
        .as_ref()
        .is_some_and(|cmd| quoted(Some(&cmd.reason.0)).is_some());
    let note = what
        .note
        .as_ref()
        .is_some_and(|note| what.facts.iter().all(|fact| fact.value != *note));
    let has_ended = matches!(page.state, State::Over | State::Settled(_) | State::Gone(_));
    let fonso = match page.who.as_ref() {
        Some(Who::Fonso(fonso) | Who::Worker { of: fonso, .. }) => Some(fonso),
        Some(Who::QuickSession { .. } | Who::Program(_) | Who::NotNamed) | None => None,
    };
    Details {
        in_their_words: (reason || note).then(|| {
            say(
                Key::WhyInWords,
                [fonso
                    .and_then(fonso_name)
                    .unwrap_or_else(|| words(Key::TheFonso).parts)],
            )
        }),
        keeps_running: what
            .command
            .as_ref()
            .filter(|cmd| cmd.keeps_running)
            .map(|_| words(Key::EscapeKeepsRunning)),
        source: what.source.as_ref().map(source),
        trial: what.dry_run.as_ref().map(|_| words(Key::ApprovalTrial)),
        sign_in: (what.has_sign_in && !has_ended).then(|| {
            Heading::new(
                say(
                    Key::ApprovalSignInOn,
                    [computer(Some(computer_of(&page.place)), None, false)],
                ),
                Some(words(Key::SignInButtonThere)),
            )
        }),
        comparison: what.comparison.as_ref().map(compared),
        capabilities: (!what.capabilities.is_empty()).then(|| words(Key::CapabilitiesTitle)),
    }
}

pub(crate) fn source(source: &phone_approval::Source) -> Sentence {
    let known = match source.language.to_ascii_lowercase().as_str() {
        "typescript" => "TypeScript",
        "javascript" => "JavaScript",
        "python" => "Python",
        "rust" => "Rust",
        "swift" => "Swift",
        "shell" => "Shell",
        _ => return words(Key::Source),
    };
    say(
        Key::SourceIn,
        [vec![Part::Name {
            text: known.to_owned(),
            of: Whose::Thing,
        }]],
    )
}

fn limit(section: &Section) -> Sentence {
    let number = |n| vec![Part::Number(n)];
    match (section.min, section.max) {
        (0, 0) => words(Key::PickNone),
        (0, max) => say(Key::PickUpTo, [number(max)]),
        (min, max) if min == max => say(Key::PickExactly, [number(min)]),
        (1, 2) => words(Key::PickOneOrTwo),
        (min, max) if max == section.options.len() as u64 => say(Key::PickAtLeast, [number(min)]),
        (min, max) => say(Key::PickBetween, [number(min), number(max)]),
    }
}

fn section(choosing: &Choosing) -> SectionWords {
    let section = &choosing.section;
    let limit = limit(section);
    let missing = (!choosing.fits).then(|| {
        if let Some(noun) = name(section.item_noun.as_deref(), Whose::Thing) {
            say(
                if section.max == 1 {
                    Key::PickFirstOne
                } else {
                    Key::PickFirstSome
                },
                [noun],
            )
        } else if let Some(label) = quoted(Some(&section.label.0)) {
            say(Key::PickFirstIn, [label])
        } else {
            limit.clone()
        }
    });
    let is_full = section.max > 0 && choosing.rows.iter().any(|row| !row.can_change);
    SectionWords {
        limit,
        missing,
        full: is_full.then(|| say(Key::PickTooMany, [vec![Part::Number(section.max)]])),
        rows: (section.options.iter().zip(&choosing.rows))
            .map(|(thing, row)| row_words(section, thing, *row))
            .collect(),
    }
}

fn row_words(section: &Section, thing: &Thing, row: Ticked) -> RowWords {
    // A card has only the word for one thing. Where several of it are to be named, the sentence has to know them by heart.
    let is_mail = section.item_noun.as_deref() == Some("mailbox");
    let number = |count| vec![Part::Number(count)];
    RowWords {
        stays_out: thing.stays_out.then(|| words(Key::PickStaysOut)),
        more: thing.more.map(|more| {
            let key = if is_mail {
                Key::PickMoreMailboxes
            } else {
                Key::PickMore
            };
            say_many(key, more, [number(more)])
        }),
        no_longer_follows: row.no_longer_follows.then(|| {
            let what = name(Some(&thing.title.0), Whose::Thing).unwrap_or_default();
            match (is_mail, thing.more) {
                (true, None) => say(Key::PickNoNewMailboxes, [what]),
                (false, None) => say(Key::PickNoNew, [what]),
                (true, Some(more)) => {
                    say_many(Key::PickNoNewMailboxesNorMore, more, [what, number(more)])
                }
                (false, Some(more)) => say_many(Key::PickNoNewNorMore, more, [what, number(more)]),
            }
        }),
    }
}

fn ticks(ticks: &TicksAllow, device: Device) -> TicksWords {
    let reason = |reason| TicksWords {
        title: None,
        reason: Some(reason),
        permissions: Vec::new(),
    };
    match ticks {
        TicksAllow::Reading => reason(words(Key::TicksReading)),
        TicksAllow::These(permissions) => TicksWords {
            title: Some(words(Key::InstallYouAllow)),
            reason: None,
            permissions: permissions.iter().map(permission).collect(),
        },
        TicksAllow::NotRead => reason(words(Key::TicksNotRead)),
        TicksAllow::CannotBeSigned(why) => reason(signed::only_no(*why, device)),
    }
}

fn permission(permission: &ForGood) -> PermissionWords {
    PermissionWords {
        computers: signed::on(&permission.permission.computers, true),
        replaces: signed::replaces(&permission.permission),
    }
}

fn to_read(text: &ToRead) -> TextWords {
    TextWords {
        label: name(Some(&text.label.0), Whose::Thing).map_or_else(
            || words(Key::Details),
            |label| say(Key::TextShownHere, [label]),
        ),
        status: match text.is {
            TextIs::Opening => Some(words(Key::TextOpening)),
            TextIs::Here { was_read, .. } => (!was_read).then(|| words(Key::TextScroll)),
            TextIs::Failed | TextIs::NotOnThisPhone => Some(words(Key::TextNotOpened)),
        },
    }
}

fn programs(programs: &Programs, device: Device) -> ProgramWords {
    ProgramWords {
        title: words(Key::ProgramsFromNowOn),
        project: words(Key::ProgramsProject),
        programs: words(Key::ProgramsPrograms),
        worktrees: programs
            .worktrees
            .as_ref()
            .filter(|trees| trees.is_ticked || programs.are != ProgramsAre::Allowed)
            .map(|_| words(Key::ProgramsWorktrees)),
        note: match programs.are {
            ProgramsAre::Offered => Some(words(Key::ProgramsWarning)),
            ProgramsAre::NotVisible => {
                Some(say(Key::ProgramsHidden, [device_words(device, false)]))
            }
            ProgramsAre::NotPlain => Some(words(Key::ProgramsNotPlain)),
            ProgramsAre::Allowed => None,
        },
    }
}

fn option(offer: &Offer, page: &Page, device: Device) -> OptionWords {
    let lasting = offer
        .signs
        .as_ref()
        .and_then(|signs| signs.choice.as_deref());
    let title = if media_of(page).is_some() {
        Some(words(if offer.allows {
            Key::MediaAllowOnce
        } else {
            Key::MediaDeny
        }))
    } else if !offer.allows && offer.label.0.trim().is_empty() {
        let changes = match page
            .signed
            .as_ref()
            .and_then(|signed| signed.facts.as_deref())
        {
            Some(Facts::Settings(settings)) => settings.changes.len(),
            Some(
                Facts::Permission(_)
                | Facts::Permissions(_)
                | Facts::Install(_)
                | Facts::SecretUse(_)
                | Facts::VaultAccess(_),
            )
            | None => 0,
        };
        let no_does = page.signed.as_ref().map(|signed| signed.no_does);
        Some(match no_does {
            Some(NoDoes::LeavesTheFile) => words(Key::SettingsKeep),
            Some(NoDoes::PutsBack) if changes > 0 => count(Key::SettingsUndo, changes),
            Some(NoDoes::PutsBack | NoDoes::NotKnown) | None => words(Key::ActDecline),
        })
    } else {
        lasting.map(|lasting| {
            if lasting.lasts == Lasts::UntilRevoked {
                words(Key::ChoiceAlways)
            } else {
                say(
                    Key::Parts,
                    [
                        words(Key::ChoiceForNow).parts,
                        signed::lasts(lasting.lasts).parts,
                    ],
                )
            }
        })
    };
    let hint = if offer.is_armed && !offer.allows {
        Some(Key::OfferArmedDecline)
    } else if offer.is_armed {
        Some(if offer.is_dangerous {
            Key::OfferArmedDanger
        } else {
            Key::OfferArmed
        })
    } else if offer.allows && offer.needs_check {
        Some(Key::OfferChecks)
    } else {
        None
    };
    let name = Some(computer_of(&page.place));
    let pale = offer.pale.as_ref().map(|pale| match pale {
        Pale::CannotBeSigned(_) => words(Key::ChoiceUnreadable),
        Pale::ComputerTooOld => say(Key::NoTooOld, [computer(name, None, false)]),
        Pale::NotReadYet => say(Key::NoNotReadYet, [computer(name, None, false)]),
        Pale::NotHere(why) => signed::not_here(why, name, vault_of(page), device),
    });
    OptionWords {
        title,
        hint: hint.map(words),
        pale,
        then_a_tap: offer
            .then_a_tap_is_enough
            .then(|| words(Key::ChoiceThenATap)),
        waits: waits(offer, page),
        permission: lasting.map(permission),
    }
}

/// What the person has to do before this yes can be tapped. A no never waits, and a pale choice can't be given at all.
fn waits(offer: &Offer, page: &Page) -> Option<Sentence> {
    if offer.waits_for_the_end {
        return Some(words(Key::TicksToTheEnd));
    }
    if !offer.allows || offer.is_ready || offer.pale.is_some() {
        return None;
    }
    if page.text.as_ref().is_some_and(|text| {
        matches!(
            text.is,
            TextIs::Here {
                was_read: false,
                ..
            }
        )
    }) {
        return Some(words(Key::TextScroll));
    }
    field_of(page)
        .filter(|field| field.state == FieldState::Empty)
        .map(|_| words(Key::FieldTypeFirst))
}
