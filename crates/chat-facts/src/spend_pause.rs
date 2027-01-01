//! The words for work a spending limit stopped, agreed with the phone: a
//! run paused in its chat, a delegated worker paused the same way, and
//! Voice and Media refusing a voice message or ending dictation, which
//! can't pause.

use chat_words::{Filling, Held, Language, Of, facts, name, text};

use crate::clock::Zone;
use crate::money;
use serde::Deserialize;
use service_answers::{COST_DECLINED, SPEND_LIMIT_REACHED};

/// A final account refusal, not a pause. A new request needs its own
/// spending check; neither a quota reset nor another sign-in clears this one.
pub const PLACEMENT_CHANGED: &str = "spending_placement_changed";
/// A message that never went, because the person didn't allow what it costs. A
/// new request has a card of its own, so it can be sent again.
pub fn declined_before_sending(language: Language) -> String {
    text(&facts::spend_send_declined(language))
}

/// A reply that ended because the person didn't allow its next step's cost.
pub fn declined_on_the_way(language: Language) -> String {
    text(&facts::spend_run_declined(language))
}

/// The line of a message or a reply that the Spending Tracker ended, because it was sent to end there instead of waiting. `None` for a reason
/// this app doesn't know: then nothing is claimed about a limit. A no of the person has lines of its own.
pub(crate) fn ended(reason: Option<&str>, nothing_ran: bool, language: Language) -> Option<String> {
    Some(text(&match (stop(reason), nothing_ran) {
        (Stop::Limit, true) => facts::spend_send_limit(language),
        (Stop::Limit, false) => facts::spend_run_limit(language),
        (Stop::TotalsUnseen, true) => facts::spend_send_offline(language),
        (Stop::TotalsUnseen, false) => facts::spend_run_offline(language),
        (Stop::Declined | Stop::Unknown, _) => return None,
    }))
}

/// A message lost its previous spending check before it could be sent.
pub fn different_cost(language: Language) -> String {
    text(&facts::spend_send_changed(language))
}

/// The scope of a limit that one saved key or account has for itself.
pub(crate) const SIGN_IN: &str = "sign_in";

/// A limit on spending that stopped or paused work.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SpendLimit {
    /// Scope and period are open strings so new values stay distinct.
    pub scope: String,
    /// Unscoped limits do not name a project or agent.
    #[serde(default)]
    pub id: Option<String>,
    pub period: String,
    pub limit_nanos: u64,
    pub spent_nanos: u64,
    /// Part of `spent_nanos`, not an extra charge. Older replies give only the total.
    #[serde(default)]
    pub held_nanos: Option<u64>,
    pub resets_at_ms: i64,
    /// Why the work may not go on, when it isn't that the limit is reached or
    /// can't hold the next step ([`Stop`]).
    #[serde(default)]
    pub reason: Option<String>,
}

/// Why the Spending Tracker stopped work at a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// The limit is reached, or the next step doesn't fit into what is left.
    Limit,
    /// What the person's other computers spent can't be read, and the person
    /// chose that paid work stops then. The limit may not be reached at all.
    TotalsUnseen,
    /// The person answered no to the card of this very request. The limit may
    /// have room, and nothing goes on by itself.
    Declined,
    /// A reason this app doesn't know, so it claims nothing about the limit.
    Unknown,
}

fn stop(reason: Option<&str>) -> Stop {
    match reason {
        None | Some("limit_reached") => Stop::Limit,
        Some("totals_unsynced") => Stop::TotalsUnseen,
        Some(COST_DECLINED) => Stop::Declined,
        Some(_) => Stop::Unknown,
    }
}

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// What a delegated worker's row says while a spending limit holds it.
pub fn worker_state(language: Language) -> String {
    text(&facts::spend_worker(language))
}

/// A voice message Voice and Media wouldn't turn into text.
pub fn voice_message(language: Language) -> String {
    text(&facts::spend_voice_limit(language))
}

/// The same, while an approval card for the limit is open.
pub fn voice_message_card(language: Language) -> String {
    text(&facts::spend_voice_card(language))
}

/// The same, held back while no limit may be reached at all: `reason` is the
/// Spending Tracker's, as Voice and Media passes it on. None when a limit is
/// the reason.
pub fn voice_message_held(reason: Option<&str>, language: Language) -> Option<String> {
    Some(text(&match stop(reason) {
        Stop::Limit => return None,
        Stop::TotalsUnseen => facts::spend_voice_offline(language),
        Stop::Declined => facts::spend_voice_declined(language),
        Stop::Unknown => facts::spend_voice_unknown(language),
    }))
}

