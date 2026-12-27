//! "For an hour", counted from the yes: the only permission that is finished on this phone.
//!
//! Every other permission on a card is signed as it came. This one can't be. Its hour begins with the yes, and when it begins and ends
//! stands in the signed bytes. So the card only names it: a new id, and which of the card's own permissions it's made from. The rest,
//! who may use what and on which computer, is copied from there. The person has all of that on the screen, because that permission is
//! one of the choices beside this one.
//!
//! The computer and the vault make the same record from the same card, so the answer doesn't carry it. It has the time and the signature.

use cingulate_grant::hour_grant;
use cortexkit_fleet_records::Record;

use crate::{
    card::{Choice, Lasts, Offer, OnlyNo, Reach, What},
    checks::digest,
    entry::Entry,
    json::Json,
    sign::CantSign,
};

/// The member of the card, and what a reason for only the no calls it.
pub(crate) const PART: &str = "hour";

/// The permission for an hour, before it's known when it begins.
#[derive(Clone, Debug)]
pub(crate) struct Hour {
    /// The lasting permission that it's made from. It's another choice on the same card.
    from: Entry,
    grant_id: String,
}

impl Hour {
    /// Reads `hour` of a card with these permissions. `None` if the card has none.
    ///
    /// The computer looks at all of this before it takes the card in. The phone looks once more, because what is wrong here would be
    /// signed for another permission than the one on the screen.
    pub fn read(grant: &Json, entries: &[Entry]) -> Result<Option<Self>, OnlyNo> {
        let Some(hour) = grant.member(PART) else {
            return Ok(None);
        };
        let text = |name| {
            (hour.closed(&["grant_id", "from"], &[]))
                .and_then(|hour| hour.member(name)?.text())
                .ok_or(OnlyNo::Unreadable(PART))
        };
        let (grant_id, from) = (text("grant_id")?, text("from")?);
        let wrong = OnlyNo::Contradiction(PART);
        let ids = || entries.iter().map(|entry| entry.facts.grant_id.as_str());
        let from = (entries.iter()).find(|entry| entry.facts.grant_id == from);
        let hour = Self {
            from: from.ok_or(wrong)?.clone(),
            grant_id: grant_id.to_owned(),
        };
        // Whether a permission for an hour can be made from it at all, says the library that makes it.
        let is_sound = hour.at(hour.from.facts.issued_at_ms).is_ok();
        // Another hour beside it would begin at another moment and read the same.
        let has_another = entries.iter().any(|entry| entry.facts.ends_at_ms.is_some());
        if !is_sound || has_another || ids().any(|id| id == grant_id) {
            return Err(wrong);
        }
        Ok(Some(hour))
    }

    /// The choice on the page. Its option on the card has the same form as that of a permission which came with the card.
    pub fn offer(self) -> Offer {
        let option = format!("grant:{}", self.grant_id);
        Offer {
            option: option.clone(),
            choice: Choice {
                id: option,
                lasts: Some(Lasts::HourFromNow),
                workers: Some(false),
                reach: Reach::ListedComputers,
                reaches_far: false,
                grant_id: Some(self.grant_id.clone()),
            },
            what: What::Hour(self),
        }
    }

    /// The permission that it's made from.
    pub fn from(&self) -> &Entry {
        &self.from
    }

    /// The id that the finished permission gets.
    pub fn grant_id(&self) -> &str {
        &self.grant_id
    }

    /// The record of the hour that begins at `issued_at_ms`, with the digest of its bytes.
    pub fn at(&self, issued_at_ms: i64) -> Result<(Record, String), CantSign> {
        let Record::Grant(from) = &self.from.record else {
            return Err(CantSign::Form);
        };
        let made = hour_grant(from, &self.from.payload, &self.grant_id, issued_at_ms);
        let (grant, _) = made.map_err(|_| CantSign::Form)?;
        let record = Record::Grant(grant);
        let bytes = record.canonical_bytes().map_err(|_| CantSign::Form)?;
        Ok((record, digest(&bytes)))
    }

    /// The moment that the record names when the person says yes at `now`. It can't be before the card's permission was made. A clock
    /// that says so is a little behind, and the first moment that the computer takes is nearer to the truth.
    pub fn begins(&self, now: i64) -> i64 {
        now.max(self.from.facts.issued_at_ms)
    }
}
