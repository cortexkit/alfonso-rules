//! The one line about a card in a list, and what stands above it.

use phone_approval::{CardText, Glance, GlanceAsker, GlanceLine, Place, SecretGlance, Who};

use crate::{
    App, Key, Sentence,
    approval::{place_words, who_asks},
    en::{count, say, words},
    media,
    parts::{Filling, computer, device_words, quoted},
    settings::part,
    signed::{access_title, permission_title, sign_in_title, ssh_title, sudo_title},
};

/// The words of one row in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlanceWords {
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
pub fn glance(glance: &Glance, app: &App<'_>) -> GlanceWords {
    match app.language {
        crate::Language::English => {}
    }
    let (place, asked_on) = place_words(&glance.place);
    let here = match &glance.place {
        Place::On(name) | Place::EveryComputer { asked_on: name } => name.as_str(),
    };
    GlanceWords {
        above: match &glance.asker {
            GlanceAsker::Person { person } => who_asks(Some(person)),
            GlanceAsker::Issuer { module } => say(Key::WhoAsks, [part(module, true)]),
            GlanceAsker::Computer => say(Key::GlanceFrom, [computer(Some(here), None, false)]),
            GlanceAsker::ApprovalNeeded => words(Key::ApprovalNeeded),
        },
        line: line(glance, here, app),
        place,
        asked_on,
    }
}

fn line(glance: &Glance, here: &str, app: &App<'_>) -> Headline {
    Headline::App(match &glance.line {
        GlanceLine::Question(question) => return Headline::Card(question.clone()),
        GlanceLine::Sandbox => words(Key::EscapeTitle),
        GlanceLine::Spending => words(Key::GlanceSpending),
        GlanceLine::Media {
            kind: _,
            output,
            estimate_nanos,
            reservation_nanos,
        } => {
            let cost = media::cost_line(
                *estimate_nanos,
                reservation_nanos.unwrap_or(*estimate_nanos),
            );
            let who = match &glance.asker {
                GlanceAsker::Person { person } => media::asker(person, app),
                GlanceAsker::Issuer { .. }
                | GlanceAsker::Computer
                | GlanceAsker::ApprovalNeeded => words(Key::AFonsoFirst).parts,
            };
            match quoted(Some(&output.0)) {
                Some(output) => say(Key::GlanceMedia, [cost.parts, who, output]),
                None => say(Key::Parts, [cost.parts, who]),
            }
        }
        GlanceLine::Permission { decision, count } => permission_title(*decision, *count),
        GlanceLine::Secret(secret) => secret_title(secret, asker(&glance.asker, here, app)),
        // The list doesn't know how many settings it's about, because only the plan as a whole is signed.
        GlanceLine::Settings => count(Key::SettingsChangedInFiles, 1),
        GlanceLine::Install { flow } => quoted(Some(flow)).map_or_else(
            || words(Key::PermissionInstall),
            |flow| say(Key::InstallTitle, [flow]),
        ),
        GlanceLine::VaultAccess { who, new_plugin } => access_title(who, *new_plugin),
        GlanceLine::RecoveryFile => words(Key::GlanceRecoveryFile),
        GlanceLine::Unreadable => words(Key::GlanceUnreadable),
    })
}

fn secret_title(secret: &SecretGlance, who: Filling) -> Sentence {
    match secret {
        SecretGlance::Use { count: 0 | 1 } => say(Key::WantsSecret, [who]),
        SecretGlance::Use { count } => say(Key::WantsSecrets, [who, crate::parts::number(*count)]),
        SecretGlance::Login { name, origins } => {
            sign_in_title(name, origins).unwrap_or_else(|| say(Key::WantsSecret, [who]))
        }
        SecretGlance::Sudo { user } => sudo_title(who, user),
        SecretGlance::Ssh { host } => ssh_title(who, host),
    }
}

/// Who wants to use a secret, in the words of the page. When the list can't say whether it's a Fonso, neither does the sentence.
fn asker(asker: &GlanceAsker, here: &str, app: &App<'_>) -> Filling {
    let on_the_computer = |key| say(key, [computer(Some(here), None, false)]).parts;
    match asker {
        GlanceAsker::Person { person } => match person {
            Who::Fonso(fonso) => crate::approval::fonso_name(fonso)
                .unwrap_or_else(|| say(Key::AskerUnknown, [device_words(app.device, false)]).parts),
            Who::Worker { of, .. } => say(Key::BellWorker, [crate::approval::a_fonso(of)]).parts,
            Who::Program(_) | Who::QuickSession { .. } | Who::NotNamed => {
                on_the_computer(Key::AskerOther)
            }
        },
        GlanceAsker::Issuer { .. } | GlanceAsker::Computer | GlanceAsker::ApprovalNeeded => {
            on_the_computer(Key::SomethingOn)
        }
    }
}
