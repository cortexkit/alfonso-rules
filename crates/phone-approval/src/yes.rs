//! The rules of a yes that is a signature: from the switches to the signature, and what the vault makes of it.
//!
//! **What is signed is what was on the screen at the tap.** So the bytes are made at that moment, from the card that is held.
//! Everything that makes this card another one ends the whole, and so does every change of what the device signs with. Before
//! anything leaves, all of it is looked at once more.
//!
//! A card takes one check of the person and one signature, however many things it asks for.

use std::collections::BTreeSet;

use phone_signed::{Choice, Clock, Facts, Holder, Needs, Now, Part};
use service_answers::VaultCode;

use crate::calls::{self, feature_names};
use crate::card::Card;
use crate::events::{Action, AnswerId, Millis, Note};
use crate::hidden::is_blank;
use crate::limits::{NEW, SIGNING, is_recent};
use crate::open::{OpenCard, Sent, Stage, Why};
use crate::own::Own;
use crate::page::{End, Fonso, Line, NoCheck, Version, Who};
use crate::signed::{NoYes, NotHere, Signed, SignedLine, StaysOff, VaultPlace, Yes};
use crate::signing::{
    Allow, Ceremony, Sign, SignEnd, SignId, SignWords, Signer, Signing, SigningHere, SignsFor,
    Step, ToTheVault,
};
use crate::time;
use crate::turn::Turn;
use crate::vault::{LeftOut, VaultStage};

/// What has left after the signature.
pub(crate) enum Leaves {
    ToTheCard(Sent),
    ToTheVault(AnswerId),
}

/// What can be read and tapped of a signed card, without the person's own choices.
#[derive(Debug, PartialEq)]
pub(crate) struct SignedFace {
    things: Vec<(Option<StaysOff>, Option<VaultCode>)>,
    no_yes: Option<NoYes>,
    is_armed: bool,
}

impl OpenCard {
    fn card(&self) -> Option<&Card> {
        self.held.as_ref().map(|held| &held.card)
    }

    fn has_ended(&self) -> bool {
        self.card().is_some_and(|card| !card.is_pending())
    }

    // ---- Why there's no yes ----

    /// For whom a signature would be, if this device could give one.
    pub fn signs_for(&self) -> Option<SignsFor> {
        if self.card()?.transfer().is_some() {
            let own = self.own.as_ref()?;
            return (self.transfer.ready
                && !is_blank(&self.names.computer)
                && self.card()?.is_pending()
                && own.card.only_no().is_empty())
            .then(|| SignsFor {
                computer: self.computer.clone(),
                vault: None,
                card_checks_too: false,
                names_the_pairing: false,
            });
        }
        if self.transfer_rules() {
            return None;
        }
        let Some(own) = &self.own else {
            return self.signs_choices_for();
        };
        let can = self.card()?.is_pending() && own.card.only_no().is_empty();
        let vault = own.card.vault_first();
        let has_permissions = matches!(
            own.facts.as_deref(),
            Some(Facts::Install(install)) if !install.permissions.is_empty()
        );
        can.then(|| SignsFor {
            computer: self.computer.clone(),
            card_checks_too: vault.is_some() && has_permissions,
            names_the_pairing: own.card.needs() == Needs::Pairing,
            vault,
        })
    }

    /// With what this device signs, or why it can't. The page says it before anybody presses.
    pub fn signer(&self) -> Result<&Signer, NotHere> {
        let signing = self.signing.as_ref().ok_or(NotHere::Preparing)?;
        let signer = match &signing.here {
            SigningHere::Ready(signer) => signer,
            SigningHere::Not(why) => return Err(why.clone()),
        };
        if self.transfer_rules() && signer.pairing.is_none() {
            return Err(NotHere::VaultIsElsewhere);
        }
        match self.own.as_ref().map(|own| own.card.needs()) {
            Some(Needs::Session) if signer.session.is_none() => Err(NotHere::Preparing),
            // Waiting doesn't help: this device and that computer don't know each other.
            Some(Needs::Pairing) if signer.pairing.is_none() => Err(NotHere::VaultIsElsewhere),
            _ => Ok(signer),
        }
    }

