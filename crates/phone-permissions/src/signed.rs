//! What needs a signature: "Confirm…" on a permission that waits, and "Allow again…" on a refusal of several computers.
//!
//! Such a change is a record that a computer prepares, the person signs, and all computers then pass on to each other. One
//! computer is enough for it. From the press to the prepared record it goes like this:
//!
//! 1. The list is read again, as for every press.
//! 2. The computer whose list has the row is asked to prepare the record. It stores nothing for that.
//! 3. It can refuse single rows. Those are left out, and the others are prepared anew after another look at the list.
//!
//! What comes after that is in `sheet`.

use std::{collections::HashSet, sync::Arc};

use phone_merge::Millis;
use serde::Serialize;

use crate::{
    asking::{Asking, Next, Press, QuestionId},
    held::Held,
    join::{Copy, Group},
    json::{Members, Unexpected},
    limits,
    list::HeldModule,
    permissions::{Ask, Came, CopyKey, Ids, Lane, Permissions, Tap, Trouble},
    rows::{ComputerName, ConfirmAll, HolderKey, Module, OtherRow, RowKey},
    sheet::{Ready, Sheet},
};

/// So many permissions can be confirmed with one press. A computer prepares no more in one call.
pub const MAX_CONFIRMED: usize = 64;

/// The feature that a computer wants to see in this call, too.
const FEATURE: &str = "permissions-sign";

/// Which preparation an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PrepareId(pub(crate) u64);

/// A call of `permissions.prepare` to be made. It changes nothing on the computer. Each has to come back in
/// [`Permissions::prepared`], once.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "the computer has to be asked"]
pub struct Prepare {
    /// For [`Permissions::prepared`].
    pub id: PrepareId,
    /// The computer to ask.
    pub computer: phone_merge::ComputerKey,
    /// The parameters, as JSON.
    pub params: String,
}

/// What follows from the end of a preparation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prepared {
    /// The list has to be read now.
    pub ask: Option<Ask>,
    /// Why the answer couldn't be read, for the record. It quotes nothing.
    pub unexpected: Option<Unexpected>,
}

/// A row that the person has pressed on and that can't be signed now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// The row, as it was when they pressed.
    pub row: OtherRow,
    /// Why.
    pub why: WhyLeftOut,
}

/// Why a row can't be signed now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyLeftOut {
    /// It's another one by now, or it's gone, or it doesn't wait any more.
    Changed,
    /// This module doesn't answer. It can be tried [again](Permissions::again).
    ModuleAway {
        /// The module.
        module: Arc<Module>,
        /// The computer on which it runs.
        computer: Arc<ComputerName>,
    },
    /// Only for a refusal: it's so new that its own computer hasn't signed it yet, which takes some seconds. After a moment it can be
    /// tried [again](Permissions::again).
    NotReady,
    /// Only for a refusal: it's dated ahead, because the device that signed it has a wrong clock. It counts all the same, and it can't be
    /// lifted before this moment. `None`: the computer didn't say when. Of several rows it's the latest moment.
    NotBefore(Option<Millis>),
    /// The computer can't do this with this module.
    NotPossible,
}

impl Lane {
    /// The module of this row doesn't answer.
    fn is_without(&self, one: &Pressed) -> WhyLeftOut {
        WhyLeftOut::ModuleAway {
            module: self.module_name(&one.key.module),
            computer: self.name.clone(),
        }
    }
}

/// A row on the computer that is asked, as it stood on the screen.
#[derive(Clone, Debug)]
pub(crate) struct Pressed {
    pub key: CopyKey,
    pub row: Arc<Held>,
    pub other: OtherRow,
    /// The person hasn't pressed on this one. It's a part of the same record as one of the others.
    comes_along: bool,
}

