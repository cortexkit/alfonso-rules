//! Permissions that a person gives with the ticks in the review of an installation.
//!
//! "Which Fonsos may use Mail?" stands there as it stands on an approval card, and the answer for the ticks has the same form. But a
//! review isn't a card: nobody has filed it, and it has no requester. What its section can allow is said by the section itself, in its
//! member `grant`. **That is only a promise.** Its words are never shown. They come from the bytes in the answer for the ticks, and the
//! promise says what has to be in that answer: which permission, for whom, and from which service.

use std::collections::{BTreeMap, BTreeSet};

use cingulate_grant::{Holder, picked};
use serde_json::value::RawValue;

use crate::{
    card::{OnlyNo, Place},
    checks::MAX_THINGS,
    choice::{ChoiceGrant, SectionGrant, behind_ticks, with_sections},
    entry::Entry,
    json::Json,
};

/// What the ticks of one section can allow for good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Promise {
    issuer: String,
    /// Each permission by its id, with the options that can stand in it.
    grants: Vec<(String, BTreeSet<String>)>,
}

impl Promise {
    /// Reads the member `grant` of a section whose options are Fonsos.
    ///
    /// The owner's own library checks all of it, also what nobody has ticked: then no choice can lead to a permission that can't be
    /// made. An error is a flaw of the whole review.
    pub fn read(grant: &RawValue) -> Result<Self, OnlyNo> {
        let unreadable = OnlyNo::Unreadable("grant");
        // This reader refuses a member that is there twice. The library gets a value in which only the last one is left.
        let read = Json::read(grant).ok_or(unreadable)?;
        let value: serde_json::Value = serde_json::from_str(grant.get()).map_err(|_| unreadable)?;
        picked::<&str>(&value, &[]).map_err(|_| unreadable)?;
        // The library passes over the names, because no byte of a permission depends on them.
        if let Some(names) = read.member("subject_names") {
            let Json::Object(names) = names else {
                return Err(unreadable);
            };
            if names.iter().any(|(_, name)| name.text().is_none()) {
                return Err(unreadable);
            }
        }
        let issuer = (read.member("issuer").and_then(Json::text)).ok_or(unreadable)?;
        let records = (read.member("records").and_then(Json::list)).ok_or(unreadable)?;
        let mut grants = Vec::with_capacity(records.len());
        for record in records {
            let id = (record.member("grant_id").and_then(Json::text)).ok_or(unreadable)?;
            let Some(Json::Object(holders)) = record.member("holders") else {
                return Err(unreadable);
            };
            for (option, its) in holders {
                let holder = its.member("holder").ok_or(unreadable)?;
                // The person ticks one Fonso, and nobody but that Fonso may get something by it.
                if holder.member("agent_id").and_then(Json::text) != Some(option) {
                    return Err(OnlyNo::Contradiction("holder"));
                }
            }
            let options = holders.iter().map(|(option, _)| option.clone());
            grants.push((id.to_owned(), options.collect()));
        }
        Ok(Self {
            issuer: issuer.to_owned(),
            grants,
        })
    }

    /// The service whose permissions they are.
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The options that can allow something for good. Each of them is the id of a Fonso. The section can have others.
    pub fn options(&self) -> impl Iterator<Item = &str> {
        let all = self.grants.iter().flat_map(|(_, options)| options);
        all.map(String::as_str)
    }

    /// How many permissions these ticks lead to. One signature is over at most [`MAX_THINGS`](crate::MAX_THINGS), so this can be said
    /// before the computer is asked. With none the ticks need no signature.
    pub fn permissions(&self, ticked: &[String]) -> usize {
        self.with(ticked).len()
    }

    /// Who gets each permission with these ticks. One that nobody gets isn't there.
    fn with(&self, ticked: &[String]) -> BTreeMap<&str, BTreeSet<&str>> {
        let ticked: BTreeSet<&str> = ticked.iter().map(String::as_str).collect();
        (self.grants.iter())
            .map(|(id, options)| {
                let its = options.iter().map(String::as_str);
                let its: BTreeSet<&str> = its.filter(|option| ticked.contains(option)).collect();
                (id.as_str(), its)
            })
            .filter(|(_, its)| !its.is_empty())
            .collect()
    }
}

/// For which review and which ticks the computer was asked.
#[derive(Clone, Copy, Debug)]
pub struct ReviewTicks<'a> {
    /// The number of the review.
    pub review_id: &'a str,
    /// Its digest.
    pub review_digest: &'a str,
    /// What is chosen in each section, also in one that promises nothing.
    pub selections: &'a BTreeMap<String, Vec<String>>,
    /// The promise of each section that has one, by the section's key.
    pub promises: &'a BTreeMap<String, Promise>,
}

/// What stands behind the ticks of a review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewGrants {
    /// The permissions, each with the key of its section, in the order in which they go back. One yes signs all of them, with
    /// [`sign_confirmations`](crate::sign_confirmations), and [`ToPublish::containers`](crate::ToPublish::containers) then has them in
    /// the same order.
    pub grants: Vec<SectionGrant>,
    /// Everybody at the computer who checks signatures accepts a single one over several permissions. **If not, two or more can't be signed.** One by
    /// itself can.
    pub takes_a_list: bool,
}