    /// Why no yes is offered. What nobody can change stands first, and what the person can last.
    fn no_yes(&self) -> Option<NoYes> {
        let own = self.own.as_ref()?;
        let card = self.card()?;
        if card.transfer().is_some() {
            return if self.transfer.lock.is_some() {
                None
            } else if !self.transfer.ready {
                Some(NoYes::NotHere(NotHere::Preparing))
            } else if !own.card.only_no().is_empty() {
                Some(NoYes::OnlyNo)
            } else if is_blank(&self.names.computer) {
                Some(NoYes::NoComputerName)
            } else if self.transfer.expired {
                Some(NoYes::RequestOver)
            } else if let Err(why) = self.signer() {
                Some(NoYes::NotHere(why))
            } else if !self.transfer.live {
                Some(NoYes::NotReadYet)
            } else {
                None
            };
        }
        let signed = card.signed.as_ref()?;
        if !own.card.only_no().is_empty() || self.card()?.terms.only_decline.is_some() {
            Some(NoYes::OnlyNo)
        } else if signed.words_are_broken {
            Some(NoYes::WordsNotReadable)
        } else if is_blank(&self.names.computer) {
            Some(NoYes::NoComputerName)
        } else if let Some(code) = &self.vault_refused {
            Some(NoYes::VaultRefused(code.clone()))
        } else if own.is_over() {
            Some(NoYes::RequestOver)
        } else if own.card.signs_a_list() && self.takes_a_list == Some(false) {
            Some(NoYes::ComputerTooOld)
        } else if own.card.signs_a_list() && self.takes_a_list.is_none()
            || own.card.vault_first().is_some() && !self.is_read
        {
            Some(NoYes::NotReadYet)
        } else if let Err(why) = self.signer() {
            Some(NoYes::NotHere(why))
        } else {
            own.card.nothing_on().map(NoYes::NothingOn)
        }
    }

    /// Whether the card waits for several signed things. What its computer and the vault there can do is written on it, and when
    /// one of them is updated, no notice comes for that. So it's read whenever the person comes back to it.
    pub fn is_read_at_each_look(&self) -> bool {
        self.card().is_some_and(Card::is_pending)
            && ((self.own.as_ref()).is_some_and(|own| own.card.signs_a_list())
                || self.choices_sign_a_list())
    }

    /// Whether a card has come by itself, for example in a notice, after a reading that found nothing, and has no yes until it's
    /// read. Then somebody has to ask.
    pub fn has_no_yes_before_a_reading(&self) -> bool {
        matches!(self.stage, Stage::Open)
            && (self.no_yes() == Some(NoYes::NotReadYet) || self.choices_wait_for_a_reading())
    }

    /// The yes that can be tapped now.
    fn offered(&self) -> Option<&Choice> {
        if self.transfer_rules() && !self.transfer_may_sign() {
            return None;
        }
        if self.no_yes().is_some() || self.key_is_not_listed() {
            return None;
        }
        self.own.as_ref()?.choice()
    }

    /// Whether a signed card has a yes to tap.
    pub fn offers_a_yes(&self) -> bool {
        self.offered().is_some()
    }

    // ---- What the person does ----

    pub fn switch(&mut self, version: Version, thing: &str, on: bool, turn: &Turn) {
        self.chooses(version, turn, |own| own.switch(thing, on));
    }

    pub fn choose(&mut self, version: Version, length: &str, turn: &Turn) {
        self.chooses(version, turn, |own| own.choose(length));
    }

    fn chooses(&mut self, version: Version, turn: &Turn, change: impl FnOnce(&mut Own) -> bool) {
        if self.was_seen(version, turn)
            && let Some(own) = &mut self.own
            && change(own)
        {
            self.forget_the_first_tap();
            self.line = None;
        }
    }