/// The part of a press that only one with a signature has.
#[derive(Clone, Debug)]
pub(crate) struct Signs {
    pub action: Action,
    /// Everything of this holder, as far as one press takes it. What that is, is said by the list that's read after the press.
    all_of: Option<HolderKey>,
    /// What is to be signed. All of it is on one computer.
    pub pressed: Vec<Pressed>,
    pub left_out: Vec<LeftOut>,
    /// How many records wait in all, after a press for all of them.
    pub waiting: Option<u32>,
    /// The call that is out.
    prepare: Option<PrepareId>,
    /// What has come back and can be signed.
    pub ready: Option<Box<Ready>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Action {
    Confirm,
    Lift,
}

#[derive(Serialize)]
struct Params<'a> {
    action: Action,
    #[serde(rename = "clientFeatures")]
    client_features: [&'a str; 1],
    targets: Vec<One<'a>>,
}

#[derive(Serialize)]
struct One<'a> {
    module: &'a str,
    id: &'a str,
    record_digest: &'a str,
}

/// What a computer says to a preparation.
enum Said {
    Records,
    /// It has refused these rows.
    Refused(Why, Vec<(String, String)>),
}

#[derive(Clone, Copy)]
enum Why {
    Changed,
    ModuleAway,
    NotReady,
    NotBefore(Option<Millis>),
    NotPossible,
}

impl Pressed {
    fn record(&self) -> &str {
        // Nothing gets here without one.
        self.row.signed_record().map_or("", |record| record)
    }
}

impl Signs {
    /// Takes the rows for which `is_it` is true, and all others of the same records: each record is signed as a whole.
    fn leave_out(
        &mut self,
        is_it: impl Fn(&Pressed) -> bool,
        why: impl Fn(&Pressed) -> WhyLeftOut,
    ) {
        let records: HashSet<Arc<str>> = (self.pressed.iter())
            .filter(|one| is_it(one))
            .filter_map(|one| one.row.signed_record().cloned())
            .collect();
        let left_out = (self.pressed).extract_if(.., |one| records.contains(one.record()));
        self.left_out.extend(left_out.map(|one| LeftOut {
            why: why(&one),
            row: one.other,
        }));
    }

    /// How many rows the person has pressed on, of those that are left.
    pub(crate) fn count_pressed(&self) -> usize {
        let pressed = self.pressed.iter().filter(|one| !one.comes_along);
        pressed.count()
    }

    fn params(&self) -> String {
        let mut records = HashSet::new();
        let is_too_many = self.pressed.len() > MAX_CONFIRMED;
        // One row is enough to name its record, but then the computer doesn't look at the others.
        let targets = (self.pressed.iter())
            .filter(|one| records.insert(one.record()) || !is_too_many)
            .map(|one| One {
                module: &one.key.module,
                id: &one.key.id,
                record_digest: one.record(),
            });
        let params = Params {
            action: self.action,
            client_features: [FEATURE],
            targets: targets.collect(),
        };
        serde_json::to_string(&params).expect("texts can always be written")
    }
}

impl Permissions {
    /// The person has tapped "Confirm…" at a computer of a row. That computer is read first. Then it has to prepare what is
    /// signed, see [`to_prepare`](Self::to_prepare), and [`asking`](Self::asking) has the sheet. Empty if it's not offered.
    ///
    /// What was allowed together is confirmed together, also when the person has tapped on one row of it.
    #[must_use = "the computer has to be asked"]
    pub fn press_confirm(&mut self, row: &RowKey, computer: &phone_merge::ComputerKey) -> Vec<Ask> {
        self.press = None;
        let copy = self.group(row).and_then(|(holder, group)| {
            let mut copies = group.copies.iter().filter(|copy| self.can_confirm(copy));
            let copy = copies.find(|copy| self.lanes[copy.lane].computer.key == *computer)?;
            Some(self.pressed(&holder.key, group, copy))
        });
        let Some(pressed) = copy else {
            return Vec::new();
        };
        let copies = vec![pressed.key.clone()];
        self.begin_signed(copies, Signs::new(Action::Confirm, None, vec![pressed]))
    }

