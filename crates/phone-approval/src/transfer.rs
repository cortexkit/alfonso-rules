//! Recovery approval state that outlives a page. Only digests and the route are kept for an attempt.

use std::collections::BTreeMap;

use phone_signed::{Pairing, RecoveryTransfer, TransferEnd};

use crate::card::Card;
use crate::{AnswerId, Millis};

/// A recovery transfer that must not be answered again until its outcome is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferAttempt {
    computer: String,
    id: String,
    statement_sha256: String,
    envelope_sha256: String,
    pairing: Pairing,
}

impl TransferAttempt {
    /// Checks the persisted form of a marker. A bad marker must not be treated as an empty log.
    pub fn new(
        computer: String,
        id: String,
        statement_sha256: String,
        envelope_sha256: String,
        signing_pairing: &str,
    ) -> Result<Self, TransferRestoreError> {
        if computer.is_empty() || id.is_empty() || !hex(&statement_sha256) || !hex(&envelope_sha256)
        {
            return Err(TransferRestoreError::Malformed);
        }
        let pairing = Pairing::new(signing_pairing).ok_or(TransferRestoreError::Malformed)?;
        Ok(Self {
            computer,
            id,
            statement_sha256,
            envelope_sha256,
            pairing,
        })
    }

    /// Stable host route identity of the giving computer.
    pub fn computer(&self) -> &str {
        &self.computer
    }
    /// Id of the approval on that route.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// SHA-256 of the statement.
    pub fn statement_sha256(&self) -> &str {
        &self.statement_sha256
    }
    /// SHA-256 of the envelope released to the host.
    pub fn envelope_sha256(&self) -> &str {
        &self.envelope_sha256
    }
    /// Direct pairing under which this phone signed.
    pub fn signing_pairing(&self) -> &Pairing {
        &self.pairing
    }

    fn result(&self, transfer: &RecoveryTransfer) -> Option<TransferResult> {
        // A decoded digest also proves that the kind, payload and target markers agree.
        if transfer.statement_sha256.as_deref() != Some(&self.statement_sha256) {
            return None;
        }
        match transfer.end.as_ref()? {
            TransferEnd::AllowedByDevice {
                device,
                envelope_sha256,
            } => match (
                device == &self.pairing,
                envelope_sha256 == &self.envelope_sha256,
            ) {
                (true, true) => Some(TransferResult::Recorded),
                (false, false) => Some(TransferResult::Elsewhere),
                _ => None,
            },
            TransferEnd::AllowedAtComputer { envelope_sha256 } => {
                (envelope_sha256 != &self.envelope_sha256).then_some(TransferResult::Elsewhere)
            }
            TransferEnd::Declined | TransferEnd::Withdrawn | TransferEnd::Expired => {
                Some(TransferResult::OtherEnd)
            }
        }
    }
}

