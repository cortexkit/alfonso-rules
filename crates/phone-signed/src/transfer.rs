//! Read a recovery transfer without trusting its card's prose.

use cingulate_statements::{Body, Statement};
use serde_json::value::RawValue;

use crate::{
    Choice, Facts, OnlyNo, Pairing, Place, Reach, Reading, SignedCard,
    card::{Expected, Offer, What},
    checks::digest,
    json::{Json, Members},
    keys::is_hex,
};

const KIND: &str = "vault_recovery_transfer";
const PAYLOAD: &str = "vaultRecoveryTransfer";
const WINNERS: [&str; 4] = [
    "answeredChoiceId",
    "answeredDevice",
    "answeredSurface",
    "answeredAtMs",
];

/// A state recognized on a recovery transfer. Missing and unrecognized values are unreadable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferState {
    /// Waiting for an answer.
    Pending,
    /// The computer says it has recorded an answer.
    Answered,
    /// The requester took it back.
    Withdrawn,
    /// Its time ran out.
    Expired,
    /// No recognized state was supplied.
    Unreadable,
}

/// The names and display ids, in the roles signed by the giving vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferNames {
    /// The signed name of the giving computer.
    pub sender: String,
    /// The giving computer's fingerprint as displayed.
    pub sender_id: String,
    /// The signed name of the receiving computer.
    pub receiver: String,
    /// The receiving computer's fingerprint as displayed.
    pub receiver_id: String,
}

/// A coherent end as written on a reserved card. It does not show who sent an answer from this app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransferEnd {
    /// An Allow attributed to a paired device.
    AllowedByDevice {
        /// The paired device named as the winner.
        device: Pairing,
        /// The recorded SHA-256 of the winning envelope.
        envelope_sha256: String,
    },
    /// An Allow attributed to the operator app on the giving computer.
    AllowedAtComputer {
        /// The recorded SHA-256 of the winning envelope.
        envelope_sha256: String,
    },
    /// An unsigned Decline from a paired device or the giving computer.
    Declined,
    /// Taken back with no recorded answer.
    Withdrawn,
    /// Timed out with no recorded answer.
    Expired,
}

/// What can be learned about a reserved recovery transfer, including when it cannot be signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryTransfer {
    /// State of the card, independently of whether it is eligible.
    pub state: TransferState,
    /// Only present for a decoded statement from this pairing with all three markers in agreement.
    pub names: Option<TransferNames>,
    /// SHA-256 of the decoded statement, independent of the current pairing.
    pub statement_sha256: Option<String>,
    /// Validity window from the statement, not from the surrounding card.
    pub window: Option<(i64, i64)>,
    /// The recorded winner fields alone do not prove that this app answered or that the key was delivered.
    pub end: Option<TransferEnd>,
    /// Eligible for a named list row, which can include ended cards and does not check winner fields.
    pub listable: bool,
}

/// A checked transfer statement whose encoding must not appear in debug output.
#[derive(Clone)]
pub(crate) struct TransferStatement {
    pub statement: Box<Statement>,
    pub issued_at_ms: u64,
}

impl std::fmt::Debug for TransferStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransferStatement").finish_non_exhaustive()
    }
}

/// A matching kind, payload member, or target kind reserves the card, even when it can't be read.
pub fn is_recovery_transfer(card: &RawValue) -> bool {
    Members::of(card).is_some_and(|members| reserved(&members))
}

fn is_kind(raw: &RawValue) -> bool {
    serde_json::from_str::<String>(raw.get()).is_ok_and(|value| value == KIND)
}

fn reserved(card: &Members<'_>) -> bool {
    card.all("kind").any(is_kind)
        || card.all(PAYLOAD).next().is_some()
        || card
            .all("target")
            .any(|target| Members::of(target).is_some_and(|target| target.all("kind").any(is_kind)))
}

fn object<'a>(members: &Members<'a>, name: &str) -> Option<Members<'a>> {
    Members::of(members.raw(name).ok()??)
}

fn text(members: &Members<'_>, name: &str) -> Option<String> {
    serde_json::from_str(members.raw(name).ok()??.get()).ok()
}

fn absent(members: &Members<'_>, name: &str) -> bool {
    matches!(members.raw(name), Ok(None))
}

