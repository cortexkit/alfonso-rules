//! Strict reading of a Spending Tracker card that asks to spend on generated media.
//!
//! Only a card that the Spending Tracker marked as media is read strictly here. Both the page and the one-line list read it
//! through [`read`], so a card that doesn't fit is never a media card in one place and an approvable ordinary card in the other.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, value::RawValue};
use service_answers::ApprovalState;

use crate::hidden::{is_blank, is_faithful};
use crate::page::{CardText, Kind, SpendingFor};
use crate::raw::{Object, whole};

/// Who files Spending Tracker cards.
pub(crate) const REQUESTER: &str = "reserved:astrocyte";
/// The exact id of the one yes a media card can offer.
pub(crate) const GRANT_ID: &str = "allow_once";
/// The exact id of the one decline a marked media card that doesn't fit can still offer.
pub(crate) const DECLINE_ID: &str = "deny";

/// Parts of a served card that a media card never draws. Present in any form, even empty, unreadable or `null`, they make the
/// card unfit: nothing the requester filed may hide behind an approvable media card.
const UNDRAWN_PARTS: [&str; 13] = [
    "preview",
    "explanation",
    "changes",
    "warnings",
    "comparison",
    "capabilities",
    "source",
    "dryRunText",
    "cardPicks",
    "picksDigest",
    "package",
    "secretUse",
    "flowInstall",
];

const RULE_SCOPES: [&str; 4] = ["alfonso", "project", "workspace", "overall"];
const LIMIT_SCOPES: [&str; 4] = ["alfonso", "project", "sign_in", "overall"];
const RULE_PERIODS: [&str; 3] = ["day", "month", "once"];
const LIMIT_PERIODS: [&str; 2] = ["day", "month"];
const KNOWN_LIMIT: [&str; 7] = [
    "id",
    "limit_nanos",
    "period",
    "remaining_nanos",
    "scope",
    "spent_nanos",
    "resets_at_ms",
];

/// The media kinds that the Spending Tracker can name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    /// A still image.
    Image,
    /// A video.
    Video,
    /// Text spoken aloud.
    Speech,
    /// Speech written as text.
    Transcription,
    /// Music.
    Music,
}

impl MediaKind {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "image" => Some(Self::Image),
            "video" => Some(Self::Video),
            "speech" => Some(Self::Speech),
            "transcription" => Some(Self::Transcription),
            "music" => Some(Self::Music),
            _ => None,
        }
    }
}

/// Why the Spending Tracker asked on a media card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaReason {
    /// No allowance matches the request: it asks every time (`"default_ask"`).
    DefaultAsk,
    /// The deciding rule asks every time (`"rule_ask"`).
    RuleAsk,
    /// The deciding media allowance would be exceeded (`"allowance"`).
    Allowance,
    /// Only an ordinary spending limit would be exceeded (`"limit"`).
    Limit,
}

impl MediaReason {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "default_ask" => Some(Self::DefaultAsk),
            "rule_ask" => Some(Self::RuleAsk),
            "allowance" => Some(Self::Allowance),
            "limit" => Some(Self::Limit),
            _ => None,
        }
    }
}

