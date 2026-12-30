//! From the prepared records to their signature, and what became of them.
//!
//! 1. `phone_signed` reads what the computer has prepared. Only when it's exactly what the person has pressed on, there's a
//!    [`Sheet`], made from the very bytes that are signed.
//! 2. The person says yes to it: [`sign`](Permissions::sign). The phone asks who they are.
//! 3. The records go to that computer: [`signed`](Permissions::signed). It passes them on to the others.
//!
//! **"Taken" isn't "in force".** Whether a permission counts somewhere, or a refusal doesn't any more, is only said by the lists.

use std::{collections::HashSet, sync::Arc};

use phone_merge::ComputerKey;
use phone_signed::{
    CantSign, ChoiceGrant, Computer, HistoryNames, Lasts, Lift, OnlyNo, OwnName, PermissionLine,
    Place, PressedRecord, PublicKey, RecordsToSign, ThisComputer, TimeState,
};
use serde::{Deserialize, Serialize};

use crate::{
    asking::{Asking, Next, Press, QuestionId},
    join::{Copy, Group, own_fonsos},
    json::Members,
    permissions::{Ask, Ids, Lane, Permissions},
    rows::{ComputerName, Effect, HolderKey, Note, OtherRow, SignedChange, SignedState},
    signed::{Action, LeftOut, Signs},
};

/// What the person reads before they sign: the bytes that are signed, and what the app itself knows about them. No other text of a
/// computer stands on it, also not the note that a row can bring along for the question before a removal. The page of what a Fonso is made of has the same
/// one when plugins are turned on for all computers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// For [`Permissions::sign`].
    pub id: QuestionId,
    /// What the signature does.
    pub change: SignedChange,
    /// The computer that has prepared it. A permission waits there.
    pub computer: Arc<ComputerName>,
    /// Who holds the row that was pressed on.
    pub holder: HolderKey,
    /// As in [`HolderRow::name`](crate::HolderRow::name).
    pub holder_name: Option<Arc<str>>,
    /// As in [`HolderRow::needs_id`](crate::HolderRow::needs_id).
    pub needs_id: bool,
    /// Everything that is signed. **All of it has to be shown.**
    pub parts: Vec<SheetPart>,
    /// There's more in it than the person has pressed on, because it belongs together. They can only have all of it.
    pub belongs_together: bool,
    /// After "Confirm all…": how many permissions wait there. It can be more than there are [`parts`](Self::parts).
    pub waiting: Option<u32>,
    /// What they have pressed on, too, and what isn't in it.
    pub left_out: Vec<LeftOut>,
    /// As in [`Question::asks_again`](crate::Question::asks_again), for a refusal.
    pub asks_again: bool,
    /// As in [`Question::counts_again`](crate::Question::counts_again), for a refusal.
    pub counts_again: Vec<OtherRow>,
    /// Why more can count again than [`counts_again`](Self::counts_again) says: what isn't known now of the computers for
    /// which a refusal is lifted.
    pub not_known: Vec<Note>,
    /// Whether the phone is asking, or why nothing was signed.
    pub state: SheetState,
}

/// One of the things that are signed: a permission, or a lift with all refusals that it ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetPart {
    /// One sentence for each row, in the owner's words. What is forbidden until now, if it's a lift.
    pub lines: Vec<PermissionLine>,
    /// The computers on which it counts then, or on which it isn't forbidden any more. `None`: all of the person.
    pub computers: Option<Vec<Computer>>,
    /// When a permission ends by itself, in Unix milliseconds.
    pub ends_at_ms: Option<i64>,
}

impl SheetPart {
    /// What stands there for a permission.
    pub fn of(grant: &ChoiceGrant) -> Self {
        Self {
            lines: grant.lines().to_vec(),
            computers: Some(grant.permission().computers.clone()),
            ends_at_ms: match grant.lasts() {
                Lasts::Until { ends_at_ms } => Some(ends_at_ms),
                _ => None,
            },
        }
    }
}

/// How far the signature is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetState {
    /// The person can say yes.
    Ready,
    /// The phone is asking who they are.
    Signing,
    /// Nothing was signed. They can say yes once more.
    NotSigned(NotSigned),
}

