use std::fmt;

use serde_json::Value;

use crate::{
    Action, Answer, Attempt, Blocked, Event, IdInput, Kind, Looked, Material, NoChanges, Part,
    ReadId, Reading, Seal,
    draft::Draft,
    row::{self, Basis, Row, Website},
    wire,
};

/// One open page for a key at a paired vault. Its debug text contains no names or addresses.
pub struct KeyEdit {
    pub(crate) name: String,
    pub(crate) computer: Option<String>,
    member: String,
    connected: bool,
    changes: Result<(), NoChanges>,
    pub(crate) row: Option<Row>,
    /// The kind of the newest row, kept for the words after the row is gone.
    pub(crate) last_kind: Option<Kind>,
    pub(crate) draft: Draft,
    pub(crate) draft_began: Vec<Website>,
    pub(crate) key_began: Vec<Website>,
    pub(crate) ports: bool,
    pub(crate) replace_open: bool,
    looked: Looked,
    looked_for: Option<Kind>,
    pub(crate) notes: [Note; 2],
    retries: [Option<Pending>; 2],
    sent: Option<(Attempt, Pending)>,
    checking: Option<Checking>,
    queued: Option<Incoming>,
    read_number: u64,
    last_read: u64,
    fresh_after: Option<u64>,
    attempt: u64,
    last_id: Option<u128>,
    pub(crate) closed: bool,
    pub(crate) missing: bool,
}