/// The typed facts of a media spending card, read from `scope` exactly as the tracker filed them.
///
/// The card's own title, prompt, fact list and option labels are not on the page beside these: the app builds its sentences
/// from these facts and its own display names. An id (`agent_id`, `project_id`, `workspace_id`, `rule_id`, a rule or limit's
/// `id`) is only a lookup key and is never shown raw; a name the app doesn't know gets a neutral word instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Media {
    /// The Fonso whose spending it is (`scope.agent_id`). A lookup key for its display name.
    pub agent_id: String,
    /// The project it belongs to, if any. A lookup key for its display name.
    pub project_id: Option<String>,
    /// The workspace it belongs to, if any. A lookup key for its display name.
    pub workspace_id: Option<String>,
    /// The tracker's id for this request. Never shown.
    pub request_id: Option<String>,
    /// The kind of media it makes.
    pub kind: MediaKind,
    /// The output in the tracker's words, such as "one 10-second video". Draw as plain text, never Markdown.
    pub output: CardText,
    /// The provider as filed. Draw as plain text (or under a display name the app knows for it).
    pub provider: CardText,
    /// The model as filed. Draw as plain text.
    pub model: CardText,
    /// The estimated cost in US dollar billionths (nanodollars).
    pub estimate_nanos: u64,
    /// The filed maximum (`max_cost_nanos`), if filed. When absent the estimate is what is set aside. Neither this nor
    /// [`reservation_nanos`](Self::reservation_nanos) is a cap on what the provider charges.
    pub maximum_nanos: Option<u64>,
    /// Why the tracker asked.
    pub reason: MediaReason,
    /// The rule that decided to ask: `Some` exactly for [`MediaReason::RuleAsk`] and [`MediaReason::Allowance`]. Its
    /// [`rule_id`](MediaRule::rule_id) is `scope.media.rule_id`.
    pub rule: Option<MediaRule>,
    /// The media allowances that this request would cross, as filed.
    pub allowances: Vec<MediaRule>,
    /// The ordinary spending limits that this request would cross, as filed.
    pub limits: Vec<MediaLimit>,
}

impl Media {
    /// What is set aside when the request is allowed: `maximum_nanos` when filed, otherwise `estimate_nanos`.
    /// This is an amount held, not a spending cap. Only when it is not above `estimate_nanos` is the cost fixed.
    pub fn reservation_nanos(&self) -> u64 {
        self.maximum_nanos.unwrap_or(self.estimate_nanos)
    }
}

/// A media rule as filed: the deciding rule ([`Media::rule`]) or one crossed allowance ([`Media::allowances`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaRule {
    /// The rule's id: the tracker's `rule_id` of the deciding rule, or the allowance's own `rule_id`. Never shown raw.
    pub rule_id: String,
    /// Whom it covers: `"alfonso"`, `"project"`, `"workspace"` or `"overall"`.
    pub scope: String,
    /// The id of whom it covers: `None` only for `"overall"`. A lookup key, never shown raw.
    pub id: Option<String>,
    /// The media kind it covers: one of the five kind words or `"media"` for all generated media.
    pub covers: String,
    /// `"ask"` (only on [`Media::rule`]) or `"limit"` (every entry in [`Media::allowances`]).
    pub mode: String,
    /// `"day"`, `"month"` or `"once"` for a limit rule; `None` for an `"ask"` rule.
    pub period: Option<String>,
    /// The allowance in US dollar billionths: `None` on an `"ask"` rule, `Some` otherwise.
    pub limit_nanos: Option<u64>,
    /// What was spent when it was filed, in US dollar billionths, if filed.
    pub spent_nanos: Option<u64>,
    /// What was left when it was filed, in US dollar billionths, if filed.
    pub remaining_nanos: Option<u64>,
}

impl MediaRule {
    /// What is left of it: the filed `remaining_nanos`, or `limit_nanos` less `spent_nanos` never below zero when both are
    /// filed. `None` when neither is filed.
    pub fn left_nanos(&self) -> Option<u64> {
        match self.remaining_nanos {
            Some(remaining) => Some(remaining),
            None => self
                .limit_nanos
                .zip(self.spent_nanos)
                .map(|(limit, spent)| left(limit, spent)),
        }
    }
}

/// An ordinary spending limit that the request would cross, as filed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaLimit {
    /// Whose limit it is: `"alfonso"`, `"project"`, `"sign_in"` or `"overall"`.
    pub scope: String,
    /// The id of whom it belongs to: `None` only for `"overall"`. A sign-in's id is never shown, and no id is shown raw.
    pub id: Option<String>,
    /// `"day"` or `"month"`.
    pub period: String,
    /// The limit in US dollar billionths.
    pub limit_nanos: u64,
    /// What was spent when it was filed, in US dollar billionths, if filed.
    pub spent_nanos: Option<u64>,
    /// What was left when it was filed, in US dollar billionths.
    pub remaining_nanos: u64,
    /// When the limit window resets, in Unix milliseconds, if filed.
    pub resets_at_ms: Option<u64>,
    /// Members a newer tracker added to this limit that this version doesn't know, as JSON text with every object's keys
    /// sorted (`None` if there are none). Never shown, but part of the facts, so a change to one makes a changed card.
    /// Another spelling of a known limit member is refused instead of kept here.
    pub extensions: Option<String>,
}

