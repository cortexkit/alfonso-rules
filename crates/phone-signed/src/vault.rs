//! "Once", "for an hour" and "for a day": the vault's own request behind a card with a choice of how long.
//!
//! These three don't become a signed permission that travels to every computer. The vault that has filed the card gives them
//! itself, against an envelope over its request. `cingulate-statements`, the library of the request's owner, reads the
//! request and writes the envelope. What is left here is the question whether the request is about the same thing as the
//! rows of the card, because the page shows that thing once for all choices.

use cingulate_grant::SecretDestination;
use cingulate_statements::{Body, Coverage, Destination, Duration, Statement, StatementSet};
use serde_json::{Value, json};

use crate::{
    card::OnlyNo,
    hidden::visible,
    permission::VaultRequest,
    statement::{ends_at_ms, unreadable},
};

/// What the vault gives by itself beside a permission, the narrowest first. The lasting one is a signed permission there.
pub(crate) const LENGTHS: [Duration; 3] = [Duration::Once, Duration::Hour, Duration::Session];

/// What the one row of the card says, in its signed words.
pub(crate) struct Shown<'a> {
    pub agent_id: &'a str,
    pub secret: &'a str,
    pub goes_to: &'a SecretDestination,
    pub signs_in: bool,
}

/// The part of the card that holds the request.
pub(crate) const PART: &str = "local_statement_b64url";

/// Reads the request and compares it with the row.
pub(crate) fn read(
    encoded: &str,
    shown: &Shown<'_>,
) -> Result<(StatementSet, VaultRequest), OnlyNo> {
    let statement = Statement::decode_b64url(encoded).map_err(|why| unreadable(why, PART))?;
    let Body::AgentSecret(asked) = statement.body() else {
        return Err(OnlyNo::Contradiction(PART));
    };
    // Whoever asks is the Fonso itself, and the yes is for it alone. A worker's request comes on another card.
    let same = statement.is_fleet()
        && asked.scope.kind == "head"
        && asked.coverage == Coverage::Scope
        && asked.agent_id.as_deref() == Some(shown.agent_id)
        && asked.secret.name == shown.secret
        && asked.secret.kind == shown.goes_to.kind.as_str()
        && written(&asked.destination) == shown.goes_to.r#use
        && asked.sign_in == shown.signs_in;
    if !same {
        return Err(OnlyNo::Contradiction(PART));
    }
    let request = VaultRequest {
        request_id: asked.request_id.clone(),
        vault: asked.member_id.clone(),
        secret_version: visible(&asked.secret.incarnation),
        chat_owner: visible(&asked.scope.owner),
        chat: visible(&asked.scope.reference),
        chat_epoch: asked.scope.epoch,
        durations: (statement.durations().iter())
            .map(|duration| duration.as_str().to_owned())
            .collect(),
        ends_at_ms: ends_at_ms(&statement),
    };
    Ok((StatementSet::from(statement), request))
}

/// The destination as the statement writes it, which is also how the rows of a permission write it.
fn written(destination: &Destination) -> Value {
    match destination {
        Destination::ApiKey {
            rules,
            location,
            flat,
            methods: _,
        } => {
            let rule = |rule: &cingulate_statements::Rule| json!({"host": rule.host, "path_prefix": rule.path_prefix});
            match rules.as_slice() {
                [one] if *flat => {
                    json!({"host": one.host, "path_prefix": one.path_prefix, "location": location})
                }
                many => {
                    json!({"rules": many.iter().map(rule).collect::<Vec<_>>(), "location": location})
                }
            }
        }
        Destination::Login { origins } => match origins.as_slice() {
            [one] => json!({"origin": one}),
            many => json!({"origins": many}),
        },
    }
}

/// One of the lengths that such a card can offer. The lasting ones are permissions of their own.
pub(crate) fn length(word: &str) -> Option<Duration> {
    LENGTHS
        .into_iter()
        .find(|duration| duration.as_str() == word)
}