/// Why nothing was signed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotSigned {
    /// The phone's check didn't complete.
    NotVerified,
    /// It can't be signed at this time: the record is from the future, so a clock is wrong, or it's too old by now.
    Time(TimeState),
    /// It didn't work on this phone.
    NotPossible,
}

/// Which signature an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SigningId(pub u64);

/// Bytes for the phone's key, to be signed after a check of the person. The end has to come back in [`Permissions::signed`].
#[derive(Clone, PartialEq, Eq)]
#[must_use = "the person has said yes"]
pub struct ToSign {
    /// For [`Permissions::signed`].
    pub id: SigningId,
    /// Exactly the bytes to sign, with ECDSA on P-256 and SHA-256.
    pub bytes: Vec<u8>,
}

/// Without the bytes.
impl std::fmt::Debug for ToSign {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "ToSign({:?})", self.id)
    }
}

/// How a signature has ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SignEnd<'a> {
    /// It was the person, and this is the signature in DER.
    Signature(&'a [u8]),
    /// The check didn't complete.
    NotVerified,
    /// It can't be done on this phone at the moment.
    NotPossible,
}

/// Without the signature.
impl std::fmt::Debug for SignEnd<'_> {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.write_str(match self {
            Self::Signature(_) => "Signature(..)",
            Self::NotVerified => "NotVerified",
            Self::NotPossible => "NotPossible",
        })
    }
}

/// Signed records for a computer: the call of `fleet.record_publish`. **The same bytes go until the computer has said something
/// about them,** and what became of them comes back in [`Permissions::published`].
#[derive(Clone, PartialEq, Eq)]
#[must_use = "nothing changes before this is sent"]
pub struct Publish {
    /// The computer.
    pub computer: ComputerKey,
    /// The ids of the records.
    pub ids: Vec<String>,
    /// The parameters, as JSON.
    pub params: String,
    /// What [`Permissions::published`] has to get back, also after a start of the app. It has no private words in it.
    pub about: String,
    /// Until when it makes sense to send them, by the clock of that computer.
    pub deliver_until_ms: i64,
}

/// Without the parameters, which hold the signature.
impl std::fmt::Debug for Publish {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "Publish({:?})", self.ids)
    }
}

/// How far signed records are on their way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Published<'a> {
    /// They go as soon as the computer is there.
    UnderWay,
    /// They may have arrived, and go again to find out.
    Unsure,
    /// The computer has them.
    Taken,
    /// It has refused them with this code.
    Refused(&'a str),
    /// Surely nothing has arrived, and nothing will.
    NotSent,
    /// Nobody knows whether they have arrived, and they don't go again.
    MaybeSent,
}

/// With this code a computer refuses a record because it already has another one with the same id. Another device was faster, and
/// that's no failure.
const SOMEBODY_WAS_FASTER: &str = "elicitation_request_conflict";

/// What was read from the prepared bytes, ready to be signed.
#[derive(Clone, Debug)]
pub(crate) struct Ready {
    what: What,
    names: Option<HistoryNames>,
    signing: Option<Signing>,
}

#[derive(Clone, Debug)]
enum What {
    Confirms(Vec<ChoiceGrant>),
    Lifts(Box<Lift>),
}

#[derive(Clone, Debug)]
struct Signing {
    id: SigningId,
    key: PublicKey,
    records: RecordsToSign,
}

/// Something that the person has signed, until the lists or the end of the page make it superfluous.
#[derive(Clone, Debug)]
pub(crate) struct Given {
    computer: ComputerKey,
    about: About,
    pub state: SignedState,
    /// Only a list that was asked for later than this knows what became of it.
    after: u64,
}

/// What signed records are about. The ids are those of the old permissions or of the refusals.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct About {
    change: SignedChange,
    ids: Vec<Arc<str>>,
}

impl Given {
    pub(crate) fn computer(&self) -> &ComputerKey {
        &self.computer
    }

    pub(crate) fn change(&self) -> SignedChange {
        self.about.change
    }

    /// Whether nothing else is to be signed for the same thing.
    fn is_under_way(&self) -> bool {
        matches!(
            self.state,
            SignedState::UnderWay | SignedState::Unsure | SignedState::Telling
        )
    }

