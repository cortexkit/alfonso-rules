//! What goes to a computer to remove a row, a permission or a refusal, and what its answer means.

use std::sync::Arc;

use serde::Serialize;
use service_answers::Why;

use crate::{
    held::{Grant, Held},
    json::{Members, Unexpected},
    limits,
    rows::{NotRevoked, TheirWords},
    words,
};

/// What a revoke names. It's exactly what stood on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Target {
    pub module: Arc<str>,
    pub row: Arc<Held>,
    /// One call for the whole grant, rather than a local call to every reachable copy.
    pub fleet: bool,
}

#[derive(Serialize)]
struct Single<'a> {
    module: &'a str,
    id: &'a str,
}

#[derive(Serialize)]
struct Several<'a> {
    targets: [One<'a>; 1],
    scope: &'static str,
}

#[derive(Serialize)]
struct One<'a> {
    module: &'a str,
    id: &'a str,
    row_key: &'a str,
    grant_id: &'a str,
}

impl Target {
    /// A shared permission names its grant, so a newer one under the same id isn't ended in its place.
    ///
    /// A repeat also asks for all computers: the permission has already been removed on the computer that receives it.
    pub(crate) fn params(&self) -> String {
        let (module, id) = (&*self.module, &*self.row.id);
        let Some(grant) = self.row.grant() else {
            return params_for(module, id);
        };
        shared_params(module, id, grant, self.fleet || self.row.is_repeatable())
    }
}

pub(crate) fn shared_params(module: &str, id: &str, grant: &Grant, all_computers: bool) -> String {
    serde_json::to_string(&Several {
        targets: [One {
            module,
            id,
            row_key: &grant.row_key,
            grant_id: &grant.id,
        }],
        scope: if all_computers {
            "all_computers"
        } else {
            "this_computer"
        },
    })
    .expect("texts can always be written")
}

/// The parameters for a permission of this computer alone.
pub(crate) fn params_for(module: &str, id: &str) -> String {
    serde_json::to_string(&Single { module, id }).expect("texts can always be written")
}

/// What a computer says about a revoke.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// It's over there.
    Revoked {
        stopping: bool,
        message: Option<TheirWords>,
        why: Option<Why>,
    },
    Pending {
        message: Option<TheirWords>,
        why: Option<Why>,
    },
    NotKnown,
    NotRevoked(NotRevoked, Option<Why>),
}

/// Reads an answer to `permissions.revoke`, in the form for one row or for several.
pub(crate) fn read_outcome(body: &[u8], target: &Target) -> Result<Outcome, Unexpected> {
    outcome_for(&target.module, &target.row.id, body)
}

pub(crate) fn outcome_for(module: &str, id: &str, body: &[u8]) -> Result<Outcome, Unexpected> {
    let members = Members::of_answer(body)?;
    if !members.has("results") {
        // So a module writes it that refuses the whole call: there's no outcome, and nothing was done.
        return Ok(match members.object("error") {
            Some(error) if !members.has("outcome") => {
                let why = error.object("detail").and_then(|detail| detail.why());
                not_revoked(error.text("code").as_deref(), why)
            }
            _ => outcome(&members),
        });
    }
    let results =
        (members.list("results")).ok_or_else(|| Unexpected::new("`results` isn't a list"))?;
    let mut about = (results.into_iter().filter_map(Members::of)).filter(|one| {
        one.text("module").as_deref() == Some(module) && one.text("id").as_deref() == Some(id)
    });
    // One about another row says nothing about this one, and of two nobody knows which one counts.
    match (about.next(), about.next()) {
        (Some(one), None) => Ok(outcome(&one)),
        _ => Err(Unexpected::new(
            "`results` has no single entry about the row",
        )),
    }
}

fn outcome(from: &Members<'_>) -> Outcome {
    let message = || {
        let text = from.text("message")?;
        words::message(&text, limits::MESSAGE).map(|text| TheirWords(text.into()))
    };
    match from.text("outcome").as_deref() {
        Some("revoked") => Outcome::Revoked {
            stopping: false,
            message: message(),
            why: from.why(),
        },
        Some("stopping") => Outcome::Revoked {
            stopping: true,
            message: message(),
            why: from.why(),
        },
        Some("already_gone") => Outcome::Revoked {
            stopping: false,
            message: None,
            why: from.why(),
        },
        Some("pending") => Outcome::Pending {
            message: message(),
            why: from.why(),
        },
        Some("refused") => not_revoked(from.text("code").as_deref(), from.why()),
        // Also a word of a later version. It may have been revoked.
        _ => Outcome::NotKnown,
    }
}

/// A refusal with the reason beside it. When the check of the person didn't complete, that is the reason, and the page says it itself.
pub(crate) fn not_revoked(code: Option<&str>, why: Option<Why>) -> Outcome {
    let refused = refusal(code);
    let why = why.filter(|_| refused != NotRevoked::NotVerified);
    Outcome::NotRevoked(refused, why)
}

pub(crate) fn refusal(code: Option<&str>) -> NotRevoked {
    match code {
        Some("operator_confirmation_declined") => NotRevoked::NotVerified,
        Some("row_changed") => NotRevoked::RowChanged,
        Some("permissions_unavailable") => NotRevoked::Unavailable,
        other => NotRevoked::Refused {
            code: other.filter(|code| is_code(code)).map(Into::into),
        },
    }
}

/// Only something that surely isn't a private text may go to a record.
fn is_code(code: &str) -> bool {
    (1..=64).contains(&code.len())
        && (code.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
