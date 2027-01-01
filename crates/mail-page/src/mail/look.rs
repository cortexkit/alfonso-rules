//! What each computer says for itself: how its checks go, and which addresses it has.

use std::collections::BTreeSet;

use super::{Asks, Mail, Watching};
use crate::{
    Private,
    again::LOOK_AGAIN,
    facts::{
        self, Address, Addresses, Assignment, Availability, Fonso, Looked, Revision,
        SavedAssignment, Source, SourceRows, WhyNot, decimal,
    },
    given::{Lost, Steady},
    orders::Do,
    wire::{self, GapSeen, SourceCall},
};

/// How one address stands, as the computer that looks has said it.
pub(super) struct Look {
    pub computer: String,
    pub source: Source,
    key: Revision,
    pub wanted: bool,
    said: Option<Result<wire::SourceState, Failed>>,
}

/// An answer that says nothing. `again` is when it's asked once more, and nothing while that is under way.
#[derive(Clone, Copy)]
pub(super) struct Failed {
    why: Why,
    again: Option<Steady>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Why {
    MailClosed,
    NotAllowed,
    Other,
}

impl Look {
    pub fn again(&self) -> Option<Steady> {
        self.said.as_ref()?.as_ref().err()?.again
    }
}

/// The addresses of one source on one computer. They're forgotten with the list to pick from.
#[derive(Default)]
pub(super) struct List {
    wanted: bool,
    said: Option<Result<wire::Addresses, Failed>>,
}

impl List {
    pub fn again(&self) -> Option<Steady> {
        self.said.as_ref()?.as_ref().err()?.again
    }
}

/// The list to pick from, as long as it's open or an address from it is.
#[derive(Default)]
pub(super) struct Picker {
    pub query: Private,
    pub is_touched: bool,
    /// What stands there. Under a finger it stays as it is.
    pub shown: Vec<Shown>,
}

pub(super) struct Shown {
    pub address: Address,
    pub account: Option<Private>,
    pub why_not: Option<WhyNot>,
}

/// Why the addresses of some computers don't stand in the list.
#[derive(Default)]
pub(super) struct Missing {
    pub not_answering: Vec<facts::Computer>,
    pub mail_closed: Vec<facts::Computer>,
    pub not_allowed: Vec<facts::Computer>,
    pub incomplete: Vec<facts::Computer>,
    pub is_reading: bool,
}

const SOURCES: [Source; 2] = [Source::Gmail, Source::AppleMail];

impl Mail {
    fn is_asked(&self, asks: &Asks, computer: &str) -> bool {
        self.flights
            .values()
            .any(|flight| flight.asks == *asks && flight.computer == computer)
    }

    /// Asks each computer for what only that one can say.
    pub(super) fn ask_sources(&mut self, out: &mut Vec<Do>) {
        let now = self.now.steady;
        if self.is_open
            && let Some(rows) = self.looked_at()
        {
            self.looks.retain(|id, look| {
                rows.iter().any(|row| {
                    row.key.assignment_id == *id
                        && row.key == look.key
                        && row.mailbox.computer.id == look.computer
                })
            });
            for row in rows {
                let computer = &row.mailbox.computer.id;
                let source = row.mailbox.source;
                if !self.can(computer, SourceCall::State, source) {
                    continue;
                }
                let id = row.key.assignment_id.clone();
                let asks = Asks::Look(id.clone());
                let look = self.looks.entry(id).or_insert_with(|| Look {
                    computer: computer.clone(),
                    source,
                    key: row.key.clone(),
                    wanted: true,
                    said: None,
                });
                let wanted = look.wanted || look.again().is_some_and(|again| now >= again);
                let Some(request) = row.key.source_request().filter(|_| wanted) else {
                    continue;
                };
                look.wanted = false;
                if let Some(Err(failed)) = &mut look.said {
                    failed.again = None;
                }
                // An answer that is still on its way can be from before the change. Until now it was better than nothing.
                self.flights.retain(|_, flight| flight.asks != asks);
                self.send(computer, request.request(source.provider()), asks, out);
            }
        }
        if self.picker.is_none() {
            return;
        }
        let all = self.given_lists();
        self.lists.retain(|key, _| all.contains(key));
        for (computer, source) in all {
            let asks = Asks::List(source);
            let is_asked = self.is_asked(&asks, &computer);
            let list = self
                .lists
                .entry((computer.clone(), source))
                .or_insert_with(|| List {
                    wanted: true,
                    said: None,
                });
            if !list.wanted && list.again().is_none_or(|again| now < again) {
                continue;
            }
            list.wanted = false;
            if let Some(Err(failed)) = &mut list.said {
                failed.again = None;
            }
            if !is_asked {
                self.send(
                    &computer,
                    wire::addresses_request(source.provider()),
                    asks,
                    out,
                );
            }
        }
    }

