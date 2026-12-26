//! Permissions that are confirmed, and refusals that are lifted: what a computer prepares for a row that the person has pressed
//! on in the list of their permissions.
//!
//! A confirmation is the same permission once more, as a new record that takes the place of the old one. A lift ends a refusal
//! that counts on several computers. For both the computer makes the bytes, and **the phone believes none of its words about
//! them.** Everything that the person reads is made from the bytes, and they have to be exactly what was pressed on: the
//! list has said its digest, its rows, its computers and its end. If anything else has come, there's nothing to sign.
//!
//! What a refusal says is pinned by its digest: the list names it, and the refusal's own bytes have to have it. The old bytes of
//! a permission come along only from a newer computer. Then the two are compared as they are. Otherwise each fact is compared with
//! the list.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::{
    DenyComputers, DenyHolder, DenyPayload, DenyRecordFacts, DenyRow, Name, Names, render_deny,
};
use cortexkit_fleet_records::{
    Computers, Deny, DenyLift, LiftedDeny, Record as FleetRecord, encode_container,
    encode_list_container, signing_input,
};
use serde::Serialize;
use serde_json::value::{RawValue, to_raw_value};

use crate::{
    card::{OnlyNo, Place},
    checks::{Check, MAX_PICKED, Thing, digest, signer},
    choice::{ChoiceGrant, PermissionLine, entry, finished, left_out},
    entry::{
        Called, Entry, LONGEST_DELIVERY_MS, Served, computers, hear, ids_left_out, in_a_sentence,
    },
    hidden::hides,
    json::{Json, Members},
    keys::{ApprovalKey, PublicKey},
    permission::{Computer, Holder, Subject},
    sign::{CantSign, NoAnswer, choice_timing, permission},
    time::{Now, TimeState},
};

/// What the list of a computer says of the record behind the rows that the person has pressed on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PressedRecord {
    /// The id of the permission or the refusal, 32 hex digits.
    pub id: String,
    /// The digest of its record, 64 hex digits.
    pub digest: String,
    /// The module that has it in its list.
    pub issuer: String,
    /// The keys of its rows, as far as the list has them. For a confirmation those have to be all.
    pub row_keys: BTreeSet<String>,
    /// The ids of the computers that it counts on. `None`: all that the person has, also later ones.
    pub computers: Option<BTreeSet<String>>,
    /// When a permission ends by itself, in Unix milliseconds. A refusal never does.
    pub ends_at_ms: Option<i64>,
}

/// The end of one or several refusals, ready to be signed. See [`lift`].
#[derive(Clone, Debug)]
pub struct Lift {
    record: FleetRecord,
    digest: String,
    issued_at_ms: i64,
    lines: Vec<PermissionLine>,
    rows: Vec<RefusedRow>,
    computers: Option<Vec<Computer>>,
}

/// Whom one row of a refusal is about, and what they may not use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedRow {
    /// Who may not. `None`: no Fonso at all, also none that comes later. A Fonso always stands here with its workers.
    pub holder: Option<Holder>,
    /// What it's about. A secret has no [destination](Subject::destination) here, because it's refused wherever it would go.
    pub subject: Subject,
}

/// Two are equal if the same would be signed and the same is shown.
impl PartialEq for Lift {
    fn eq(&self, other: &Self) -> bool {
        self.digest == other.digest
            && self.lines == other.lines
            && self.rows == other.rows
            && self.computers == other.computers
    }
}

impl Eq for Lift {}

impl Lift {
    /// One sentence for each row of the refusals: what is forbidden until this is signed.
    pub fn lines(&self) -> &[PermissionLine] {
        &self.lines
    }

    /// The same rows as facts, one for each of [`lines`](Self::lines) and in their order. The ids are the signed ones, and the names
    /// follow the same rule as those of a permission: see [`Named::needs_id`](crate::Named::needs_id).
    pub fn rows(&self) -> &[RefusedRow] {
        &self.rows
    }

