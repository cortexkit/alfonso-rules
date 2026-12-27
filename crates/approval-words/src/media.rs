//! Words for a request to spend on generated media. They come only from the card's typed facts and from the app's own names.
//!
//! An id is only good for looking up a name. When the app has none, a neutral word stands in its place, never the id.

use phone_approval::{Fonso, Media, MediaKind, MediaReason, MediaRule, Offer, SpendingFor, Who};

use crate::{
    App, Device, Key, Sentence, Whose,
    en::{say, words},
    parts::{Filling, device_words, listed, money, name, number, plain_address_or_marked, quoted},
};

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
    let labelled = |label, value| LabelledWords {
        label: words(label),
        value,
    };
    let holds_more = media.reservation_nanos() > media.estimate_nanos;
    let estimate = money(media.estimate_nanos);
    let has_a_yes = options.iter().any(|one| one.allows);
    MediaWords {
        kind: words(match media.kind {
            MediaKind::Image => Key::MediaImages,
            MediaKind::Video => Key::MediaVideo,
            MediaKind::Speech => Key::MediaSpeech,
            MediaKind::Transcription => Key::MediaTranscription,
            MediaKind::Music => Key::MediaMusic,
        }),
        model: labelled(
            Key::MediaModel,
            say(
                Key::Parts,
                [
                    plain_address_or_marked(&media.model.0),
                    provider(&media.provider.0, app),
                ],
            ),
        ),
        cost: if holds_more {
            labelled(
                Key::MediaEstimatedCost,
                say(
                    Key::MediaToReserve,
                    [estimate, money(media.reservation_nanos())],
                ),
            )
        } else {
            labelled(Key::MediaCost, say(Key::NameAlone, [estimate]))
        },
        project: media.project_id.as_deref().map(|id| {
            labelled(
                Key::ProgramsProject,
                say(Key::NameAlone, [project(Some(id), app)]),
            )
        }),
        asked_by: labelled(Key::MediaAskedBy, asked_by(media, who, app)),
        crossed_title: crossed_title(media.allowances.len(), media.limits.len()),
        crossed: crossed(media, who, app),
        may_cost_more: (holds_more && has_a_yes).then(|| words(Key::MediaMayCostMore)),
        only_this_one: has_a_yes.then(|| words(Key::MediaOnlyThisOne)),
    }
}

/// The Fonso, the project and the saved key of an ordinary spending card, as far as this app has a name for them. Without one there's
/// no line: the card's own words say already that it's some Fonso.
pub(crate) fn spends_for(of: &SpendingFor, who: Option<&Who>, app: &App<'_>) -> Vec<SpendsFor> {
    let fonso = of.agent_id.as_deref().and_then(|id| {
        Some(SpendsFor {
            covers: Covers::Fonso(Some(id.to_owned())),
            title: say(Key::SpendingFor, [known_fonso(id, who, app)?]),
        })
    });
    let project = of.project_id.as_deref().and_then(|id| {
        let title = name(
            (app.project)(id).as_deref(),
            Whose::Project(Some(id.to_owned())),
        )?;
        Some(SpendsFor {
            covers: Covers::Project(Some(id.to_owned())),
            title: say(Key::NameAlone, [title]),
        })
    });
    let saved = of.credential_id.as_deref().and_then(|id| {
        // `apikey:openrouter:work`: how it signs in, where, and what it's called.
        let service = id.split(':').nth(1)?;
        let service = name(
            (app.provider)(service).as_deref(),
            Whose::Service(service.to_owned()),
        )?;
        let title = match name((app.saved)(id).as_deref(), Whose::Thing) {
            Some(its) => say(Key::Parts, [service, its]),
            None => say(Key::NameAlone, [service]),
        };
        Some(SpendsFor {
            covers: Covers::SignIn,
            title,
        })
    });
    [fonso, project, saved].into_iter().flatten().collect()
}

/// "Ada wants to make “one 10-second video”". The output is the Spending Tracker's word, so it stands between marks.
pub(crate) fn question(media: &Media, who: Option<&Who>, app: &App<'_>) -> Sentence {
    let asks = fonso(Some(&media.agent_id), who, app);
    match quoted(Some(&media.output.0)) {
        Some(output) => say(Key::MediaWants, [asks, output]),
        None => say(Key::MediaWantsUnnamed, [asks]),
    }
}