    fn is_out(&self) -> bool {
        matches!(self.state, SignedState::UnderWay | SignedState::Unsure)
    }

    fn is_about(&self, id: &str, refuses: bool) -> bool {
        let is_lift = self.about.change == SignedChange::AllowAgain;
        is_lift == refuses && self.about.ids.iter().any(|its| **its == *id)
    }
}

impl Permissions {
    // The sheet

    /// Reads what a computer has prepared. The reason names what doesn't fit and quotes nothing.
    pub(crate) fn read_records(
        &self,
        signs: &Signs,
        computer: &ComputerKey,
        body: &[u8],
    ) -> Result<(Sheet, Ready), String> {
        let wrong = |why: OnlyNo| format!("what was prepared can't be signed: {why:?}");
        let lane = self.lane(computer).ok_or("the computer isn't paired")?;
        let reply = Members::raw_of_answer(body).ok_or("broken JSON")?;
        let pressed = (signs.pressed_records(lane))
            .ok_or("the list doesn't say enough about what was pressed on")?;
        let place = self.names_for_signing(lane);
        let what = match signs.action {
            Action::Confirm => {
                let grants = phone_signed::confirmations(reply, &pressed, &place);
                What::Confirms(grants.map_err(wrong)?)
            }
            Action::Lift => What::Lifts(Box::new(
                phone_signed::lift(reply, &pressed, &place).map_err(wrong)?,
            )),
        };
        let sheet = (self.sheet(signs, lane, &what)).ok_or("nothing was pressed on")?;
        let ready = Ready {
            what,
            names: phone_signed::history_names(reply),
            signing: None,
        };
        Ok((sheet, ready))
    }

    /// A computer whose pairing has brought no id gives its name to no machine. The sheet then has the name that came with the prepared record,
    /// if there's one, and says that the id has to stand beside it.
    fn names_for_signing(&self, lane: &Lane) -> Place {
        let own_names = self.lanes.iter().filter_map(|lane| {
            Some(OwnName {
                machine_id: lane.machine_by(Ids::OfThePairing)?.to_string(),
                name: lane.name.name.to_string(),
            })
        });
        let this = lane.machine_by(Ids::OfThePairing).map(ToString::to_string);
        Place {
            this_computer: this.map_or(ThisComputer::NotKnown, ThisComputer::Known),
            // Nothing on this page is for a vault.
            this_vault: None,
            own_names: own_names.collect(),
            own_fonsos: own_fonsos(&self.fonsos),
        }
    }

    fn sheet(&self, signs: &Signs, lane: &Lane, what: &What) -> Option<Sheet> {
        let first = signs.pressed.first()?;
        let holder = &first.other.holder;
        let holder_row = self.holders.iter().find(|one| one.row.key == *holder);
        let (change, parts) = match what {
            What::Confirms(grants) => {
                let parts = grants.iter().map(SheetPart::of).collect();
                (SignedChange::Confirm, parts)
            }
            What::Lifts(lift) => {
                let part = SheetPart {
                    lines: lift.lines().to_vec(),
                    computers: lift.computers().map(<[_]>::to_vec),
                    ends_at_ms: None,
                };
                (SignedChange::AllowAgain, vec![part])
            }
        };
        let lines = |parts: &[SheetPart]| parts.iter().map(|part| part.lines.len()).sum::<usize>();
        let mut sheet = Sheet {
            id: QuestionId(0),
            change,
            computer: lane.name.clone(),
            holder: holder.clone(),
            holder_name: holder_row.and_then(|one| one.row.name.clone()),
            // Without a row there's no name either.
            needs_id: holder_row.is_none_or(|one| one.row.needs_id),
            belongs_together: lines(&parts) > signs.count_pressed(),
            parts,
            waiting: signs.waiting,
            left_out: signs.left_out.clone(),
            asks_again: false,
            counts_again: Vec::new(),
            not_known: Vec::new(),
            state: SheetState::Ready,
        };
        self.say_what_follows(&mut sheet, signs, what);
        Some(sheet)
    }