impl fmt::Debug for KeyEdit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeyEdit")
            .field("kind", &self.row.as_ref().map(|row| row.kind))
            .field("closed", &self.closed)
            .field("under_way", &self.under_way())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Note {
    None,
    Done,
    Changed,
    Missing,
    Declined,
    NotAnswered,
    Refused(Refusal),
    NotReached,
    Unclear(Option<Refusal>),
    LeftUnclear,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    Other,
    QuestionTooLong,
    LastWebsite,
    TooMany,
    DifferentVersions,
    Waiting,
    Known(&'static str),
    MultiHostOff,
    BasicSignInOff,
    PortsOff,
    HomeElsewhere,
    HomeIncomplete,
    UpdatePhone,
    NotPaired,
    PairingUnavailable,
    NotAttested,
    SyncOff,
}

struct Pending {
    id: String,
    basis: Basis,
    request: Request,
    items: Option<Vec<row::Item>>,
    // A read that was already started when the answer went missing cannot settle the save.
    lost_after: Option<u64>,
}

enum Request {
    Websites {
        body: Value,
        wanted: Vec<Website>,
    },
    Key {
        fields: Value,
        replaces: Value,
        aad: Vec<u8>,
        material: Material,
    },
}

impl Pending {
    fn part(&self) -> Part {
        match self.request {
            Request::Websites { .. } => Part::Websites,
            Request::Key { .. } => Part::Key,
        }
    }

    fn action(&self, attempt: Attempt, seal: Seal) -> Action {
        match &self.request {
            Request::Websites { body, .. } => Action::Websites {
                attempt,
                id: self.id.clone(),
                method: "manage.secret_edit",
                body: body.clone(),
            },
            Request::Key {
                fields,
                replaces,
                aad,
                material,
            } => Action::Key {
                attempt,
                id: self.id.clone(),
                method: "secret.deposit",
                fields: fields.clone(),
                replaces: replaces.clone(),
                aad: aad.clone(),
                material: *material,
                seal,
            },
        }
    }
}

struct Checking {
    after: u64,
    part: Part,
    basis: Basis,
    changed: bool,
}

struct Incoming {
    id: ReadId,
    row: Option<Row>,
    absent: bool,
    unavailable: bool,
    ports: bool,
}

fn slot(part: Part) -> usize {
    match part {
        Part::Websites => 0,
        Part::Key => 1,
    }
}

impl KeyEdit {
    /// Opens a page for one named key and the member id of the vault that serves it.
    /// `computer` is a display name from the app's pairing information, if known.
    pub fn new(name: String, member_id: String, computer: Option<String>) -> Self {
        Self {
            name,
            member: member_id,
            computer,
            connected: false,
            changes: Err(NoChanges::Unsupported),
            row: None,
            last_kind: None,
            draft: Draft::default(),
            draft_began: Vec::new(),
            key_began: Vec::new(),
            ports: false,
            replace_open: false,
            looked: Looked::Empty,
            looked_for: None,
            notes: [Note::None; 2],
            retries: [None, None],
            sent: None,
            checking: None,
            queued: None,
            read_number: 0,
            last_read: 0,
            fresh_after: None,
            attempt: 0,
            last_id: None,
            closed: false,
            missing: false,
        }
    }

    /// Call when starting a list read, before sending it. IDs belong to this page alone.
    /// The app can also use this before giving the page its first, already known row.
    pub fn begin_read(&mut self) -> ReadId {
        self.read_number = self.read_number.saturating_add(1);
        ReadId(self.read_number)
    }

    /// Check just before sending an action, including after preparing a seal. A closed page or
    /// changed route must not dispatch its old action. If it is still the current attempt,
    /// report the unsent end so the page can stop waiting.
    pub fn may_dispatch(&self, attempt: Attempt) -> bool {
        !self.closed
            && self.connected
            && self.changes.is_ok()
            && self.sent.as_ref().is_some_and(|(out, _)| *out == attempt)
    }

    /// Applies an event and returns the app's actions, to be done in order.
    pub fn apply(&mut self, event: Event<'_>) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.closed {
            return actions;
        }
        match event {
            Event::Access { connected, changes } => {
                self.connected = connected;
                self.changes = changes;
            }
            Event::Read {
                id,
                reading,
                rule_ports,
            } => self.read(id, reading, rule_ports, &mut actions),
            Event::Close | Event::PairingEnded => self.close(&mut actions),
            Event::Ended(attempt, answer) => self.ended(attempt, answer, &mut actions),
            Event::Press(part, input) => self.press(part, input, &mut actions),
            other if self.under_way().is_none() => self.input(other, &mut actions),
            _ => {}
        }
        actions
    }

    fn input(&mut self, event: Event<'_>, actions: &mut Vec<Action>) {
        match event {
            Event::CancelWebsites => {
                self.reset_websites();
                self.retries[0] = None;
                if !matches!(self.notes[0], Note::Unclear(_)) {
                    self.notes[0] = Note::None;
                }
                return;
            }
            Event::CloseReplace if self.replace_open => {
                self.forget_key(actions);
                if !matches!(self.notes[1], Note::Unclear(_)) {
                    self.notes[1] = Note::None;
                }
                return;
            }
            _ => {}
        }
        let Some(row) = &self.row else { return };
        let changed = match event {
            Event::WebsiteChanged(field, text) => self.draft.change(field, text),
            Event::WebsiteLeft(field) => {
                self.draft
                    .leave(field, row.kind, self.ports, &row.basis.websites);
                false
            }
            Event::AddWebsite => self.draft.add(row::max_websites(row.kind)),
            Event::RemoveWebsite(field) => self.draft.remove(field),
            Event::OpenReplace if !self.replace_open && self.base_block().is_none() => {
                self.replace_open = true;
                self.looked_for = Some(row.kind);
                self.key_began.clone_from(&row.basis.websites);
                if !matches!(self.notes[1], Note::Unclear(_)) {
                    self.notes[1] = Note::None;
                }
                false
            }
            Event::KeyChanged(looked) if self.replace_open => {
                self.looked = looked;
                self.looked_for = Some(row.kind);
                self.invalidate(Part::Key, actions);
                false
            }
            _ => false,
        };
        if changed {
            self.invalidate(Part::Websites, actions);
        }
    }

    fn invalidate(&mut self, part: Part, actions: &mut Vec<Action>) {
        let i = slot(part);
        if self.retries[i].take().is_some() && part == Part::Key {
            actions.push(Action::ForgetSealed);
        }
        if !matches!(self.notes[i], Note::Unclear(_) | Note::Changed) {
            self.notes[i] = Note::None;
        }
    }

    pub(crate) fn under_way(&self) -> Option<Part> {
        self.sent
            .as_ref()
            .map(|(_, p)| p.part())
            .or_else(|| self.checking.as_ref().map(|p| p.part))
    }

    pub(crate) fn base_block(&self) -> Option<Blocked> {
        if self.closed {
            return Some(Blocked::Ended);
        }
        if self.missing {
            return Some(Blocked::Gone);
        }
        let Some(row) = &self.row else {
            return Some(Blocked::NotEditable);
        };
        if self
            .member
            .strip_prefix("fed-computer:")
            .is_none_or(|id| !row::is_hex_id(id))
        {
            return Some(Blocked::NotEditable);
        }
        if !self.connected {
            return Some(Blocked::NoConnection);
        }
        if let Err(why) = self.changes {
            return Some(Blocked::NoChangesHere(why));
        }
        if row.awaits.is_some() {
            return Some(Blocked::WaitsForAnotherComputer);
        }
        if row.conflict {
            return Some(Blocked::DifferentVersions);
        }
        if self.fresh_after.is_some() {
            return Some(Blocked::Reading);
        }
        None
    }

    pub(crate) fn blocked(&self, part: Part, wanted: Option<&[Website]>) -> Option<Blocked> {
        if let Some(active) = self.under_way() {
            return Some(if active == part {
                Blocked::UnderWay
            } else {
                Blocked::TheOtherIsUnderWay
            });
        }
        if let Some(reason) = self.base_block() {
            return Some(reason);
        }
        let row = self.row.as_ref()?;
        match part {
            Part::Websites if self.replace_open => Some(Blocked::NotOpen),
            Part::Key if !self.replace_open => Some(Blocked::NotOpen),
            _ if self.retries[slot(part)].is_some() => None,
            Part::Websites => match wanted {
                None => Some(Blocked::SomethingWrong),
                Some(sites) if row::same_websites(sites, &row.basis.websites) => {
                    Some(Blocked::NothingChanged)
                }
                _ => None,
            },
            Part::Key => match self.key_judgment() {
                Looked::Empty => Some(Blocked::NothingChanged),
                Looked::Fine => None,
                _ => Some(Blocked::SomethingWrong),
            },
        }
    }

    pub(crate) fn key_judgment(&self) -> Looked {
        let Some(row) = &self.row else {
            return Looked::Empty;
        };
        if self.looked_for != Some(row.kind) {
            return Looked::Empty;
        }
        if self.looked == Looked::NeverInAHeader {
            if row.location.as_deref().is_some_and(|location| {
                location == "authorization_bearer" || location.starts_with("header:")
            }) {
                Looked::CantBeSent
            } else {
                Looked::Fine
            }
        } else {
            self.looked
        }
    }

    fn press(&mut self, part: Part, input: IdInput, actions: &mut Vec<Action>) {
        let Some(row) = &self.row else { return };
        let wanted = (part == Part::Websites)
            .then(|| {
                self.draft
                    .check(row.kind, self.ports, &row.basis.websites)
                    .1
            })
            .flatten();
        if self.blocked(part, wanted.as_deref()).is_some() {
            return;
        }
        let Some(attempt) = self.attempt.checked_add(1) else {
            return;
        };
        let i = slot(part);
        let (pending, seal) = if let Some(pending) = self.retries[i].take() {
            (pending, Seal::TheSameBytes)
        } else {
            let Some((number, id)) = wire::id(input, self.last_id) else {
                if !matches!(self.notes[i], Note::Unclear(_)) {
                    self.notes[i] = Note::NotReached;
                }
                return;
            };
            let request = match part {
                Part::Websites => {
                    let Some(wanted) = wanted else { return };
                    let body = wire::scope_request(&id, &self.name, row, &wanted);
                    Request::Websites { body, wanted }
                }
                Part::Key => {
                    let (fields, replaces, aad, material) =
                        wire::deposit(&id, &self.member, &self.name, row);
                    Request::Key {
                        fields,
                        replaces,
                        aad,
                        material,
                    }
                }
            };
            self.last_id = Some(number);
            (
                Pending {
                    id,
                    basis: row.basis.clone(),
                    items: row.items.clone(),
                    request,
                    lost_after: None,
                },
                Seal::Anew,
            )
        };
        self.attempt = attempt;
        let attempt = Attempt(attempt);
        self.notes[i] = Note::None;
        actions.push(pending.action(attempt, seal));
        self.sent = Some((attempt, pending));
    }

    fn ended(&mut self, attempt: Attempt, answer: Answer<'_>, actions: &mut Vec<Action>) {
        if self.sent.as_ref().is_none_or(|(out, _)| *out != attempt) {
            return;
        }
        let Some((_, pending)) = self.sent.take() else {
            return;
        };
        let part = pending.part();
        let i = slot(part);
        match answer {
            Answer::NotSent => {
                self.notes[i] = if pending.lost_after.is_some() {
                    Note::Unclear(None)
                } else {
                    Note::NotReached
                };
                self.retries[i] = Some(pending);
            }
            Answer::NotPrepared => {
                if pending.lost_after.is_some() {
                    // This attempt made no deposit, but the original can still have arrived.
                    self.notes[i] = Note::Unclear(None);
                    self.retries[i] = Some(pending);
                } else {
                    self.notes[i] = Note::NotReached;
                    if part == Part::Key {
                        actions.push(Action::ForgetSealed);
                    }
                }
            }
            Answer::Answered(body)
                if matches!(body["status"].as_str(), Some("edited" | "already_edited"))
                    && row::hex_id(&body["incarnation"]).is_some()
                    && row::positive(&body["revision"]).is_some()
                    && body.get("error").is_none() =>
            {
                self.done(part, actions)
            }
            Answer::Answered(body) => {
                let error = body.get("error").unwrap_or(body);
                let code = error["code"].as_str().unwrap_or_default();
                match refusal_proof(code) {
                    Proof::TheEdit => self.refused(pending, error, actions),
                    Proof::ThisAttempt if pending.lost_after.is_none() => {
                        self.refused(pending, error, actions);
                    }
                    Proof::ThisAttempt => {
                        let detail = refusal(error);
                        self.unclear(pending, (detail != Refusal::Other).then_some(detail));
                        if code == "not_found" {
                            actions.push(Action::ReadAgain);
                        }
                    }
                    Proof::None => {
                        self.unclear(pending, None);
                        actions.push(Action::ReadAgain);
                    }
                }
            }
            Answer::Lost => {
                self.unclear(pending, None);
                actions.push(Action::ReadAgain);
            }
        }
        if let Some(read) = self.queued.take() {
            self.apply_read(read, actions);
        }
    }

    fn unclear(&mut self, mut pending: Pending, detail: Option<Refusal>) {
        let i = slot(pending.part());
        pending.lost_after.get_or_insert(self.read_number);
        self.notes[i] = Note::Unclear(detail);
        self.retries[i] = Some(pending);
    }

    fn refused(&mut self, pending: Pending, error: &Value, actions: &mut Vec<Action>) {
        let part = pending.part();
        let i = slot(part);
        if part == Part::Key {
            actions.push(Action::ForgetSealed);
        }
        let code = error["code"].as_str().unwrap_or_default();
        self.notes[i] = match code {
            "row_changed" | "not_found" => {
                let changed = code == "row_changed";
                if changed && let Some(row) = Row::read(&error["row"], &self.name) {
                    // This row was read as the request ended, after any reading already queued.
                    self.last_read = self.read_number;
                    self.queued = None;
                    self.take_row(row, actions);
                    Note::Changed
                } else {
                    self.checking = Some(Checking {
                        after: self.read_number,
                        part,
                        basis: pending.basis,
                        changed,
                    });
                    actions.push(Action::ReadAgain);
                    Note::None
                }
            }
            "approval_declined" => Note::Declined,
            "approval_unavailable" => Note::NotAnswered,
            "sync_replacement_pending" => {
                self.last_read = self.read_number;
                self.queued = None;
                if let Some(row) = self.row.as_mut() {
                    row.awaits = Some(row::computer_name(&error["computer"]));
                }
                Note::Refused(Refusal::Waiting)
            }
            "sync_conflict_unresolved" => {
                self.last_read = self.read_number;
                self.queued = None;
                if let Some(row) = self.row.as_mut() {
                    row.conflict = true;
                }
                actions.push(Action::ReadAgain);
                Note::Refused(Refusal::DifferentVersions)
            }
            _ => Note::Refused(refusal(error)),
        };
    }

    fn read(&mut self, id: ReadId, reading: Reading<'_>, ports: bool, actions: &mut Vec<Action>) {
        if id.0 <= self.last_read || id.0 > self.read_number {
            return;
        }
        self.last_read = id.0;
        let incoming = Incoming {
            id,
            row: match reading {
                Reading::Row(Some(raw)) => Row::read(raw, &self.name),
                _ => None,
            },
            absent: matches!(reading, Reading::Row(None)),
            unavailable: matches!(reading, Reading::Unavailable),
            ports,
        };
        if self.sent.is_some() {
            self.queued = Some(incoming);
        } else {
            self.apply_read(incoming, actions);
        }
    }

    fn apply_read(&mut self, read: Incoming, actions: &mut Vec<Action>) {
        if self.fresh_after.is_some_and(|after| read.id.0 <= after)
            || self
                .checking
                .as_ref()
                .is_some_and(|checking| read.id.0 <= checking.after)
        {
            return;
        }
        if read.unavailable {
            if let Some(checking) = self.checking.take() {
                self.notes[slot(checking.part)] = Note::Refused(Refusal::Other);
            }
            return;
        }
        self.fresh_after = None;
        self.ports = read.ports;
        if read.absent {
            if !self.missing {
                self.forget_key(actions);
                self.retries[0] = None;
                self.checking = None;
                self.missing = true;
                self.notes = [Note::Missing; 2];
                self.row = None;
                self.reset_websites();
            }
            return;
        }
        let Some(row) = read.row else {
            self.checking = None;
            self.row = None;
            return;
        };
        if self.missing {
            self.notes = [Note::None; 2];
        }
        self.missing = false;
        if let Some(checking) = self.checking.take() {
            self.notes[slot(checking.part)] =
                if checking.changed || checking.basis.differs(&row.basis) {
                    Note::Changed
                } else {
                    Note::Refused(Refusal::Other)
                };
        }
        let proved = self.retries[0].as_ref().is_some_and(|pending| {
            pending.lost_after.is_some_and(|after| read.id.0 > after)
                && row.basis.revision > pending.basis.revision
                && matches!(&pending.request, Request::Websites { wanted, .. } if row::same_websites(wanted, &row.basis.websites))
        });
        self.take_row(row, actions);
        if proved {
            self.retries[0] = None;
            self.notes[0] = Note::Done;
            self.reset_websites();
            if !self.replace_open {
                self.forget_key(actions);
            }
        }
    }

    fn take_row(&mut self, row: Row, actions: &mut Vec<Action>) {
        let changed = self.row.as_ref().is_some_and(|prior| {
            prior.basis.differs(&row.basis)
                || prior.kind != row.kind
                || prior.location != row.location
                || (prior.awaits.is_some() && row.awaits.is_none())
        });
        let key_typed = self.replace_open && self.looked != Looked::Empty;
        for (part, typed) in [(Part::Websites, self.draft.touched), (Part::Key, key_typed)] {
            let i = slot(part);
            if matches!(self.notes[i], Note::Unclear(_)) {
                continue;
            }
            if self.retries[i]
                .as_ref()
                .is_some_and(|p| p.lost_after.is_none() && (changed || p.items != row.items))
            {
                self.retries[i] = None;
                if part == Part::Key {
                    actions.push(Action::ForgetSealed);
                }
            }
            if changed && typed {
                self.notes[i] = Note::Changed;
            }
        }
        self.last_kind = Some(row.kind);
        self.row = Some(row);
        if !self.draft.touched {
            self.reset_websites();
        }
    }

    fn done(&mut self, part: Part, actions: &mut Vec<Action>) {
        self.queued = None;
        self.fresh_after = Some(self.read_number);
        self.notes[slot(part)] = Note::Done;
        self.retries[slot(part)] = None;
        if part == Part::Websites {
            self.reset_websites();
        }
        self.forget_key(actions);
        actions.push(Action::ReadAgain);
    }

    fn reset_websites(&mut self) {
        self.draft_began = self
            .row
            .as_ref()
            .map(|row| row.basis.websites.clone())
            .unwrap_or_default();
        self.draft = Draft::from(&self.draft_began);
    }

    fn forget_key(&mut self, actions: &mut Vec<Action>) {
        self.replace_open = false;
        self.looked = Looked::Empty;
        self.looked_for = None;
        self.key_began.clear();
        self.retries[1] = None;
        actions.extend([Action::ForgetKey, Action::ForgetSealed]);
    }

    fn close(&mut self, actions: &mut Vec<Action>) {
        let out = self.sent.take().map(|(_, p)| p.part());
        for part in [Part::Websites, Part::Key] {
            let i = slot(part);
            if out == Some(part) || matches!(self.notes[i], Note::Unclear(_)) {
                self.notes[i] = Note::LeftUnclear;
            }
        }
        self.closed = true;
        self.row = None;
        self.queued = None;
        self.checking = None;
        self.retries[0] = None;
        self.reset_websites();
        self.forget_key(actions);
        if out.is_some() {
            actions.push(Action::ReadAgain);
        }
    }
}

