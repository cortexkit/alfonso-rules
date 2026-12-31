//! Live reads and the interactive transfer ceremony for one open card.

use phone_signed::{Pairing, PublicKey, RecoveryTransfer, TransferNames, TransferState};

use super::{
    Answered, Card, End, Held, Line, Meaning, Millis, Object, OpenCard, Reading, Sent, SignedLine,
    Stage, TransferSend, Turn, Why, calls, reply,
};
use crate::TransferAttempt;
use crate::events::{Age, AnswerId};
use crate::limits::{NO_END, VERIFIED};
use crate::own::Own;
use crate::page::Gone;
use crate::signing::{SignEnd, SignId, Step};
use crate::transfer::{Readback, TransferResult};

#[derive(Debug)]
pub(crate) struct TransferPage {
    pub ready: bool,
    pub lock: Option<TransferAttempt>,
    seen: bool,
    pub live: bool,
    current: bool,
    pub expired: bool,
    pub expiry: Option<Millis>,
    pub queued_yes: Option<AnswerId>,
    pub result: Option<TransferResult>,
}

impl TransferPage {
    pub fn new(ready: bool, lock: Option<TransferAttempt>) -> Self {
        Self {
            ready,
            lock,
            seen: false,
            live: false,
            current: false,
            expired: false,
            expiry: None,
            queued_yes: None,
            result: None,
        }
    }
}

#[derive(Debug)]
pub(super) struct TransferRead {
    signer: Option<(PublicKey, Option<Pairing>)>,
    vault: Option<String>,
    asked: Millis,
    superseded: bool,
    locked: bool,
    readback: Option<Readback>,
}

impl OpenCard {
    pub fn transfer_rules(&self) -> bool {
        self.transfer.seen || self.transfer.lock.is_some()
    }

    pub fn transfer_facts(&self) -> Option<&RecoveryTransfer> {
        self.held.as_ref()?.card.transfer()
    }

    pub fn transfer_replaced_while_locked(&self) -> bool {
        self.transfer.lock.as_ref().is_some_and(|lock| {
            self.transfer_facts()
                .and_then(|facts| facts.statement_sha256.as_deref())
                != Some(lock.statement_sha256())
        })
    }

    pub fn transfer_names(&self) -> Option<&TransferNames> {
        let facts = self.transfer_facts()?;
        if self.transfer.lock.is_some() {
            if self.transfer_replaced_while_locked() {
                return None;
            }
        } else if facts.state == TransferState::Unreadable
            || (facts.state == TransferState::Pending
                && self.transfer.ready
                && self
                    .own
                    .as_ref()
                    .is_some_and(|own| !own.card.only_no().is_empty()))
        {
            return None;
        }
        facts.names.as_ref()
    }

    pub fn transfer_declines(&self) -> bool {
        self.transfer.ready
            && self.transfer.lock.is_none()
            && self.transfer.current
            && !self.transfer.expired
            && matches!(self.stage, Stage::Open)
    }

    pub fn transfer_may_sign(&self) -> bool {
        self.transfer.ready
            && self.transfer.lock.is_none()
            && self.transfer.live
            && !self.transfer.expired
            && matches!(self.stage, Stage::Open)
    }

    pub fn transfer_signer(&self) -> Option<(PublicKey, Pairing)> {
        let signer = self.signer().ok()?;
        Some((signer.key.clone(), signer.pairing.clone()?))
    }

    pub fn transfer_signer_context(&self) -> Option<(PublicKey, Option<Pairing>)> {
        if !self.transfer_rules() {
            return None;
        }
        let crate::SigningHere::Ready(signer) = &self.signing.as_ref()?.here else {
            return None;
        };
        Some((signer.key.clone(), signer.pairing.clone()))
    }

    pub(super) fn transfer_read_binding(&self, turn: &Turn) -> TransferRead {
        TransferRead {
            signer: self.transfer_signer_context(),
            vault: self.names.computers.this_vault.clone(),
            asked: turn.now.steady,
            superseded: false,
            locked: self.transfer.lock.is_some(),
            readback: turn.transfers.readback(&self.computer, &self.id),
        }
    }

    pub fn transfer_supersede(&mut self) {
        if let Some(reading) = &mut self.reading {
            reading.transfer.superseded = true;
        }
    }

    pub fn transfer_invalidate(&mut self, turn: &mut Turn) {
        self.transfer.live = false;
        self.transfer.queued_yes = None;
        self.end_prompt(turn);
    }

    pub fn transfer_signer_changed(&mut self, turn: &mut Turn) {
        self.transfer_invalidate(turn);
        self.transfer_supersede();
        self.want(turn);
    }

    pub fn transfer_disconnected(&mut self, turn: &mut Turn) {
        self.transfer_invalidate(turn);
        self.reading = None;
        self.wanted = None;
    }