impl MediaLimit {
    /// What is left of the limit when it was filed, never below zero.
    pub fn left_nanos(&self) -> u64 {
        self.remaining_nanos
    }
}

fn left(limit: u64, spent: u64) -> u64 {
    limit.saturating_sub(spent)
}

fn balanced(limit: Option<u64>, spent: Option<u64>, remaining: Option<u64>) -> bool {
    match (limit, spent, remaining) {
        (Some(limit), Some(spent), Some(remaining)) => remaining == limit.saturating_sub(spent),
        _ => true,
    }
}

/// A key with case and everything but letters removed: `spend_kind`, `spendKind` and `SPEND-KIND` all fold to `spendkind`.
fn marker_key(key: &str) -> String {
    key.to_lowercase()
        .chars()
        .filter(|sign| sign.is_alphabetic())
        .collect()
}

/// Whether the Spending Tracker marked this card as a media request, whether or not its facts can be read.
///
/// `requesterLabel` must be the Spending Tracker and `scope` an object with a member whose key reads as `spendkind` when
/// lowercased and stripped to letters and whose string value is `"media"` ignoring case. A card of another kind or target
/// can still carry the marker; it then fails [`read`] and is only decline-only, never an approvable ordinary card.
pub(crate) fn is_marked(card: &Object<'_>) -> bool {
    if card.glance::<String>("requesterLabel").as_deref() != Some(REQUESTER) {
        return false;
    }
    let Some(scope) = card.object("scope") else {
        return false;
    };
    scope.names().any(|name| {
        marker_key(name) == "spendkind"
            && scope
                .glance::<String>(name)
                .is_some_and(|value| value.to_lowercase() == "media")
    })
}

/// For whom an ordinary card of the Spending Tracker would cross a limit. `None` on another card, and when it names nobody.
///
/// Whatever is missing here or can't be read costs only a name, so it never makes the card unfit.
pub(crate) fn spending_for(card: &Object<'_>) -> Option<SpendingFor> {
    if card.glance::<String>("requesterLabel").as_deref() != Some(REQUESTER)
        || card.object("target")?.glance::<String>("kind").as_deref() != Some("spend")
    {
        return None;
    }
    let scope = card.object("scope")?;
    let id = |name| scope.glance::<String>(name).filter(|id| !is_blank(id));
    // The other ids can be there, too, and then say where it runs, not whose limit it is.
    let limit: Option<String> = scope.glance("limit");
    let of = |kind| limit.as_deref() == Some(kind);
    let found = SpendingFor {
        agent_id: id("agent_id"),
        project_id: id("project_id").filter(|_| of("project")),
        credential_id: id("credential_id").filter(|_| of("sign_in")),
    };
    (found != SpendingFor::default()).then_some(found)
}

/// The typed facts of a marked card, or `None` when it isn't a media card this version can show exactly.
///
/// Pure on `card`: nothing here marks members of the enclosing card broken.
pub(crate) fn read(card: &Object<'_>, kind: &Kind) -> Option<Media> {
    if *kind != Kind::Consent || crate::glance::signed_candidate(card, kind) {
        return None;
    }
    if card.glance::<String>("kind").as_deref() != Some("consent") {
        return None;
    }
    let state: String = card.glance("state")?;
    if matches!(ApprovalState::from(state), ApprovalState::Other(_)) {
        return None;
    }
    if !card
        .glance::<String>("elicitationId")
        .is_some_and(|id| !is_blank(&id))
    {
        return None;
    }
    if !card
        .glance::<String>("prompt")
        .is_some_and(|p| !is_blank(&p))
    {
        return None;
    }
    // The generic record reader refuses a card that doesn't name who asks, and the card never draws these facts without one.
    if !card
        .object("subject")
        .and_then(|subject| subject.glance::<String>("label"))
        .is_some_and(|label| !label.is_empty())
    {
        return None;
    }
    let target = card.object("target")?;
    if target.glance::<String>("kind").as_deref() != Some("spend")
        || !target
            .glance::<String>("label")
            .is_some_and(|label| !label.is_empty())
    {
        return None;
    }
    if !ordinary_parts(card) || !ordinary_options(card) {
        return None;
    }
    let mut scope = card.object("scope")?;
    let mut media = read_scope(&mut scope)?;
    if let Some(at) = row_of(card, &media.output.text) {
        media.output = CardText::card(media.output.text, format!("facts/{at}/value"));
    }
    (!scope.is_broken()).then_some(media)
}