enum Proof {
    /// The vault checked for a completed edit with this id before refusing.
    TheEdit,
    /// The vault refused this attempt without proving whether this id was already saved.
    ThisAttempt,
    /// The end of even this attempt is unknown.
    None,
}

fn refusal_proof(code: &str) -> Proof {
    match code {
        "row_changed"
        | "sync_replacement_pending"
        | "sync_update_needed"
        | "statement_outdated"
        | "sync_conflict_unresolved"
        | "last_website"
        | "limit_exceeded"
        | "secret_multi_host_disabled"
        | "secret_basic_auth_disabled"
        | "secret_port_unsupported"
        | "secret_key_unusable"
        | "approval_declined"
        | "approval_unavailable"
        | "approval_stale" => Proof::TheEdit,
        "pairing_unavailable"
        | "phone_not_registered"
        | "phone_not_attested"
        | "secret_home_elsewhere"
        | "secret_remote_setup_incomplete"
        | "secret_setup_incomplete"
        | "sync_not_ready"
        | "not_found"
        | "invalid_params"
        | "deposit_conflict"
        | "op_version_unsupported"
        | "operator_summary_invalid"
        | "manage_home_elsewhere" => Proof::ThisAttempt,
        _ => Proof::None,
    }
}

fn refusal(error: &Value) -> Refusal {
    match (
        error["code"].as_str().unwrap_or_default(),
        error["reason"].as_str(),
    ) {
        ("limit_exceeded", Some("question_too_long")) => Refusal::QuestionTooLong,
        ("limit_exceeded", _) => Refusal::TooMany,
        ("last_website", _) => Refusal::LastWebsite,
        ("sync_update_needed", _) => Refusal::Known("sync_update_needed"),
        ("secret_key_unusable", Some("placeholder_text")) => {
            Refusal::Known("secret_key_placeholder")
        }
        ("secret_key_unusable", Some("too_short")) => Refusal::Known("secret_key_too_short"),
        ("secret_key_unusable", Some("unsendable_character")) => {
            Refusal::Known("secret_key_unsendable")
        }
        ("secret_multi_host_disabled", _) => Refusal::MultiHostOff,
        ("secret_basic_auth_disabled", _) => Refusal::BasicSignInOff,
        ("secret_port_unsupported", _) => Refusal::PortsOff,
        ("secret_home_elsewhere" | "manage_home_elsewhere", _) => Refusal::HomeElsewhere,
        ("secret_remote_setup_incomplete" | "secret_setup_incomplete", _) => {
            Refusal::HomeIncomplete
        }
        ("op_version_unsupported", _) => Refusal::Known("vault_update_needed"),
        ("statement_outdated", _) => Refusal::UpdatePhone,
        ("phone_not_registered", _) => Refusal::NotPaired,
        ("pairing_unavailable", _) => Refusal::PairingUnavailable,
        ("phone_not_attested", _) => Refusal::NotAttested,
        ("sync_not_ready", _) => Refusal::SyncOff,
        _ => Refusal::Other,
    }
}