    /// The person has tapped "Confirm all…" above the rows of this holder: the first [`MAX_CONFIRMED`] that wait on this
    /// computer. From here on it's the same as after [`press_confirm`](Self::press_confirm).
    #[must_use = "the computer has to be asked"]
    pub fn press_confirm_all(
        &mut self,
        holder: &HolderKey,
        computer: &phone_merge::ComputerKey,
    ) -> Vec<Ask> {
        self.press = None;
        let pressed = self.all_that_wait(holder, computer);
        // One of them is enough to know the computer. What there is to confirm is looked for in the next list.
        let copies = pressed.iter().map(|one| one.key.clone()).take(1).collect();
        self.begin_signed(
            copies,
            Signs::new(Action::Confirm, Some(holder.clone()), pressed),
        )
    }

    /// The person wants to try once more what has come to nothing: a computer didn't answer, or one of its modules. It begins
    /// with the reading of the list, like a new press on the same rows.
    #[must_use = "the computers have to be asked"]
    pub fn again(&mut self) -> Vec<Ask> {
        let Some(press) = self.press.take_if(|press| press.asking.is_an_end()) else {
            return Vec::new();
        };
        match press.signs {
            Some(mut signs) => {
                signs.left_out.clear();
                signs.pressed.clone_from(&press.first_pressed);
                signs.prepare = None;
                signs.waiting = None;
                self.begin_signed(press.copies, signs)
            }
            None => self.begin(press.copies, press.named),
        }
    }

    fn begin_signed(&mut self, copies: Vec<CopyKey>, signs: Signs) -> Vec<Ask> {
        let asks = self.begin(copies, None);
        if let Some(press) = &mut self.press {
            press.first_pressed.clone_from(&signs.pressed);
            press.signs = Some(signs);
        }
        asks
    }

    /// What has to be prepared by a computer now. It's to be asked for after each call that can have changed something, and
    /// each one is given once.
    #[must_use = "the computer has to be asked"]
    pub fn to_prepare(&mut self) -> Option<Prepare> {
        let prepare = self.prepare.take()?;
        // The person may have gone on to something else in between.
        let signs = self.press.as_ref()?.signs.as_ref()?;
        (signs.prepare == Some(prepare.id)).then_some(prepare)
    }

    /// How a preparation has ended.
    pub fn prepared(&mut self, id: PrepareId, came: Came<'_>) -> Prepared {
        let mut prepared = Prepared::default();
        let is_it = |signs: &Signs| signs.prepare == Some(id);
        let Some(press) =
            (self.press.as_mut()).filter(|press| press.signs.as_ref().is_some_and(is_it))
        else {
            // The person has gone on to something else.
            return prepared;
        };
        let Some(computer) = press.copies.first().map(|copy| copy.computer.clone()) else {
            return prepared;
        };
        let signs = press.signs.as_mut().expect("looked at above");
        signs.prepare = None;
        let name = |lanes: &[Lane]| {
            let lane = lanes.iter().find(|lane| lane.computer.key == computer);
            lane.map(|lane| lane.name.clone())
        };
        let Some(name) = name(&self.lanes) else {
            self.press = None;
            return prepared;
        };
        let why = match came {
            Came::Refused(_, why) => why.cloned(),
            _ => None,
        };
        let said = match came {
            Came::Answer(body) => read_prepared(body),
            Came::NoAnswer | Came::Refused("permissions_unavailable", _) => {
                press.asking = Asking::NoAnswer {
                    computer: name,
                    why,
                };
                return prepared;
            }
            Came::Refused("permissions_operator_required", _) => {
                press.asking = Asking::NotAllowed {
                    computer: name,
                    why,
                };
                return prepared;
            }
            Came::Refused(..) => {
                press.asking = Asking::CantSign {
                    computer: name,
                    why,
                };
                return prepared;
            }
        };
        match said {
            Err(unexpected) => {
                prepared.unexpected = Some(unexpected);
                press.asking = Asking::CantSign {
                    computer: name,
                    why: None,
                };
            }
            Ok(Said::Records) => {
                let signs = signs.clone();
                let Came::Answer(body) = came else {
                    return prepared;
                };
                let read = self.read_records(&signs, &computer, body);
                let id = QuestionId(self.next_number());
                let press = self.press.as_mut().expect("looked at above");
                match read {
                    Ok((sheet, ready)) => {
                        press.asking = Asking::Sign(Box::new(Sheet { id, ..sheet }));
                        if let Some(signs) = &mut press.signs {
                            signs.ready = Some(Box::new(ready));
                        }
                        // A list can have come while the computer has prepared it.
                        self.look_at_press();
                    }
                    Err(why) => {
                        press.asking = Asking::CantSign {
                            computer: name,
                            why: None,
                        };
                        prepared.unexpected = Some(Unexpected::new(why));
                    }
                }
            }
            Ok(Said::Refused(why, targets)) => {
                let before = signs.pressed.len();
                let lane = self.lanes.iter().find(|lane| lane.computer.key == computer);
                let away =
                    |one: &Pressed| lane.map_or(WhyLeftOut::Changed, |lane| lane.is_without(one));
                signs.leave_out(
                    |one| {
                        let mut targets = targets.iter();
                        targets.any(|(module, id)| *module == *one.key.module && *id == *one.key.id)
                    },
                    |one| match why {
                        Why::Changed => WhyLeftOut::Changed,
                        Why::ModuleAway => away(one),
                        Why::NotReady => WhyLeftOut::NotReady,
                        Why::NotBefore(moment) => WhyLeftOut::NotBefore(moment),
                        Why::NotPossible => WhyLeftOut::NotPossible,
                    },
                );
                if signs.pressed.len() == before {
                    // It speaks of something that nobody has asked for.
                    press.asking = Asking::CantSign {
                        computer: name,
                        why: None,
                    };
                    return prepared;
                }
                if signs.pressed.is_empty() {
                    press.asking = Asking::NothingLeft(signs.left_out.clone());
                }
                // Those that are left are the same ones that were pressed, also when more would wait by now.
                signs.all_of = None;
                prepared.ask = self.read_for_the_press(&computer);
            }
        }
        prepared
    }

