//! Words beside the ordinary parts of an approval page, including its state and system prompt.

use phone_approval::{
    AtVault, By, CardText, Change, Check, CheckAbout, Choosing, Comparison, End, Ending, Field,
    FieldState, Fonso, ForGood, Gone, KeyNote, Kind, Line, Media, Offer, OnlyDecline, Outcome,
    Page, PageReading, Pale, Place, Programs, ProgramsAre, Section, Settled, Silence, State,
    TextIs, Thing, Ticked, TicksAllow, ToRead, Who, Without,
};
use phone_signed::{Facts, Lasts, VaultChange};

use crate::{
    App, CardSays, Device, FolderWords, LeftOut, card, folders, media,
    parts::{
        FillSentence, Filling, Requester, address, home_name, marked, name, quoted, render,
        render1, unnamed,
    },
    said, signed, standing, w,
};
use sentences::{Language, Of, Sentence};

/// The words that go beside the facts and card text in an approval page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The card's own displayed texts. `None` leaves them as filed, with English for the screen reader.
    pub card: Option<CardSays>,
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
    /// What no text names. Draw these bare values below the question.
    pub left_out: LeftOut,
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
    /// The group to draw in place of its ordinary options, if there is a readable choice.
    pub folder_choice: Option<FolderWords>,
    /// Why an ordinary card offers only a no.
    pub only_decline: Option<Sentence>,
    /// The words above options that reach much further than the request.
    pub danger: Option<Heading>,
    /// The signed part of the card, if there is one.
    pub signed: Option<signed::SignedWords>,
    /// What the person has to know about this device before they answer a change of settings. It stands above the buttons.
    pub key_note: Option<standing::NoteWords>,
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
    /// Sentences of the service that asks about the text, such as what a lasting yes allows from then on, or that a deletion can't be undone.
    /// **All of them have to stand above the text,** each as a paragraph of its own. The text itself stays in English and has them, too, so
    /// there are none when the card is shown in English.
    pub notes: Vec<Sentence>,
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
    /// Draw this option through the folder group, not as a separate button.
    pub in_folder_choice: bool,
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
    /// The card's own question as it came, in English.
    Card(CardText),
    /// What is being confirmed, in the person's language: the app's explanation, or the card's question if it can be read in that language.
    App(Sentence),
}

/// Translate the approval page without changing what the page offers or says has happened.
pub fn page(reading: &PageReading<'_>, app: &App<'_>) -> Shown {
    let lang = crate::language(app.language);
    let page = reading.page();
    let transfer = match page
        .signed
        .as_ref()
        .and_then(|signed| signed.facts.as_deref())
    {
        Some(Facts::RecoveryTransfer(transfer)) => Some(transfer),
        _ => None,
    };
    let description =
        transfer.and_then(|transfer| crate::transfer::description(lang, transfer.names.as_ref()?));
    let unnamed;
    let page = if transfer.is_some() && description.is_none() {
        // The outcome and reasons still render, but must not reveal a name outside the description.
        unnamed = Page {
            place: Place::On(String::new()),
            ..page.clone()
        };
        &unnamed
    } else {
        page
    };
    let mut question = question(page, app);
    let folder_choice = folders::words(page, lang);
    let options = page
        .options
        .iter()
        .map(|one| {
            let mut words = option(lang, one, page, app);
            words.in_folder_choice = folder_choice.as_ref().is_some_and(|group| {
                group
                    .parts
                    .iter()
                    .any(|part| part.option.as_deref() == Some(&one.id))
            });
            words
        })
        .collect::<Vec<_>>();
    let card = card::for_page(reading, question.is_none(), &options, lang, app);
    if let (Some(media), Some(card)) = (
        page.what.as_ref().and_then(|what| what.media.as_ref()),
        card.as_ref(),
    ) {
        // The card itself can say in this language what the request makes.
        question = Some(Heading::new(
            media::question(media, page.who.as_ref(), Some(card), app),
            None,
        ));
    }
    let head = head(lang, page);
    let state = state(lang, page, app.device);
    let line = page
        .line
        .as_ref()
        .map(|one| line(lang, one, page, app.device))
        .filter(|one| state.as_ref().is_none_or(|heading| heading.title != *one));
    let danger = page
        .options
        .iter()
        .any(|option| option.is_dangerous)
        .then(|| {
            Heading::new(
                w::approval::offer_danger(lang),
                Some(w::approval::offer_danger_explained(lang)),
            )
        });
    let mut shown = Shown {
        head,
        state,
        line,
        settled: if let State::Settled(settled) = &page.state {
            Some(settled_words(lang, settled))
        } else {
            None
        },
        question,
        left_out: LeftOut::default(),
        end: end(lang, page.end, app.device),
        continue_until: page
            .continue_until
            .map(|until| w::approval::approval_continue(lang, until)),
        silence: match &page.silence {
            Silence::Option(choice) => card::quoted(card.as_ref(), choice, lang)
                .map(|choice| w::approval::approval_silence(lang, choice)),
            Silence::NotSaid | Silence::Words(_) => None,
        },
        details: details(lang, page, card.as_ref()),
        media: media_of(page).map(|one| media::show(one, page.who.as_ref(), &page.options, app)),
        spends_for: (page.what.as_ref())
            .and_then(|what| what.spending.as_ref())
            .map(|one| media::spends_for(one, page.who.as_ref(), app))
            .unwrap_or_default(),
        lookalikes: lookalikes(lang, page),
        field: field(lang, page, app.device),
        sections: page
            .sections
            .iter()
            .map(|value| section(lang, value, card.as_ref()))
            .collect(),
        ticks: page
            .ticks_allow
            .as_ref()
            .map(|one| ticks(lang, one, app.device)),
        to_read: page
            .text
            .as_ref()
            .map(|value| to_read(lang, value, card.as_ref())),
        programs: page
            .programs
            .as_ref()
            .map(|one| programs(lang, one, app.device)),
        options,
        folder_choice,
        only_decline: page
            .only_decline
            .and_then(|one| only_decline(lang, one, page, app.device)),
        danger,
        signed: page
            .signed
            .as_ref()
            .map(|one| signed::show(one, page, description, app)),
        key_note: page
            .key_note
            .map(|note| standing::settings(note, computer_of(&page.place), app.device, lang)),
        try_again: (matches!(page.state, State::Away | State::NotKnown)
            || page
                .text
                .as_ref()
                .is_some_and(|text| text.is == TextIs::Failed)
            || page.ticks_allow == Some(TicksAllow::NotRead))
        .then(|| w::approval::try_again(lang)),
        send_again: (app.device == Device::Computer
            && page.state == State::AtTheVault(AtVault::NotHeard))
        .then(|| w::approval::send_answer_again(lang)),
        open_permissions: (matches!(
            page.state,
            State::AtTheVault(AtVault::NotHeard | AtVault::MayBeAllowed)
        ) || matches!(&page.state, State::Settled(settled) if !settled.lasting.is_empty()))
        .then(|| w::approval::approval_open_permissions(lang)),
        card,
    };
    shown.left_out = said::left_out(reading, &shown, lang);
    shown
}

