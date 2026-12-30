use std::collections::HashSet;

use serde_json::{Value, json};

use crate::wire::{self, Approval, ServerClock};
use crate::{
    Action, ActionKey, Blocked, Call, Clock, Control, DeviceClass, Effect, Identity, Method,
    MutationReply, NotSent, Offer, Outcome, Page, PageId, PageStatus, PairedPeer, PairingId, Peer,
    PublicKey, Refusal, Session, SessionId, SignReply, Ticket, View,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Binding {
    computer: Peer,
    own: PairingId,
    action: Action,
    key: Option<PublicKey>,
}

struct Intent {
    ticket: Ticket,
    binding: Binding,
    name: Option<String>,
    stage: Stage,
}

enum Stage {
    Confirm,
    Sign(Approval),
    Queued {
        call: Call,
        approval: Option<Approval>,
    },
    Issued {
        context_lost: bool,
    },
}

#[derive(PartialEq, Eq, Hash)]
enum Change {
    Rename(String),
    Unpair {
        fingerprint: String,
        own: PairingId,
        target: PairingId,
    },
    Introduce(String, String),
}

impl Intent {
    fn outcome(&self, outcome: Outcome) -> Effect {
        Effect::Outcome {
            ticket: self.ticket,
            computer: self.binding.computer.clone(),
            action: self.binding.action.clone(),
            name: self.name.clone(),
            outcome,
        }
    }

    fn change(&self) -> Change {
        change(
            &self.binding.action,
            &self.binding.own,
            self.name.as_deref(),
        )
        .expect("an intent always has its required input")
    }
}

fn change(action: &Action, own: &PairingId, name: Option<&str>) -> Option<Change> {
    let fingerprint = |peer: &PairedPeer| peer.peer.fingerprint.as_str().to_owned();
    Some(match action {
        Action::Rename => Change::Rename(name?.to_owned()),
        Action::Unpair { target, .. } => Change::Unpair {
            fingerprint: fingerprint(target),
            own: own.clone(),
            target: target.pairing_id.clone(),
        },
        // The wire request has no generation IDs and either order names the same pair.
        Action::Introduce { left, right } => {
            let (mut left, mut right) = (fingerprint(left), fingerprint(right));
            if left > right {
                std::mem::swap(&mut left, &mut right);
            }
            Change::Introduce(left, right)
        }
    })
}

/// A computer page. Keep it across visits in the same pairing and session:
/// closing the page cannot settle an issued change.
pub struct Machine {
    id: PageId,
    identity: Identity,
    sequence: u64,
    closed: bool,
    session: Option<Session>,
    used_sessions: HashSet<SessionId>,
    poisoned: bool,
    own: Option<PairingId>,
    page: Option<Page>,
    clock: Option<ServerClock>,
    read: Option<Ticket>,
    watch: Option<Ticket>,
    visible: Vec<(Binding, ActionKey)>,
    intent: Option<Intent>,
    unsigned_refused: HashSet<Change>,
    unsettled: HashSet<Change>,
}

impl Machine {
    /// Open with an externally unique page ID and the configured pair.
    pub fn new(id: PageId, identity: Identity) -> Self {
        Self {
            id,
            identity,
            sequence: 0,
            closed: false,
            session: None,
            used_sessions: HashSet::new(),
            poisoned: false,
            own: None,
            page: None,
            clock: None,
            read: None,
            watch: None,
            visible: Vec::new(),
            intent: None,
            unsigned_refused: HashSet::new(),
            unsettled: HashSet::new(),
        }
    }

    /// Update authenticated session facts. Call on disconnect, reconnect, a
    /// proof/offer/key change, and before returning SDK results. Reusing an ID
    /// after disconnect fails closed. Discovery of new offers does not itself act.
    pub fn set_session(&mut self, session: Option<Session>) -> Vec<Effect> {
        if self.closed || self.session == session {
            return Vec::new();
        }
        let old_gate = self.read_gate();
        let new_id = session.as_ref().map(|session| session.id);
        let changed = self.session.as_ref().map(|s| s.id) != new_id;
        if changed {
            self.poisoned = new_id.is_some_and(|id| !self.used_sessions.insert(id));
            self.own = None;
            self.unsigned_refused.clear();
            self.unsettled.clear();
            self.lose_issued_context();
        } else if self.session.as_ref().map(|s| &s.authenticated)
            != session.as_ref().map(|s| &s.authenticated)
        {
            self.poisoned = true;
        }
        self.session = session;
        let gate = self.read_gate();
        let mut effects = Vec::new();
        if changed || gate.is_err() {
            self.clear_reading();
            self.stop_watch(&mut effects);
            self.lose_issued_context();
        }
        if gate.is_ok() && (changed || old_gate.is_err()) {
            effects.extend(self.refresh());
        }
        self.update_watch(&mut effects);
        self.recheck(&mut effects);
        effects
    }

    fn update_watch(&mut self, effects: &mut Vec<Effect>) {
        if self.read_gate().is_ok() && self.session.as_ref().is_some_and(|s| s.operations.watch) {
            if self.watch.is_none()
                && let Some(ticket) = self.ticket()
            {
                self.watch = Some(ticket);
                effects.push(Effect::Watch(Call {
                    ticket,
                    method: Method::Watch,
                    params: json!({}),
                }));
            }
        } else {
            self.stop_watch(effects);
        }
    }

    /// The original generation read for this authenticated session. It is not
    /// inferred from an offline page and never changes within a session.
    pub fn own_pairing_id(&self) -> Option<&PairingId> {
        self.read_gate().ok()?;
        self.own.as_ref()
    }

    /// View the last validated facts and current action keys or disabled reasons.
    pub fn view(&self) -> View<'_> {
        let gate = self.read_gate();
        let status = match gate {
            Ok(()) if self.clock.is_some() => PageStatus::Current,
            Ok(()) => PageStatus::Waiting(Blocked::NoReading),
            Err(Blocked::MissingOperation) => PageStatus::Unsupported,
            Err(reason) => PageStatus::Waiting(reason),
        };
        let controls = if status == PageStatus::Unsupported {
            Vec::new()
        } else {
            self.candidates()
                .into_iter()
                .map(|(binding, offered)| {
                    let key = self.allowed(&binding, offered).and_then(|()| {
                        if self.intent.is_some() {
                            return Err(Blocked::Busy);
                        }
                        self.visible
                            .iter()
                            .find(|(visible, _)| visible == &binding)
                            .map(|&(_, key)| key)
                            .ok_or(Blocked::NoReading)
                    });
                    Control {
                        action: binding.action,
                        key,
                    }
                })
                .collect()
        };
        View {
            reading: self.read.is_some(),
            status,
            page: self.page.as_ref(),
            controls,
        }
    }

    /// Request a new read (not a mutation retry). Only the newest outstanding
    /// read survives, and a current watch notice can supersede it.
    pub fn refresh(&mut self) -> Vec<Effect> {
        if self.read_gate().is_err() {
            return Vec::new();
        }
        let Some(ticket) = self.ticket() else {
            return Vec::new();
        };
        self.read = Some(ticket);
        vec![Effect::Read(Call {
            ticket,
            method: Method::Read,
            params: json!({}),
        })]
    }

    /// Deliver the authenticated JSON reply and the steady sample at receipt.
    /// Pass the raw body so duplicate JSON identity members cannot be collapsed.
    pub fn page_reply(&mut self, ticket: &Ticket, body: &str, clock: Clock) -> Vec<Effect> {
        if self.read != Some(*ticket) {
            return Vec::new();
        }
        self.read = None;
        self.accept_page(body, clock)
    }

    /// Deliver an authenticated watch notice in SDK stream order.
    pub fn watch_notice(&mut self, ticket: &Ticket, body: &str, clock: Clock) -> Vec<Effect> {
        if self.watch != Some(*ticket) {
            return Vec::new();
        }
        self.read = None;
        self.accept_page(body, clock)
    }

    /// A read ended without a page. An already current watch reading still stands.
    pub fn read_ended(&mut self, ticket: &Ticket) {
        if self.read == Some(*ticket) {
            self.read = None;
        }
    }

    /// The watch ended. Drop its authority and request a new current reading;
    /// do not reopen the watch or replay an action here.
    pub fn watch_ended(&mut self, ticket: &Ticket) -> Vec<Effect> {
        if self.watch != Some(*ticket) {
            return Vec::new();
        }
        self.watch = None;
        self.clear_reading();
        let mut effects = Vec::new();
        self.recheck(&mut effects);
        effects.extend(self.refresh());
        effects
    }

    fn accept_page(&mut self, body: &str, clock: Clock) -> Vec<Effect> {
        if self.read_gate().is_err() {
            return Vec::new();
        }
        let mut effects = Vec::new();
        if let Some(page) = Page::read(body, &self.identity) {
            if self
                .own
                .as_ref()
                .is_some_and(|own| own != &page.own_pairing_id)
            {
                self.poisoned = true;
                self.clear_reading();
                self.stop_watch(&mut effects);
                self.lose_issued_context();
            } else {
                self.own.get_or_insert_with(|| page.own_pairing_id.clone());
                self.check_issued_pairing(&page);
                self.clock = Some(ServerClock::new(page.served_at_ms, clock));
                self.page = Some(page);
            }
        } else {
            self.clear_reading();
            self.lose_issued_context();
        }
        self.recheck(&mut effects);
        let stale_approval = self.intent.as_ref().is_some_and(|intent| {
            let approval = match &intent.stage {
                Stage::Sign(approval) => Some(approval),
                Stage::Queued { approval, .. } => approval.as_ref(),
                _ => None,
            };
            approval
                .is_some_and(|approval| !self.clock.is_some_and(|now| approval.current(now, clock)))
        });
        if stale_approval {
            self.cancel(NotSent::Clock, &mut effects);
        }
        effects
    }
}