    /// Writes on the sheet what follows from a lift, by the lists as they are now.
    fn say_what_follows(&self, sheet: &mut Sheet, signs: &Signs, what: &What) {
        let What::Lifts(lift) = what else {
            return;
        };
        sheet.counts_again = self.all_that_count_again(&lift.refusals().collect());
        let is_for = |lane: &&Lane| {
            // A computer whose pairing has brought no id can be any of them.
            let its = lane.machine_by(Ids::OfThePairing);
            let on = lift.computers();
            on.is_none_or(|on| its.is_none_or(|its| on.iter().any(|one| *one.machine_id == **its)))
        };
        let is_about_it = |note: &Note| {
            let mut pressed = signs.pressed.iter();
            (note.module()).is_none_or(|module| pressed.any(|one| one.key.module == module.id))
        };
        let notes = self.lanes.iter().filter(is_for).flat_map(|lane| {
            // What a computer that is still starting has already named is said by the list, or by a note of its own.
            let is_named = (signs.pressed.iter()).all(|one| lane.module(&one.key.module).is_some());
            // No row stands on the sheet, only what is signed.
            let mut notes = lane.notes(&|_| false);
            notes.retain(|note| !(is_named && matches!(note, Note::StillStarting { .. })));
            notes
        });
        sheet.not_known = notes.filter(is_about_it).collect();
        let is_a_fonso =
            (signs.pressed.first()).is_some_and(|one| one.row.text.holder.is_a_fonso());
        sheet.asks_again =
            is_a_fonso && sheet.counts_again.is_empty() && sheet.not_known.is_empty();
    }

    /// What follows from a lift is read from the lists, and one that comes later can say something else.
    pub(crate) fn is_still_true(&self, press: &Press, signs: &Signs) -> Next {
        let (Asking::Sign(before), Some(ready)) = (&press.asking, &signs.ready) else {
            return Next::Stays;
        };
        let mut sheet = before.clone();
        self.say_what_follows(&mut sheet, signs, &ready.what);
        if sheet == *before {
            Next::Stays
        } else {
            Next::Renews(sheet)
        }
    }

    /// Puts this in the place of the sheet that is open. A yes, or a check of the person that isn't over yet, was for the other words.
    pub(crate) fn renews(&mut self, mut sheet: Box<Sheet>) {
        sheet.id = QuestionId(self.next_number());
        let Some(press) = &mut self.press else {
            return;
        };
        let ready = press.signs.as_mut().and_then(|its| its.ready.as_mut());
        if ready.is_some_and(|ready| ready.signing.take().is_some()) {
            sheet.state = SheetState::Ready;
        }
        press.asking = Asking::Sign(sheet);
    }

    /// What all of these refusals keep from counting, each row once.
    fn all_that_count_again(&self, refusals: &HashSet<&str>) -> Vec<OtherRow> {
        let mut found: Vec<OtherRow> = Vec::new();
        for group in self.holders.iter().flat_map(|holder| &holder.groups) {
            let is_lifted = |copy: &Copy| {
                let grant = copy.row.grant();
                grant.is_some_and(|grant| grant.refuses && refusals.contains(&*grant.id))
            };
            if !group.copies.iter().any(is_lifted) {
                continue;
            }
            for row in self.counts_again(group, Ids::OfThePairing) {
                if found.iter().all(|one| one.row != row.row) {
                    found.push(row);
                }
            }
        }
        found
    }

    // The signature

    /// The person has said yes to this sheet. `key` is the approval key of this phone, which the computer of the sheet has to
    /// know, and `now` the time of that computer. `None` if it's not the sheet that is shown, if the phone is asking already, or if it
    /// can't be signed now. The sheet then says why.
    #[must_use = "the person has said yes"]
    pub fn sign(
        &mut self,
        question: QuestionId,
        key: &PublicKey,
        now: phone_signed::Now,
    ) -> Option<ToSign> {
        let id = SigningId(self.next_number());
        let (sheet, ready) = open_sheet(self.press.as_mut()?)?;
        if sheet.id != question || ready.signing.is_some() {
            return None;
        }
        let made = match &ready.what {
            What::Confirms(grants) => {
                phone_signed::sign_confirmations(grants, key.fingerprint(), now)
            }
            What::Lifts(lift) => lift.sign(key.fingerprint(), now),
        };
        match made {
            Ok(records) => {
                sheet.state = SheetState::Signing;
                let bytes = records.bytes().to_vec();
                ready.signing = Some(Signing {
                    id,
                    key: key.clone(),
                    records,
                });
                Some(ToSign { id, bytes })
            }
            Err(why) => {
                sheet.state = SheetState::NotSigned(match why {
                    CantSign::Time(state) => NotSigned::Time(state),
                    _ => NotSigned::NotPossible,
                });
                None
            }
        }
    }