    /// The computers on which it's allowed again. `None`: on all.
    pub fn computers(&self) -> Option<&[Computer]> {
        self.computers.as_deref()
    }

    /// The ids of the refusals that it ends.
    pub fn refusals(&self) -> impl Iterator<Item = &str> {
        let lifted = match &self.record {
            FleetRecord::DenyLift(lift) => lift.lifts.as_slice(),
            _ => &[],
        };
        lifted.iter().map(|one| one.deny_id.as_str())
    }

    /// Whether it can be signed now.
    pub fn timing(&self, now: Now) -> TimeState {
        TimeState::of_making(Some(self.issued_at_ms), now.ms)
    }

    /// Makes the bytes. A lift is always signed by itself.
    pub fn sign(&self, key: &ApprovalKey, now: Now) -> Result<RecordsToSign, CantSign> {
        match self.timing(now) {
            TimeState::Open => {}
            state => return Err(CantSign::Time(state)),
        }
        let thing = Thing {
            digest: self.digest.clone(),
            alone: signing_input(&self.record, &signer(key)),
        };
        Ok(RecordsToSign {
            key: key.clone(),
            check: Check::over(vec![thing], MAX_PICKED, key)?,
            records: vec![Signed {
                record: self.record.clone(),
                digest: self.digest.clone(),
                payload: None,
            }],
            deliver_until_ms: self.issued_at_ms.saturating_add(LONGEST_DELIVERY_MS),
        })
    }
}

/// The permissions that confirm these, in their order: `reply` is the answer of `permissions.prepare`. An error if any of them
/// isn't exactly what was pressed on. One signature is over all, so then there's none.
pub fn confirmations(
    reply: &RawValue,
    pressed: &[PressedRecord],
    place: &Place,
) -> Result<Vec<ChoiceGrant>, OnlyNo> {
    let unreadable = OnlyNo::Unreadable("records");
    let reply = Json::read(reply).ok_or(unreadable)?;
    let records = (reply.member("records").and_then(Json::list)).ok_or(unreadable)?;
    if records.is_empty() || records.len() != pressed.len() {
        return Err(OnlyNo::Contradiction("records"));
    }
    let mut found = Vec::with_capacity(pressed.len());
    for record in records {
        let record = (record.closed(
            &["record_b64url", "payload_b64url"],
            // What the computer has drawn and written about it. Another version of it does that in other words for the same bytes, and
            // the page is made from the bytes. So only the names in it are looked at.
            // `confirms` is the old record.
            &["card", "lines", "signing", "confirms"],
        ))
        .ok_or(unreadable)?;
        let (entry, names) = entry(record)?;
        // The id is made from the old record. So two devices that confirm the same one make one permission and not two, and a
        // removal of it can't leave another one in force.
        let id = entry.facts.grant_id.as_str();
        let (at, old) = (pressed.iter().enumerate())
            .find(|(_, old)| id == confirmed_id(&old.digest))
            .ok_or(OnlyNo::Contradiction("grant_id"))?;
        if found.iter().any(|(its, _)| *its == at) {
            return Err(OnlyNo::Contradiction("records"));
        }
        let payload = &entry.payload;
        let row_keys = payload.rows().iter().map(|row| row.row_key().to_owned());
        let on = payload.computers().iter().cloned().collect();
        for (is_same, what) in [
            (payload.issuer() == old.issuer, "issuer"),
            (row_keys.collect::<BTreeSet<_>>() == old.row_keys, "rows"),
            (old.computers.as_ref() == Some(&on), "computers"),
            (payload.expires_at_ms() == old.ends_at_ms, "expires_at_ms"),
            (payload.replaces().contains(&old.id), "replaces"),
        ] {
            if !is_same {
                return Err(OnlyNo::Contradiction(what));
            }
        }
        if let Some(confirms) = record.member("confirms") {
            is_the_same_once_more(&entry, confirms, old)?;
        }
        found.push((at, (entry, names)));
    }
    let fleet =
        |(_, (entry, _)): &(usize, (crate::entry::Entry, Served))| entry.facts.fleet.clone();
    let is_one_fleet =
        (found.iter().zip(found.iter().skip(1))).all(|(one, next)| fleet(one) == fleet(next));
    if !is_one_fleet {
        return Err(OnlyNo::Contradiction("fleet_id"));
    }
    found.sort_by_key(|(at, _)| *at);
    finished(found.into_iter().map(|(_, entry)| entry).collect(), place)
}

