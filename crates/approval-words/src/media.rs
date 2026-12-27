//! Words for a request to spend on generated media. They come only from the card's typed facts and from the app's own names.
//!
//! An id is only good for looking up a name. When the app has none, a neutral word stands in its place, never the id.

use phone_approval::{Fonso, Media, MediaKind, MediaReason, MediaRule, Offer, SpendingFor, Who};

use crate::{
    App, CardSays, Device, card,
    parts::{
        FillSentence, Filling, money, name, plain_address_or_marked, render, render1, unnamed,
    },
    w,
};
use sentences::{Language, Of, Sentence};

/// What a media spending card says. Its question is in [`Shown::question`](crate::Shown::question), and the two buttons are in
/// [`Shown::options`](crate::Shown::options).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaWords {
    /// What sort of thing is made, in the app's own word.
    pub kind: Sentence,
    /// The model and the provider that makes it.
    pub model: LabelledWords,
    /// The cost. When it can turn out higher, it's called an estimate and names the amount that is held for it, too.
    pub cost: LabelledWords,
    /// The project that it's for, if the request names one.
    pub project: Option<LabelledWords>,
    /// The rule that made it ask, as it was then.
    pub asked_by: LabelledWords,
    /// How many allowances and limits it would cross, above [`crossed`](Self::crossed). `None` if it's none.
    pub crossed_title: Option<Sentence>,
    /// Each allowance that it would cross, then each spending limit.
    pub crossed: Vec<CrossedRow>,
    /// That the provider may charge more than the amount that is held. Above the buttons, and only as long as there's a yes.
    pub may_cost_more: Option<Sentence>,
    /// That the yes counts for this request alone. Below the buttons, and only as long as there's a yes.
    pub only_this_one: Option<Sentence>,
}

/// A label and what stands beside or below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelledWords {
    /// What it is.
    pub label: Sentence,
    /// What it says.
    pub value: Sentence,
}

/// One allowance or spending limit that the request would cross.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrossedRow {
    /// Whom it covers, for the face or the symbol of the row.
    pub covers: Covers,
    /// Whom and what it covers.
    pub title: Sentence,
    /// How much it allows in which time, and what was left when the request came.
    pub amounts: Sentence,
}

/// One line about for whom an ordinary spending limit would be crossed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendsFor {
    /// Whom it covers, for the face or the symbol of the line.
    pub covers: Covers,
    /// “For Ada”, the project, or “OpenRouter · work”.
    pub title: Sentence,
}

/// Whom an allowance or a limit covers. The ids only find a picture and are never shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Covers {
    /// One Fonso.
    Fonso(Option<String>),
    /// Everyone in a project.
    Project(Option<String>),
    /// Everyone in a workspace.
    Workspace(Option<String>),
    /// Everything that one sign-in pays for. It has no id here, because nobody may show it.
    SignIn,
    /// All Fonsos.
    Everyone,
}

pub(crate) fn show(
    media: &Media,
    who: Option<&Who>,
    options: &[Offer],
    app: &App<'_>,
) -> MediaWords {
    let lang = crate::language(app.language);
    let labelled = |label, value| LabelledWords {
        label: render(lang, label),
        value,
    };
    let holds_more = media.reservation_nanos() > media.estimate_nanos;
    let estimate = money(media.estimate_nanos);
    let has_a_yes = options.iter().any(|one| one.allows);
    MediaWords {
        kind: render(
            lang,
            match media.kind {
                MediaKind::Image => w::media::media_images,
                MediaKind::Video => w::media::media_video,
                MediaKind::Speech => w::media::media_speech,
                MediaKind::Transcription => w::media::media_transcription,
                MediaKind::Music => w::media::media_music,
            },
        ),
        model: labelled(
            w::media::media_model,
            w::approval::parts(
                lang,
                plain_address_or_marked(lang, &media.model.text),
                provider(&media.provider.text, app),
            ),
        ),
        cost: if holds_more {
            labelled(
                w::media::media_estimated_cost,
                w::media::media_to_reserve(lang, estimate, money(media.reservation_nanos())),
            )
        } else {
            labelled(
                w::media::media_cost,
                w::approval::name_alone(lang, estimate),
            )
        },
        project: media.project_id.as_deref().map(|id| {
            labelled(
                w::approval::programs_project,
                w::approval::name_alone(lang, project(Some(id), app)),
            )
        }),
        asked_by: labelled(w::media::media_asked_by, asked_by(media, who, app)),
        crossed_title: crossed_title(lang, media.allowances.len(), media.limits.len()),
        crossed: crossed(media, who, app),
        may_cost_more: (holds_more && has_a_yes).then(|| w::media::media_may_cost_more(lang)),
        only_this_one: has_a_yes.then(|| w::media::media_only_this_one(lang)),
    }
}