    pub fn transfer_restored(&mut self, turn: &mut Turn) {
        self.transfer.ready = true;
        self.transfer.lock = turn.transfers.on(&self.computer, &self.id).cloned();
        if self.transfer_rules() {
            self.transfer_signer_changed(turn);
            if self.transfer.lock.is_some() {
                self.stage = Stage::Looking(Why::NotKnown);
            }
        }
    }

    fn same_transfer(&self, card: &Card) -> bool {
        let before = self
            .held
            .as_ref()
            .and_then(|held| held.card.signed.as_ref());
        let after = card.signed.as_ref();
        before
            .zip(after)
            .is_some_and(|(before, after)| before.card.is_same(&after.card))
    }

    /// A pending copy of the same statement cannot undo a confirmed result.
    /// Compare statement digests because a different statement can reuse the card id.
    fn pending_after_result(&self, card: &Card) -> bool {
        if self.transfer.result.is_none() || !card.is_pending() {
            return false;
        }
        let earlier = self
            .transfer_facts()
            .and_then(|facts| facts.statement_sha256.as_ref());
        let incoming = card
            .transfer()
            .and_then(|facts| facts.statement_sha256.as_ref());
        earlier.is_some() && earlier == incoming
    }

    /// A watch/list can remove authority, but cannot supply time, settle a lock or enable signing.
    pub(super) fn transfer_notice(&mut self, card: Option<Card>, age: Age, turn: &mut Turn) {
        if card
            .as_ref()
            .is_some_and(|card| self.pending_after_result(card))
        {
            return;
        }
        let changed =
            !self.transfer.current || card.as_ref().is_none_or(|card| !self.same_transfer(card));
        if changed || self.transfer.lock.is_some() {
            self.transfer_supersede();
            self.want(turn);
        }
        if changed {
            self.transfer_invalidate(turn);
            let sending = matches!(self.stage, Stage::Sending { .. })
                .then(|| std::mem::replace(&mut self.stage, Stage::Unreadable));
            self.hold_transfer(card, age, turn);
            if let Some(sending) = sending {
                self.stage = sending;
            }
        }
    }

    fn hold_transfer(&mut self, card: Option<Card>, age: Age, turn: &mut Turn) {
        let changed = card.as_ref().is_none_or(|card| !self.same_transfer(card));
        if !self.transfer_rules() && card.as_ref().is_some_and(|card| card.transfer().is_some()) {
            self.signing = None;
            self.shown_clock = None;
        }
        self.transfer.seen |= card.as_ref().is_some_and(|card| card.transfer().is_some());
        self.transfer.current = card.as_ref().is_some_and(|card| card.transfer().is_some());
        if changed {
            self.reading_number = self.reading_number.wrapping_add(1);
            self.armed = None;
            self.transfer.result = None;
            self.own = card
                .as_ref()
                .filter(|card| card.transfer().is_some())
                .and_then(|card| card.signed.as_ref())
                .map(|signed| Own::new(&signed.card, turn.now.steady));
        }
        // Never put a replacement ordinary card's prose on a transfer page.
        self.held = card
            .filter(|card| card.transfer().is_some())
            .map(|card| Held {
                card,
                asked: age.asked.min(turn.now.steady),
                end: End::Never,
                continue_until: None,
                awaits_report_until: None,
            });
        self.is_refused = false;
        self.look_again_at = None;
        if self
            .transfer_facts()
            .is_some_and(|facts| turn.transfers.was_recorded(&self.computer, &self.id, facts))
        {
            self.transfer.result = Some(TransferResult::Recorded);
        }
        match self.transfer_facts().map(|facts| facts.state) {
            Some(TransferState::Pending)
                if matches!(self.stage, Stage::Signing(_) | Stage::Sending { .. }) => {}
            Some(TransferState::Pending) => self.stage = Stage::Open,
            Some(TransferState::Answered | TransferState::Withdrawn | TransferState::Expired) => {
                self.line = None;
                self.stage = Stage::Settled;
            }
            _ if matches!(self.stage, Stage::Sending { .. }) => {}
            _ => self.stage = Stage::Unreadable,
        }
    }

    pub(super) fn transfer_missing_from_list(&mut self, age: Age, turn: &mut Turn) {
        if self.missing_since.is_none() {
            self.missing_since = Some(age.asked);
            self.transfer.current = false;
            self.transfer_signer_changed(turn);
        }
    }

    pub fn transfer_time(&mut self, turn: &mut Turn) {
        let now = turn.now.steady;
        self.transfer.expiry = self.transfer_facts().and_then(|facts| {
            turn.transfers.deadline(
                &self.computer,
                &self.id,
                facts.statement_sha256.as_deref()?,
                now,
            )
        });
        self.transfer.expired = self.transfer.expiry.is_some_and(|at| turn.has_come(at));
        self.transfer.live &= self.transfer.expiry.is_some();
        if self.transfer.expired {
            self.transfer_invalidate(turn);
        }
    }

