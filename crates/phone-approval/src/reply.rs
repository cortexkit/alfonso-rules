//! What the computer's replies mean.

use serde_json::value::RawValue;
use service_answers::Json;

use crate::events::Answered;
use crate::raw::Object;

/// What an answer has led to.
#[derive(Clone, PartialEq)]
pub(crate) enum Meaning {
    /// It's recorded. `is_new` if this very call did it, and not an earlier one.
    Recorded { card: Json, is_new: bool },
    /// Something else had ended the card before.
    Conflict(Option<Json>),
    /// The choices are others by now.
    Changed(Option<Json>),
    /// The choices in this section aren't right.
    WrongChoices {
        section: Option<String>,
        card: Option<Json>,
    },
    /// A check of the person is missing.
    NoPresence(Option<Json>),
    /// The option isn't offered, or not to this app.
    NotOffered(Option<Json>),
    /// A Fonso decides now.
    FonsoDecides,
    /// The card isn't there.
    NotThere,
    /// This phone may not answer.
    PhoneNotAccepted,
    /// This phone may not allow it. A no doesn't need what it lacks.
    YesNotAccepted,
    /// The card's time is over.
    Over,
    /// Nothing was recorded, and the card is to be read before anything else is done.
    ReadAgain(Option<Json>),
    /// Surely nothing was recorded.
    Nothing,
    /// It may have been recorded or not.
    NotKnown,
}

/// The reply itself, out of its `{"result": ...}` if it stands in one.
pub(crate) fn body(bytes: &[u8]) -> Option<Json> {
    let raw: Box<RawValue> = serde_json::from_slice(bytes).ok()?;
    let result = Object::read(&raw)
        .and_then(|mut reply| reply.take_with("result", |result| Some(result.to_owned())));
    Some(Json::from(result.unwrap_or(raw)))
}

/// The code of a refusal that is handed in as the whole body: `code` and `message`, and nothing that a reply or a card has.
pub(crate) fn refusal(body: &Json) -> Option<String> {
    let refusal = Object::read(body)?;
    let is_other = refusal.has("ok") || refusal.has("elicitationId");
    refusal.glance("code").filter(|_| !is_other)
}

/// The section that a message names, which is then JSON itself.
pub(crate) fn section(message: &str) -> Option<String> {
    Object::parse(message)?.glance("section")
}

/// Whether a refused reading says that there's no such card.
pub(crate) fn is_not_there(code: &str) -> bool {
    matches!(code, "elicitation_not_found" | "not_found")
}

/// Whether a refused opening of a card's text means that the card may be another one by now, or none.
pub(crate) fn is_about_the_card(code: &str) -> bool {
    is_not_there(code)
        || matches!(
            code,
            "elicitation_not_pending" | "elicitation_invalid_request"
        )
}

/// Whether the computer hasn't taken a yes because it was signed with the second key: it wants a check of the person now, or something
/// about that signature isn't right. Nothing was allowed.
pub(crate) fn refuses_a_tap(end: &Answered) -> bool {
    let code = match end {
        Answered::Answered(bytes, _) => body(bytes).and_then(|raw| {
            let reply = Object::read(&raw)?;
            let is_no = reply.glance("ok") != Some(true);
            reply.glance::<String>("code").filter(|_| is_no)
        }),
        Answered::Refused { code, .. } => Some(code.clone()),
        Answered::NotSent | Answered::NotKnown(_) => None,
    };
    matches!(
        code.as_deref(),
        Some("elicitation_presence_required" | "elicitation_invalid_answer")
    )
}

/// Whether a refusal says that the computer doesn't take this device's word.
pub(crate) fn is_about_the_phone(code: &str) -> bool {
    matches!(
        code,
        "elicitation_operator_required"
            // The same for a reading. Without the rights of the person, `consent.get` takes the device for a program that asks
            // for its own cards.
            | "elicitation_requester_refused"
            | "elicitation_not_owner"
            | "elicitation_sandbox_escape_approval_required"
            // The connection doesn't prove that this is the released app.
            | "peer_build_not_production"
    )
}

/// Reads the reply to an answer. One that can't be read says nothing, so it's a doubt and not a failure.
pub(crate) fn answered(bytes: &[u8]) -> Meaning {
    let Some(raw) = body(bytes) else {
        return Meaning::NotKnown;
    };
    let Some(mut reply) = Object::read(&raw) else {
        return Meaning::NotKnown;
    };
    if let Some(code) = refusal(&raw) {
        let message: String = reply.glance("message").unwrap_or_default();
        return refused(&code, None, section(&message));
    }
    let card = reply
        .take_with("elicitation", |card| Some(card.to_owned()))
        .map(Json::from);
    match (reply.take::<bool>("ok"), card) {
        (Some(true), Some(card)) => Meaning::Recorded {
            card,
            is_new: reply.glance("alreadyAnswered") == Some(false),
        },
        (Some(false), card) => {
            let section = reply.take_with("message", |message| {
                // The object itself, or a text that holds it.
                let text: Option<String> = serde_json::from_str(message.get()).ok();
                section(text.as_deref().unwrap_or(message.get()))
            });
            let code: String = reply.glance("code").unwrap_or_default();
            refused(&code, card, section)
        }
        _ => Meaning::NotKnown,
    }
}

/// The meaning of a code. It can stand in a reply with the card beside it, or come as an error without one.
pub(crate) fn refused(code: &str, card: Option<Json>, section: Option<String>) -> Meaning {
    match code {
        "conflict" => Meaning::Conflict(card),
        "access_wrong_leg" => Meaning::FonsoDecides,
        // The settings were filed anew meanwhile, and the answer was for the last filing.
        "elicitation_card_changed" | "round_changed"
        // The text that belongs to the card wasn't read, or it was another one.
        | "elicitation_preview_required" => Meaning::Changed(card),
        // The statement has counted before. Another one needs a new decision of the person.
        "statement_reused" => Meaning::ReadAgain(card),
        // The hour that begins with the yes would begin at a time that the computer doesn't take, or it would be over. The card comes
        // back with the computer's time, and by that one the next try is right.
        "signed_before_card" | "signed_ahead" | "hour_over" => Meaning::ReadAgain(card),
        "elicitation_pick_invalid" => Meaning::WrongChoices { section, card },
        "elicitation_presence_required" => Meaning::NoPresence(card),
        "elicitation_option_group_required"
        | "elicitation_choice_not_offered"
        | "elicitation_invalid_choice"
        | "elicitation_invalid_answer" => Meaning::NotOffered(card),
        "elicitation_expired" => Meaning::Over,
        code if is_not_there(code) => Meaning::NotThere,
        "peer_build_not_production" => Meaning::YesNotAccepted,
        code if is_about_the_phone(code) => Meaning::PhoneNotAccepted,
        // The service looks at these before it touches a card.
        "consent_unavailable"
        | "elicitation_request_too_large"
        | "elicitation_invalid_request"
        | "elicitation_transient_preview_required"
        | "invalid_request"
        | "unknown_method" => Meaning::Nothing,
        // `cancelled` and `elicitation_store_error` can come after the answer was recorded. Of a code that this version
        // doesn't know, nobody can say it.
        _ => Meaning::NotKnown,
    }
}