/// The Fonso, the project and the saved key of an ordinary spending card, as far as this app has a name for them. Without one there's
/// no line: the card's own words say already that it's some Fonso.
pub(crate) fn spends_for(of: &SpendingFor, who: Option<&Who>, app: &App<'_>) -> Vec<SpendsFor> {
    let lang = crate::language(app.language);
    let fonso = of.agent_id.as_deref().and_then(|id| {
        Some(SpendsFor {
            covers: Covers::Fonso(Some(id.to_owned())),
            title: w::media::spending_for(lang, known_fonso(id, who, app)?),
        })
    });
    let project = of.project_id.as_deref().and_then(|id| {
        let title = name((app.project)(id).as_deref(), Of::Project, Some(id))?;
        Some(SpendsFor {
            covers: Covers::Project(Some(id.to_owned())),
            title: w::approval::name_alone(lang, title),
        })
    });
    let saved = of.credential_id.as_deref().and_then(|id| {
        // `apikey:openrouter:work`: how it signs in, where, and what it's called.
        let service = id.split(':').nth(1)?;
        let service = name(
            (app.provider)(service).as_deref(),
            Of::Provider,
            Some(service),
        )?;
        let title = match name((app.saved)(id).as_deref(), Of::Other, None) {
            Some(its) => w::approval::parts(lang, service, its),
            None => w::approval::name_alone(lang, service),
        };
        Some(SpendsFor {
            covers: Covers::SignIn,
            title,
        })
    });
    [fonso, project, saved].into_iter().flatten().collect()
}

/// "Ada wants to make “one 10-second video”". The output is the Spending Tracker's word, so it stands between marks.
pub(crate) fn question(
    media: &Media,
    who: Option<&Who>,
    card: Option<&CardSays>,
    app: &App<'_>,
) -> Sentence {
    let lang = crate::language(app.language);
    let asks = fonso(Some(&media.agent_id), who, app);
    match card::quoted(card, &media.output, lang) {
        Some(output) => w::media::media_wants(lang, asks, output),
        None => w::media::media_wants_unnamed(lang, asks),
    }
}

/// The amounts for the system's prompt, the cost first: a prompt that is cut loses its end.
pub(crate) fn cost_line(lang: Language, estimate_nanos: u64, reservation_nanos: u64) -> Sentence {
    if reservation_nanos > estimate_nanos {
        w::media::media_estimate_short(lang, money(estimate_nanos), money(reservation_nanos))
    } else {
        w::media::media_cost_short(lang, money(estimate_nanos))
    }
}

/// Who a row in a list says it's from.
pub(crate) fn asker(who: &Who, app: &App<'_>) -> Filling {
    match who {
        Who::Fonso(one) | Who::Worker { of: one, .. } => fonso(Some(&one.id), Some(who), app),
        Who::QuickSession { .. } | Who::Program(_) | Who::NotNamed => fonso(None, None, app),
    }
}

/// The name of the Fonso with this id: this app's own, or else the one that the page has for it.
fn fonso(id: Option<&str>, who: Option<&Who>, app: &App<'_>) -> Filling {
    id.and_then(|id| known_fonso(id, who, app))
        .unwrap_or_else(unnamed)
}

fn known_fonso(id: &str, who: Option<&Who>, app: &App<'_>) -> Option<Filling> {
    let known = (app.fonso)(id).or_else(|| match who {
        Some(
            Who::Fonso(Fonso {
                id: its,
                name: Some(name),
                ..
            })
            | Who::Worker {
                of:
                    Fonso {
                        id: its,
                        name: Some(name),
                        ..
                    },
                ..
            },
        ) if its == id => Some(name.clone()),
        _ => None,
    });
    name(known.as_deref(), Of::Fonso, Some(id))
}

fn project(id: Option<&str>, app: &App<'_>) -> Filling {
    let lang = crate::language(app.language);
    let known = id.and_then(|id| (app.project)(id));
    name(known.as_deref(), Of::Project, id)
        .unwrap_or_else(|| w::media::media_a_project(lang).fill())
}

fn workspace(id: Option<&str>, app: &App<'_>) -> Filling {
    let lang = crate::language(app.language);
    let known = id.and_then(|id| (app.workspace)(id));
    name(known.as_deref(), Of::Workspace, id)
        .unwrap_or_else(|| w::media::media_a_workspace(lang).fill())
}

fn provider(id: &str, app: &App<'_>) -> Filling {
    let lang = crate::language(app.language);
    name((app.provider)(id).as_deref(), Of::Provider, Some(id))
        .unwrap_or_else(|| w::media::media_a_provider(lang, app.device.into()).fill())
}