/// The amounts for the system's prompt, the cost first: a prompt that is cut loses its end.
pub(crate) fn cost_line(estimate_nanos: u64, reservation_nanos: u64) -> Sentence {
    if reservation_nanos > estimate_nanos {
        say(
            Key::MediaEstimateShort,
            [money(estimate_nanos), money(reservation_nanos)],
        )
    } else {
        say(Key::MediaCostShort, [money(estimate_nanos)])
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
        .unwrap_or_else(|| words(Key::AFonsoFirst).parts)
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
    name(known.as_deref(), Whose::Fonso(Some(id.to_owned())))
}

fn project(id: Option<&str>, app: &App<'_>) -> Filling {
    let known = id.and_then(|id| (app.project)(id));
    name(known.as_deref(), Whose::Project(id.map(str::to_owned)))
        .unwrap_or_else(|| words(Key::MediaAProject).parts)
}

fn workspace(id: Option<&str>, app: &App<'_>) -> Filling {
    let known = id.and_then(|id| (app.workspace)(id));
    name(known.as_deref(), Whose::Workspace(id.map(str::to_owned)))
        .unwrap_or_else(|| words(Key::MediaAWorkspace).parts)
}

fn provider(id: &str, app: &App<'_>) -> Filling {
    name((app.provider)(id).as_deref(), Whose::Service(id.to_owned()))
        .unwrap_or_else(|| say(Key::MediaAProvider, [device_words(app.device, false)]).parts)
}

/// Whom a rule or a limit covers, and how that is called.
fn covered(scope: &str, id: Option<&str>, who: Option<&Who>, app: &App<'_>) -> (Covers, Filling) {
    let own = || id.map(str::to_owned);
    match scope {
        "alfonso" => (Covers::Fonso(own()), fonso(id, who, app)),
        "project" => (Covers::Project(own()), project(id, app)),
        "workspace" => (Covers::Workspace(own()), workspace(id, app)),
        "sign_in" => (Covers::SignIn, words(Key::MediaASignIn).parts),
        _ => (Covers::Everyone, words(Key::MediaEveryone).parts),
    }
}

/// What a rule covers. A word that this version doesn't know never reaches the page: the card can't be read then.
fn what(covers: &str) -> Filling {
    words(match covers {
        "image" => Key::MediaImages,
        "video" => Key::MediaVideo,
        "speech" => Key::MediaSpeech,
        "transcription" => Key::MediaTranscription,
        "music" => Key::MediaMusic,
        "media" => Key::MediaAll,
        _ => Key::MediaOther,
    })
    .parts
}

fn asked_by(media: &Media, who: Option<&Who>, app: &App<'_>) -> Sentence {
    match media.reason {
        MediaReason::DefaultAsk => words(Key::MediaDefaultAsk),
        MediaReason::Limit => words(Key::MediaSpendingLimit),
        MediaReason::RuleAsk | MediaReason::Allowance => {
            let Some(rule) = &media.rule else {
                return unshown(app.device);
            };
            let title = rule_title(rule, who, app).1;
            let says = if rule.mode == "ask" {
                words(Key::MediaAskEveryTime)
            } else {
                amounts(rule, app.device)
            };
            say(Key::Parts, [title.parts, says.parts])
        }
    }
}

fn rule_title(rule: &MediaRule, who: Option<&Who>, app: &App<'_>) -> (Covers, Sentence) {
    let (covers, whom) = covered(&rule.scope, rule.id.as_deref(), who, app);
    (covers, say(Key::Parts, [whom, what(&rule.covers)]))
}

/// "$20.00 a month · $1.12 left".
fn amounts(rule: &MediaRule, device: Device) -> Sentence {
    let limit = rule
        .limit_nanos
        .map(|limit| allowed(limit, rule.period.as_deref()));
    let left = rule.left_nanos().map(left);
    match (limit, left) {
        (Some(limit), Some(left)) => say(Key::Parts, [limit.parts, left.parts]),
        (Some(one), None) | (None, Some(one)) => one,
        (None, None) => unshown(device),
    }
}

fn allowed(nanos: u64, period: Option<&str>) -> Sentence {
    say(
        match period {
            Some("day") => Key::MediaADay,
            Some("month") => Key::MediaAMonth,
            Some("once") => Key::MediaOneOff,
            _ => Key::NameAlone,
        },
        [money(nanos)],
    )
}

fn left(nanos: u64) -> Sentence {
    say(Key::MediaLeft, [money(nanos)])
}

fn unshown(device: Device) -> Sentence {
    say(Key::MediaUnshown, [device_words(device, false)])
}

fn crossed(media: &Media, who: Option<&Who>, app: &App<'_>) -> Vec<CrossedRow> {
    let allowances = media.allowances.iter().map(|rule| {
        let (covers, title) = rule_title(rule, who, app);
        CrossedRow {
            covers,
            title,
            amounts: amounts(rule, app.device),
        }
    });
    let limits = media.limits.iter().map(|limit| {
        let (covers, whom) = covered(&limit.scope, limit.id.as_deref(), who, app);
        CrossedRow {
            covers,
            title: say(Key::Parts, [whom, words(Key::MediaSpendingLimit).parts]),
            amounts: say(
                Key::Parts,
                [
                    allowed(limit.limit_nanos, Some(&limit.period)).parts,
                    left(limit.left_nanos()).parts,
                ],
            ),
        }
    });
    allowances.chain(limits).collect()
}

/// "This request exceeds two allowances and a spending limit."
fn crossed_title(allowances: usize, limits: usize) -> Option<Sentence> {
    let several = |count, one, many| match count {
        0 => None,
        1 => Some(words(one).parts),
        _ => Some(say(many, [in_words(count)]).parts),
    };
    let what = listed(
        [
            several(allowances, Key::MediaAnAllowance, Key::MediaAllowances),
            several(limits, Key::MediaALimit, Key::MediaLimits),
        ]
        .into_iter()
        .flatten()
        .collect(),
    )?;
    Some(say(Key::MediaExceeds, [what]))
}

/// A small number is written as a word in a sentence.
fn in_words(count: usize) -> Filling {
    words(match count {
        2 => Key::NumberTwo,
        3 => Key::NumberThree,
        4 => Key::NumberFour,
        5 => Key::NumberFive,
        6 => Key::NumberSix,
        7 => Key::NumberSeven,
        8 => Key::NumberEight,
        9 => Key::NumberNine,
        10 => Key::NumberTen,
        _ => return number(count),
    })
    .parts
}