/// The row of the card's own list that says the same as this text of the scope, letter for letter. The words for that row are the
/// words for this text, too: the scope is closed and has none beside it.
fn row_of(card: &Object<'_>, says: &str) -> Option<usize> {
    let rows = card.glance::<Vec<Value>>("facts")?;
    (rows.iter()).position(|row| row.get("value").and_then(Value::as_str) == Some(says))
}

fn ordinary_parts(card: &Object<'_>) -> bool {
    if UNDRAWN_PARTS.iter().any(|name| card.has(name)) || card.has("transientPreview") {
        return false;
    }
    if card.has("inputs")
        && !card
            .glance::<Vec<Value>>("inputs")
            .is_some_and(|list| list.is_empty())
    {
        return false;
    }
    if card.has("input_supplied") && card.glance::<bool>("input_supplied") != Some(false) {
        return false;
    }
    if card.has("requirePresence") && card.glance::<bool>("requirePresence").is_none() {
        return false;
    }
    // A whole number of milliseconds from 0 to `i64::MAX`. Text, a fraction, a boolean, `null` and a negative number are
    // unreadable deadlines, and only an absent member means no deadline.
    !card.has("expiresAtMs")
        || card
            .glance::<u64>("expiresAtMs")
            .is_some_and(|deadline| deadline <= i64::MAX.unsigned_abs())
}

/// Exactly the two choices the tracker files: `allow_once` with `grant` and `deny` with `decline`, both ordinary (no group),
/// with a label and no `detail` or `grant` behind them, and with no other options.
fn ordinary_options(card: &Object<'_>) -> bool {
    let Some(raw_options) = card.glance::<Vec<Box<RawValue>>>("options") else {
        return false;
    };
    if raw_options.len() != 2 {
        return false;
    }
    let mut options = Vec::with_capacity(raw_options.len());
    for raw in &raw_options {
        let mut option = match Object::read(raw) {
            Some(option) => option,
            None => return false,
        };
        if option.has("group")
            || option.has("detail")
            || option.has("grant")
            || (option.has("once") && option.take::<bool>("once") != Some(false))
            || (option.has("require_presence") && option.take::<bool>("require_presence").is_none())
        {
            return false;
        }
        let (Some(id), Some(_), Some(effect)) = (
            option.take::<String>("id").filter(|id| !is_blank(id)),
            option
                .take::<String>("label")
                .filter(|label| !is_blank(label)),
            option.take::<String>("effect"),
        ) else {
            return false;
        };
        if option.is_broken() || !matches!(effect.as_str(), "grant" | "decline") {
            return false;
        }
        options.push((id, effect));
    }
    options
        .iter()
        .any(|(id, effect)| id == GRANT_ID && effect == "grant")
        && options
            .iter()
            .any(|(id, effect)| id == DECLINE_ID && effect == "decline")
}