    /// A tap on the yes.
    pub fn allow(&mut self, allow: &Allow, turn: &mut Turn) {
        if !self.was_seen(allow.version, turn) || (self.transfer_rules() && self.is_in_back) {
            return;
        }
        let Some((choice, own)) = self.offered().cloned().zip(self.own.as_ref()) else {
            return;
        };
        // What the button said has to be what is chosen, also when a switch has moved under the finger.
        let named: BTreeSet<&String> = allow.things.iter().collect();
        let on: BTreeSet<&String> = own.card.on().iter().collect();
        let is_it = choice.id == allow.length && named == on && allow.things.len() == on.len();
        if !is_it || turn.now.steady < own.since().saturating_add(NEW) {
            return;
        }
        self.line = None;
        // The first tap has made a new version of the page. So this one was made on the button that says "Tap again".
        if !self.disarm(&choice.id) && choice.reaches_far {
            self.arm(choice.id, turn);
            return;
        }
        self.begins_to_sign(choice, turn);
    }

    /// Makes the bytes of this yes, and asks for the signature.
    fn begins_to_sign(&mut self, choice: Choice, turn: &mut Turn) {
        let (now, until) = if self.transfer_rules() {
            let Some(ms) = turn.transfers.time(&self.computer, turn.now.steady) else {
                return;
            };
            let Some(until) = self
                .transfer
                .expiry
                .filter(|&until| until > turn.now.steady)
            else {
                return;
            };
            (
                Now {
                    ms,
                    by: Clock::Computer,
                },
                until,
            )
        } else {
            (self.checks_at(turn), turn.after(SIGNING))
        };
        let Some((own, signer)) = self.own.as_ref().zip(self.signer().ok().cloned()) else {
            return;
        };
        let to_sign = match own.card.prepare(&choice.id, signer.signs_as(), now) {
            Ok(to_sign) => to_sign,
            Err(why) => return self.could_not_sign(why, now.by, turn),
        };
        let things = own.card.on().to_vec();
        if self.transfer_rules() {
            self.transfer_supersede();
        }
        let id = SignId(turn.number());
        turn.act(Action::Sign(Box::new(Sign {
            id,
            words: SignWords {
                facts: self.own.as_ref().and_then(|own| own.facts.clone()),
                who: self.who_asks(),
                place: self.place(),
                vault: self.vault_place(),
                choice: choice.clone(),
            },
            bytes: to_sign.bytes().to_vec(),
        })));
        self.stage = Stage::Signing(Box::new(Ceremony {
            sign: id,
            to_sign,
            signer,
            things,
            choice,
            option: None,
            tapped: turn.now.steady,
            made_at_ms: now.ms,
            until,
            step: Step::Finger,
        }));
    }

    /// The time by the clock of the computer that checks the signature. If it hasn't said its time yet, the device's own is
    /// the best there is. Another computer's would only look right.
    pub fn checks_at(&self, turn: &Turn) -> Now {
        match self.signing.as_ref().and_then(|signing| signing.clock) {
            Some(clock) => Now {
                ms: turn.now.steady.saturating_add(clock),
                by: Clock::Computer,
            },
            None => Now {
                ms: turn.now.real,
                by: Clock::Phone,
            },
        }
    }

    // ---- What the device says ----

    /// A signature has ended.
    pub fn signed(
        &mut self,
        id: SignId,
        end: SignEnd,
        at: Millis,
        turn: &mut Turn,
    ) -> Option<Leaves> {
        if self.transfer_rules() {
            self.transfer_signed(id, end, at, turn);
            return None;
        }
        let Stage::Signing(ceremony) = &self.stage else {
            return None;
        };
        let is_second =
            matches!(ceremony.step, Step::Waiting { .. }) && matches!(end, SignEnd::Signature(_));
        if ceremony.sign != id || is_second {
            return None;
        }
        let Stage::Signing(ceremony) = std::mem::replace(&mut self.stage, Stage::Open) else {
            return None;
        };
        let is_by_tap = matches!(ceremony.step, Step::ByTap { .. });
        let signature = match end {
            // The person's word is too old by now, and they can give it again. The second key asks nobody, so its age says nothing.
            SignEnd::Signature(_) if !is_by_tap && !is_recent(at, turn.now.steady) => {
                self.line = Some(Line::NothingApproved);
                return None;
            }
            SignEnd::Signature(signature) => signature,
            SignEnd::Cancelled => {
                self.line = Some(Line::NothingApproved);
                return None;
            }
            SignEnd::KeyGone | SignEnd::NotPossible(_)
                if matches!(ceremony.step, Step::ByTap { .. }) =>
            {
                self.second_key_failed(&ceremony, turn);
                return None;
            }
            SignEnd::KeyGone | SignEnd::NotPossible(NoCheck::KeyGone) => {
                // Until the caller has another one, this device can't sign.
                self.signing = None;
                self.line = Some(Line::NoCheck(NoCheck::KeyGone));
                return None;
            }
            SignEnd::NotPossible(why) => {
                self.line = Some(Line::NoCheck(why));
                return None;
            }
        };
        if let Step::Introducing(introduction) = &ceremony.step {
            match introduction.signed(&signature, &ceremony.signer.key) {
                Ok(signature) => self.waits_for_the_second_key(ceremony, signature, turn),
                Err(wrong) => self.is_a_wrong_signature(wrong, turn),
            }
            return None;
        }
        let verified = if is_by_tap { turn.now.steady } else { at };
        if let Some(tapped) = &ceremony.option {
            return self.choice_leaves(&ceremony, tapped, &signature, verified, turn);
        }
        if !self.is_as_at_the_tap(&ceremony, turn) {
            self.line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
            return None;
        }
        self.leaves(&ceremony, &signature, verified, turn)
    }