/// A voice message that Voice and Media took and then ended at a limit, before
/// it was sent to a provider: `reason` and `scope` are those of its ending. An
/// ending without a reason comes from a Voice and Media that leaves it out, so
/// it doesn't say that the limit was reached.
pub fn voice_message_ended(
    reason: Option<&str>,
    scope: Option<&str>,
    language: Language,
) -> String {
    match voice_message_held(Some(reason.unwrap_or_default()), language) {
        Some(held) => held,
        None if scope == Some("sign_in") => text(&facts::spend_voice_key(language)),
        None => voice_message(language),
    }
}

/// Dictation Voice and Media ended at a limit; what was heard stays.
pub fn dictation(language: Language) -> String {
    text(&facts::spend_dictation_limit(language))
}

/// What dictation that Voice and Media ended says, from its ending's failure
/// code and the Spending Tracker's reason in it: none for any failure but a
/// spending limit. An ending without a reason comes from a Voice and Media
/// that leaves it out, so it doesn't say that the limit was reached.
pub fn dictation_ended(code: &str, reason: Option<&str>, language: Language) -> Option<String> {
    (code == SPEND_LIMIT_REACHED).then(|| match reason.map(|reason| stop(Some(reason))) {
        Some(Stop::Limit) => dictation(language),
        Some(Stop::TotalsUnseen) => text(&facts::spend_dictation_offline(language)),
        Some(Stop::Declined) => text(&facts::spend_dictation_declined(language)),
        Some(Stop::Unknown) | None => text(&facts::spend_dictation_unknown(language)),
    })
}

/// Whether the limit still has money left, before rounding. The most that the
/// next step can cost is held back before it starts, so work also pauses when
/// that doesn't fit into what is left.
fn has_room(limit: &SpendLimit) -> bool {
    limit.spent_nanos < limit.limit_nanos
}

/// The limit of a sign-in, with what the person calls that sign-in. None for
/// every other limit, and for a name of which nothing can be seen.
fn reached_by_name(limit: &SpendLimit, saved: Option<&str>, language: Language) -> Option<String> {
    let saved = saved.filter(|_| limit.scope == SIGN_IN)?;
    let saved = Filling::quote(language, saved, None)?;
    let sentence = match (limit.period.as_str(), has_room(limit)) {
        ("day", false) => facts::spend_named_sign_in_daily_reached,
        ("month", false) => facts::spend_named_sign_in_monthly_reached,
        ("day", true) => facts::spend_named_sign_in_daily_short,
        ("month", true) => facts::spend_named_sign_in_monthly_short,
        _ => return None,
    };
    Some(text(&sentence(
        language,
        amount(limit.limit_nanos, language),
        saved,
    )))
}

/// Who reached which limit, or whose next step doesn't fit into what is left.
fn reached(limit: &SpendLimit, saved: Option<&str>, language: Language) -> String {
    if let Some(words) = reached_by_name(limit, saved, language) {
        return words;
    }
    let sentence: fn(Language, Filling) -> chat_words::Sentence =
        match (limit.scope.as_str(), limit.period.as_str(), has_room(limit)) {
            ("alfonso", "day", false) => facts::spend_agent_daily_reached,
            ("alfonso", "month", false) => facts::spend_agent_monthly_reached,
            ("project", "day", false) => facts::spend_project_daily_reached,
            ("project", "month", false) => facts::spend_project_monthly_reached,
            ("sign_in", "day", false) => facts::spend_sign_in_daily_reached,
            ("sign_in", "month", false) => facts::spend_sign_in_monthly_reached,
            ("overall", "day", false) => facts::spend_overall_daily_reached,
            ("overall", "month", false) => facts::spend_overall_monthly_reached,
            ("alfonso", "day", true) => facts::spend_agent_daily_short,
            ("alfonso", "month", true) => facts::spend_agent_monthly_short,
            ("project", "day", true) => facts::spend_project_daily_short,
            ("project", "month", true) => facts::spend_project_monthly_short,
            ("sign_in", "day", true) => facts::spend_sign_in_daily_short,
            ("sign_in", "month", true) => facts::spend_sign_in_monthly_short,
            ("overall", "day", true) => facts::spend_overall_daily_short,
            ("overall", "month", true) => facts::spend_overall_monthly_short,
            _ => return text(&facts::run_spending_paused(language)),
        };
    text(&sentence(language, amount(limit.limit_nanos, language)))
}

fn amount(nanos: u64, language: Language) -> Filling {
    name(&money::of_nanos(nanos, language), Of::Other)
}