    /// The addresses whose computers are asked how they stand. While the shared list is being read, that waits for it. If nobody can give that list,
    /// each computer can still say how its own check goes.
    fn looked_at(&self) -> Option<Vec<SavedAssignment>> {
        (self.current().is_some() || self.registry.computer.is_none())
            .then(|| self.own.as_ref().map(|own| own.all.rows.clone()))
            .flatten()
    }

    fn can(&self, computer: &str, call: SourceCall, source: Source) -> bool {
        self.computer(computer)
            .is_some_and(|one| one.answers && one.offers(call.of(source.provider())))
    }

    fn given_lists(&self) -> BTreeSet<(String, Source)> {
        self.computers
            .iter()
            .filter(|one| one.answers)
            .flat_map(|one| {
                SOURCES
                    .into_iter()
                    .filter(|source| one.gives(*source))
                    .map(|source| (one.key.clone(), source))
            })
            .collect()
    }

    /// Everything that the open page has to hear of.
    pub(super) fn watched(&self) -> BTreeSet<Watching> {
        if !self.is_open {
            return BTreeSet::new();
        }
        let registry = self.registry.computer.clone().map(|computer| Watching {
            computer,
            source: None,
        });
        let rows = self
            .looked_at()
            .into_iter()
            .flatten()
            .map(|row| (row.mailbox.computer.id, row.mailbox.source));
        let lists = self.picker.iter().flat_map(|_| self.lists.keys().cloned());
        let sources = rows
            .chain(lists)
            .filter(|(computer, source)| self.can(computer, SourceCall::Watch, *source))
            .map(|(computer, source)| Watching {
                computer,
                source: Some(source),
            });
        registry.into_iter().chain(sources).collect()
    }

    pub(super) fn looked(&mut self, id: &str, answer: Result<Vec<u8>, Lost>) {
        let Some(look) = self.looks.get(id) else {
            return;
        };
        let row = self.own.as_ref().and_then(|own| own.all.get(id));
        let read = answer.map(|body| wire::decode::<wire::SourceState>(&body));
        let is_older = matches!(
            &read,
            Ok(Err(wire::Error::Refused(refusal)))
                if refusal.code == wire::RefusalCode::NotCurrent
        );
        let said = read
            .ok()
            .and_then(Result::ok)
            .filter(|state| {
                // It has to be about this very state of the assignment.
                row.is_some_and(|row| {
                    facts::check(&look.key, state.clone(), &row.mailbox, &self.called()).is_some()
                })
            })
            .ok_or(Failed {
                why: Why::Other,
                again: Some(self.now.steady.saturating_add(LOOK_AGAIN)),
            });
        if let Some(look) = self.looks.get_mut(id) {
            look.said = Some(said);
        }
        if self.gap_seen.as_ref().is_some_and(|(seen, _)| seen == id) {
            self.gap_seen = None;
        }
        if is_older {
            self.ask_own_again();
        }
    }

    pub(super) fn listed(&mut self, computer: &str, source: Source, answer: Result<Vec<u8>, Lost>) {
        let again = Some(self.now.steady.saturating_add(LOOK_AGAIN));
        let Some(list) = self.lists.get_mut(&(computer.to_owned(), source)) else {
            return;
        };
        let other = Why::Other;
        let said = match answer.map(|body| wire::decode::<wire::Addresses>(&body)) {
            Ok(Ok(all)) if Source::from(all.source) == source => Ok(all),
            Ok(Err(wire::Error::Refused(refusal))) => {
                Err(match refusal.detail.and_then(|detail| detail.reason) {
                    Some(wire::Reason::MailClosed) => Why::MailClosed,
                    Some(wire::Reason::PermissionMissing) => Why::NotAllowed,
                    _ => other,
                })
            }
            _ => Err(other),
        };
        list.said = Some(said.map_err(|why| Failed { why, again }));
    }