    /// For what the phone has to be asking now. When this is another one or none, an open check of the person has to be taken back:
    /// what they had read isn't so any more, or they have gone away.
    pub fn signing(&self) -> Option<SigningId> {
        let press = self.press.as_ref()?;
        if !matches!(press.asking, Asking::Sign(_)) {
            return None;
        }
        let ready = press.signs.as_ref()?.ready.as_ref()?;
        ready.signing.as_ref().map(|signing| signing.id)
    }

    /// How a signature has ended. The end of one that isn't [asked for](Self::signing) any more does nothing.
    pub fn signed(&mut self, id: SigningId, end: SignEnd<'_>) -> Option<Publish> {
        if self.signing() != Some(id) {
            return None;
        }
        let press = self.press.as_mut()?;
        let computer = press.copies.first()?.computer.clone();
        let (sheet, ready) = open_sheet(press)?;
        let signing = ready.signing.take()?;
        let made = match end {
            SignEnd::Signature(signature) => {
                (signing
                    .records
                    .publish(signature, &signing.key, ready.names.as_ref()))
                .map_err(|_| NotSigned::NotPossible)
            }
            SignEnd::NotVerified => Err(NotSigned::NotVerified),
            SignEnd::NotPossible => Err(NotSigned::NotPossible),
        };
        let published = match made {
            Ok(published) => published,
            Err(why) => {
                sheet.state = SheetState::NotSigned(why);
                return None;
            }
        };
        let change = sheet.change;
        let lifted: Option<Vec<Arc<str>>> = match &ready.what {
            What::Confirms(_) => None,
            What::Lifts(lift) => Some(lift.refusals().map(Into::into).collect()),
        };
        let press = self.press.take()?;
        let ids = lifted.unwrap_or_else(|| {
            let mut ids: Vec<Arc<str>> = Vec::new();
            for one in press.signs.iter().flat_map(|signs| &signs.pressed) {
                let id = one.row.grant().map(|grant| &grant.id);
                if let Some(id) = id.filter(|id| !ids.contains(id)) {
                    ids.push(id.clone());
                }
            }
            ids
        });
        let about = About { change, ids };
        let text = serde_json::to_string(&about).expect("texts can always be written");
        self.gives(&computer, about, SignedState::UnderWay);
        Some(Publish {
            computer,
            ids: published.ids,
            params: published.params,
            about: text,
            deliver_until_ms: published.deliver_until_ms,
        })
    }

    // Afterwards

    /// What became of signed records, also of those from before a start of the app. `about` is what
    /// [`Publish::about`] was. Returns a reading that has to be made now: only the list says how things stand.
    #[must_use = "the computer has to be asked"]
    pub fn published(
        &mut self,
        computer: &ComputerKey,
        about: &str,
        state: Published<'_>,
    ) -> Option<Ask> {
        self.lane(computer)?;
        let about: About = serde_json::from_str(about).ok()?;
        let state = match state {
            Published::UnderWay => SignedState::UnderWay,
            Published::Unsure => SignedState::Unsure,
            Published::Taken => SignedState::Telling,
            Published::Refused(SOMEBODY_WAS_FASTER) => {
                self.given
                    .retain(|one| one.computer != *computer || one.about != about);
                return self.ask(computer);
            }
            Published::Refused(_) => SignedState::Refused,
            Published::NotSent => SignedState::NotReached,
            Published::MaybeSent => SignedState::NotKnown,
        };
        self.gives(computer, about, state);
        let is_over = matches!(state, SignedState::Telling | SignedState::Refused)
            || state == SignedState::NotKnown;
        is_over.then(|| self.ask(computer)).flatten()
    }