/// Whom a rule or a limit covers, and how that is called.
fn covered(scope: &str, id: Option<&str>, who: Option<&Who>, app: &App<'_>) -> (Covers, Filling) {
    let lang = crate::language(app.language);
    let own = || id.map(str::to_owned);
    match scope {
        "alfonso" => (
            Covers::Fonso(own()),
            w::media::media_fonso_label(lang, fonso(id, who, app)).fill(),
        ),
        "project" => (Covers::Project(own()), project(id, app)),
        "workspace" => (Covers::Workspace(own()), workspace(id, app)),
        "sign_in" => (Covers::SignIn, w::media::media_a_sign_in(lang).fill()),
        _ => (Covers::Everyone, w::media::media_everyone(lang).fill()),
    }
}

/// What a rule covers. A word that this version doesn't know never reaches the page: the card can't be read then.
fn what(lang: Language, covers: &str) -> Filling {
    render(
        lang,
        match covers {
            "image" => w::media::media_images,
            "video" => w::media::media_video,
            "speech" => w::media::media_speech,
            "transcription" => w::media::media_transcription,
            "music" => w::media::media_music,
            "media" => w::media::media_all,
            _ => w::media::media_other,
        },
    )
    .fill()
}

fn asked_by(media: &Media, who: Option<&Who>, app: &App<'_>) -> Sentence {
    let lang = crate::language(app.language);
    match media.reason {
        MediaReason::DefaultAsk => w::media::media_default_ask(lang),
        MediaReason::Limit => w::media::media_spending_limit(lang),
        MediaReason::RuleAsk | MediaReason::Allowance => {
            let Some(rule) = &media.rule else {
                return unshown(lang, app.device);
            };
            let title = rule_title(rule, who, app).1;
            let says = if rule.mode == "ask" {
                w::media::media_ask_every_time(lang)
            } else {
                amounts(lang, rule, app.device)
            };
            w::approval::parts(lang, title.fill(), says.fill())
        }
    }
}

fn rule_title(rule: &MediaRule, who: Option<&Who>, app: &App<'_>) -> (Covers, Sentence) {
    let lang = crate::language(app.language);
    let (covers, whom) = covered(&rule.scope, rule.id.as_deref(), who, app);
    (
        covers,
        w::approval::parts(lang, whom, what(lang, &rule.covers)),
    )
}

/// "$20.00 a month · $1.12 left".
fn amounts(lang: Language, rule: &MediaRule, device: Device) -> Sentence {
    let limit = rule
        .limit_nanos
        .map(|limit| allowed(lang, limit, rule.period.as_deref()));
    let left = rule.left_nanos().map(|value| left(lang, value));
    match (limit, left) {
        (Some(limit), Some(left)) => w::approval::parts(lang, limit.fill(), left.fill()),
        (Some(one), None) | (None, Some(one)) => one,
        (None, None) => unshown(lang, device),
    }
}

fn allowed(lang: Language, nanos: u64, period: Option<&str>) -> Sentence {
    render1(
        lang,
        match period {
            Some("day") => w::media::media_a_day,
            Some("month") => w::media::media_a_month,
            Some("once") => w::media::media_one_off,
            _ => w::approval::name_alone,
        },
        money(nanos),
    )
}

fn left(lang: Language, nanos: u64) -> Sentence {
    w::media::media_left(lang, money(nanos))
}

fn unshown(lang: Language, device: Device) -> Sentence {
    w::media::media_unshown(lang, device.into())
}

fn crossed(media: &Media, who: Option<&Who>, app: &App<'_>) -> Vec<CrossedRow> {
    let lang = crate::language(app.language);
    let allowances = media.allowances.iter().map(|rule| {
        let (covers, title) = rule_title(rule, who, app);
        CrossedRow {
            covers,
            title,
            amounts: amounts(lang, rule, app.device),
        }
    });
    let limits = media.limits.iter().map(|limit| {
        let (covers, whom) = covered(&limit.scope, limit.id.as_deref(), who, app);
        CrossedRow {
            covers,
            title: w::approval::parts(lang, whom, w::media::media_spending_limit(lang).fill()),
            amounts: w::approval::parts(
                lang,
                allowed(lang, limit.limit_nanos, Some(&limit.period)).fill(),
                left(lang, limit.left_nanos()).fill(),
            ),
        }
    });
    allowances.chain(limits).collect()
}

/// A request can cross an allowance, a spending limit or both.
fn crossed_title(lang: Language, allowances: usize, limits: usize) -> Option<Sentence> {
    (allowances > 0 || limits > 0)
        .then(|| w::media::media_exceeds(lang, allowances as u64, limits as u64))
}