impl Machine {
    /// Press the key of a currently visible action. Only rename takes input;
    /// a rename press is the user's Save, not the start of editing.
    pub fn press(&mut self, key: &ActionKey, name: Option<&str>) -> Vec<Effect> {
        if self.intent.is_some() {
            return Vec::new();
        }
        let Some(binding) = self
            .visible
            .iter()
            .find(|(_, visible)| visible == key)
            .map(|(binding, _)| binding.clone())
        else {
            return Vec::new();
        };
        let Some(ticket) = self.ticket() else {
            return Vec::new();
        };
        let mut intent = Intent {
            ticket,
            binding,
            name: None,
            stage: Stage::Confirm,
        };
        let mut effects = Vec::new();
        match intent.binding.action {
            Action::Rename => {
                let Some(name) = name.and_then(wire::name) else {
                    return vec![intent.outcome(Outcome::NotSent(NotSent::InvalidName))];
                };
                intent.name = Some(name);
                if self.unsettled.contains(&intent.change()) {
                    return vec![intent.outcome(Outcome::NotSent(NotSent::Unsettled))];
                }
                Self::queue(&mut intent, None, &mut effects);
            }
            Action::Unpair { .. } if name.is_none() => effects.push(Effect::Confirm {
                ticket,
                computer: intent.binding.computer.clone(),
                action: intent.binding.action.clone(),
            }),
            Action::Introduce { .. } if name.is_none() => {
                Self::queue(&mut intent, None, &mut effects)
            }
            _ => return effects,
        }
        self.intent = Some(intent);
        effects
    }