fn end(card: &Members<'_>, payload: &Members<'_>, state: TransferState) -> Option<TransferEnd> {
    let no = |name| absent(card, name);
    let no_digest = absent(payload, "envelope_sha256");
    let no_answer =
        no("answeredChoiceId") && no("answeredDevice") && no("answeredSurface") && no_digest;
    let device = || Pairing::new(&text(card, "answeredDevice")?);
    let at_computer = || text(card, "answeredSurface").as_deref() == Some("operator_app");
    match state {
        TransferState::Answered => match text(card, "answeredChoiceId").as_deref()? {
            "allow" => {
                let envelope_sha256 = text(payload, "envelope_sha256")?;
                if !is_hex(&envelope_sha256, 64) {
                    return None;
                }
                if no("answeredSurface") {
                    Some(TransferEnd::AllowedByDevice {
                        device: device()?,
                        envelope_sha256,
                    })
                } else if no("answeredDevice") && at_computer() {
                    Some(TransferEnd::AllowedAtComputer { envelope_sha256 })
                } else {
                    None
                }
            }
            "decline"
                if no_digest
                    && ((no("answeredSurface") && device().is_some())
                        || (no("answeredDevice") && at_computer())) =>
            {
                Some(TransferEnd::Declined)
            }
            _ => None,
        },
        TransferState::Withdrawn if no_answer => Some(TransferEnd::Withdrawn),
        TransferState::Expired if no_answer => Some(TransferEnd::Expired),
        _ => None,
    }
}

pub(crate) fn read(raw: &RawValue, place: &Place) -> Option<Reading> {
    let card = Members::of(raw)?;
    if !reserved(&card) {
        return None;
    }
    let id = text(&card, "elicitationId").unwrap_or_default();
    let payload = object(&card, PAYLOAD);
    let target = object(&card, "target");
    let markers_agree = text(&card, "kind").as_deref() == Some(KIND)
        && target
            .as_ref()
            .and_then(|target| text(target, "kind"))
            .as_deref()
            == Some(KIND);
    let payload = payload.as_ref().filter(|_| markers_agree);
    let statement = payload
        .and_then(|payload| text(payload, "statement_b64url"))
        .and_then(|encoded| Statement::decode_b64url(&encoded).ok());
    let transfer = statement
        .as_ref()
        .and_then(|statement| match statement.body() {
            Body::RecoveryTransfer(body)
                if body.sender.computer != body.receiver.computer
                    && body.sender.machine_id != body.receiver.machine_id =>
            {
                Some((statement, body))
            }
            _ => None,
        });
    let state = match text(&card, "state").as_deref() {
        Some("pending") => TransferState::Pending,
        Some("answered") => TransferState::Answered,
        Some("withdrawn") => TransferState::Withdrawn,
        Some("expired") => TransferState::Expired,
        _ => TransferState::Unreadable,
    };
    let moment = |key| card.json(key).ok()??.integer();
    let expires = moment("expiresAtMs");
    let options = match card.json("options") {
        Ok(Some(Json::List(options))) => options,
        _ => Vec::new(),
    };
    let mut only_no = Vec::new();
    let paired =
        transfer.filter(|(_, body)| place.this_vault.as_deref() == Some(&body.sender.computer));
    if let Some((statement, _)) = transfer {
        if paired.is_none() {
            only_no.push(OnlyNo::OtherVault);
        }
        if text(&card, "dedupKey").as_deref() != Some(statement.request_id())
            || expires != Some(statement.expires_at_ms())
        {
            only_no.push(OnlyNo::Contradiction(PAYLOAD));
        }
    } else {
        only_no.push(if payload.is_none() {
            OnlyNo::Contradiction(PAYLOAD)
        } else {
            OnlyNo::Unreadable(PAYLOAD)
        });
    }
    only_no.extend(wrapper_reasons(&card, &id, &options));
    let listable = only_no.is_empty() && state != TransferState::Unreadable;
    if state != TransferState::Pending {
        only_no.push(OnlyNo::Contradiction("state"));
    }
    if WINNERS.into_iter().any(|key| !absent(&card, key))
        || payload.is_some_and(|payload| !absent(payload, "envelope_sha256"))
    {
        only_no.push(OnlyNo::Contradiction("answer"));
    }

    let offer = paired
        .filter(|_| only_no.is_empty())
        .map(|(statement, body)| Offer {
            option: "allow".to_owned(),
            choice: Choice {
                id: "allow".to_owned(),
                lasts: None,
                workers: None,
                reach: Reach::OnlyVault {
                    vault: body.sender.computer.clone(),
                },
                reaches_far: false,
                grant_id: None,
            },
            what: What::RecoveryTransfer(TransferStatement {
                statement: Box::new(statement.clone()),
                issued_at_ms: body.issued_at_ms,
            }),
        });
    let facts = RecoveryTransfer {
        state,
        names: paired.map(|(_, body)| {
            let (sender_id, receiver_id) = body.short_ids();
            TransferNames {
                sender: body.sender.name.clone(),
                sender_id,
                receiver: body.receiver.name.clone(),
                receiver_id,
            }
        }),
        statement_sha256: transfer.map(|(statement, _)| digest(statement.bytes())),
        window: transfer.and_then(|(statement, body)| {
            Some((
                i64::try_from(body.issued_at_ms).ok()?,
                i64::try_from(statement.expires_at_ms()).ok()?,
            ))
        }),
        end: payload.and_then(|payload| end(&card, payload, state)),
        listable,
    };
    Some(Reading::Here(Box::new(SignedCard {
        decline: (state == TransferState::Pending && !id.is_empty() && has_decline(&card))
            .then(|| "decline".to_owned()),
        id,
        ends_at_ms: expires.and_then(|ms| i64::try_from(ms).ok()),
        made_at_ms: moment("createdAtMs").and_then(|ms| i64::try_from(ms).ok()),
        facts: Some(Facts::RecoveryTransfer(facts)),
        offers: offer.into_iter().collect(),
        only_no,
        round: None,
        usable: Vec::new(),
        on: Vec::new(),
        nothing_on: None,
        takes_a_list: false,
    })))
}