/// Compares a confirmation with the old permission itself. An older computer doesn't send that one along, and then the list is all
/// there is: it names the rows, but neither their actions nor what the old permission had replaced.
fn is_the_same_once_more(
    new: &Entry,
    confirms: &Json,
    pressed: &PressedRecord,
) -> Result<(), OnlyNo> {
    let confirms = confirms
        .closed(&["grant_id", "record_b64url", "payload_b64url"], &[])
        .ok_or(OnlyNo::Unreadable("confirms"))?;
    let old = Entry::read(confirms)?;
    // By its digest, nothing in it can be anything but what the person has in the list.
    let is_it = old.digest == pressed.digest
        && old.facts.grant_id == pressed.id
        && confirms.member("grant_id").and_then(Json::text) == Some(&pressed.id);
    let mut replaced: BTreeSet<&str> = [&*pressed.id].into();
    replaced.extend(old.payload.replaces().iter().map(String::as_str));
    let replaces = new.payload.replaces().iter().map(String::as_str);
    for (is_right, what) in [
        (is_it, "confirms"),
        (new.payload.rows() == old.payload.rows(), "rows"),
        (replaces.eq(replaced), "replaces"),
    ] {
        if !is_right {
            return Err(OnlyNo::Contradiction(what));
        }
    }
    Ok(())
}

/// The id of the permission that confirms the one with this digest.
fn confirmed_id(old: &str) -> String {
    let mut id = digest(format!("ck-confirm/v1:{old}").as_bytes());
    id.truncate(32);
    id
}

/// One refusal, read from its own bytes.
struct Refused {
    deny: Deny,
    digest: String,
    payload: DenyPayload,
}

impl Refused {
    fn read(body: &Json) -> Result<Self, OnlyNo> {
        let (record_bytes, payload_bytes) = (
            bytes(body, "record_b64url")?,
            bytes(body, "payload_b64url")?,
        );
        let record = FleetRecord::decode(&record_bytes);
        let Ok(FleetRecord::Deny(deny)) = record else {
            return Err(OnlyNo::Unreadable("denies"));
        };
        let on = match &deny.computers {
            Computers::Listed(ids) => DenyComputers::Listed(ids.clone()),
            Computers::Fleet => DenyComputers::Fleet,
        };
        let known = DenyRecordFacts {
            id: &deny.id,
            issuer: &deny.issuer,
            computers: &on,
            payload_digest: &deny.payload_digest,
        };
        let payload = DenyPayload::decode(&payload_bytes, known)
            .map_err(|_| OnlyNo::Unreadable("payload"))?;
        if is_hiding(&record_bytes) || is_hiding(&payload_bytes) {
            return Err(OnlyNo::HiddenCharacters);
        }
        Ok(Self {
            digest: digest(&record_bytes),
            deny,
            payload,
        })
    }

    /// The sentences for the page.
    fn lines(&self, names: &Names) -> Vec<PermissionLine> {
        let drawn = render_deny(&self.payload, names).rows.into_iter();
        (drawn.map(|row| row.line).zip(self.payload.rows()))
            .map(|(text, row)| {
                let holder = match row.holder() {
                    DenyHolder::Agent { agent_id } => Some((&**agent_id, &names.agents)),
                    DenyHolder::Project { project_root } => {
                        Some((&**project_root, &names.projects))
                    }
                    DenyHolder::EveryAgent => None,
                };
                let subject = row.subject();
                let subject =
                    in_a_sentence(subject.kind, &subject.id).map(|id| (id, &names.subjects));
                let ids: Vec<_> = holder.into_iter().chain(subject).collect();
                let labels: Vec<&str> = (row.actions().unwrap_or_default().iter())
                    .map(|action| action.label.as_str())
                    .collect();
                let mut leaves_out = ids_left_out(&text, &ids);
                leaves_out.extend(left_out(&text, &labels, true));
                PermissionLine { text, leaves_out }
            })
            .collect()
    }
}