    /// Answer the exact unpairing confirmation. A changed offer needs a fresh
    /// press and confirmation; an old answer can never approve the new offer.
    pub fn confirm(&mut self, ticket: &Ticket, yes: bool, clock: Clock) -> Vec<Effect> {
        let Some(mut intent) = self.take(ticket, |stage| matches!(stage, Stage::Confirm)) else {
            return Vec::new();
        };
        if !yes {
            return vec![intent.outcome(Outcome::Cancelled)];
        }
        if !self.current(&intent) {
            return vec![intent.outcome(Outcome::NotSent(NotSent::Superseded))];
        }
        let mut effects = Vec::new();
        if let Some(key) = &intent.binding.key {
            let approval = self.clock.and_then(|origin| {
                Approval::start(
                    &intent.binding.computer,
                    self.identity.phone.as_str(),
                    &intent.binding.own,
                    &intent.binding.action,
                    origin,
                    clock,
                )
            });
            let Some(approval) = approval else {
                return vec![intent.outcome(Outcome::NotSent(NotSent::Clock))];
            };
            effects.push(Effect::Sign {
                ticket: *ticket,
                key: key.clone(),
                statement: approval.statement.clone(),
            });
            intent.stage = Stage::Sign(approval);
        } else {
            Self::queue(&mut intent, None, &mut effects);
        }
        self.intent = Some(intent);
        effects
    }

    /// Check that a deferred SDK sign prompt is still for the current action.
    /// The caller executes each emitted sign request at most once.
    pub fn may_sign(&self, ticket: &Ticket, clock: Clock) -> bool {
        self.intent.as_ref().is_some_and(|intent| {
            intent.ticket == *ticket
                && self.current(intent)
                && matches!(&intent.stage, Stage::Sign(approval) if self.fresh(approval, clock))
        })
    }