/// Translate the system prompt for a check the approval rules have already asked for.
///
/// `reading` is the page when the check is asked for. A media spending card has no words of its own in the [`Check`], so its prompt is made
/// from [`What::media`](phone_approval::What::media). The texts of the card stand there in the person's language, if it can be read.
pub fn check(check: &Check, reading: Option<&PageReading<'_>>, app: &App<'_>) -> CheckWords {
    let lang = crate::language(app.language);
    let about = reading.and_then(|reading| reading.page().what.as_deref());
    let card = reading.and_then(|reading| card::for_check(reading, check, lang, app));
    let card = card.as_ref();
    let place = match &check.place {
        Place::On(name) => w::approval::check_on(lang, home_name(Some(name), None)),
        Place::EveryComputer { .. } => w::signed::check_everywhere(lang),
    }
    .fill();
    let media = about.and_then(|what| what.media.as_deref());
    if let Some(media) = media.filter(|_| check.about == CheckAbout::TheCard) {
        // A prompt that is cut loses its end, so the cost stands before the place.
        let cost = media::cost_line(lang, media.estimate_nanos, media.reservation_nanos());
        return CheckWords {
            title: CheckTitle::App(media::question(media, Some(&check.who), card, app)),
            line: w::approval::parts(lang, cost.fill(), place),
        };
    }
    let who = requester(Some(&check.who));
    let who = (who.kind != w::Asker::Nobody)
        .then(|| w::approval::check_requester(lang, who.kind, who.fonso, who.program).fill());
    let line = match (who, card::quoted(card, &check.option, lang)) {
        (Some(who), Some(choice)) => w::approval::check_line(lang, choice, place, who),
        (None, Some(choice)) => w::approval::check_line_nobody(lang, choice, place),
        (Some(who), None) => w::approval::parts(lang, who, place),
        (None, None) => w::approval::name_alone(lang, place),
    };
    let title = match check.about {
        CheckAbout::TheCard if !check.question.text.trim().is_empty() => {
            card::sentence(card, &check.question)
                .map_or_else(|| CheckTitle::Card(check.question.clone()), CheckTitle::App)
        }
        CheckAbout::TheCard => CheckTitle::App(w::approval::check_title(lang)),
        CheckAbout::Programs { with_worktrees } => CheckTitle::App(render(
            lang,
            if with_worktrees {
                w::approval::programs_ask_worktrees
            } else {
                w::approval::programs_ask
            },
        )),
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
    name(fonso.name.as_deref(), Of::Fonso, Some(&fonso.id))
}

fn requester(who: Option<&Who>) -> Requester {
    match who {
        Some(Who::Fonso(fonso)) => Requester::new(w::Asker::Fonso, fonso_name(fonso)),
        Some(Who::Worker { of, .. }) => Requester::new(w::Asker::Worker, fonso_name(of)),
        Some(Who::Program(program)) => match name(Some(&program.text), Of::Program, None) {
            Some(program) => Requester {
                program,
                ..Requester::new(w::Asker::Program, None)
            },
            None => Requester::new(w::Asker::Nobody, None),
        },
        Some(Who::QuickSession { .. }) => Requester::new(w::Asker::Quick, None),
        Some(Who::NotNamed) | None => Requester::new(w::Asker::Nobody, None),
    }
}

/// Who asks, as the title of the page and above a line in a list.
pub(crate) fn who_asks(lang: Language, who: Option<&Who>) -> Sentence {
    let who = requester(who);
    w::approval::who_asks(lang, who.kind, who.fonso, who.program)
}

/// Where a yes counts, and the computer that asks if that isn't the same.
pub(crate) fn place_words(lang: Language, place: &Place) -> (Sentence, Option<Sentence>) {
    match place {
        Place::On(name) => (
            w::approval::approval_on(lang, home_name(Some(name), None)),
            None,
        ),
        Place::EveryComputer { asked_on } => (
            w::approval::approval_everywhere(lang),
            Some(w::approval::approval_asked_on(
                lang,
                home_name(Some(asked_on), None),
            )),
        ),
    }
}

fn head(lang: Language, page: &Page) -> Head {
    let work = match page.who.as_ref() {
        Some(Who::Worker { title, .. }) => {
            quoted(lang, title.as_ref().map(|text| text.text.as_str()))
                .map(|what| w::approval::approval_worker_title(lang, what))
        }
        Some(Who::QuickSession { project }) => {
            quoted(lang, project.as_ref().map(|text| text.text.as_str()))
                .map(|what| w::approval::quick_project(lang, what))
        }
        Some(Who::Fonso(_) | Who::Program(_) | Who::NotNamed) | None => None,
    };
    let (place, asked_on) = place_words(lang, &page.place);
    Head {
        title: who_asks(lang, page.who.as_ref()),
        work,
        place,
        asked_on,
        filed_by: name(
            page.filed_by.as_ref().map(|text| text.text.as_str()),
            Of::Program,
            None,
        )
        .map(|part| w::approval::approval_filed_by(lang, part)),
    }
}

fn state(lang: Language, page: &Page, device: Device) -> Option<Heading> {
    let computer_name = Some(computer_of(&page.place));
    let inside = || home_name(computer_name, None);
    let single = |key| Some(Heading::new(render(lang, key), None));
    match &page.state {
        State::Looking => single(w::approval::approval_opening),
        // A refusal is an answer from the computer; it doesn't mean the computer is unreachable.
        State::Away if page.line == Some(Line::PhoneNotAccepted) => Some(Heading::new(
            line(lang, &Line::PhoneNotAccepted, page, device),
            None,
        )),
        State::Away => Some(Heading::new(
            w::approval::cant_reach(lang, inside()),
            Some(w::approval::approval_away(lang, inside())),
        )),
        State::Open { without } => match without {
            // The note above the buttons says it.
            None | Some(Without::KeyNotListed) => None,
            Some(Without::OnlyInforms) => single(w::approval::approval_informs),
            Some(Without::Elsewhere) => single(w::approval::approval_elsewhere),
        },
        State::Checking { .. } | State::Signing { .. } => single(w::approval::approval_verifying),
        State::Sending { .. } => single(w::approval::approval_sending),
        State::AtTheVault(step) => Some(at_the_vault(lang, *step, page)),
        State::Unsure => single(w::approval::approval_unsure),
        State::NotKnown => Some(Heading::new(
            w::approval::approval_not_known(lang, inside()),
            None,
        )),
        State::Over => single(w::approval::approval_expired),
        State::Settled(settled) => {
            // Pending changes can arrive on another card until somebody undoes them.
            if settled.how == Ending::Expired
                && page
                    .what
                    .as_ref()
                    .is_some_and(|what| what.kind == Kind::Settings)
            {
                Some(Heading::new(
                    w::approval::settings_expired(lang),
                    Some(w::approval::settings_still_wait(lang)),
                ))
            } else {
                let kind = page.what.as_deref().map(|what| &what.kind);
                let facts = page.signed.as_ref().and_then(|one| one.facts.as_deref());
                Some(Heading::new(
                    ending(lang, settled, kind),
                    outcome(lang, settled, kind, facts),
                ))
            }
        }
        State::Unreadable
            if page
                .what
                .as_ref()
                .is_some_and(|what| what.kind == Kind::RecoveryTransfer) =>
        {
            None
        }
        State::Unreadable => single(w::approval::approval_elsewhere),
        State::Gone(gone) => match gone {
            Gone::NotThere => Some(Heading::new(
                w::approval::approval_gone(lang),
                Some(w::approval::approval_gone_from(
                    lang,
                    home_name(computer_name, None),
                )),
            )),
            Gone::FonsoDecides => single(w::approval::approval_fonso_decides),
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

fn at_the_vault(lang: Language, step: AtVault, page: &Page) -> Heading {
    let (vault, id) = vault_of(page);
    let who = requester(page.who.as_ref());
    match step {
        AtVault::Asking => Heading::new(
            w::approval::vault_asking(lang, home_name(vault, id)),
            Some(w::approval::vault_can_close(lang)),
        ),
        AtVault::Unsure => Heading::new(
            w::approval::approval_unsure(lang),
            Some(w::approval::vault_unsure(lang, home_name(vault, id))),
        ),
        AtVault::Telling => Heading::new(
            w::approval::vault_telling(lang, who.kind, who.fonso, who.program),
            None,
        ),
        AtVault::NotHeard => Heading::new(
            w::approval::vault_not_heard(lang, who.kind, who.fonso, who.program),
            None,
        ),
        AtVault::MayBeAllowed => Heading::new(w::approval::vault_maybe(lang), None),
    }
}

fn settled_words(lang: Language, settled: &Settled) -> SettledWords {
    SettledWords {
        at: settled
            .at
            .map(|at| w::approval::name_alone(lang, Filling::time(at))),
        always_allowed: (!settled.lasting.is_empty())
            .then(|| w::approval::approval_always_allowed(lang)),
        replaced: settled
            .replaced_by
            .as_ref()
            .map(|_| w::approval::approval_replaced(lang)),
        open_newer: settled
            .replaced_by
            .as_ref()
            .map(|_| w::approval::approval_open_newer(lang)),
    }
}

fn ending(lang: Language, settled: &Settled, kind: Option<&Kind>) -> Sentence {
    let answered = |choice: &Option<CardText>| {
        // The word of a choice about settings could sound as if something had changed. Whether anything has, the card doesn't say.
        if kind == Some(&Kind::Settings) {
            return None;
        }
        let choice = quoted(lang, choice.as_ref().map(|choice| choice.text.as_str()))?;
        Some(render1(
            lang,
            by(
                settled.by,
                [
                    w::approval::approval_you_chose,
                    w::approval::approval_other_device,
                    w::approval::approval_by_fonso,
                    w::approval::approval_already,
                ],
            ),
            choice,
        ))
    };
    match &settled.how {
        Ending::Allowed(choice) => answered(choice).unwrap_or_else(|| {
            render(
                lang,
                by(
                    settled.by,
                    [
                        w::approval::approval_you_allowed,
                        w::approval::approval_other_device_allowed,
                        w::approval::approval_fonso_allowed,
                        w::approval::approval_allowed,
                    ],
                ),
            )
        }),
        Ending::ApprovalRecorded => w::approval::approval_recorded(lang),
        Ending::Declined(choice) => answered(choice).unwrap_or_else(|| {
            render(
                lang,
                by(
                    settled.by,
                    [
                        w::approval::approval_you_declined,
                        w::approval::approval_other_device_declined,
                        w::approval::approval_fonso_declined,
                        w::approval::approval_declined,
                    ],
                ),
            )
        }),
        Ending::Unclear(choice) => {
            answered(choice).unwrap_or_else(|| w::approval::approval_unclear(lang))
        }
        Ending::Expired => w::approval::approval_expired_unanswered(lang),
        Ending::Withdrawn => w::approval::approval_withdrawn(lang),
        Ending::AccessAdded => w::approval::approval_access_added(lang),
        Ending::PersonStopped => w::approval::approval_person_stopped(lang),
    }
}

fn by<T>(by: By, [you, device, fonso, other]: [T; 4]) -> T {
    match by {
        By::ThisPhone => you,
        By::AnotherDevice => device,
        By::Fonso => fonso,
        By::Somebody | By::Nobody => other,
    }
}

fn outcome(
    lang: Language,
    settled: &Settled,
    kind: Option<&Kind>,
    facts: Option<&Facts>,
) -> Option<Sentence> {
    if kind == Some(&Kind::RecoveryTransfer) {
        return None;
    }
    match settled.how {
        Ending::Allowed(_) => {}
        Ending::ApprovalRecorded
        | Ending::Declined(_)
        | Ending::Unclear(_)
        | Ending::Expired
        | Ending::Withdrawn
        | Ending::AccessAdded
        | Ending::PersonStopped => return None,
    }
    // Settings and vault access have no Fonso acting on the result. Their sentence stands until the computer reports a concrete outcome.
    if matches!(settled.outcome, None | Some(Outcome::Awaited)) {
        if kind == Some(&Kind::Settings) {
            return Some(w::approval::outcome_settings_allowed(lang));
        }
        if kind == Some(&Kind::VaultAccess) {
            let new_plugin = matches!(
                facts,
                Some(Facts::VaultAccess(access))
                    if matches!(&access.change, VaultChange::TakesIn { .. })
            );
            return Some(render(
                lang,
                if new_plugin {
                    w::approval::outcome_vault_access_new_plugin
                } else {
                    w::approval::outcome_vault_access_allowed
                },
            ));
        }
    }
    Some(render(
        lang,
        match &settled.outcome {
            // Most requests never get a report, so waiting for one would stand there for good.
            None => return None,
            Some(Outcome::Awaited) => w::approval::outcome_waiting,
            // A command can go on for hours after it was reported.
            Some(Outcome::Done) if kind == Some(&Kind::SandboxEscape) => {
                w::approval::outcome_started
            }
            Some(Outcome::Done) => w::approval::outcome_done,
            Some(Outcome::NotDone(reason)) => match reason.as_deref() {
                // Older versions of Approvals wrote this by themselves when the chat ended, also when the action had run.
                Some("session_ended") => w::approval::outcome_unknown,
                Some("target_gone") => w::approval::outcome_target_gone,
                Some("grant_store_unavailable") => w::approval::outcome_not_recorded,
                Some("refused_at_dispatch") => w::approval::outcome_refused,
                Some(_) | None => w::approval::outcome_not_done,
            },
            Some(Outcome::NotKnown) => w::approval::outcome_unknown,
            Some(Outcome::Other(_)) => w::approval::outcome_newer,
        },
    ))
}

fn end(lang: Language, end: End, device: Device) -> Option<Sentence> {
    match end {
        End::Never => None,
        End::At(until) => Some(w::approval::approval_expires_in(lang, until)),
        End::NotKnown => Some(w::approval::approval_end_unknown(lang, device.into())),
    }
}

fn only_decline(lang: Language, why: OnlyDecline, page: &Page, device: Device) -> Option<Sentence> {
    let who = page.who.as_ref();
    if page.key_note == Some(KeyNote::NotListed) {
        // Nothing can be answered here, whatever the card itself would allow, and the note has said so.
        return None;
    }
    if page.state
        == (State::Open {
            without: Some(Without::Elsewhere),
        })
    {
        // Not even a no can be given here, so no sentence may offer one. The state says where to answer.
        return match why {
            OnlyDecline::UnknownKind | OnlyDecline::UnknownChoice | OnlyDecline::NotReadable => {
                Some(w::approval::only_unanswerable(lang))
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
        OnlyDecline::NotBuilt => w::approval::approval_not_built(lang),
        OnlyDecline::UnknownKind | OnlyDecline::UnknownChoice | OnlyDecline::NotReadable => {
            let who = requester(who);
            w::approval::only_unreadable(lang, who.kind, who.fonso, who.program)
        }
        OnlyDecline::HiddenCharacters => w::approval::only_hidden(lang, device.into()),
        OnlyDecline::Input => w::approval::only_input(lang),
        OnlyDecline::NoDecline => w::approval::approval_elsewhere(lang),
        OnlyDecline::NoComputerName => w::approval::only_no_computer(lang, device.into()),
        OnlyDecline::AppNotProven => w::approval::only_app_not_proven(lang, device.into()),
    })
}

fn line(lang: Language, line: &Line, page: &Page, device: Device) -> Sentence {
    let name = Some(computer_of(&page.place));
    match line {
        Line::Changed => w::approval::line_changed(lang),
        Line::ChoicesGone { names, more } => choices_gone(lang, names, *more),
        Line::Replaced => w::approval::line_replaced(lang),
        Line::TextChanged => w::approval::text_changed(lang),
        Line::WrongChoices { .. } => w::approval::line_wrong_choices(lang),
        Line::NothingApproved => w::approval::line_nothing_approved(lang),
        Line::ConfirmationNowNeeded => w::approval::line_confirmation_now_needed(lang),
        Line::NoCheck(why) => super::outside::no_check(lang, *why, device),
        Line::NotOffered => w::approval::line_not_offered(lang),
        Line::PhoneNotAccepted => {
            w::approval::line_phone_not_accepted(lang, device.into(), home_name(name, None))
        }
        Line::YesNotAccepted => {
            w::signed::here_not_accepted(lang, device.into(), home_name(name, None))
        }
        Line::NotAnswered => w::approval::line_not_answered(lang),
        Line::NotSent => w::approval::line_not_sent(lang, home_name(name, None)),
        Line::Signed(one) => signed::line(lang, one, name, vault_of(page), device),
    }
}

/// Which choices fell away while the person was choosing. A choice without a name that can be shown is only counted.
fn choices_gone(lang: Language, names: &[CardText], more: usize) -> Sentence {
    let readable: Vec<_> = names
        .iter()
        .filter(|one| quoted(lang, Some(&one.text)).is_some())
        .collect();
    let unnamed = (names.len() - readable.len()).saturating_add(more);
    match (readable.as_slice(), unnamed) {
        ([], _) => w::approval::line_choices_gone_unnamed(lang, unnamed as u64),
        ([only], 0) => quoted(lang, Some(&only.text)).map_or_else(
            || w::approval::line_choices_gone_unnamed(lang, 1),
            |one| w::approval::line_choice_gone(lang, one),
        ),
        (_, _) => Filling::first_quotes(
            lang,
            readable.into_iter().map(|one| one.text.as_str()),
            unnamed as u64,
        )
        .map_or_else(
            || {
                w::approval::line_choices_gone_unnamed(
                    lang,
                    names.len().saturating_add(more) as u64,
                )
            },
            |choices| w::approval::line_choices_gone(lang, choices),
        ),
    }
}

fn media_of(page: &Page) -> Option<&Media> {
    page.what.as_ref()?.media.as_deref()
}

/// What the underlined characters are, and before which buttons somebody should look at them. It names only buttons that stand there.
fn lookalikes(lang: Language, page: &Page) -> Option<Sentence> {
    let offers = |id: &str| {
        matches!(page.state, State::Open { .. } | State::GivesWay)
            && page.options.iter().any(|one| one.allows && one.id == id)
    };
    page.has_lookalikes.then(|| {
        render(
            lang,
            match (offers("run_once"), offers("always_programs")) {
                (true, true) => w::approval::escape_lookalikes_always,
                (true, false) => w::approval::escape_lookalikes,
                (false, _) => w::approval::escape_lookalikes_only,
            },
        )
    })
}

fn field_of(page: &Page) -> Option<&Field> {
    page.what.as_ref()?.field.as_ref()
}

fn field(lang: Language, page: &Page, device: Device) -> Option<FieldWords> {
    let field = field_of(page)?;
    let here = || home_name(Some(computer_of(&page.place)), None);
    let requester = field.requester.as_ref().map(|name| name.text.as_str());
    Some(FieldWords {
        hint: w::approval::field_type_here(lang),
        sealed: name(requester, Of::Program, None).map_or_else(
            || w::approval::field_sealed_nobody(lang, device.into(), here()),
            |who| w::approval::field_sealed(lang, device.into(), here(), who),
        ),
        note: match field.state {
            FieldState::TooLong => Some(w::approval::field_too_long(lang)),
            // While an answer is on its way the field is empty, too, and nobody has to type anything.
            FieldState::Empty if field.cleared && matches!(page.state, State::Open { .. }) => {
                Some(w::approval::field_cleared(lang))
            }
            FieldState::Empty | FieldState::Ready => None,
        },
    })
}

pub(crate) fn compared(
    lang: Language,
    comparison: &Comparison,
    card: Option<&CardSays>,
) -> ComparisonWords {
    ComparisonWords {
        title: w::approval::comparison_title(lang),
        rows: comparison
            .rows
            .iter()
            .map(|row| match &row.change {
                Change::Changed { .. } => Some(w::approval::entry_changed(lang)),
                Change::Added(_) => Some(w::approval::entry_added(lang)),
                Change::Removed(_) => Some(w::approval::entry_removed(lang)),
                Change::Other(_) => None,
            })
            .collect(),
        rest: if let Some(version) = card::translated(card, &comparison.against) {
            w::approval::comparison_rest_quoted(lang, version)
        } else {
            address(&comparison.against.text).map_or_else(
                || {
                    w::approval::comparison_rest_quoted(
                        lang,
                        marked(lang, Some(&comparison.against.text)),
                    )
                },
                |version| w::approval::comparison_rest(lang, version),
            )
        },
    }
}

fn question(page: &Page, app: &App<'_>) -> Option<Heading> {
    let lang = crate::language(app.language);
    let what = page.what.as_ref()?;
    if let Some(media) = &what.media {
        return Some(Heading::new(
            media::question(media, page.who.as_ref(), None, app),
            None,
        ));
    }
    match &what.kind {
        Kind::SandboxEscape => Some(Heading::new(
            w::approval::escape_title(lang),
            Some(w::approval::escape_warning(lang)),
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
        | Kind::RecoveryTransfer
        | Kind::RecoveryFile
        | Kind::Other(_) => None,
    }
}

fn details(lang: Language, page: &Page, card: Option<&CardSays>) -> Details {
    let Some(what) = &page.what else {
        return Details::default();
    };
    let reason = what
        .command
        .as_ref()
        .is_some_and(|cmd| quoted(lang, Some(&cmd.reason.text)).is_some());
    let note = what
        .note
        .as_ref()
        .is_some_and(|note| what.facts.iter().all(|fact| fact.value.text != note.text));
    let has_ended = matches!(page.state, State::Over | State::Settled(_) | State::Gone(_));
    let fonso = match page.who.as_ref() {
        Some(Who::Fonso(fonso) | Who::Worker { of: fonso, .. }) => Some(fonso),
        Some(Who::QuickSession { .. } | Who::Program(_) | Who::NotNamed) | None => None,
    };
    Details {
        in_their_words: (reason || note).then(|| {
            w::approval::why_in_words(lang, fonso.and_then(fonso_name).unwrap_or_else(unnamed))
        }),
        keeps_running: what
            .command
            .as_ref()
            .filter(|cmd| cmd.keeps_running)
            .map(|_| w::approval::escape_keeps_running(lang)),
        source: what.source.as_ref().map(|value| source(lang, value)),
        trial: what
            .dry_run
            .as_ref()
            .map(|_| w::approval::approval_trial(lang)),
        sign_in: (what.has_sign_in && !has_ended).then(|| {
            Heading::new(
                w::approval::approval_sign_in_on(
                    lang,
                    home_name(Some(computer_of(&page.place)), None),
                ),
                Some(w::approval::sign_in_button_there(lang)),
            )
        }),
        comparison: what
            .comparison
            .as_ref()
            .map(|value| compared(lang, value, card)),
        capabilities: (!what.capabilities.is_empty())
            .then(|| w::approval::capabilities_title(lang)),
    }
}

pub(crate) fn source(lang: Language, source: &phone_approval::Source) -> Sentence {
    let known = match source.language.to_ascii_lowercase().as_str() {
        "typescript" => "TypeScript",
        "javascript" => "JavaScript",
        "python" => "Python",
        "rust" => "Rust",
        "swift" => "Swift",
        "shell" => "Shell",
        _ => return w::settings::source(lang),
    };
    Filling::name(known, Of::Other, None).map_or_else(
        || w::settings::source(lang),
        |known| w::approval::source_in(lang, known),
    )
}

fn limit(lang: Language, section: &Section) -> Sentence {
    choose(lang, section.min, section.max, section.options.len() as u64)
}

pub(crate) fn choose(lang: Language, least: u64, most: u64, options: u64) -> Sentence {
    let number = Filling::count;
    match (least, most) {
        (0, 0) => w::approval::pick_none(lang),
        (0, max) => w::approval::pick_up_to(lang, number(max)),
        (min, max) if min == max => w::approval::pick_exactly(lang, number(min)),
        (1, 2) => w::approval::pick_one_or_two(lang),
        (min, max) if max == options => w::approval::pick_at_least(lang, number(min)),
        (min, max) => w::approval::pick_between(lang, number(max), number(min)),
    }
}

fn section(lang: Language, choosing: &Choosing, card: Option<&CardSays>) -> SectionWords {
    let section = &choosing.section;
    let limit = limit(lang, section);
    // The card has the word for one thing in English only. Those that are known have a sentence of their own in every language.
    let known = match (section.item_noun.as_deref(), section.max == 1) {
        (Some("mailbox"), true) => Some(w::What::OneMailbox),
        (Some("mailbox"), false) => Some(w::What::SomeMailboxes),
        (Some("calendar"), true) => Some(w::What::OneCalendar),
        (Some("calendar"), false) => Some(w::What::SomeCalendars),
        _ => None,
    };
    let missing = (!choosing.fits).then(|| {
        if let Some(known) = known {
            w::approval::pick_first_known(lang, known)
        } else if let Some(noun) = section
            .item_noun
            .as_deref()
            .filter(|_| card.is_none())
            .and_then(|noun| name(Some(noun), Of::Other, None))
        {
            render1(
                lang,
                if section.max == 1 {
                    w::approval::pick_first_one
                } else {
                    w::approval::pick_first_some
                },
                noun,
            )
        } else if let Some(label) = card::quoted(card, &section.label, lang) {
            w::approval::pick_first_in(lang, label)
        } else {
            limit.clone()
        }
    });
    let is_full = section.max > 0 && choosing.rows.iter().any(|row| !row.can_change);
    SectionWords {
        limit,
        missing,
        full: is_full.then(|| w::approval::pick_too_many(lang, Filling::count(section.max))),
        rows: (section.options.iter().zip(&choosing.rows))
            .map(|(thing, row)| row_words(lang, section, thing, *row, card))
            .collect(),
    }
}

fn row_words(
    lang: Language,
    section: &Section,
    thing: &Thing,
    row: Ticked,
    card: Option<&CardSays>,
) -> RowWords {
    // A card has only the word for one thing. Where several of it are to be named, the sentence has to know them by heart.
    let is_mail = section.item_noun.as_deref() == Some("mailbox");
    RowWords {
        stays_out: thing.stays_out.then(|| w::approval::pick_stays_out(lang)),
        more: thing.more.map(|more| {
            if is_mail {
                w::approval::pick_more_mailboxes(lang, more)
            } else {
                w::approval::pick_more(lang, Filling::count(more))
            }
        }),
        no_longer_follows: row.no_longer_follows.then(|| {
            let what = card::named(card, &thing.title).unwrap_or_else(unnamed);
            match (is_mail, thing.more) {
                (true, None) => w::approval::pick_no_new_mailboxes(lang, what),
                (false, None) => w::approval::pick_no_new(lang, what),
                (true, Some(more)) => w::approval::pick_no_new_mailboxes_nor_more(lang, what, more),
                (false, Some(more)) => w::approval::pick_no_new_nor_more(lang, more, what),
            }
        }),
    }
}

pub(crate) fn ticks(lang: Language, ticks: &TicksAllow, device: Device) -> TicksWords {
    let reason = |reason| TicksWords {
        title: None,
        reason: Some(reason),
        permissions: Vec::new(),
    };
    match ticks {
        TicksAllow::Reading => reason(w::approval::ticks_reading(lang)),
        TicksAllow::These(permissions) => TicksWords {
            title: Some(w::approval::install_you_allow(lang)),
            reason: None,
            permissions: permissions
                .iter()
                .map(|value| permission(lang, value))
                .collect(),
        },
        TicksAllow::NotRead => reason(w::approval::ticks_not_read(lang)),
        TicksAllow::CannotBeSigned(why) => reason(signed::only_no(lang, *why, device)),
    }
}

fn permission(lang: Language, permission: &ForGood) -> PermissionWords {
    PermissionWords {
        computers: signed::on(lang, &permission.permission.computers, true),
        replaces: signed::replaces(lang, &permission.permission),
    }
}

fn to_read(lang: Language, text: &ToRead, card: Option<&CardSays>) -> TextWords {
    TextWords {
        label: card::named(card, &text.label).map_or_else(
            || w::approval::details(lang),
            |label| w::approval::text_shown_here(lang, label),
        ),
        status: match text.is {
            TextIs::Opening => Some(w::approval::text_opening(lang)),
            TextIs::Here { was_read, .. } => (!was_read).then(|| w::approval::text_scroll(lang)),
            TextIs::Failed | TextIs::NotOnThisPhone => Some(w::approval::text_not_opened(lang)),
        },
        notes: card.map(|card| card.notes.clone()).unwrap_or_default(),
    }
}

fn programs(lang: Language, programs: &Programs, device: Device) -> ProgramWords {
    ProgramWords {
        title: w::approval::programs_from_now_on(lang),
        project: w::approval::programs_project(lang),
        programs: w::approval::programs_programs(lang),
        worktrees: programs
            .worktrees
            .as_ref()
            .filter(|trees| trees.is_ticked || programs.are != ProgramsAre::Allowed)
            .map(|_| w::approval::programs_worktrees(lang)),
        note: match programs.are {
            ProgramsAre::Offered => Some(w::approval::programs_warning(lang)),
            ProgramsAre::NotVisible => Some(w::approval::programs_hidden(lang, device.into())),
            ProgramsAre::NotPlain => Some(w::approval::programs_not_plain(lang)),
            ProgramsAre::Allowed => None,
        },
    }
}

fn option(lang: Language, offer: &Offer, page: &Page, app: &App<'_>) -> OptionWords {
    let device = app.device;
    let lasting = offer
        .signs
        .as_ref()
        .and_then(|signs| signs.choice.as_deref());
    let title = if page
        .what
        .as_ref()
        .is_some_and(|what| what.kind == Kind::RecoveryTransfer)
    {
        (!offer.allows)
            .then(|| crate::transfer::decline(lang))
            .flatten()
    } else if media_of(page).is_some() {
        Some(render(
            lang,
            if offer.allows {
                w::approval::media_allow_once
            } else {
                w::approval::media_deny
            },
        ))
    } else if !offer.allows && offer.label.text.trim().is_empty() {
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
                | Facts::VaultAccess(_)
                | Facts::RecoveryTransfer(_),
            )
            | None => 0,
        };
        let no_does = page.signed.as_ref().map(|signed| signed.no_does);
        Some(no_does.map_or_else(
            || w::approval::act_decline(lang),
            |does| crate::settings::no(lang, does, changes),
        ))
    } else {
        lasting.map(|lasting| {
            if lasting.lasts == Lasts::UntilRevoked {
                w::approval::choice_always(lang)
            } else {
                w::approval::parts(
                    lang,
                    w::approval::choice_for_now(lang).fill(),
                    signed::lasts(lang, lasting.lasts).fill(),
                )
            }
        })
    };
    let hint: Option<fn(Language) -> Sentence> = if offer.is_armed && !offer.allows {
        Some(w::approval::offer_armed_decline)
    } else if offer.is_armed {
        Some(if offer.is_dangerous {
            w::approval::offer_armed_danger
        } else {
            w::approval::offer_armed
        })
    // With a sign for the check on the button, words for it below would say it twice.
    } else if offer.allows && offer.needs_check && app.check != crate::CheckBy::Icon {
        Some(w::approval::offer_checks)
    } else {
        None
    };
    let name = Some(computer_of(&page.place));
    let pale = (offer.pale.as_ref()).map(|why| pale(lang, why, name, vault_of(page), device));
    OptionWords {
        in_folder_choice: false,
        title,
        hint: hint.map(|make| make(lang)),
        pale,
        then_a_tap: offer
            .then_a_tap_is_enough
            .then(|| w::approval::choice_then_a_tap(lang)),
        waits: waits(lang, offer, page),
        permission: lasting.map(|value| permission(lang, value)),
    }
}

/// Why something that needs a signature can't be tapped here.
pub(crate) fn pale(
    lang: Language,
    why: &Pale,
    home: Option<&str>,
    vault: (Option<&str>, Option<&str>),
    device: Device,
) -> Sentence {
    match why {
        Pale::CannotBeSigned(_) => w::approval::choice_unreadable(lang),
        Pale::ComputerTooOld => w::approval::no_too_old(lang, home_name(home, None)),
        Pale::NotReadYet => w::approval::no_not_read_yet(lang, home_name(home, None)),
        Pale::NotHere(why) => signed::not_here(lang, why, home, vault, device),
    }
}

/// What the person has to do before this yes can be tapped. A no never waits, and a pale choice can't be given at all.
fn waits(lang: Language, offer: &Offer, page: &Page) -> Option<Sentence> {
    if offer.waits_for_the_end {
        return Some(w::approval::ticks_to_the_end(lang));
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
        return Some(w::approval::text_scroll(lang));
    }
    field_of(page)
        .filter(|field| field.state == FieldState::Empty)
        .map(|_| w::approval::field_type_first(lang))
}