    /// Reads the list once more for a press that goes on.
    fn read_for_the_press(&mut self, computer: &phone_merge::ComputerKey) -> Option<Ask> {
        let ask = self.ask(computer)?;
        if let Some(press) = &mut self.press {
            press.waits = vec![(computer.clone(), ask.id, false)];
        }
        Some(ask)
    }

    /// Whether this permission can be confirmed for this computer now.
    pub(crate) fn can_confirm(&self, copy: &Copy) -> bool {
        copy.carried.is_none()
            && copy.row.is_confirmable()
            && self.tap(copy).is_none_or(Tap::is_free)
            && !self.is_given(copy)
    }

    /// The computers on which several permissions of these can be confirmed.
    pub(crate) fn confirm_all(&self, groups: &[Group]) -> Vec<ConfirmAll> {
        let mut records: Vec<HashSet<&str>> = vec![HashSet::new(); self.lanes.len()];
        for copy in groups.iter().flat_map(|group| &group.copies) {
            if copy.row.waiting.is_some()
                && self.can_confirm(copy)
                && let Some(record) = copy.row.signed_record()
            {
                records[copy.lane].insert(record);
            }
        }
        (self.lanes.iter().zip(records))
            .filter(|(_, records)| records.len() > 1)
            .map(|(lane, records)| ConfirmAll {
                computer: lane.name.clone(),
                count: u32::try_from(records.len()).unwrap_or(u32::MAX),
            })
            .collect()
    }

    fn pressed(&self, holder: &HolderKey, group: &Group, copy: &Copy) -> Pressed {
        Pressed {
            key: self.copy_key(copy),
            row: copy.row.clone(),
            other: self.other_row(holder, group, Ids::OfThePairing),
            comes_along: false,
        }
    }