    /// Deliver the SDK's interactive signature, or its terminal cancellation.
    pub fn signed(&mut self, ticket: &Ticket, reply: SignReply, clock: Clock) -> Vec<Effect> {
        let Some(mut intent) = self.take(ticket, |stage| matches!(stage, Stage::Sign(_))) else {
            return Vec::new();
        };
        let der = match reply {
            SignReply::Cancelled => return vec![intent.outcome(Outcome::Cancelled)],
            SignReply::Failed => {
                return vec![intent.outcome(Outcome::NotSent(NotSent::SigningFailed))];
            }
            SignReply::Signature(bytes) => bytes,
        };
        if !self.current(&intent) {
            return vec![intent.outcome(Outcome::NotSent(NotSent::Superseded))];
        }
        let Stage::Sign(approval) = &intent.stage else {
            unreachable!()
        };
        if !self.fresh(approval, clock) {
            return vec![intent.outcome(Outcome::NotSent(NotSent::Clock))];
        }
        if !intent
            .binding
            .key
            .as_ref()
            .is_some_and(|key| key.has_signed(&approval.statement, &der))
        {
            return vec![intent.outcome(Outcome::NotSent(NotSent::Signature))];
        }
        let mut approval = approval.clone();
        let params = approval.signed(clock, &der);
        let mut effects = Vec::new();
        Self::queue(&mut intent, Some((approval, params)), &mut effects);
        self.intent = Some(intent);
        effects
    }

    /// Revalidate the queued action, session and signature time immediately
    /// before issue. This check alone does not consume the ticket.
    pub fn may_dispatch(&self, ticket: &Ticket, clock: Clock) -> bool {
        self.intent.as_ref().is_some_and(|intent| {
            intent.ticket == *ticket && self.current(intent) && matches!(&intent.stage,
                Stage::Queued { approval, .. } if approval.as_ref().is_none_or(|approval| self.fresh(approval, clock)))
        })
    }

    /// Revalidate and consume permission to issue. Only send the returned call,
    /// immediately and once, on its named session. If the SDK cannot issue it,
    /// deliver its actual terminal result with `mutation_reply`.
    pub fn dispatch(&mut self, ticket: &Ticket, clock: Clock) -> Result<Call, Vec<Effect>> {
        let Some(mut intent) = self.take(ticket, |stage| matches!(stage, Stage::Queued { .. }))
        else {
            return Err(Vec::new());
        };
        if !self.current(&intent) {
            return Err(vec![intent.outcome(Outcome::NotSent(NotSent::Superseded))]);
        }
        let Stage::Queued { call, approval } = &intent.stage else {
            unreachable!()
        };
        if approval
            .as_ref()
            .is_some_and(|approval| !self.fresh(approval, clock))
        {
            return Err(vec![intent.outcome(Outcome::NotSent(NotSent::Clock))]);
        }
        let call = call.clone();
        intent.stage = Stage::Issued {
            context_lost: false,
        };
        self.intent = Some(intent);
        Ok(call)
    }

    /// End a queued mutation that never reached dispatch, for instance if saving it failed.
    /// An issued call needs the transport's result instead.
    pub fn mutation_not_sent(&mut self, ticket: &Ticket) -> Vec<Effect> {
        self.take(ticket, |stage| matches!(stage, Stage::Queued { .. }))
            .map(|intent| intent.outcome(Outcome::NotSent(NotSent::Transport)))
            .into_iter()
            .collect()
    }

    /// Deliver the SDK's terminal result, even if the page has disconnected or
    /// closed. No result or read-back can issue another mutation.
    pub fn mutation_reply(&mut self, ticket: &Ticket, reply: MutationReply<'_>) -> Vec<Effect> {
        let Some(intent) = self.take(ticket, |stage| matches!(stage, Stage::Issued { .. })) else {
            return Vec::new();
        };
        let same_session = self
            .session
            .as_ref()
            .is_some_and(|s| s.id == ticket.session);
        let outcome = if matches!(intent.stage, Stage::Issued { context_lost: true }) {
            Outcome::Unknown
        } else {
            wire::result(reply)
        };
        let mut effects = vec![intent.outcome(outcome)];
        if same_session {
            let unsigned_refusal = outcome == Outcome::Refused(Refusal::ApprovalRequired)
                && matches!(intent.binding.action, Action::Unpair { check: false, .. });
            if unsigned_refusal {
                self.unsigned_refused.insert(intent.change());
            }
            if outcome == Outcome::Unknown {
                self.unsettled.insert(intent.change());
            }
            if unsigned_refusal
                || matches!(
                    outcome,
                    Outcome::Confirmed
                        | Outcome::Unknown
                        | Outcome::Refused(Refusal::PairingChanged)
                )
            {
                self.clear_reading();
                effects.extend(self.refresh());
            }
            self.recheck(&mut effects);
        }
        effects
    }