/// Even after a run ends, some of the total can still be set aside for it.
/// What remains can include estimates, so neither amount is a bill.
fn spent(limit: &SpendLimit, language: Language) -> Option<String> {
    matches!(
        limit.scope.as_str(),
        "alfonso" | "project" | "sign_in" | "overall"
    )
    .then_some(())?;
    type Counted = fn(Language, Held, Filling) -> chat_words::Sentence;
    type Reserved = fn(Language, Filling, Filling) -> chat_words::Sentence;
    let (counted, reserved): (Counted, Reserved) = match limit.period.as_str() {
        "day" => (
            facts::spend_counted_today,
            facts::spend_counted_today_reserved,
        ),
        "month" => (
            facts::spend_counted_month,
            facts::spend_counted_month_reserved,
        ),
        _ => return None,
    };
    let total = amount(limit.spent_nanos, language);
    Some(text(
        &match limit.held_nanos.filter(|held| *held <= limit.spent_nanos) {
            Some(0) => counted(language, Held::No, total),
            Some(held) if money::cents(held) == 0 => counted(language, Held::Tiny, total),
            Some(held) => reserved(language, amount(held, language), total),
            None => counted(language, Held::Unreported, total),
        },
    ))
}

/// When the limit resets, as the usage-limit line says it: "in 2 h 14 min,
/// at 00:00", "in 3 days, on Fri at 00:00".
fn resets_in(resets_at: i64, now: i64, zone: Zone, language: Language) -> Option<String> {
    let at = zone.at(resets_at)?;
    let left = resets_at.saturating_sub(now);
    let clock = || Filling::words(crate::clock::time(&at, false, language));
    let day = || Filling::words(crate::clock::weekday(at.date_naive(), language));
    let whole = |value: i64| u64::try_from(value).unwrap_or_default();
    Some(text(&match left {
        ..=0 if zone.at(now)?.date_naive() == at.date_naive() => {
            facts::spend_reset_today(language, clock())
        }
        ..=0 => facts::spend_reset_past(language, clock(), day()),
        1..MINUTE => facts::spend_reset_soon(language),
        MINUTE..HOUR => facts::spend_reset_minutes(language, whole(left / MINUTE)),
        HOUR..DAY => facts::spend_reset_hours(
            language,
            clock(),
            whole(left / HOUR),
            whole(left % HOUR / MINUTE),
        ),
        _ => facts::spend_reset_days(language, clock(), whole(left / DAY), day()),
    }))
}

/// The reset ends the period. A release of held money can let work continue
/// sooner, and even a fresh period might not have room for the next step.
fn resumes(card: bool, language: Language) -> String {
    text(&if card {
        facts::spend_resume_card(language)
    } else {
        facts::spend_resume_room(language)
    })
}

/// The sentences for work paused at `limit`: who reached which limit or whose
/// next step doesn't fit, what counts against the limit, and when it resets. `card` says an approval
/// card for it is open.
pub fn paused(limit: &SpendLimit, card: bool, now: i64, zone: Zone, language: Language) -> String {
    paused_named(limit, card, now, zone, None, language)
}

/// [`paused`] with what the person calls the sign-in whose limit it is, by
/// [`SpendLimit::id`]. One provider can have several, and only the name says
/// which limit to raise. None where the app has no name: the id is never shown.
/// The words for any other limit don't use it.
pub fn paused_named(
    limit: &SpendLimit,
    card: bool,
    now: i64,
    zone: Zone,
    saved: Option<&str>,
    language: Language,
) -> String {
    use facts::{SpendPauseOfflineCard, SpendPauseUnknownCard};
    let card_choice = match stop(limit.reason.as_deref()) {
        Stop::Limit => None,
        Stop::TotalsUnseen => Some(facts::spend_pause_offline(
            language,
            if card {
                SpendPauseOfflineCard::Shown
            } else {
                SpendPauseOfflineCard::Other
            },
        )),
        // The run ends on a no. A pause that still names it is about to.
        Stop::Declined => Some(facts::spend_run_declined(language)),
        Stop::Unknown => Some(facts::spend_pause_unknown(
            language,
            if card {
                SpendPauseUnknownCard::Shown
            } else {
                SpendPauseUnknownCard::Other
            },
        )),
    };
    if let Some(sentence) = card_choice {
        return text(&sentence);
    }
    let reset = resets_in(limit.resets_at_ms, now, zone, language);
    let resume = (reset.is_some() && limit.resets_at_ms > now).then(|| resumes(card, language));
    let mut words = reached(limit, saved, language);
    for sentence in [spent(limit, language), resume, reset]
        .into_iter()
        .flatten()
    {
        words.push(' ');
        words.push_str(&sentence);
    }
    words
}

/// When the words of [`paused`] next change: at the next whole minute of
/// the countdown, or at the reset itself in its last minute.
pub fn next_change(limit: &SpendLimit, now: i64, zone: Zone) -> Option<i64> {
    // The words for any other reason name no time.
    if stop(limit.reason.as_deref()) != Stop::Limit {
        return None;
    }
    zone.at(limit.resets_at_ms)?;
    let left = limit.resets_at_ms.saturating_sub(now);
    match left {
        ..=0 => None,
        1..MINUTE => Some(limit.resets_at_ms),
        // Whole minutes round down, so the shown span drops just after the
        // remaining time crosses a whole minute.
        _ => Some(now.saturating_add(left % MINUTE + 1)),
    }
}