    /// Whether nothing is another one than when the bytes were made. Each change ends the signing by itself, at once. This is
    /// the second look, so that a change that was forgotten there still sends nothing.
    fn is_as_at_the_tap(&self, ceremony: &Ceremony, turn: &Turn) -> bool {
        let Some(own) = &self.own else {
            return false;
        };
        let timing = own.card.timing(&ceremony.choice.id, self.checks_at(turn));
        self.card().is_some_and(Card::is_pending)
            && self.offered() == Some(&ceremony.choice)
            && own.card.on() == ceremony.things
            && self.signer().ok() == Some(&ceremony.signer)
            && timing.is_some_and(|timing| timing.state == phone_signed::TimeState::Open)
    }

    /// The signature is there. The one place from which a signed yes leaves, and it leaves once.
    fn leaves(
        &mut self,
        ceremony: &Ceremony,
        signature: &[u8],
        verified: Millis,
        turn: &mut Turn,
    ) -> Option<Leaves> {
        let (key, to_sign) = (&ceremony.signer.key, &ceremony.to_sign);
        // The signature is checked with the public key before anything of the answer exists.
        let wrong = if to_sign.is_for_the_vault() {
            match to_sign.for_the_vault(signature, key, &feature_names(turn.draws)) {
                Ok(yes) => return Some(Leaves::ToTheVault(self.hands_over(yes, ceremony, turn))),
                Err(wrong) => wrong,
            }
        } else {
            match to_sign.answer(signature, key) {
                Ok(members) => {
                    let option = members.get("choiceId").and_then(|id| id.as_str());
                    let option = option.unwrap_or_default().to_owned();
                    let call = calls::signed_answer(&self.computer, members, turn.draws);
                    // The requests on the card can end sooner than the card itself.
                    let end = self.end_of_all(self.held.as_ref()?.end);
                    let sent = self.goes_out(call, &option, None, Some(verified), end, turn);
                    return sent.map(Leaves::ToTheCard);
                }
                Err(wrong) => wrong,
            }
        };
        self.is_a_wrong_signature(wrong, turn);
        None
    }

    pub fn is_a_wrong_signature(&mut self, wrong: phone_signed::NoAnswer, turn: &mut Turn) {
        self.line = Some(Line::Signed(SignedLine::WrongSignature));
        turn.act(Action::Note(Note::WrongSignature(wrong)));
    }

    fn hands_over(
        &mut self,
        yes: phone_signed::ForTheVault,
        ceremony: &Ceremony,
        turn: &mut Turn,
    ) -> AnswerId {
        let number = AnswerId(turn.number());
        let passed = turn.now.steady.saturating_sub(ceremony.tapped);
        let left = (yes.ends_at_ms).saturating_sub(ceremony.made_at_ms.saturating_add(passed));
        turn.act(Action::ToTheVault(Box::new(ToTheVault {
            number,
            computer: self.computer.clone(),
            id: self.id.clone(),
            round: self.card().map_or(0, |card| card.round),
            vault: yes.vault,
            call: yes.call,
            params: yes.params,
            requests: yes.requests,
            all_or_nothing: yes.all_or_nothing,
            answer: yes.answer,
            tapped: ceremony.tapped,
            until: turn.now.real.saturating_add(left),
        })));
        self.stage = Stage::AtTheVault(VaultStage::Asking);
        number
    }