    fn gives(&mut self, computer: &ComputerKey, about: About, state: SignedState) {
        let after = self.number;
        let mut given = self.given.iter_mut();
        match given.find(|one| one.computer == *computer && one.about == about) {
            Some(one) => {
                one.state = state;
                one.after = after;
            }
            None => self.given.push(Given {
                computer: computer.clone(),
                about,
                state,
                after,
            }),
        }
    }

    /// What the person has signed for this row, as long as it says more than the list.
    pub(crate) fn given(&self, copy: &Copy) -> Option<&Given> {
        // There are never many, and mostly none.
        if self.given.is_empty() {
            return None;
        }
        let grant = copy.row.grant()?;
        if !grant.refuses && copy.waiting().is_none() {
            return None;
        }
        let mut given = self.given.iter().rev();
        given.find(|one| one.is_about(&grant.id, grant.refuses))
    }

    /// Whether something that the person has signed for this row is still on its way.
    pub(crate) fn is_given(&self, copy: &Copy) -> bool {
        self.given(copy).is_some_and(Given::is_under_way)
    }

    /// The person begins anew with these rows, and has read why the last try came to nothing.
    pub(crate) fn forget_what_was_read(&mut self, groups: &[Group]) {
        if self.given.is_empty() {
            return;
        }
        let copies = groups.iter().flat_map(|group| &group.copies);
        let ids: HashSet<(Arc<str>, bool)> = copies
            .filter_map(|copy| copy.row.grant())
            .map(|grant| (grant.id.clone(), grant.refuses))
            .collect();
        self.given.retain(|one| {
            one.is_under_way() || !ids.iter().any(|(id, refuses)| one.is_about(id, *refuses))
        });
    }

    /// The page is closed. What is on its way is still told when it opens again.
    pub(crate) fn closes_what_was_given(&mut self) {
        self.given.retain(Given::is_out);
    }

    /// A list of this computer has come.
    pub(crate) fn settle_what_was_given(&mut self, computer: &ComputerKey, asked: u64) {
        if self.given.is_empty() {
            return;
        }
        let lanes = &self.lanes;
        self.given.retain(|one| {
            let mut grants = lanes.iter().flat_map(|lane| &lane.grants);
            let is_there = grants.any(|grant| one.is_about(&grant.id, grant.refuses));
            let is_decided = one.state == SignedState::NotKnown
                && one.computer == *computer
                && asked > one.after;
            one.is_out() || is_there && !is_decided
        });
    }
}

/// The sheet of a press, if there's one, with what would be signed.
fn open_sheet(press: &mut Press) -> Option<(&mut Sheet, &mut Ready)> {
    let ready = press.signs.as_mut()?.ready.as_mut()?;
    match &mut press.asking {
        Asking::Sign(sheet) => Some((sheet, ready)),
        _ => None,
    }
}

impl Signs {
    /// What the list says of each record behind the pressed rows. `None` if it doesn't say enough to compare.
    fn pressed_records(&self, lane: &Lane) -> Option<Vec<PressedRecord>> {
        let mut all: Vec<PressedRecord> = Vec::new();
        for one in &self.pressed {
            let shared = one.row.shared.as_ref()?;
            let digest = shared.record.as_ref()?;
            if all.iter().any(|there| there.digest == **digest) {
                continue;
            }
            let module = lane.module(&one.key.module)?;
            let its = (module.rows.iter()).filter(|row| row.signed_record() == Some(digest));
            let mut row_keys = std::collections::BTreeSet::new();
            for row in its {
                if row.text.expires_at != one.row.text.expires_at {
                    return None;
                }
                row_keys.insert(row.grant()?.row_key.to_string());
            }
            if !shared.everywhere && shared.more {
                return None;
            }
            let computers = shared.computers.iter().map(|told| told.machine.to_string());
            all.push(PressedRecord {
                id: shared.grant.id.to_string(),
                digest: digest.to_string(),
                issuer: one.key.module.to_string(),
                row_keys,
                computers: (!shared.everywhere).then(|| computers.collect()),
                ends_at_ms: (one.row.text.effect == Effect::Allowed)
                    .then_some(one.row.text.expires_at)
                    .flatten(),
            });
        }
        Some(all)
    }
}