    pub(super) fn transfer_read(
        &mut self,
        read: TransferRead,
        raw: Option<service_answers::Json>,
        end: Reading,
        turn: &mut Turn,
    ) -> Option<Sent> {
        let locked = self.transfer.lock.is_some();
        let binding_matches = read.signer == self.transfer_signer_context()
            && read.vault == self.names.computers.this_vault;
        if read.superseded || (read.locked && !locked) || (!locked && !binding_matches) {
            return None;
        }
        let Reading::Answered(_, age) = end else {
            self.transfer_invalidate(turn);
            self.has_failed = true;
            if matches!(end, Reading::Refused(ref code, _) if reply::is_not_there(code))
                && !matches!(self.stage, Stage::Settled | Stage::Sending { .. })
                && self.transfer.lock.is_none()
            {
                self.transfer.current = false;
                self.stage = Stage::Gone(Gone::NotThere, turn.now.steady);
            }
            return None;
        };
        let Some(card) = raw.as_ref().and_then(|raw| self.read(raw)) else {
            self.transfer_invalidate(turn);
            self.has_failed = true;
            return None;
        };
        if self.pending_after_result(&card) {
            return None;
        }
        let same = self.transfer.current && self.same_transfer(&card);
        let signing = matches!(self.stage, Stage::Signing(_));
        let waiting_for_decline = matches!(self.stage, Stage::Looking(Why::NotKnown));
        let raw_time: Option<i64> = raw
            .as_ref()
            .and_then(|raw| Object::read(raw)?.glance("servedAtMs"));
        let trusted = card.transfer().and_then(|facts| {
            let (issue, expiry) = facts.window?;
            let raw = raw_time
                .filter(|raw| binding_matches && *raw >= issue && *raw <= 9_007_199_254_740_991)?;
            turn.transfers.sample(
                (&self.computer, &self.id, facts.statement_sha256.as_deref()?),
                expiry,
                raw,
                age.asked.clamp(read.asked, turn.now.steady),
                turn.now.steady,
            )
        });
        if !same || trusted.is_none() {
            self.transfer_invalidate(turn);
        }
        if locked {
            // Readback can prove the result without a current signing context, but cannot enable Allow.
            let result = read
                .readback
                .and_then(|proof| turn.transfers.read_result(&self.computer, &card, proof));
            if result.is_some() {
                self.transfer.lock = None;
            }
            self.transfer.live = false;
            self.has_failed = false;
            self.hold_transfer(Some(card), age, turn);
            self.transfer_time(turn);
            if let Some(result) = result {
                self.transfer.result = Some(result);
            }
            return None;
        }
        let eligible = card.is_pending()
            && card
                .signed
                .as_ref()
                .is_some_and(|signed| signed.card.choices().any(|choice| choice.id == "allow"));
        self.transfer.live = eligible
            && trusted.is_some()
            && read.signer.is_some_and(|(_, pairing)| pairing.is_some());
        self.has_failed = false;
        self.hold_transfer(Some(card), age, turn);
        if waiting_for_decline && matches!(self.stage, Stage::Open) {
            self.line = Some(Line::NotAnswered);
        }
        self.transfer_time(turn);
        if signing && (!eligible || !self.transfer.live) {
            self.end_prompt(turn);
            return None;
        }
        self.release_transfer(raw_time?, turn)
    }

    pub fn transfer_signed(&mut self, id: SignId, end: SignEnd, at: Millis, turn: &mut Turn) {
        let Stage::Signing(ceremony) = &mut self.stage else {
            return;
        };
        if ceremony.sign != id || !matches!(ceremony.step, Step::Finger) {
            return;
        }
        let key_gone = matches!(
            end,
            SignEnd::KeyGone | SignEnd::NotPossible(crate::NoCheck::KeyGone)
        );
        if let SignEnd::Signature(signature) = end
            && at >= ceremony.tapped
            && at <= turn.now.steady
            && let Some(until) = at
                .checked_add(VERIFIED)
                .filter(|until| *until > turn.now.steady)
        {
            ceremony.until = ceremony.until.min(until);
            ceremony.step = Step::TransferRecheck {
                signature,
                verified: at,
            };
            self.reading = None;
            self.want(turn);
            return;
        }
        self.stage = Stage::Open;
        self.line = Some(Line::NothingApproved);
        if key_gone {
            self.signing = None;
            self.transfer_signer_changed(turn);
        }
    }