fn read_scope(scope: &mut Object<'_>) -> Option<Media> {
    if !keys(
        scope,
        &["agent_id", "media", "spend_kind"],
        &["project_id", "workspace_id", "request_id"],
    ) || scope.take::<String>("spend_kind").as_deref() != Some("media")
    {
        return None;
    }
    let agent_id = text(scope.take("agent_id"))?;
    let project_id = optional_text(scope, "project_id")?;
    let workspace_id = optional_text(scope, "workspace_id")?;
    let request_id = optional_text(scope, "request_id")?;
    let mut media = scope.object("media")?;
    let facts = read_media(&mut media, agent_id, project_id, workspace_id, request_id)?;
    (!media.is_broken()).then_some(facts)
}

fn read_media(
    media: &mut Object<'_>,
    agent_id: String,
    project_id: Option<String>,
    workspace_id: Option<String>,
    request_id: Option<String>,
) -> Option<Media> {
    if !keys(
        media,
        &[
            "allowances",
            "currency",
            "est_cost_nanos",
            "kind",
            "limits",
            "model",
            "output",
            "provider",
            "reason",
            "use",
        ],
        &["max_cost_nanos", "rule", "rule_id"],
    ) || media.take::<String>("currency").as_deref() != Some("USD")
        || media.take::<String>("use").as_deref() != Some("alfonso")
    {
        return None;
    }
    let kind_word: String = media.take("kind")?;
    let kind = MediaKind::from_word(&kind_word)?;
    let output = faithful_text(media.take("output"))?;
    let provider = faithful_text(media.take("provider"))?;
    let model = faithful_text(media.take("model"))?;
    let estimate_nanos: u64 = media.take("est_cost_nanos")?;
    let maximum_nanos = if media.has("max_cost_nanos") {
        let maximum: u64 = media.take("max_cost_nanos")?;
        if maximum < estimate_nanos {
            return None;
        }
        Some(maximum)
    } else {
        None
    };
    let reason_word: String = media.take("reason")?;
    let reason = MediaReason::from_word(&reason_word)?;
    let allowances: Vec<MediaRule> = media.list("allowances", allowance)?;
    let limits: Vec<MediaLimit> = media.list("limits", limit)?;
    if media.is_broken() {
        return None;
    }
    let rule: Option<MediaRule> = if media.has("rule") {
        Some(media.inner("rule", deciding_rule)?)
    } else {
        None
    };
    let rule_id = optional_text(media, "rule_id")?;

    match reason {
        MediaReason::DefaultAsk => {
            if rule.is_some() || rule_id.is_some() || !allowances.is_empty() {
                return None;
            }
        }
        MediaReason::Limit => {
            if rule.is_some() || rule_id.is_some() || !allowances.is_empty() || limits.is_empty() {
                return None;
            }
        }
        MediaReason::RuleAsk => {
            if rule.as_ref().map(|rule| rule.mode.as_str()) != Some("ask") || rule_id.is_none() {
                return None;
            }
        }
        MediaReason::Allowance => {
            let (Some(rule), Some(rule_id)) = (&rule, &rule_id) else {
                return None;
            };
            let (Some(amount), Some(spent)) = (rule.limit_nanos, rule.spent_nanos) else {
                return None;
            };
            let first = allowances.first()?;
            if rule.mode != "limit"
                || first.rule_id != *rule_id
                || first.id != rule.id
                || first.scope != rule.scope
                || first.covers != rule.covers
                || first.period != rule.period
                || first.limit_nanos != Some(amount)
                || first.remaining_nanos != Some(amount.saturating_sub(spent))
            {
                return None;
            }
        }
    }

    let ours = |scope: &str, id: &Option<String>| match scope {
        "overall" => id.is_none(),
        "alfonso" => id.as_deref() == Some(agent_id.as_str()),
        "project" => id.is_some() && id.as_deref() == project_id.as_deref(),
        "workspace" => {
            project_id.is_some()
                && workspace_id.is_some()
                && id.as_deref() == workspace_id.as_deref()
        }
        "sign_in" => id.is_some(),
        _ => false,
    };
    let covers = |rule: &MediaRule| rule.covers == kind_word || rule.covers == "media";
    let rules_ok = rule.iter().chain(allowances.iter()).all(|rule| {
        covers(rule)
            && ours(&rule.scope, &rule.id)
            && balanced(rule.limit_nanos, rule.spent_nanos, rule.remaining_nanos)
    });
    let limits_ok = limits.iter().all(|limit| {
        ours(&limit.scope, &limit.id)
            && balanced(
                Some(limit.limit_nanos),
                limit.spent_nanos,
                Some(limit.remaining_nanos),
            )
    });
    if !rules_ok || !limits_ok || media.is_broken() {
        return None;
    }

    let rule = rule.map(|mut rule| {
        if let Some(rule_id) = &rule_id {
            rule.rule_id = rule_id.clone();
        }
        rule
    });
    Some(Media {
        agent_id,
        project_id,
        workspace_id,
        request_id,
        kind,
        output: CardText::piece(output),
        provider: CardText::as_written(provider),
        model: CardText::as_written(model),
        estimate_nanos,
        maximum_nanos,
        reason,
        rule,
        allowances,
        limits,
    })
}