    // ---- What the caller says ----

    pub fn may_sign(&mut self, signing: Signing, turn: &mut Turn) {
        if self.signs_for().as_ref() != Some(&signing.about) {
            return;
        }
        if self.transfer_rules() {
            let previous = self.transfer_signer_context();
            self.signing = Some(signing);
            if self.transfer_signer_context() != previous {
                self.transfer_signer_changed(turn);
            }
            return;
        }
        self.shown_clock = match (self.shown_clock, signing.clock) {
            (Some(shown), Some(new)) => Some(time::settled(shown, new)),
            (_, new) => new,
        };
        self.signing = Some(signing);
        if let Stage::Signing(ceremony) = &self.stage
            && self.signer().ok() != Some(&ceremony.signer)
        {
            // Another key or session. What was made doesn't fit it.
            self.end_prompt(turn);
        }
    }

    /// Forgets what was said for another computer or vault than the card needs now.
    pub fn signing_fits(&mut self) {
        let about = self.signs_for();
        if (self.signing.as_ref()).is_some_and(|signing| Some(&signing.about) != about.as_ref()) {
            self.signing = None;
            self.shown_clock = None;
        }
    }

    // ---- The time ----

    /// Ends a signing that takes too long, and switches off what is over by the clock of the vault's computer. Without that
    /// clock nothing is switched off: a phone's own can be hours fast.
    pub fn requests_are_due(&mut self, turn: &mut Turn) {
        if let Stage::Signing(ceremony) = &self.stage
            && turn.has_come(ceremony.until)
        {
            let line = match ceremony.step {
                Step::Waiting { .. } | Step::ByTap { has_a_finger: true } => {
                    Line::Signed(SignedLine::TapNotSetUp)
                }
                _ => Line::NothingApproved,
            };
            self.takes_no_tap |= matches!(ceremony.step, Step::ByTap { .. });
            self.end_prompt(turn);
            self.line = Some(line);
        }
        if self.transfer_rules() {
            return;
        }
        if !matches!(self.stage, Stage::Open | Stage::Signing(_)) {
            return;
        }
        let Some((own, clock)) = self.own.as_mut().zip(self.shown_clock) else {
            return;
        };
        let mut has_ended = false;
        for (id, end) in own.ends() {
            if turn.has_come(end.saturating_sub(clock)) {
                own.ended(id.as_deref());
                has_ended = true;
            }
        }
        if has_ended {
            self.forget_the_first_tap();
            self.end_prompt(turn);
        }
    }

    /// When the card is over for what is switched on: its own end, or that of the first request to end.
    pub fn end_of_all(&self, end: End) -> End {
        let first = (self.own.as_ref().zip(self.shown_clock)).and_then(|(own, clock)| {
            let ends = own.ends().into_iter();
            ends.map(|(_, end)| end.saturating_sub(clock)).min()
        });
        match (end, first) {
            (End::At(end), Some(first)) => End::At(end.min(first)),
            (_, Some(first)) => End::At(first),
            (end, None) => end,
        }
    }

    // ---- The vault ----