    fn release_transfer(&mut self, raw_time: i64, turn: &mut Turn) -> Option<Sent> {
        let Stage::Signing(ceremony) = &self.stage else {
            return None;
        };
        let Step::TransferRecheck { .. } = ceremony.step else {
            return None;
        };
        let Stage::Signing(ceremony) = std::mem::replace(&mut self.stage, Stage::Open) else {
            return None;
        };
        let Step::TransferRecheck {
            signature,
            verified,
        } = &ceremony.step
        else {
            return None;
        };
        let facts = self.transfer_facts()?;
        let (issue, expiry) = facts.window?;
        let limit = raw_time.checked_add(120_000)?;
        let until = self.transfer.expiry?.min(verified.checked_add(VERIFIED)?);
        if raw_time < issue
            || raw_time >= expiry
            || limit < ceremony.made_at_ms
            || turn.now.steady >= until
            || self.is_in_back
            || self.transfer.expired
        {
            self.line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
            return None;
        }
        let guard = turn.now.steady.checked_add(NO_END)?;
        let (key, pairing) = self.transfer_signer()?;
        if key != ceremony.signer.key || Some(&pairing) != ceremony.signer.pairing.as_ref() {
            return None;
        }
        let marker = TransferAttempt::new(
            self.computer.clone(),
            self.id.clone(),
            facts.statement_sha256.clone()?,
            ceremony.to_sign.transfer_envelope_sha256()?.to_owned(),
            pairing.as_str(),
        )
        .ok()?;
        let members = match ceremony.to_sign.answer(signature, &key) {
            Ok(members) => members,
            Err(wrong) => {
                self.is_a_wrong_signature(wrong, turn);
                return None;
            }
        };
        let mut sent = self.answer_until(
            (
                calls::signed_answer(&self.computer, members, turn.draws),
                false,
            ),
            "allow",
            None,
            Some(*verified),
            until,
            turn,
        )?;
        sent.transfer = Some(TransferSend::Allow);
        self.sent = Some(sent.clone());
        self.transfer.queued_yes = Some(sent.number);
        self.transfer.lock = Some(marker.clone());
        turn.transfers.begin(marker, sent.number, guard);
        Some(sent)
    }

    pub fn transfer_allow_answered(
        &mut self,
        not_sent: bool,
        terminal: Option<(Card, Age, TransferResult)>,
        turn: &mut Turn,
    ) {
        self.transfer.queued_yes = None;
        self.transfer.lock = turn.transfers.on(&self.computer, &self.id).cloned();
        if let Some((card, age, result)) = terminal {
            self.transfer_invalidate(turn);
            self.transfer_supersede();
            self.hold_transfer(Some(card), age, turn);
            self.transfer.result = Some(result);
        } else if not_sent {
            if self
                .transfer_facts()
                .is_some_and(|facts| facts.state == TransferState::Pending)
                && self.transfer.current
            {
                self.open_with(Some(Line::NotSent));
            } else if matches!(self.stage, Stage::Sending { .. }) {
                self.stage = Stage::Unreadable;
            }
        } else {
            self.stage = Stage::Looking(Why::NotKnown);
            self.transfer_signer_changed(turn);
        }
    }

    pub fn transfer_answered(&mut self, sent: &Sent, end: Answered, turn: &mut Turn) {
        // A terminal get can settle the *page* for a Decline before the first answer end.
        if !self.is_sending(sent) {
            return;
        }
        if matches!(end, Answered::NotSent) {
            self.reopen(sent, Line::NotSent, turn);
            return;
        }
        let terminal = match end {
            Answered::Answered(bytes, age) => match reply::answered(&bytes) {
                Meaning::Recorded { card, is_new } => Some((card, age, is_new)),
                Meaning::Conflict(Some(card)) => Some((card, age, false)),
                _ => None,
            },
            Answered::NotKnown(Some(came)) if came.computer == self.computer => {
                Some((came.card, came.age, false))
            }
            _ => None,
        };
        if let Some((raw, age, recorded)) = terminal
            && let Some(card) = self.read_in_a_reply(&raw)
            && card.transfer().is_some_and(|facts| {
                matches!(
                    facts.state,
                    TransferState::Answered | TransferState::Expired | TransferState::Withdrawn
                )
            })
        {
            self.is_ours = recorded
                && card
                    .transfer()
                    .is_some_and(|facts| facts.end == Some(phone_signed::TransferEnd::Declined));
            self.transfer_invalidate(turn);
            self.hold_transfer(Some(card), age, turn);
        } else {
            self.stage = Stage::Looking(Why::NotKnown);
            self.transfer_signer_changed(turn);
        }
    }

    pub fn transfer_declined_by(&self, card: &Card) -> crate::By {
        if self.sent.as_ref().is_some_and(|sent| {
            let Some(TransferSend::Decline(digest)) = &sent.transfer else {
                return false;
            };
            card.transfer()
                .is_some_and(|facts| facts.statement_sha256 == *digest)
        }) {
            self.ended_by(card)
        } else {
            crate::By::Somebody
        }
    }
}