    /// The first ones of a holder that wait on this computer, the broad ones first and then by name.
    fn all_that_wait(
        &self,
        holder: &HolderKey,
        computer: &phone_merge::ComputerKey,
    ) -> Vec<Pressed> {
        let mut records = HashSet::new();
        let its = self.holders.iter().find(|one| one.row.key == *holder);
        let groups = its.iter().flat_map(|its| &its.groups);
        let waiting = groups.filter_map(|group| {
            let mut copies = group.copies.iter();
            let copy = copies.find(|copy| self.lanes[copy.lane].computer.key == *computer)?;
            if !self.can_confirm(copy) {
                return None;
            }
            let record = copy.row.signed_record()?;
            if !records.contains(record) {
                if records.len() == MAX_CONFIRMED {
                    return None;
                }
                records.insert(record.clone());
            }
            Some(self.pressed(holder, group, copy))
        });
        waiting.collect()
    }

    /// Adds the other rows of the same records, whoever holds them.
    fn with_the_rest(&self, pressed: Vec<Pressed>, lane: &Lane) -> Vec<Pressed> {
        let records: HashSet<&str> = pressed.iter().map(Pressed::record).collect();
        let is_there = |key: &CopyKey| pressed.iter().any(|one| one.key == *key);
        let mut rest = Vec::new();
        for holder in &self.holders {
            for group in &holder.groups {
                for copy in &group.copies {
                    let is_its = copy
                        .row
                        .signed_record()
                        .is_some_and(|its| records.contains(&**its));
                    if is_its
                        && self.lanes[copy.lane].computer.key == lane.computer.key
                        && self.can_confirm(copy)
                        && !is_there(&self.copy_key(copy))
                    {
                        rest.push(Pressed {
                            comes_along: true,
                            ..self.pressed(&holder.row.key, group, copy)
                        });
                    }
                }
            }
        }
        let mut all = pressed.clone();
        all.extend(rest);
        all
    }

    /// Looks how far a press is that needs a signature. `is_ready` says that the list for it is there.
    pub(crate) fn next_signed(
        &self,
        press: &Press,
        signs: &Signs,
        is_ready: bool,
        is_there: &dyn Fn(&Lane) -> bool,
    ) -> Next {
        if matches!(press.asking, Asking::Sign(_)) {
            return self.is_still_right(press, signs);
        }
        if press.asking != Asking::Reading {
            // What stands there is the end of it.
            return Next::Stays;
        }
        let lane = (press.copies.first()).and_then(|copy| self.lane(&copy.computer));
        let Some(lane) = lane else {
            return Next::Closes(Vec::new());
        };
        if signs.prepare.is_some() || !is_ready {
            return Next::Shows(Asking::Reading);
        }
        let (computer, why) = (lane.name.clone(), lane.why.clone());
        let shows = Next::Shows;
        if !is_there(lane) {
            return shows(match lane.trouble {
                Some(Trouble::NotAllowed) => Asking::NotAllowed { computer, why },
                _ => Asking::NoAnswer { computer, why },
            });
        }
        let mut signs = signs.clone();
        if let Some(holder) = &signs.all_of {
            signs.pressed = self.all_that_wait(holder, &lane.computer.key);
            let page = self.holders.iter().find(|one| one.row.key == *holder);
            let all = page.map_or_else(Vec::new, |page| self.confirm_all(&page.groups));
            let its = all.iter().find(|one| one.computer.key == lane.computer.key);
            signs.waiting = its.map(|one| one.count);
        }
        let is_unread = |one: &Pressed| {
            let module = lane.module(&one.key.module);
            match lane.find(&one.key.module, &one.key.id) {
                Some((_, is_old)) => is_old,
                None => !module.is_some_and(HeldModule::is_proof),
            }
        };
        signs.leave_out(is_unread, |one| lane.is_without(one));
        let is_other = |one: &Pressed| {
            let found = lane.find(&one.key.module, &one.key.id);
            found.is_none_or(|(row, _)| !row.is_still(&one.row))
        };
        signs.leave_out(is_other, |_| WhyLeftOut::Changed);
        if signs.pressed.is_empty() {
            return shows(Asking::NothingLeft(signs.left_out));
        }
        if signs.action == Action::Confirm {
            signs.pressed = self.with_the_rest(signs.pressed, lane);
        }
        Next::Prepares(Box::new(signs))
    }