impl Refused {
    /// The same rows as facts.
    fn rows(&self, called: &AllCalled) -> Vec<RefusedRow> {
        let row = |row: &DenyRow| RefusedRow {
            holder: match row.holder() {
                DenyHolder::Agent { agent_id } => Some(Holder::Fonso {
                    name: called.fonsos.named(agent_id),
                    workers: Some(true),
                }),
                DenyHolder::Project { project_root } => {
                    Some(Holder::Project(called.projects.named(project_root)))
                }
                DenyHolder::EveryAgent => None,
            },
            subject: Subject {
                kind: row.subject().kind,
                name: called.subjects.named(&row.subject().id),
                destination: None,
            },
        };
        self.payload.rows().iter().map(row).collect()
    }
}

/// Whatever this reader can't take may hide something, too.
fn is_hiding(signed: &[u8]) -> bool {
    Json::parse(signed).is_none_or(|signed| hides(&signed))
}

fn bytes(body: &Json, name: &'static str) -> Result<Vec<u8>, OnlyNo> {
    (body.member(name).and_then(Json::text))
        .and_then(|text| URL_SAFE_NO_PAD.decode(text).ok())
        .ok_or(OnlyNo::Unreadable("record"))
}

/// The lift of these refusals: `reply` is the answer of `permissions.prepare`. An error if one of `pressed` isn't in it, or if
/// anything about it isn't clear.
///
/// Further refusals can come along, of the same module and for the same computers. They are lifted with the same signature, so
/// [`Lift::lines`] has them all.
pub fn lift(reply: &RawValue, pressed: &[PressedRecord], place: &Place) -> Result<Lift, OnlyNo> {
    let unreadable = OnlyNo::Unreadable("records");
    let reply = Json::read(reply).ok_or(unreadable)?;
    let [only] = (reply.member("records").and_then(Json::list)).ok_or(unreadable)? else {
        return Err(OnlyNo::Contradiction("records"));
    };
    let only =
        (only.closed(&["record_b64url", "denies"], &["lines", "signing"])).ok_or(unreadable)?;
    let record_bytes = bytes(only, "record_b64url")?;
    let record = FleetRecord::decode(&record_bytes).map_err(|_| OnlyNo::Unreadable("record"))?;
    let FleetRecord::DenyLift(lift) = &record else {
        return Err(OnlyNo::Unreadable("record"));
    };
    if is_hiding(&record_bytes) {
        return Err(OnlyNo::HiddenCharacters);
    }
    let issued_at_ms =
        i64::try_from(lift.issued_at_ms).map_err(|_| OnlyNo::Unreadable("record"))?;

    let served = names_of(&reply);
    let mut refused = Vec::new();
    for body in (only.member("denies").and_then(Json::list)).ok_or(unreadable)? {
        let body = (body.closed(&["deny_id", "record_b64url", "payload_b64url"], &["lines"]))
            .ok_or(unreadable)?;
        let one = Refused::read(body)?;
        if body.member("deny_id").and_then(Json::text) != Some(&one.deny.id) {
            return Err(OnlyNo::Contradiction("deny_id"));
        }
        refused.push(one);
    }
    fits(lift, &refused)?;
    was_pressed(&refused, pressed)?;
    let on = match &lift.computers {
        Computers::Listed(ids) => Some(computers(ids, &served.computers, place)),
        Computers::Fleet => None,
    };
    let called = AllCalled::new(&refused, &served, place);
    let shown = called.in_sentences();
    Ok(Lift {
        digest: digest(&record_bytes),
        issued_at_ms,
        lines: refused.iter().flat_map(|one| one.lines(&shown)).collect(),
        rows: refused.iter().flat_map(|one| one.rows(&called)).collect(),
        computers: on,
        record,
    })
}