    pub(super) fn read_lists_again(&mut self, which: impl Fn(&(String, Source)) -> bool) {
        for (key, list) in &mut self.lists {
            if which(key) {
                list.wanted = true;
            }
        }
        self.flights.retain(|_, flight| match flight.asks {
            Asks::List(source) => !which(&(flight.computer.clone(), source)),
            _ => true,
        });
    }

    /// Everything that only the list to pick from needed is forgotten.
    pub(super) fn leave_picker(&mut self) {
        self.picker = None;
        self.lists.clear();
        self.fleet = None;
        self.flights
            .retain(|_, flight| !matches!(flight.asks, Asks::List(_) | Asks::Fleet));
    }

    fn rows_of(&self, computer: &str, source: Source) -> Option<SourceRows> {
        let list = self.lists.get(&(computer.to_owned(), source))?;
        let all = list.said.as_ref()?.as_ref().ok()?;
        Some(facts::addresses(
            all.clone(),
            &facts::Names::computer(&self.called(), computer),
        ))
    }

    /// The list to pick from as it's known now, whatever stands under a finger.
    pub(super) fn addresses(&self) -> Addresses {
        let names = self.called();
        let owners = self
            .fleet
            .as_ref()
            .filter(|(from, _)| Some(from) == self.registry.computer.as_ref())
            .and_then(|(_, fleet)| facts::owners(fleet.clone(), &names))
            .unwrap_or_default();
        // What this Fonso has is known from its own list, too.
        let own = self.current().map(|own| &own.all);
        let mut all = Addresses::default();
        for (computer, source) in self.lists.keys() {
            let Some(rows) = self.rows_of(computer, *source) else {
                continue;
            };
            // Nobody is sent to Gmail as long as Gmail has nothing to give there.
            let gmail_gives = self
                .computer(computer)
                .is_some_and(|one| one.gives(Source::Gmail))
                && !self
                    .rows_of(computer, Source::Gmail)
                    .is_some_and(|gmail| gmail.not_yet);
            all.rows.extend(rows.rows.into_iter().map(|mut row| {
                if row.availability == Availability::UseGmail && !gmail_gives {
                    row.availability = Availability::NotYet;
                }
                let address = &row.mailbox.address;
                row.owner = owners
                    .get(&address.to_ascii_lowercase())
                    .cloned()
                    .or_else(|| {
                        let own = own?
                            .rows
                            .iter()
                            .find(|one| one.mailbox.address.eq_ignore_ascii_case(address))?;
                        Some(facts::Owner {
                            fonso: self.fonso.clone(),
                            assignment: own.key.clone(),
                        })
                    });
                row
            }));
        }
        all.sort();
        all
    }

    /// Lets the list to pick from follow what is known, unless a finger is on it.
    pub(super) fn show_picker(&mut self) {
        if self.picker.as_ref().is_none_or(|picker| picker.is_touched) {
            return;
        }
        let all = self.addresses();
        let home = self.home();
        let shown = all
            .rows
            .iter()
            .map(|row| Shown {
                account: all.same_address_account(row).cloned(),
                why_not: all.why_not(row, &self.fonso.id, home.as_ref()),
                address: row.clone(),
            })
            .collect();
        if let Some(picker) = &mut self.picker {
            picker.shown = shown;
        }
    }