    /// The chain has said how the yes to this card stands.
    pub fn vault_says(&mut self, round: u64, stage: VaultStage, turn: &mut Turn) {
        if self.card().is_some_and(|card| card.round > round)
            || matches!(self.stage, Stage::AtTheVault(VaultStage::Allowed { .. }))
        {
            return;
        }
        let stays = matches!(stage, VaultStage::Allowed { .. } | VaultStage::MayBeAllowed);
        if stays || stage.is_under_way() {
            // It takes the page over from every other state. A yes that may count is more than all else that could stand here.
            self.end_prompt(turn);
            self.forget_the_first_tap();
            self.line = None;
            self.stage = Stage::AtTheVault(stage);
            if self.has_ended() && !self.vault_has_the_word() {
                self.stage = Stage::Settled;
            }
            return;
        }
        if !matches!(self.stage, Stage::AtTheVault(_)) {
            return;
        }
        if self.has_ended() {
            // It has ended meanwhile, and now it's sure that nothing was allowed here.
            self.stage = Stage::Settled;
            return;
        }
        let (line, reads) = match stage {
            VaultStage::NotAllowed { granted, refused } => {
                (SignedLine::VaultNotAllowed { granted, refused }, false)
            }
            VaultStage::NeedsAnotherYes => (SignedLine::VaultNotReached, false),
            VaultStage::Refused(code) => {
                let reads = is_about_the_card(&code);
                if !reads {
                    self.vault_refused = Some(code.clone());
                }
                (SignedLine::VaultRefused(code), reads)
            }
            _ => {
                // The request is over. If the card itself still waits, the reading says so.
                self.stage = Stage::Over;
                self.want(turn);
                return;
            }
        };
        self.comes_back(Line::Signed(line), reads, turn);
    }

    /// The yes was never handed on. Nobody but this device has heard of it.
    pub fn was_not_handed(&mut self, turn: &mut Turn) {
        if !matches!(&self.stage, Stage::AtTheVault(stage) if stage.is_under_way()) {
            return;
        }
        if self.has_ended() {
            self.stage = Stage::Settled;
        } else {
            self.comes_back(Line::NotSent, false, turn);
        }
    }

    /// The choices come back, if the card is there and nothing says that it's another one.
    fn comes_back(&mut self, line: Line, reads: bool, turn: &mut Turn) {
        let is_spoiled = self.was_spoiled();
        if self.held.is_none() || is_spoiled || reads {
            self.stage = Stage::Looking(Why::Doubtful);
            self.line = Some(line);
            self.want(turn);
        } else {
            self.open_with(Some(line));
        }
    }

    /// Whether the vault's word counts more than that of a card that has ended.
    ///
    /// While the vault is being asked, its end says whether something was allowed. When it has allowed something, that stays
    /// true. And when nobody knows, "it ran out" would sound as if nothing was. Then only a card that says itself that it was
    /// allowed settles it.
    pub fn vault_has_the_word(&self) -> bool {
        match &self.stage {
            Stage::AtTheVault(VaultStage::MayBeAllowed) => {
                !self.card().is_some_and(Card::was_allowed)
            }
            Stage::AtTheVault(_) => true,
            _ => false,
        }
    }

    /// Whether this is a further filing of settings, made because the last approval of them couldn't be checked.
    pub fn is_unverified(&self) -> bool {
        let facts = self.own.as_ref().and_then(|own| own.facts.as_deref());
        matches!(facts, Some(Facts::Settings(settings)) if settings.unverified.is_some())
    }

    // ---- The page ----

    fn left_out(&self) -> &[LeftOut] {
        match &self.stage {
            Stage::AtTheVault(VaultStage::Allowed { left_out, .. }) => left_out,
            _ => &[],
        }
    }

    fn vault_place(&self) -> Option<VaultPlace> {
        let id = self.own.as_ref()?.card.vault_first()?.vault;
        let name = match &id {
            None => Some(self.names.computer.clone()),
            Some(id) => {
                let known = self.names.vaults.iter().find(|vault| vault.id == *id);
                known.map(|vault| vault.name.clone())
            }
        };
        Some(VaultPlace { id, name })
    }