/// Whether a lift ends exactly these refusals. A guard would leave one in force that differs in any of this, and then the page would
/// say something that isn't so.
fn fits(lift: &DenyLift, refused: &[Refused]) -> Result<(), OnlyNo> {
    let mut named: Vec<LiftedDeny> = (refused.iter())
        .map(|one| LiftedDeny {
            deny_id: one.deny.id.clone(),
            deny_digest: one.digest.clone(),
        })
        .collect();
    named.sort_by(|one, other| one.deny_id.cmp(&other.deny_id));
    if named != lift.lifts {
        return Err(OnlyNo::Contradiction("lifts"));
    }
    for Refused { deny, .. } in refused {
        for (is_same, what) in [
            (deny.issuer == lift.issuer, "issuer"),
            (deny.fleet_id == lift.fleet_id, "fleet_id"),
            (deny.computers == lift.computers, "computers"),
            (deny.issued_at_ms <= lift.issued_at_ms, "issued_at_ms"),
        ] {
            if !is_same {
                return Err(OnlyNo::Contradiction(what));
            }
        }
    }
    Ok(())
}

fn was_pressed(refused: &[Refused], pressed: &[PressedRecord]) -> Result<(), OnlyNo> {
    if pressed.is_empty() {
        return Err(OnlyNo::Contradiction("denies"));
    }
    for old in pressed {
        let one = (refused.iter())
            .find(|one| old.digest == one.digest && old.id == one.deny.id)
            .ok_or(OnlyNo::Contradiction("denies"))?;
        let on = match &one.deny.computers {
            Computers::Listed(ids) => Some(ids.iter().cloned().collect()),
            Computers::Fleet => None,
        };
        let rows: BTreeSet<&str> = (one.payload.rows().iter())
            .map(|row| row.row_key())
            .collect();
        let has_all =
            !old.row_keys.is_empty() && old.row_keys.iter().all(|key| rows.contains(&**key));
        for (is_same, what) in [
            (one.deny.issuer == old.issuer, "issuer"),
            (on == old.computers, "computers"),
            (has_all, "rows"),
        ] {
            if !is_same {
                return Err(OnlyNo::Contradiction(what));
            }
        }
    }
    Ok(())
}

/// The names beside the records. What isn't a name there counts as none.
fn names_of(reply: &Json) -> Served {
    let texts = |member| match reply.member(member) {
        Some(Json::Object(served)) => (served.iter())
            .filter_map(|(id, name)| {
                let name = Name {
                    name: name.text()?.to_owned(),
                    source: "computer".to_owned(),
                };
                Some((id.clone(), Some(name)))
            })
            .collect(),
        _ => BTreeMap::new(),
    };
    let holders: BTreeMap<_, _> = texts("names");
    let mut names = Served {
        agents: holders.clone(),
        projects: holders,
        subjects: texts("subject_names"),
        ..Served::default()
    };
    if let Some(Json::Object(served)) = reply.member("computers") {
        for (id, one) in served {
            hear(
                &mut names.computers,
                Some(&Json::Text(id.clone())),
                Some(one),
            );
        }
    }
    names
}

/// What the things in the records are called, for the computer's history of answers. It comes with the prepared records and goes
/// back with the signed ones, **unread and unsigned.** Nothing on the screen is made from it.
#[derive(Clone, Debug)]
pub struct HistoryNames(Box<RawValue>);

/// More than this isn't sent along.
const MAX_HISTORY_NAMES: usize = 64 * 1024;

