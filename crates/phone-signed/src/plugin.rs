//! A plugin that is turned on for a Fonso and counts on several computers: what Service Connections prepares for the switch.
//!
//! There's no card, because the person stands in front of the switch. The computer makes the permission, and **the phone believes
//! none of its words about it:** it has to be for exactly this Fonso and exactly this plugin, and everything that the person reads
//! is made from the bytes that are signed.

use std::collections::BTreeSet;

use cingulate_grant::{Holder, SubjectKind};
use serde_json::value::RawValue;

use crate::{
    card::{OnlyNo, Place},
    choice::{ChoiceGrant, entry, finished},
    entry::{Entry, Served},
    json::Json,
};

/// Service Connections. Nobody else gives a permission for a plugin.
const ISSUER: &str = "plexus";

/// What a computer has prepared for a plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginAccess {
    /// Nothing to sign: a permission would only count on this computer. Either there's no other one, or it was ended on all of them and that
    /// end doesn't count everywhere yet.
    OnlyHere,
    /// This permission, which counts on all computers that it names once it's signed.
    Shared(Box<ChoiceGrant>),
}

/// Reads the answers of `plugin_access.prepare`, each with the package that it was asked for, for this Fonso. The results are in the
/// same order. An error if a permission is for anything else, or if not everything about it is clear. Such a plugin is never turned on
/// in another way, because the person can't be told what the computer has tried.
///
/// Give all answers of one sheet at once: two plugins with the same name are only found that way. Everything that isn't an error can
/// be signed together, with [`sign_confirmations`](crate::sign_confirmations).
pub fn plugin_access(
    replies: &[(&str, &RawValue)],
    fonso: &str,
    place: &Place,
) -> Vec<Result<PluginAccess, OnlyNo>> {
    let read = replies
        .iter()
        .map(|(package, reply)| read(reply, package, fonso, place));
    let read: Vec<Result<Option<(Entry, Served)>, OnlyNo>> = read.collect();
    let entries: Vec<(Entry, Served)> = (read.iter().flatten().flatten().cloned()).collect();
    let fleets: BTreeSet<&str> = (entries.iter())
        .map(|(entry, _)| entry.facts.fleet.as_str())
        .collect();
    let mut grants = match fleets.len() > 1 {
        // One signature is over all of them.
        true => Err(OnlyNo::Contradiction("fleet_id")),
        false => finished(entries, place).map(Vec::into_iter),
    };
    let result = |one: Result<Option<(Entry, Served)>, OnlyNo>| {
        if one?.is_none() {
            return Ok(PluginAccess::OnlyHere);
        }
        let next = grants.as_mut().map_err(|why| *why)?.next();
        let grant = next.ok_or(OnlyNo::Unreadable("records"))?;
        Ok(PluginAccess::Shared(Box::new(grant)))
    };
    read.into_iter().map(result).collect()
}

/// `None` if the permission would only count on this computer.
fn read(
    reply: &RawValue,
    package: &str,
    fonso: &str,
    place: &Place,
) -> Result<Option<(Entry, Served)>, OnlyNo> {
    let unreadable = OnlyNo::Unreadable("records");
    let reply = Json::read(reply).ok_or(unreadable)?;
    let only = match (reply.member("records").and_then(Json::list)).ok_or(unreadable)? {
        [] if matches!(
            reply.member("reason").and_then(Json::text),
            Some("this_computer_only" | "stays_here")
        ) =>
        {
            return Ok(None);
        }
        [only] => only,
        _ => return Err(OnlyNo::Contradiction("records")),
    };
    let only = (only.closed(
        &["record_b64url", "payload_b64url"],
        // What the computer has drawn and written about it. Only the names in it are looked at, as for the page of the permissions.
        &["card", "lines", "signing"],
    ))
    .ok_or(unreadable)?;
    let (entry, names) = entry(only)?;
    let payload = &entry.payload;
    // Without an id of its own, nobody can say whether it would count where the person turns it on.
    let is_here = (place.this_machine())
        .is_some_and(|this| payload.computers().iter().any(|its| *its == *this));
    let [row] = payload.rows() else {
        return Err(OnlyNo::Contradiction("rows"));
    };
    let holder = match row.holder() {
        // With its workers it's more than what the person has pressed on.
        Holder::Agent { agent_id, workers } => agent_id == fonso && *workers != Some(true),
        _ => false,
    };
    let subject = row.subject();
    let is_the_plugin = subject.kind == SubjectKind::Package
        && subject.id == package
        && subject.destination.is_none();
    for (is_right, what) in [
        (payload.issuer() == ISSUER, "issuer"),
        (holder, "holder"),
        (is_the_plugin, "subject"),
        (row.resource().is_none(), "resource"),
        (payload.expires_at_ms().is_none(), "expires_at_ms"),
        (payload.replaces().is_empty(), "replaces"),
        (is_here, "computers"),
    ] {
        if !is_right {
            return Err(OnlyNo::Contradiction(what));
        }
    }
    Ok(Some((entry, names)))
}