fn has_decline(card: &Members<'_>) -> bool {
    let Some(options) = card
        .raw("options")
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<Vec<&RawValue>>(raw.get()).ok())
    else {
        return false;
    };
    let mut candidates = options
        .into_iter()
        .filter_map(Members::of)
        .filter(|option| {
            option.all("id").chain(option.all("effect")).any(|raw| {
                serde_json::from_str::<String>(raw.get()).is_ok_and(|word| word == "decline")
            })
        });
    candidates.next().is_some_and(|option| {
        text(&option, "id").as_deref() == Some("decline")
            && text(&option, "effect").as_deref() == Some("decline")
    }) && candidates.next().is_none()
}

fn wrapper_reasons(card: &Members<'_>, id: &str, options: &[Json]) -> Vec<OnlyNo> {
    let mut only_no = Vec::new();
    if id.is_empty() {
        only_no.push(OnlyNo::Unreadable("elicitationId"));
    }
    if text(card, "requesterLabel").as_deref() != Some("reserved:claustrum") {
        only_no.push(OnlyNo::Contradiction("requesterLabel"));
    }
    if [
        "grant",
        "configPlan",
        "flowInstall",
        "secretUse",
        "vaultAccess",
    ]
    .into_iter()
    .any(|key| !absent(card, key))
        || options
            .iter()
            .any(|option| option.member("grant").is_some())
    {
        only_no.push(OnlyNo::Contradiction(PAYLOAD));
    }
    if ["cardPicks", "inputs", "transientPreview"]
        .into_iter()
        .any(|key| !absent(card, key))
        || !matches!(
            card.json("requirePresence"),
            Ok(None | Some(Json::Bool(false)))
        )
        || options.iter().any(|option| {
            option
                .member("require_presence")
                .is_some_and(|value| *value != Json::Bool(false))
        })
    {
        only_no.push(OnlyNo::NeedsMore);
    }
    let expected = [
        Expected::new("allow", "grant"),
        Expected::new("decline", "decline"),
    ];
    if options.len() != expected.len()
        || expected
            .iter()
            .any(|expected| options.iter().filter(|option| expected.is(option)).count() != 1)
        || text(card, "default").as_deref() != Some("decline")
    {
        only_no.push(OnlyNo::Choices);
    }
    only_no
}