    /// The person reads the sheet, and a list may have come. What another device or a computer has changed meanwhile isn't
    /// signed any more. What a list only can't say at the moment changes nothing.
    fn is_still_right(&self, press: &Press, signs: &Signs) -> Next {
        let lane = (press.copies.first()).and_then(|copy| self.lane(&copy.computer));
        let Some(lane) = lane else {
            return Next::Closes(Vec::new());
        };
        let is_other = |one: &Pressed| match lane.find(&one.key.module, &one.key.id) {
            Some((_, true)) => false,
            Some((row, false)) => !row.is_still(&one.row),
            None => (lane.module(&one.key.module)).is_some_and(HeldModule::is_proof),
        };
        if !signs.pressed.iter().any(is_other) {
            return self.is_still_true(press, signs);
        }
        let mut signs = signs.clone();
        signs.leave_out(is_other, |_| WhyLeftOut::Changed);
        Next::Shows(Asking::NothingLeft(signs.left_out))
    }

    /// A refusal of several computers is lifted for all of them at once, so there's nothing to ask before the sheet. Of the
    /// computers that have it, the one that has answered first has the best connection.
    pub(crate) fn lifts(
        &self,
        holder: &HolderKey,
        group: &Group,
        is_there: &dyn Fn(&Lane) -> bool,
    ) -> Next {
        let there = (group.copies.iter())
            .filter(|copy| self.can_revoke(copy) && is_there(&self.lanes[copy.lane]));
        match there.min_by_key(|copy| self.lanes[copy.lane].answered) {
            Some(copy) => {
                let pressed = vec![self.pressed(holder, group, copy)];
                Next::Prepares(Box::new(Signs::new(Action::Lift, None, pressed)))
            }
            None => Next::Closes(Vec::new()),
        }
    }

    /// Everything is known that the computer has to know.
    pub(crate) fn prepares(&mut self, mut signs: Signs) {
        let id = PrepareId(self.next_number());
        let Some(first) = signs.pressed.first() else {
            return;
        };
        self.prepare = Some(Prepare {
            id,
            computer: first.key.computer.clone(),
            params: signs.params(),
        });
        signs.prepare = Some(id);
        if let Some(press) = &mut self.press {
            press.asking = Asking::Reading;
            press.copies = signs.pressed.iter().map(|one| one.key.clone()).collect();
            if press.first_pressed.is_empty() {
                press.first_pressed.clone_from(&signs.pressed);
            }
            press.signs = Some(signs);
        }
    }
}

impl Signs {
    fn new(action: Action, all_of: Option<HolderKey>, pressed: Vec<Pressed>) -> Self {
        Self {
            action,
            all_of,
            pressed,
            left_out: Vec::new(),
            waiting: None,
            prepare: None,
            ready: None,
        }
    }
}

fn read_prepared(body: &[u8]) -> Result<Said, Unexpected> {
    let members = Members::of_answer(body)?;
    if members.has("records") && !members.has("outcome") {
        return Ok(Said::Records);
    }
    if members.text("outcome").as_deref() != Some("refused") {
        return Err(Unexpected::new("neither `records` nor a refusal"));
    }
    let why = match members.text("code").as_deref() {
        Some("row_changed") => Why::Changed,
        Some("module_unreachable") => Why::ModuleAway,
        Some("record_not_ready") => Why::NotReady,
        Some("dated_ahead") => Why::NotBefore(members.number("from_ms")),
        Some("not_a_provider") => Why::NotPossible,
        _ => return Err(Unexpected::new("a refusal with an unknown `code`")),
    };
    let sent = (members.list("targets"))
        .filter(|targets| targets.len() <= limits::TARGETS)
        .ok_or_else(|| Unexpected::new("the refusal names no `targets`"))?;
    let targets: Option<Vec<(String, String)>> = (sent.into_iter())
        .map(|raw| {
            let one = Members::of(raw)?;
            Some((one.text("module")?, one.text("id")?))
        })
        .collect();
    let targets = targets.ok_or_else(|| Unexpected::new("a target of the refusal is unclear"))?;
    Ok(Said::Refused(why, targets))
}