/// The names in the answer of `permissions.prepare`, if the computer says that it wants them back. `None` also if they aren't
/// texts, or too many: the records are good without them.
pub fn history_names(reply: &RawValue) -> Option<HistoryNames> {
    let members = Members::of(reply)?;
    let accepts = members.json("publish_accepts").ok()??;
    let is_wanted = |word: &Json| word.text() == Some("subject_names");
    if !accepts.list()?.iter().any(is_wanted) {
        return None;
    }
    let Ok(Some(Json::Object(names))) = members.json("subject_names") else {
        return None;
    };
    let raw = members.raw("subject_names").ok()??;
    let are_texts = names.iter().all(|(_, name)| name.text().is_some());
    (are_texts && raw.get().len() <= MAX_HISTORY_NAMES).then(|| HistoryNames(raw.to_owned()))
}

/// The same for several answers whose records go in one call. A single map goes back as it came, and several become one. Of two names for
/// the same id the first one counts.
pub fn history_names_of_all<'a>(
    replies: impl IntoIterator<Item = &'a RawValue>,
) -> Option<HistoryNames> {
    let mut found: Vec<HistoryNames> = replies.into_iter().filter_map(history_names).collect();
    if found.len() < 2 {
        return found.pop();
    }
    let mut all: BTreeMap<String, String> = BTreeMap::new();
    for HistoryNames(names) in &found {
        let names: BTreeMap<String, String> = serde_json::from_str(names.get()).ok()?;
        for (id, name) in names {
            all.entry(id).or_insert(name);
        }
    }
    let all = to_raw_value(&all).ok()?;
    (all.get().len() <= MAX_HISTORY_NAMES).then_some(HistoryNames(all))
}

/// How everything in these refusals is called. One look at the names of all, so that two with the same name are found wherever they
/// stand.
struct AllCalled {
    fonsos: Called,
    projects: Called,
    subjects: Called,
}

impl AllCalled {
    fn new(refused: &[Refused], served: &Served, place: &Place) -> Self {
        let rows = || refused.iter().flat_map(|one| one.payload.rows());
        let fonsos = rows().filter_map(|row| match row.holder() {
            DenyHolder::Agent { agent_id } => Some(agent_id),
            _ => None,
        });
        let projects = rows().filter_map(|row| match row.holder() {
            DenyHolder::Project { project_root } => Some(project_root),
            _ => None,
        });
        let subjects = rows().map(|row| (row.subject().kind, &row.subject().id));
        Self {
            fonsos: Called::fonsos(fonsos, &served.agents, place),
            projects: Called::projects(projects, &served.projects),
            subjects: Called::subjects(subjects, &served.subjects),
        }
    }

    fn in_sentences(&self) -> Names {
        Names {
            agents: self.fonsos.in_sentences(),
            projects: self.projects.in_sentences(),
            subjects: self.subjects.in_sentences(),
            ..Names::default()
        }
    }
}

/// One record that is signed, with everything that belongs into its container.
#[derive(Clone)]
struct Signed {
    record: FleetRecord,
    digest: String,
    payload: Option<Vec<u8>>,
}

/// Records of one press, from their bytes to their containers. All of it is made before the person is asked, and they're asked
/// once.
#[derive(Clone)]
pub struct RecordsToSign {
    key: ApprovalKey,
    check: Check,
    records: Vec<Signed>,
    deliver_until_ms: i64,
}

/// Without the bytes. The same bytes with a signature are a permission, so they don't belong into any log.
impl fmt::Debug for RecordsToSign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RecordsToSign({})", self.records.len())
    }
}

/// Signed records on their way to the computers.
#[derive(Clone, PartialEq, Eq)]
pub struct ToPublish {
    /// The parameters of `fleet.record_publish`, as JSON. **They go out as they are, each time.**
    pub params: String,
    /// The ids of the records, in their order.
    pub ids: Vec<String>,
    /// The signed records by themselves, in the same order and as they stand in [`params`](Self::params), for a service that takes its
    /// own one directly.
    pub containers: Vec<String>,
    /// Until when it makes sense to send them, by the clock of the computer that has made them. That's the last moment at which
    /// each of the permissions is still taken in for the first time. A lift names no such moment and gets just as long.
    pub deliver_until_ms: i64,
}

