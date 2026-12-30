//! The one line about a card in a list, and what stands above it.

use phone_approval::{
    CardText, Glance, GlanceAsker, GlanceLine, GlanceReading, Place, SecretGlance, Who,
};

use crate::{
    App, CardSays, Device,
    approval::{place_words, who_asks},
    card, media,
    parts::{FillSentence, Requester, home_name, quoted, unnamed},
    settings::module,
    signed::{
        access_title, full_name, permission_title, program_title, secrets_title, sign_in_title,
        ssh_title, sudo_title,
    },
    w,
};
use sentences::{Language, Of, Sentence};

/// The words of one row in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlanceWords {
    /// The card's question in the person's language, if it can be read from the whole card.
    pub card: Option<CardSays>,
    /// What stands above the line: who asks, or which computer.
    pub above: Sentence,
    /// What the card is about.
    pub line: Headline,
    /// Where it counts, for a list with the cards of several computers.
    pub place: Sentence,
    /// The computer that asks, when a yes counts on all of them.
    pub asked_on: Option<Sentence>,
}

/// The main line of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Headline {
    /// The requester's own question, unchanged. Draw it in the look of somebody else's words, as on the page.
    Card(CardText),
    /// The app's sentence.
    App(Sentence),
}

/// Puts words to one row of a list. The end of the card stays in [`Glance::expires_at_ms`], because only the app's clock can say how
/// long that is.
pub fn glance(reading: &GlanceReading, app: &App<'_>) -> GlanceWords {
    let lang = crate::language(app.language);
    let glance = reading.glance();
    let transfer = match &glance.line {
        GlanceLine::RecoveryTransfer(names) => Some(crate::transfer::question(lang, names)),
        _ => None,
    };
    let unnamed_place = Place::On(String::new());
    let location = if transfer == Some(None) {
        &unnamed_place
    } else {
        &glance.place
    };
    let (place, asked_on) = place_words(lang, location);
    let here = match &glance.place {
        Place::On(name) | Place::EveryComputer { asked_on: name } => name.as_str(),
    };
    let card = card::for_glance(reading, lang, app);
    let line = line(glance, here, card.as_ref(), transfer.flatten(), app);
    GlanceWords {
        card,
        above: match &glance.asker {
            GlanceAsker::Person { person } => who_asks(lang, Some(person)),
            GlanceAsker::Issuer { module: id } => w::glance::module_asks(lang, module(id)),
            GlanceAsker::Computer => w::glance::glance_from(lang, home_name(Some(here), None)),
            GlanceAsker::ApprovalNeeded => w::approval::approval_needed(lang),
        },
        line,
        place,
        asked_on,
    }
}

fn line(
    glance: &Glance,
    here: &str,
    card: Option<&CardSays>,
    transfer: Option<Sentence>,
    app: &App<'_>,
) -> Headline {
    let lang = crate::language(app.language);
    Headline::App(match &glance.line {
        GlanceLine::Question(question) => return Headline::Card(question.clone()),
        GlanceLine::Sandbox => w::approval::escape_title(lang),
        GlanceLine::Spending => w::glance::glance_spending(lang),
        GlanceLine::Media {
            kind: _,
            output,
            estimate_nanos,
            reservation_nanos,
        } => {
            let cost = media::cost_line(
                lang,
                *estimate_nanos,
                reservation_nanos.unwrap_or(*estimate_nanos),
            );
            let who = match &glance.asker {
                GlanceAsker::Person { person } => media::asker(person, app),
                GlanceAsker::Issuer { .. }
                | GlanceAsker::Computer
                | GlanceAsker::ApprovalNeeded => unnamed(),
            };
            match card::quoted(card, output, lang) {
                Some(output) => w::glance::glance_media(lang, cost.fill(), who, output),
                None => w::glance::glance_media_no_output(lang, cost.fill(), who),
            }
        }
        GlanceLine::Permission { decision, count } => permission_title(lang, *decision, *count),
        GlanceLine::Secret(secret) => secret_title(lang, secret, glance, here, app.device),
        // Only the plan as a whole is signed, so the list knows neither how many settings it's about nor whether a file was changed already.
        GlanceLine::Settings => w::glance::glance_settings(lang),
        GlanceLine::Install { flow } => quoted(lang, Some(flow)).map_or_else(
            || w::signed::permission_install(lang),
            |flow| w::signed::install_title(lang, flow),
        ),
        GlanceLine::VaultAccess { who, new_plugin } => access_title(lang, who, *new_plugin),
        GlanceLine::RecoveryTransfer(_) => {
            transfer.unwrap_or_else(|| w::glance::glance_unreadable(lang))
        }
        GlanceLine::RecoveryFile => w::glance::glance_recovery_file(lang),
        GlanceLine::Unreadable => w::glance::glance_unreadable(lang),
    })
}

fn secret_title(
    lang: Language,
    secret: &SecretGlance,
    glance: &Glance,
    here: &str,
    device: Device,
) -> Sentence {
    let who = || asker(&glance.asker, here);
    match secret {
        SecretGlance::Use { count } => secrets_title(lang, who(), device, *count),
        SecretGlance::Login { name, origins } => sign_in_title(lang, name, origins)
            .unwrap_or_else(|| secrets_title(lang, who(), device, 1)),
        SecretGlance::Sudo { user } => sudo_title(lang, who(), device, user),
        SecretGlance::Ssh { host } => ssh_title(lang, who(), device, host),
        SecretGlance::Program {
            program,
            part,
            fonso,
        } => (|| {
            program_title(
                lang,
                part,
                fonso.as_ref(),
                device,
                full_name(program, Of::Program, None)?,
                full_name(here, Of::Computer, None)?,
            )
        })()
        .unwrap_or_else(|| w::glance::glance_unreadable(lang)),
    }
}

/// Who wants to use a secret, in the words of the page. When the list can't say whether it's a Fonso, neither does the sentence.
fn asker(asker: &GlanceAsker, here: &str) -> Requester {
    let on_the_computer = |kind| Requester {
        home: home_name(Some(here), None),
        ..Requester::new(kind, None)
    };
    match asker {
        GlanceAsker::Person { person } => match person {
            Who::Fonso(fonso) => crate::approval::fonso_name(fonso).map_or_else(
                || Requester::new(w::Asker::UnknownFonso, None),
                |name| Requester::new(w::Asker::Fonso, Some(name)),
            ),
            Who::Worker { of, .. } => {
                Requester::new(w::Asker::Worker, crate::approval::fonso_name(of))
            }
            Who::Program(_) | Who::QuickSession { .. } | Who::NotNamed => {
                on_the_computer(w::Asker::ProgramOnHome)
            }
        },
        GlanceAsker::Issuer { .. } | GlanceAsker::Computer | GlanceAsker::ApprovalNeeded => {
            on_the_computer(w::Asker::SomethingOnHome)
        }
    }
}