    /// Cancel this local intent. An SDK-issued mutation cannot be cancelled by
    /// the page; its terminal result must still arrive.
    pub fn cancel_action(&mut self, ticket: &Ticket) -> Vec<Effect> {
        let Some(intent) = self.take(ticket, |stage| !matches!(stage, Stage::Issued { .. })) else {
            return Vec::new();
        };
        Self::dismiss(&intent)
            .into_iter()
            .chain([intent.outcome(Outcome::Cancelled)])
            .collect()
    }

    /// Close the page, stop the watch, and invalidate unissued work.
    /// An issued mutation still holds its own ticket until the SDK reports back.
    pub fn close(&mut self) -> Vec<Effect> {
        self.closed = true;
        self.clear_reading();
        self.page = None;
        self.lose_issued_context();
        let mut effects = Vec::new();
        self.stop_watch(&mut effects);
        self.recheck(&mut effects);
        effects
    }

    /// Return to the same local pairing and authenticated session with a fresh page ID.
    /// Read again rather than restoring controls or replaying a change. The caller must
    /// check the session and its current offers before issuing the returned requests.
    pub fn reopen(&mut self, id: PageId) -> Vec<Effect> {
        if !self.closed || id == self.id {
            return Vec::new();
        }
        self.id = id;
        self.closed = false;
        let mut effects = self.refresh();
        self.update_watch(&mut effects);
        effects
    }

    fn queue(intent: &mut Intent, approval: Option<(Approval, Value)>, effects: &mut Vec<Effect>) {
        let (method, mut params) = match &intent.binding.action {
            Action::Rename => (Method::Rename, json!({"name": intent.name})),
            Action::Unpair { target, .. } => (
                Method::Unpair,
                json!({
                    "fingerprint": target.peer.fingerprint.as_str(), "pairing_id": target.pairing_id.as_str(),
                }),
            ),
            Action::Introduce { left, right } => (
                Method::Introduce,
                json!({
                    "left": left.peer.fingerprint.as_str(), "right": right.peer.fingerprint.as_str(),
                }),
            ),
        };
        let approval = approval.map(|(approval, signed)| {
            params["approval"] = signed;
            approval
        });
        let call = Call {
            ticket: intent.ticket,
            method,
            params,
        };
        effects.push(Effect::Mutation(call.clone()));
        intent.stage = Stage::Queued { call, approval };
    }
}

impl Machine {
    fn read_gate(&self) -> Result<(), Blocked> {
        let session = self
            .session
            .as_ref()
            .filter(|_| !self.closed)
            .ok_or(Blocked::Offline)?;
        if self.poisoned || session.authenticated != self.identity {
            return Err(Blocked::Identity);
        }
        if !session.production_phone {
            return Err(Blocked::NoPhoneProof);
        }
        if !session.operations.read {
            return Err(Blocked::MissingOperation);
        }
        Ok(())
    }

    fn candidates(&self) -> Vec<(Binding, Offer)> {
        let Some(page) = &self.page else {
            return Vec::new();
        };
        let key = self
            .session
            .as_ref()
            .and_then(|session| session.approval_key.as_ref());
        let bind = |action, offer, key: Option<&PublicKey>| {
            (
                Binding {
                    computer: page.computer.clone(),
                    own: page.own_pairing_id.clone(),
                    action,
                    key: key.cloned(),
                },
                offer,
            )
        };
        std::iter::once(bind(Action::Rename, page.rename, None))
            .chain(
                page.devices
                    .iter()
                    .filter(|row| !row.this_phone)
                    .map(|row| {
                        let check = row.unpair == Offer::Check;
                        bind(
                            Action::Unpair {
                                target: row.paired.clone(),
                                check,
                            },
                            row.unpair,
                            key.filter(|_| check),
                        )
                    }),
            )
            .chain(page.missing_links.iter().map(|link| {
                bind(
                    Action::Introduce {
                        left: link.left.clone(),
                        right: link.right.clone(),
                    },
                    link.introduce,
                    None,
                )
            }))
            .collect()
    }