/// Without the parameters and the records, which hold the signature.
impl fmt::Debug for ToPublish {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToPublish")
            .field("ids", &self.ids)
            .field("deliver_until_ms", &self.deliver_until_ms)
            .finish_non_exhaustive()
    }
}

/// Makes the bytes for these confirmations, for [plugins that are turned on](crate::plugin_access), or for the ticks in the
/// [review of an installation](crate::review_grants): one permission by itself, or a list of the digests of all. Every one of them has
/// to be on the screen with all its lines and computers.
pub fn sign_confirmations(
    grants: &[ChoiceGrant],
    key: &ApprovalKey,
    now: Now,
) -> Result<RecordsToSign, CantSign> {
    let all: Vec<&ChoiceGrant> = grants.iter().collect();
    match choice_timing(&all, now).state {
        TimeState::Open => {}
        state => return Err(CantSign::Time(state)),
    }
    if grants.is_empty() {
        return Err(CantSign::NotOffered);
    }
    let things = grants.iter().map(|grant| permission(&grant.entry, key));
    let records = grants.iter().map(|grant| Signed {
        record: grant.entry.record.clone(),
        digest: grant.entry.digest.clone(),
        payload: Some(grant.entry.payload.canonical_bytes().to_vec()),
    });
    let ends = grants
        .iter()
        .map(|grant| grant.entry.facts.deliver_until_ms);
    Ok(RecordsToSign {
        key: key.clone(),
        check: Check::over(things.collect(), MAX_PICKED, key)?,
        records: records.collect(),
        // There's at least one.
        deliver_until_ms: ends.min().unwrap_or_default(),
    })
}

impl RecordsToSign {
    /// Exactly the bytes to sign, with ECDSA on P-256 and SHA-256. The signature is made over them and not over their digest.
    pub fn bytes(&self) -> &[u8] {
        self.check.bytes()
    }

    /// The digests of the records, in their order.
    pub fn digests(&self) -> impl Iterator<Item = &str> {
        self.records.iter().map(|one| one.digest.as_str())
    }

    /// The call that brings the records with their signature to a computer. `signature` and `key` are as in
    /// [`ToSign::answer`](crate::ToSign::answer), and `names` are those of [`history_names`].
    pub fn publish(
        &self,
        signature: &[u8],
        key: &PublicKey,
        names: Option<&HistoryNames>,
    ) -> Result<ToPublish, NoAnswer> {
        #[derive(Serialize)]
        struct Params<'a> {
            containers_b64url: &'a [String],
            #[serde(skip_serializing_if = "Option::is_none")]
            subject_names: Option<&'a RawValue>,
        }
        if *key.fingerprint() != self.key {
            return Err(NoAnswer::OtherKey);
        }
        let signature = self.check.signed_bytes(signature, key)?;
        let signer = signer(&self.key);
        let mut containers = Vec::with_capacity(self.records.len());
        let mut ids = Vec::with_capacity(self.records.len());
        for Signed {
            record, payload, ..
        } in &self.records
        {
            let payload = payload.as_deref();
            let container = if self.check.is_over_several() {
                let digests = self.check.digests();
                encode_list_container(record, &signer, digests, &signature, payload)
            } else {
                encode_container(record, &signer, &signature, payload)
            };
            containers.push(URL_SAFE_NO_PAD.encode(container.map_err(|_| NoAnswer::Wrong)?));
            match record {
                FleetRecord::Grant(grant) => ids.push(grant.id.clone()),
                FleetRecord::DenyLift(lift) => ids.push(lift.id.clone()),
                // Nothing else is ever put in here.
                _ => return Err(NoAnswer::Wrong),
            }
        }
        Ok(ToPublish {
            params: serde_json::to_string(&Params {
                containers_b64url: &containers,
                subject_names: names.map(|names| &*names.0),
            })
            .map_err(|_| NoAnswer::Wrong)?,
            ids,
            containers,
            deliver_until_ms: self.deliver_until_ms,
        })
    }
}
