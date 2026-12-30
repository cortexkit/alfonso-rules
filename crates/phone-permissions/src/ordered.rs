//! A revoke that another page orders, for something that it shows itself, such as a plugin of a Fonso. That page asks the person
//! and reads its own list afterwards. What goes to the computer and what its answer means stands in this crate alone.

use service_answers::Why;

use crate::{
    asking::End,
    held::grant,
    json::{Member, Members},
    list::listed_grants,
    revoke::{Outcome, not_revoked, outcome_for, params_for, shared_params},
    rows::{NotRevoked, TheirWords},
};

/// What became of such a revoke, as far as the computer has said it. Whether the thing is really over is said by the list of the
/// page that ordered it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Became {
    /// It's over, or it was over before.
    Over {
        /// Something that was begun before still ends.
        stopping: bool,
        /// The module's own sentence.
        message: Option<TheirWords>,
        /// The reason that the computer gave beside that.
        why: Option<Why>,
    },
    /// The computer has saved it, and the module hasn't done it yet.
    Pending {
        /// The module's own sentence.
        message: Option<TheirWords>,
        /// The reason why it can't be done now.
        why: Option<Why>,
    },
    /// Nobody knows it.
    NotKnown,
    /// Surely nothing was sent.
    NotSent,
    /// It's still allowed. The reason is the one that the computer gave.
    NotRevoked(NotRevoked, Option<Why>),
}

/// The parameters of `permissions.revoke` for a permission of the computer that the call goes to.
pub fn revoke_params(module: &str, id: &str) -> String {
    params_for(module, id)
}

/// Why a permission cannot be revoked on all computers using this reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CannotRevokeAll {
    /// There is no fresh list to use.
    NotListed,
    /// There isn't exactly one matching permission with readable fleet identifiers.
    UnclearTarget,
    /// The computer does not offer to end this permission on all computers.
    NotOffered,
}

/// The parameters of `permissions.revoke` for all computers, from a fresh `permissions.list_all` answer.
pub fn revoke_all_params(module: &str, id: &str, body: &[u8]) -> Result<String, CannotRevokeAll> {
    use CannotRevokeAll::{NotListed, NotOffered, UnclearTarget};
    let rows = listed_grants(body, module).ok_or(NotListed)?;
    let mut matching = rows.into_iter().filter_map(Members::of).filter(|row| {
        row.id("id").as_deref() == Some(id)
            && row.text("module").as_deref() == Some(module)
            && row.text("effect").as_deref() != Some("deny")
    });
    let row = matching.next().ok_or(UnclearTarget)?;
    if matching.next().is_some() || matches!(row.get("effect"), Member::Unclear) {
        return Err(UnclearTarget);
    }
    let fleet = row.object("fleet").ok_or(UnclearTarget)?;
    let grant = grant(&fleet, false).ok_or(UnclearTarget)?;
    if !fleet.is_true("revoke_all") {
        return Err(NotOffered);
    }
    Ok(shared_params(module, id, &grant, true))
}

/// What the end of such a call means. An answer that can't be read, or that is about another permission, says nothing.
pub fn revoke_became(module: &str, id: &str, end: End<'_>) -> Became {
    let outcome = match end {
        End::Answer(body) => outcome_for(module, id, body).unwrap_or(Outcome::NotKnown),
        End::Refused(code, why) => not_revoked(Some(code), why.cloned()),
        End::NotSent => return Became::NotSent,
        End::NotKnown => Outcome::NotKnown,
    };
    match outcome {
        Outcome::Revoked {
            stopping,
            message,
            why,
        } => Became::Over {
            stopping,
            message,
            why,
        },
        Outcome::Pending { message, why } => Became::Pending { message, why },
        Outcome::NotKnown => Became::NotKnown,
        Outcome::NotRevoked(refused, why) => Became::NotRevoked(refused, why),
    }
}