    /// `is_open` says whether the buttons are there.
    pub fn signed_page(&self, is_open: bool) -> Option<Signed> {
        let own = self.own.as_ref()?;
        let card = self.card()?;
        let transfer = card.transfer().is_some();
        let signed = card.signed.as_ref()?;
        let mut things = own.switches();
        for left in self.left_out() {
            let mut switches = things.iter_mut();
            if let Some(its) = switches.find(|one| one.id.as_ref() == Some(&left.request)) {
                its.left_out = Some(left.code.clone());
            }
        }
        for one in &mut things {
            one.can_change &= is_open && one.left_out.is_none();
        }
        let yes = self.offered().filter(|_| is_open).map(|choice| Yes {
            choice: choice.clone(),
            things: own.card.on().to_vec(),
            is_armed: self.is_armed(&choice.id),
        });
        let facts = match own.facts.as_deref() {
            Some(Facts::RecoveryTransfer(transfer)) if self.transfer_names().is_none() => {
                let mut transfer = transfer.clone();
                transfer.names = None;
                Some(std::sync::Arc::new(Facts::RecoveryTransfer(transfer)))
            }
            _ => own.facts.clone(),
        };
        Some(Signed {
            facts,
            only_no: if transfer {
                own.card.only_no().first().copied().into_iter().collect()
            } else {
                own.card.only_no().to_vec()
            },
            says_itself: signed.says_itself.clone(),
            changes: if signed.changes.iter().any(|row| row.changed_by.is_some()) {
                let mut rows = signed.changes.to_vec();
                for row in &mut rows {
                    row.changed_by = row
                        .changed_by
                        .as_ref()
                        .map(|by| by.named(&self.names.computers));
                }
                rows.into()
            } else {
                signed.changes.clone()
            },
            no_does: signed.no_does,
            things,
            lengths: if transfer {
                Vec::new()
            } else {
                own.card.choices().cloned().collect()
            },
            length: own
                .choice()
                .filter(|_| !transfer)
                .map(|choice| choice.id.clone()),
            yes,
            // Where the phone's key isn't listed, the page's note is the reason, and none of these.
            no_yes: (self.no_yes()).filter(|_| is_open && !self.key_is_not_listed()),
            vault: self.vault_place(),
        })
    }

    pub fn signed_face(&self) -> Option<SignedFace> {
        let page = self.signed_page(true)?;
        Some(SignedFace {
            things: (page.things.into_iter())
                .map(|thing| (thing.stays_off, thing.left_out))
                .collect(),
            // That one comes from the switches, which are the person's own doing.
            no_yes: (page.no_yes).filter(|why| !matches!(why, NoYes::NothingOn(_))),
            is_armed: page.yes.is_some_and(|yes| yes.is_armed),
        })
    }

    /// Notes what the button for the yes says on the page that goes out now.
    pub fn yes_was_shown(&mut self, turn: &Turn) {
        let said = self.offered().map(|choice| choice.id.clone());
        if let Some(own) = &mut self.own {
            own.says(said, turn.now.steady);
        }
    }

    /// Who asks, by what is signed. The card's own word for it isn't.
    pub fn who_asks(&self) -> Option<Who> {
        match self.own.as_ref()?.facts.as_deref()? {
            Facts::SecretUse(asked) => {
                // All that can be allowed are from the same one. One that can't may say anything.
                let good = asked.requests.iter().filter(|one| one.only_no.is_none());
                let asks = &good.filter_map(|one| one.says.as_ref()).next()?.asks;
                Some(match (&asks.fonso, &asks.part) {
                    (Some(named), Part::Itself) => Who::Fonso(Fonso::from(named)),
                    (Some(named), _) => Who::Worker {
                        of: Fonso::from(named),
                        title: None,
                    },
                    (None, _) => Who::NotNamed,
                })
            }
            Facts::Permission(permission) => match &permission.rows.first()?.holder {
                Holder::Fonso { name, .. } => Some(Who::Fonso(Fonso::from(name))),
                _ => None,
            },
            Facts::Permissions(all) => {
                // Only if all of them are for the same one. Otherwise each line says it for itself.
                let mut rows = all.iter().flat_map(|permission| &permission.rows);
                let Holder::Fonso { name, .. } = &rows.next()?.holder else {
                    return None;
                };
                let is_it = |holder: &Holder| matches!(holder, Holder::Fonso { name: other, .. } if other.id == name.id);
                rows.all(|row| is_it(&row.holder))
                    .then(|| Who::Fonso(Fonso::from(name)))
            }
            Facts::Settings(_)
            | Facts::Install(_)
            | Facts::VaultAccess(_)
            | Facts::RecoveryTransfer(_) => None,
        }
    }
}

/// Codes after which the card is read again, because they say something about the request and not about this device or the
/// vault. After every other one there's only the no.
fn is_about_the_card(code: &VaultCode) -> bool {
    matches!(
        code,
        VaultCode::ApprovalInvalid
            | VaultCode::AlreadyDecided
            | VaultCode::Expired
            | VaultCode::StatementChanged
    )
}