/// The permissions behind these ticks: `reply` is the answer of `catalog.review_picked_grants`.
///
/// It counts only for exactly this review and these ticks. Every permission that the ticks are promised has to be there once, for
/// exactly the Fonsos that are ticked and from the service that has promised it, and nothing else may be there. An error if anything
/// isn't so, or isn't clear, and then there's no yes with these ticks.
pub fn review_grants(
    reply: &RawValue,
    asked: ReviewTicks<'_>,
    place: &Place,
) -> Result<ReviewGrants, OnlyNo> {
    let unreadable = OnlyNo::Unreadable("grants");
    let reply = Json::read(reply).ok_or(unreadable)?;
    let text = |name| reply.member(name).and_then(Json::text);
    for (name, expected) in [
        ("review_id", asked.review_id),
        ("review_digest", asked.review_digest),
    ] {
        if text(name) != Some(expected) {
            return Err(OnlyNo::Contradiction(name));
        }
    }
    if reply.member("selections").and_then(chosen) != Some(sorted(asked.selections)) {
        return Err(OnlyNo::Contradiction("selections"));
    }
    let none = Vec::new();
    let promised: BTreeMap<String, (&str, BTreeMap<&str, BTreeSet<&str>>)> =
        (asked.promises.iter())
            .map(|(key, promise)| {
                let ticked = asked.selections.get(key).unwrap_or(&none);
                (key.clone(), (promise.issuer(), promise.with(ticked)))
            })
            .collect();
    let grants = (reply.member("grants").and_then(Json::list)).ok_or(unreadable)?;
    let (keys, entries) = behind_ticks(grants, &promised, |(issuer, promised), entry| {
        if entry.payload.issuer() != *issuer {
            return Err(OnlyNo::Contradiction("issuer"));
        }
        let its = promised.get(entry.facts.grant_id.as_str());
        let its = its.ok_or(OnlyNo::Contradiction("grant_id"))?;
        (fonsos(entry).as_ref() == Some(its))
            .then_some(())
            .ok_or(OnlyNo::Contradiction("holder"))
    })?;
    // None of them is there twice, and each is a promised one. So with the same number none is missing.
    let number: usize = promised.values().map(|(_, its)| its.len()).sum();
    if entries.len() != number {
        return Err(OnlyNo::Contradiction("grants"));
    }
    if entries.len() > MAX_THINGS {
        return Err(OnlyNo::TooManyThings(entries.len()));
    }
    Ok(ReviewGrants {
        grants: with_sections(keys, entries, place)?,
        takes_a_list: reply.member("signatureList").and_then(Json::flag) == Some(true),
    })
}

/// Who gets this permission. `None` if somebody else than a Fonso does.
fn fonsos(entry: &Entry) -> Option<BTreeSet<&str>> {
    let rows = entry.payload.rows().iter();
    rows.map(|row| match row.holder() {
        Holder::Agent { agent_id, .. } => Some(agent_id.as_str()),
        _ => None,
    })
    .collect()
}

/// What is chosen in each section. The order in which it was ticked says nothing.
fn sorted(selections: &BTreeMap<String, Vec<String>>) -> BTreeMap<&str, Vec<&str>> {
    let lists = selections.iter().map(|(key, ids)| {
        let mut ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        ids.sort_unstable();
        (key.as_str(), ids)
    });
    lists.collect()
}

fn chosen(selections: &Json) -> Option<BTreeMap<&str, Vec<&str>>> {
    let Json::Object(lists) = selections else {
        return None;
    };
    let lists = lists.iter().map(|(key, ids)| {
        let ids: Option<Vec<&str>> = ids.list()?.iter().map(Json::text).collect();
        let mut ids = ids?;
        ids.sort_unstable();
        Some((key.as_str(), ids))
    });
    lists.collect()
}

/// The most bytes that the signed containers of these can have together, as they stand in a call. So somebody with a limit knows
/// before the person is asked whether they fit.
pub fn containers_size(grants: &[ChoiceGrant]) -> usize {
    /// The signer, the signature and the names of the members.
    const AROUND: usize = 1_024;
    /// A digest with its quotes and its comma.
    const DIGEST: usize = 64 + 3;
    let base64 = |bytes: usize| bytes.saturating_mul(4).div_ceil(3);
    let digests = match grants.len() {
        0 | 1 => 0,
        several => several * DIGEST,
    };
    let one = |grant: &ChoiceGrant| {
        // One that can't be written can't be signed either.
        let record = grant
            .entry
            .record
            .canonical_bytes()
            .map_or(0, |its| its.len());
        let payload = base64(grant.entry.payload.canonical_bytes().len());
        base64(record + payload + digests + AROUND)
    };
    grants.iter().map(one).sum()
}