fn hex(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Why an attempt log could not initialize an approval machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferRestoreError {
    /// The host could not read the complete durable log.
    Unavailable,
    /// A marker was malformed.
    Malformed,
    /// Different markers claimed the same route and approval id.
    Conflict,
    /// The machine already has its log and does not accept a replacement.
    AlreadyInitialized,
}

#[derive(Debug)]
struct Unresolved {
    marker: TransferAttempt,
    /// Kept after the first answer end so a get belongs to this attempt even if a later marker is identical.
    number: Option<AnswerId>,
    awaiting_end: bool,
    guard: Option<Millis>,
}

/// A get started while this particular attempt was eligible for readback.
#[derive(Debug)]
pub(crate) struct Readback(Option<AnswerId>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TransferResult {
    Recorded,
    Elsewhere,
    OtherEnd,
}

#[derive(Debug, Default)]
pub(crate) struct Transfers {
    initialized: bool,
    unresolved: Vec<Unresolved>,
    settled: Vec<TransferAttempt>,
    confirmed: Vec<TransferAttempt>,
    clocks: BTreeMap<String, Sample>,
    deadlines: BTreeMap<(String, String, String), Deadline>,
}

#[derive(Clone, Copy, Debug)]
struct Sample {
    ms: i64,
    at: Millis,
}

impl Sample {
    fn time(self, now: Millis) -> Option<i64> {
        self.ms.checked_add(now.checked_sub(self.at)?)
    }
}

#[derive(Debug)]
struct Deadline {
    expiry: i64,
    /// Earliest expiry on the phone's steady clock, independent of the connection.
    until: Millis,
}

impl Transfers {
    pub fn restore(
        &mut self,
        markers: impl IntoIterator<Item = TransferAttempt>,
    ) -> Result<(), TransferRestoreError> {
        if self.initialized {
            return Err(TransferRestoreError::AlreadyInitialized);
        }
        let mut unique = BTreeMap::new();
        for marker in markers {
            let key = (marker.computer.clone(), marker.id.clone());
            match unique.entry(key) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(marker);
                }
                std::collections::btree_map::Entry::Occupied(slot) if slot.get() == &marker => {}
                _ => return Err(TransferRestoreError::Conflict),
            }
        }
        self.unresolved
            .extend(unique.into_values().map(|marker| Unresolved {
                marker,
                number: None,
                awaiting_end: false,
                guard: None,
            }));
        self.initialized = true;
        Ok(())
    }

    pub fn initialized(&self) -> bool {
        self.initialized
    }

    pub fn on(&self, computer: &str, id: &str) -> Option<&TransferAttempt> {
        self.entry(computer, id).map(|entry| &entry.marker)
    }

    fn entry(&self, computer: &str, id: &str) -> Option<&Unresolved> {
        self.unresolved
            .iter()
            .find(|entry| entry.marker.computer == computer && entry.marker.id == id)
    }

    pub fn numbered(&self, number: AnswerId) -> Option<&TransferAttempt> {
        self.unresolved
            .iter()
            .find(|entry| entry.number == Some(number) && entry.awaiting_end)
            .map(|entry| &entry.marker)
    }

    pub fn unresolved(&self) -> impl Iterator<Item = &TransferAttempt> {
        self.unresolved.iter().map(|entry| &entry.marker)
    }

    pub fn settled(&mut self) -> Vec<TransferAttempt> {
        std::mem::take(&mut self.settled)
    }

    pub fn begin(&mut self, marker: TransferAttempt, number: AnswerId, guard: Millis) {
        self.unresolved.push(Unresolved {
            marker,
            number: Some(number),
            awaiting_end: true,
            guard: Some(guard),
        });
    }

    pub fn ended(
        &mut self,
        number: AnswerId,
        not_sent: bool,
        card: Option<&Card>,
    ) -> Option<TransferResult> {
        let position = self
            .unresolved
            .iter()
            .position(|entry| entry.number == Some(number) && entry.awaiting_end)?;
        if not_sent {
            self.settle(position, None);
            return None;
        }
        let entry = self.unresolved.get_mut(position)?;
        entry.awaiting_end = false;
        entry.guard = None;
        let result = card
            .filter(|card| card.id == entry.marker.id)
            .and_then(Card::transfer)
            .and_then(|transfer| entry.marker.result(transfer))?;
        self.settle(position, Some(result));
        Some(result)
    }

    pub fn guard_at(&self, computer: &str, id: &str) -> Option<Millis> {
        self.entry(computer, id)?.guard
    }

    pub fn guarded(&mut self, computer: &str, id: &str) {
        if let Some(entry) = self
            .unresolved
            .iter_mut()
            .find(|entry| entry.marker.computer == computer && entry.marker.id == id)
        {
            entry.guard = None;
        }
    }

    pub fn readback(&self, computer: &str, id: &str) -> Option<Readback> {
        let entry = self.entry(computer, id)?;
        entry.guard.is_none().then_some(Readback(entry.number))
    }

    pub fn read_result(
        &mut self,
        computer: &str,
        card: &Card,
        readback: Readback,
    ) -> Option<TransferResult> {
        let position = self.unresolved.iter().position(|entry| {
            entry.marker.computer == computer
                && entry.marker.id == card.id
                && entry.number == readback.0
        })?;
        let result = self
            .unresolved
            .get(position)?
            .marker
            .result(card.transfer()?)?;
        self.settle(position, Some(result));
        Some(result)
    }

    fn settle(&mut self, position: usize, result: Option<TransferResult>) {
        let marker = self.unresolved.swap_remove(position).marker;
        if result == Some(TransferResult::Recorded) && !self.confirmed.contains(&marker) {
            self.confirmed.push(marker.clone());
        }
        self.settled.push(marker);
    }

    pub fn was_recorded(&self, computer: &str, id: &str, transfer: &RecoveryTransfer) -> bool {
        self.confirmed.iter().any(|marker| {
            marker.computer == computer
                && marker.id == id
                && marker.result(transfer) == Some(TransferResult::Recorded)
        })
    }

    /// Learns time only from a get that still belongs to this page and its current binding.
    pub fn sample(
        &mut self,
        (computer, id, digest): (&str, &str, &str),
        expiry: i64,
        raw: i64,
        asked: Millis,
        now: Millis,
    ) -> Option<i64> {
        let fresh = Sample { ms: raw, at: asked }.time(now)?;
        let ms = match self.clocks.get(computer) {
            Some(old) => old.time(now)?.max(fresh),
            None => fresh,
        };
        self.clocks
            .insert(computer.to_owned(), Sample { ms, at: now });
        self.deadlines
            .entry((computer.to_owned(), id.to_owned(), digest.to_owned()))
            .or_insert(Deadline {
                expiry,
                until: Millis::MAX,
            });
        // A later reading of this computer can shorten any of its pending requests.
        // Keep the bound even if the connection ends before the scheduled tick.
        for ((route, _, _), deadline) in &mut self.deadlines {
            if route == computer {
                let remaining = deadline.expiry.saturating_sub(ms).max(0);
                deadline.until = deadline
                    .until
                    .min(now.checked_add(remaining).unwrap_or(now));
            }
        }
        Some(ms)
    }

    pub fn time(&self, computer: &str, now: Millis) -> Option<i64> {
        self.clocks.get(computer)?.time(now)
    }

    pub fn disconnect(&mut self) {
        self.clocks.clear();
    }

    pub fn deadline(&self, computer: &str, id: &str, digest: &str, now: Millis) -> Option<Millis> {
        let deadline =
            self.deadlines
                .get(&(computer.to_owned(), id.to_owned(), digest.to_owned()))?;
        Some(deadline.until.max(now))
    }
}