fn deciding_rule(fields: &mut Object<'_>) -> Option<MediaRule> {
    if !keys(
        fields,
        &["covers", "mode", "scope"],
        &[
            "id",
            "period",
            "limit_nanos",
            "spent_nanos",
            "remaining_nanos",
        ],
    ) {
        return None;
    }
    let scope = text(fields.take("scope"))?;
    if !RULE_SCOPES.contains(&scope.as_str()) {
        return None;
    }
    let covers = text(fields.take("covers"))?;
    if covers != "media" && MediaKind::from_word(&covers).is_none() {
        return None;
    }
    let mode = text(fields.take("mode"))?;
    let id = owner_id(fields, &scope)?;
    match mode.as_str() {
        "ask" => {
            for name in ["period", "limit_nanos", "spent_nanos", "remaining_nanos"] {
                if fields.has(name) {
                    return None;
                }
            }
            Some(MediaRule {
                rule_id: String::new(),
                scope,
                id,
                covers,
                mode,
                period: None,
                limit_nanos: None,
                spent_nanos: None,
                remaining_nanos: None,
            })
        }
        "limit" => {
            let period = text(fields.take("period"))?;
            if !RULE_PERIODS.contains(&period.as_str()) {
                return None;
            }
            let limit_nanos: u64 = fields.take("limit_nanos")?;
            let spent_nanos = optional_number(fields, "spent_nanos")?;
            let remaining_nanos = optional_number(fields, "remaining_nanos")?;
            Some(MediaRule {
                rule_id: String::new(),
                scope,
                id,
                covers,
                mode,
                period: Some(period),
                limit_nanos: Some(limit_nanos),
                spent_nanos,
                remaining_nanos,
            })
        }
        _ => None,
    }
}

fn allowance(raw: &RawValue) -> Option<MediaRule> {
    whole(raw, |fields| {
        if !keys(
            fields,
            &[
                "covers",
                "limit_nanos",
                "period",
                "remaining_nanos",
                "rule_id",
                "scope",
            ],
            &["id", "spent_nanos"],
        ) {
            return None;
        }
        let scope = text(fields.take("scope"))?;
        if !RULE_SCOPES.contains(&scope.as_str()) {
            return None;
        }
        let covers = text(fields.take("covers"))?;
        if covers != "media" && MediaKind::from_word(&covers).is_none() {
            return None;
        }
        let period = text(fields.take("period"))?;
        if !RULE_PERIODS.contains(&period.as_str()) {
            return None;
        }
        let rule_id_value = text(fields.take("rule_id"))?;
        let limit_nanos: u64 = fields.take("limit_nanos")?;
        let remaining_nanos: u64 = fields.take("remaining_nanos")?;
        let spent_nanos = optional_number(fields, "spent_nanos")?;
        let id = owner_id(fields, &scope)?;
        Some(MediaRule {
            rule_id: rule_id_value,
            scope,
            id,
            covers,
            mode: "limit".to_owned(),
            period: Some(period),
            limit_nanos: Some(limit_nanos),
            spent_nanos,
            remaining_nanos: Some(remaining_nanos),
        })
    })
}