    fn allowed(&self, binding: &Binding, offer: Offer) -> Result<(), Blocked> {
        self.read_gate()?;
        if self.clock.is_none() {
            return Err(Blocked::NoReading);
        }
        let operations = self.session.as_ref().ok_or(Blocked::Offline)?.operations;
        let (exposed, positive) = match &binding.action {
            Action::Rename => (operations.rename, offer == Offer::Yes),
            Action::Unpair { target, .. } => (
                operations.unpair,
                target.class != DeviceClass::Unknown && matches!(offer, Offer::Yes | Offer::Check),
            ),
            Action::Introduce { .. } => (operations.introduce, offer == Offer::Yes),
        };
        if !exposed {
            return Err(Blocked::MissingOperation);
        }
        if !positive {
            return Err(Blocked::Offer(offer));
        }
        if offer == Offer::Check && binding.key.is_none() {
            return Err(Blocked::NoApprovalKey);
        }
        if let Some(change) = change(&binding.action, &binding.own, None) {
            if self.unsettled.contains(&change) {
                return Err(Blocked::Unsettled);
            }
            if offer == Offer::Yes && self.unsigned_refused.contains(&change) {
                return Err(Blocked::RefreshNeedsCheck);
            }
        }
        Ok(())
    }

    fn recheck(&mut self, effects: &mut Vec<Effect>) {
        let mut old = std::mem::take(&mut self.visible);
        for (binding, offered) in self.candidates() {
            if self.allowed(&binding, offered).is_ok() {
                if let Some(index) = old.iter().position(|(existing, _)| existing == &binding) {
                    self.visible.push(old.swap_remove(index));
                } else if let Some(ticket) = self.ticket() {
                    self.visible.push((binding, ActionKey(ticket)));
                }
            }
        }
        if self.intent.as_ref().is_some_and(|intent| {
            !matches!(intent.stage, Stage::Issued { .. }) && !self.current(intent)
        }) {
            self.cancel(NotSent::Superseded, effects);
        }
    }

    fn current(&self, intent: &Intent) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.id == intent.ticket.session)
            && self
                .visible
                .iter()
                .any(|(binding, _)| binding == &intent.binding)
    }

    fn fresh(&self, approval: &Approval, clock: Clock) -> bool {
        self.clock.is_some_and(|now| approval.current(now, clock))
    }

    fn ticket(&mut self) -> Option<Ticket> {
        let session = self.session.as_ref()?.id;
        self.sequence = self.sequence.checked_add(1)?;
        Some(Ticket {
            page: self.id,
            session,
            sequence: self.sequence,
        })
    }

    fn take(&mut self, ticket: &Ticket, stage: impl FnOnce(&Stage) -> bool) -> Option<Intent> {
        if self
            .intent
            .as_ref()
            .is_some_and(|intent| intent.ticket == *ticket && stage(&intent.stage))
        {
            self.intent.take()
        } else {
            None
        }
    }

    fn dismiss(intent: &Intent) -> Option<Effect> {
        match intent.stage {
            Stage::Confirm => Some(Effect::CancelConfirm(intent.ticket)),
            Stage::Sign(_) => Some(Effect::CancelSign(intent.ticket)),
            _ => None,
        }
    }

    fn cancel(&mut self, why: NotSent, effects: &mut Vec<Effect>) {
        if let Some(intent) = self.intent.take() {
            effects.extend(Self::dismiss(&intent));
            effects.push(intent.outcome(Outcome::NotSent(why)));
        }
    }

    fn clear_reading(&mut self) {
        self.read = None;
        self.clock = None;
        self.visible.clear();
    }

    fn stop_watch(&mut self, effects: &mut Vec<Effect>) {
        if let Some(ticket) = self.watch.take() {
            effects.push(Effect::StopWatch(ticket));
        }
    }

    fn lose_issued_context(&mut self) {
        if let Some(Intent {
            stage: Stage::Issued { context_lost },
            ..
        }) = &mut self.intent
        {
            *context_lost = true;
        }
    }

    fn check_issued_pairing(&mut self, page: &Page) {
        let replaced = |peer: &PairedPeer| {
            page.devices.iter().any(|row| {
                row.paired.peer.fingerprint == peer.peer.fingerprint
                    && row.paired.pairing_id != peer.pairing_id
            })
        };
        let changed = self
            .intent
            .as_ref()
            .is_some_and(|intent| match &intent.binding.action {
                Action::Unpair { target, .. } => replaced(target),
                Action::Introduce { left, right } => replaced(left) || replaced(right),
                Action::Rename => false,
            });
        if changed {
            self.lose_issued_context();
        }
    }
}