    /// The computers whose addresses don't stand in the list to pick from, by the reason.
    pub(super) fn missing(&self) -> Missing {
        let names = self.called();
        let mut missing = Missing::default();
        for one in &self.computers {
            let named = || facts::Names::computer(&names, &one.key);
            if !one.answers {
                // One whose catalog was never read can have some.
                if one.parts.is_empty() || SOURCES.into_iter().any(|source| one.gives(source)) {
                    missing.not_answering.push(named());
                }
                continue;
            }
            for source in SOURCES.into_iter().filter(|source| one.gives(*source)) {
                let list = self.lists.get(&(one.key.clone(), source));
                let to = match list.and_then(|list| list.said.as_ref()) {
                    None => {
                        missing.is_reading = true;
                        continue;
                    }
                    Some(Ok(_)) => {
                        if !self
                            .rows_of(&one.key, source)
                            .is_some_and(|rows| rows.is_incomplete)
                        {
                            continue;
                        }
                        &mut missing.incomplete
                    }
                    Some(Err(failed)) => match failed.why {
                        Why::MailClosed => &mut missing.mail_closed,
                        Why::NotAllowed => &mut missing.not_allowed,
                        Why::Other => &mut missing.incomplete,
                    },
                };
                if !to.iter().any(|held: &facts::Computer| held.id == one.key) {
                    to.push(named());
                }
            }
        }
        missing
    }

    /// An address that the Fonso has, with what its computer says about it.
    pub(super) fn assignment(&self, row: &SavedAssignment) -> Assignment {
        let is_current = self.current().is_some();
        let computer = &row.mailbox.computer.id;
        let check = self
            .looks
            .get(&row.key.assignment_id)
            .and_then(|look| look.said.as_ref())
            .map(|said| {
                said.as_ref().ok().and_then(|state| {
                    facts::check(&row.key, state.clone(), &row.mailbox, &self.called())
                })
            });
        let looked = if !self.answers(computer) {
            Looked::NotAnswering
        } else if is_current && !self.can(computer, SourceCall::State, row.mailbox.source) {
            Looked::TooOld
        } else {
            match &check {
                None => Looked::Asked,
                Some(None) => Looked::Failed,
                Some(Some(check)) => Looked::Said(check),
            }
        };
        row.join(looked, is_current)
    }

    /// The person has looked into the mailbox themselves. Exactly the warning that stood there goes.
    pub(super) fn saw_gap(&mut self, key: &Revision, gap: String, out: &mut Vec<Do>) {
        let Some(row) = self
            .current()
            .and_then(|own| own.all.get(&key.assignment_id))
            .filter(|row| row.key == *key)
        else {
            return;
        };
        let source = row.mailbox.source;
        let computer = row.mailbox.computer.id.clone();
        let Some(expected_revision) = decimal(key) else {
            return;
        };
        let request = GapSeen {
            assignment_id: key.assignment_id.clone(),
            expected_revision,
            gap_id: gap.clone(),
        };
        self.refused = None;
        self.gap_seen = Some((key.assignment_id.clone(), gap));
        self.send(
            &computer,
            request.request(source.provider()),
            Asks::GapSeen,
            out,
        );
    }

    pub(super) fn can_see_gap(&self, row: &SavedAssignment) -> bool {
        self.can(
            &row.mailbox.computer.id,
            SourceCall::GapSeen,
            row.mailbox.source,
        )
    }

    pub(super) fn gap_was_seen(&mut self, computer: &str, answer: Result<Vec<u8>, Lost>) {
        let read = answer.map(|body| wire::decode::<wire::GapAcknowledged>(&body));
        match &read {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => {
                let names = self.called();
                let asked = facts::Names::computer(&names, computer);
                self.refused = Some(facts::refusal(error, &asked, &names));
            }
            // It may have worked. What the computer says next shows it.
            Err(_) => {}
        }
        let is_done = matches!(read, Ok(Ok(_)));
        if let Some(look) = self
            .gap_seen
            .as_ref()
            .and_then(|(id, _)| self.looks.get_mut(id))
        {
            look.wanted = true;
        }
        if !is_done {
            self.gap_seen = None;
        }
    }

    /// The Fonso that has an address from the list, if it isn't this one.
    pub(super) fn other_owner(&self, address: &Address) -> Option<Fonso> {
        address
            .owner
            .as_ref()
            .map(|owner| owner.fonso.clone())
            .filter(|owner| owner.id != self.fonso.id)
    }
}