fn limit(raw: &RawValue) -> Option<MediaLimit> {
    whole(raw, |fields| {
        if !unique_keys(fields)
            || !["limit_nanos", "period", "remaining_nanos", "scope"]
                .iter()
                .all(|name| fields.has(name))
        {
            return None;
        }
        let scope = text(fields.take("scope"))?;
        if !LIMIT_SCOPES.contains(&scope.as_str()) {
            return None;
        }
        let period = text(fields.take("period"))?;
        if !LIMIT_PERIODS.contains(&period.as_str()) {
            return None;
        }
        let limit_nanos: u64 = fields.take("limit_nanos")?;
        let remaining_nanos: u64 = fields.take("remaining_nanos")?;
        let spent_nanos = optional_number(fields, "spent_nanos")?;
        let resets_at_ms = optional_number(fields, "resets_at_ms")?;
        let id = owner_id(fields, &scope)?;
        let extra_names: Vec<String> = fields
            .names()
            .filter(|name| !KNOWN_LIMIT.contains(name))
            .map(str::to_owned)
            .collect();
        let mut extra = BTreeMap::new();
        for name in extra_names {
            if KNOWN_LIMIT
                .iter()
                .any(|known| folded(known) == folded(&name))
            {
                return None;
            }
            let value: Value = fields.take(&name)?;
            extra.insert(name, value);
        }
        let extensions = if extra.is_empty() {
            None
        } else {
            let mut text = String::new();
            write_canonical(&Value::Object(extra.into_iter().collect()), &mut text)?;
            Some(text)
        };
        Some(MediaLimit {
            scope,
            id,
            period,
            limit_nanos,
            spent_nanos,
            remaining_nanos,
            resets_at_ms,
            extensions,
        })
    })
}

/// Keys with case and separators removed, so `limitNanos` and `limit_nanos` read as one field.
fn folded(key: &str) -> String {
    key.to_lowercase()
        .chars()
        .filter(|sign| sign.is_alphabetic() || sign.is_numeric())
        .collect()
}

/// Serializes JSON with every object's keys sorted, as the iPhone's canonical JSON does.
fn write_canonical(value: &Value, out: &mut String) -> Option<()> {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<_> = map.iter().collect();
            entries.sort_by(|one, other| one.0.cmp(other.0));
            out.push('{');
            for (index, (key, value)) in entries.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).ok()?);
                out.push(':');
                write_canonical(value, out)?;
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_canonical(item, out)?;
            }
            out.push(']');
        }
        other => out.push_str(&serde_json::to_string(other).ok()?),
    }
    Some(())
}

/// A rule or limit names whom it covers, except one for everyone. Absent for `"overall"` is `Some(None)`; absent elsewhere,
/// present with `null`, twice or unreadable is `None`.
fn owner_id(fields: &Object<'_>, scope: &str) -> Option<Option<String>> {
    if !fields.has("id") {
        return (scope == "overall").then_some(None);
    }
    text(fields.glance::<String>("id")).map(Some)
}

fn optional_number(fields: &mut Object<'_>, key: &str) -> Option<Option<u64>> {
    if !fields.has(key) {
        return Some(None);
    }
    fields.take::<u64>(key).map(Some)
}

/// Every required key is there once, and no key outside the two lists is there at all (not even under another spelling).
fn keys(object: &Object<'_>, required: &[&str], optional: &[&str]) -> bool {
    unique_keys(object)
        && required.iter().all(|name| object.has(name))
        && object
            .names()
            .all(|name| required.contains(&name) || optional.contains(&name))
}

fn unique_keys(object: &Object<'_>) -> bool {
    let mut seen = BTreeSet::new();
    object.names().all(|name| seen.insert(name))
}

fn text(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty() && !is_blank(value))
}

fn faithful_text(value: Option<String>) -> Option<String> {
    text(value).filter(|value| is_faithful(value, false))
}

fn optional_text(object: &mut Object<'_>, key: &str) -> Option<Option<String>> {
    if !object.has(key) {
        return Some(None);
    }
    text(object.take::<String>(key)).map(Some)
}
