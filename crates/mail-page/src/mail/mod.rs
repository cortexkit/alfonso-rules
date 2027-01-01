//! The machine behind the pages: events go in, orders come out.
//!
//! Every event goes the same way: it changes what is known, then everything that follows from that is settled in one place. That's where
//! questions are asked, watches opened and closed, and where a page gets a new number once it says something else.

mod change;
mod look;
mod view;

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use sentences::Millis;

use crate::{
    Private,
    again::{self, ANSWER},
    facts::{self, Assignments, Fonso, Names, Source},
    given::{Computer, Event, Lost, Now, On, Standing, Steady, Watched},
    kept,
    orders::Do,
    page::{AddressKey, BoxesKey, Page, Row, What},
    wire::{self, Request, Scope},
};
use change::{Editor, Sent};
use look::{List, Look, Picker};
use view::Stands;

/// The Mail page of one Fonso. Keep it as long as the Fonso's page can be seen, and after that as long as a change is under way.
pub struct Mail {
    fonso: Fonso,
    on: On,
    now: Now,
    computers: Vec<Computer>,
    home: Option<String>,
    agents: Vec<Fonso>,
    standing: BTreeMap<String, Standing>,
    is_open: bool,
    /// The last number that an order has.
    number: u64,
    flights: BTreeMap<u64, Flight>,
    watches: BTreeMap<Watching, Watch>,
    registry: Registry,
    own: Option<Own>,
    /// Who has which address, and the computer that says so. Only while the list to pick from is needed.
    fleet: Option<(String, wire::Assignments)>,
    wants_fleet: bool,
    looks: BTreeMap<String, Look>,
    lists: BTreeMap<(String, Source), List>,
    picker: Option<Picker>,
    editor: Option<Editor>,
    sent: Option<Sent>,
    /// What became of a change whose page is closed.
    refused: Option<facts::Refusal>,
    /// The assignment and its warning that the person has acknowledged, until the computer has said how it stands now.
    gap_seen: Option<(String, String)>,
    /// The number of the page on top. Every button carries it.
    page: u64,
    stands: Option<Stands>,
    /// The number of the boxes that were shown last.
    boxes: u64,
}

/// An order without an answer so far.
struct Flight {
    asks: Asks,
    computer: String,
    until: Steady,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Asks {
    Own,
    Fleet,
    Look(String),
    List(Source),
    /// The review for which nobody has pressed. It's never committed.
    Early,
    Review,
    Commit,
    Result,
    GapSeen,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Watching {
    computer: String,
    /// `None`: who has which address.
    source: Option<Source>,
}

struct Watch {
    number: Option<u64>,
    /// When to open it again, after it has ended.
    again: Steady,
    failures: u32,
}

/// The one computer that is asked for everything that all of them share. A review only counts where it was made, so it's the same one for a
/// whole change.
#[derive(Default)]
struct Registry {
    computer: Option<String>,
    /// These couldn't give a current list in this round. A round begins when Mail is opened, when a computer or the connection comes back, or
    /// after a pause once all have failed.
    tried: BTreeSet<String>,
    /// When the next round begins, after all have failed.
    again: Option<Steady>,
    rounds: u32,
    /// The list has to be read again, though what is there still counts until then.
    wants_own: bool,
}

/// What the Fonso has.
struct Own {
    all: Assignments,
    at: Millis,
    /// The number of the order that has brought it.
    number: u64,
    /// The computer that has said it, as long as that counts as what is true now.
    from: Option<String>,
}

/// What the app calls computers and Fonsos.
struct Called<'a> {
    fonso: &'a Fonso,
    agents: &'a [Fonso],
    computers: &'a [Computer],
}

/// Enough to tell two computers of the same name apart.
const MARK: usize = 4;

impl Names for Called<'_> {
    fn computer(&self, id: &str) -> facts::Computer {
        let found = self.computers.iter().find(|one| one.key == id);
        let name = found.map(|one| one.name.clone()).unwrap_or_default();
        let is_twice = found.is_some()
            && self
                .computers
                .iter()
                .any(|one| one.key != id && one.name.trim() == name.trim());
        facts::Computer {
            id: id.to_owned(),
            name,
            mark: is_twice.then(|| id.chars().take(MARK).collect()),
            here: false,
        }
    }

    fn fonso(&self, id: &str) -> Fonso {
        std::iter::once(self.fonso)
            .chain(self.agents)
            .find(|one| one.id == id)
            .cloned()
            .unwrap_or_else(|| Fonso {
                id: id.to_owned(),
                name: Private::default(),
            })
    }
}

impl Mail {
    /// The Mail page of this Fonso, closed and without anything in it.
    pub fn new(fonso: Fonso, on: On) -> Self {
        Self {
            fonso,
            on,
            now: Now::default(),
            computers: Vec::new(),
            home: None,
            agents: Vec::new(),
            standing: BTreeMap::new(),
            is_open: false,
            number: 0,
            flights: BTreeMap::new(),
            watches: BTreeMap::new(),
            registry: Registry::default(),
            own: None,
            fleet: None,
            wants_fleet: false,
            looks: BTreeMap::new(),
            lists: BTreeMap::new(),
            picker: None,
            editor: None,
            sent: None,
            refused: None,
            gap_seen: None,
            page: 0,
            stands: None,
            boxes: 0,
        }
    }

    /// Something has happened. What comes back is done in this order.
    pub fn handle(&mut self, now: Now, event: Event) -> Vec<Do> {
        self.now = now;
        let mut out = Vec::new();
        self.take(event, &mut out);
        self.expire(&mut out);
        self.settle(&mut out);
        out
    }

    /// The row on the Fonso's page. It's there if some computer has everything for it. If none answers, it's there for what was read before, so that
    /// a person without a connection can still look at it.
    pub fn row(&self) -> Row {
        let answers = self.computers.iter().any(|one| one.answers);
        Row {
            is_shown: self.computers.iter().any(Computer::serves)
                || (!answers && self.own.is_some()),
            addresses: self.own.as_ref().map(|own| own.all.rows.len()),
        }
    }

    /// The page on top, or `None` while Mail is closed.
    pub fn page(&self) -> Option<Page> {
        self.is_open.then(|| self.build(self.page))
    }

    /// The computer that is asked for a change. Read `callosum.approval_key_standing` there, whenever this is another one and whenever Mail is
    /// opened, and hand it in with [`Event::Standing`].
    pub fn asks(&self) -> Option<&str> {
        self.registry.computer.as_deref()
    }

    /// The device on which the page stands.
    pub fn on(&self) -> On {
        self.on
    }

    /// Whether a change is still on its way, or somebody is still asked what became of it. Then an app keeps this, also if nobody looks at the
    /// Fonso any more. Once nobody could say it, nothing more happens by itself, and the list says what is true when Mail is opened anew.
    pub fn is_changing(&self) -> bool {
        self.stage()
            .is_some_and(|stage| stage != change::Stage::Unknown)
    }

    /// When to hand in [`Event::Woke`], if nothing else happens before.
    pub fn wakes_at(&self) -> Option<Steady> {
        let flights = self.flights.values().map(|flight| flight.until);
        let open = self.is_open.then(|| {
            let round = self
                .registry
                .again
                .filter(|_| self.computers.iter().any(Computer::serves));
            let watches = self
                .watches
                .values()
                .filter(|watch| watch.number.is_none())
                .map(|watch| watch.again);
            let looks = self.looks.values().filter_map(Look::again);
            let lists = self.lists.values().filter_map(List::again);
            // What is due and couldn't be done waits for something else, such as a computer that comes back.
            let now = self.now.steady;
            round
                .into_iter()
                .chain(watches)
                .chain(looks)
                .chain(lists)
                .filter(move |at| *at > now)
        });
        flights
            .chain(open.into_iter().flatten())
            .chain(self.sent_wakes_at())
            .min()
    }

    fn called(&self) -> Called<'_> {
        Called {
            fonso: &self.fonso,
            agents: &self.agents,
            computers: &self.computers,
        }
    }

    fn computer(&self, key: &str) -> Option<&Computer> {
        self.computers.iter().find(|one| one.key == key)
    }

    fn answers(&self, key: &str) -> bool {
        self.computer(key).is_some_and(|one| one.answers)
    }

    fn home(&self) -> Option<facts::Computer> {
        self.home
            .as_deref()
            .map(|home| self.called().computer(home))
    }

    /// What the Fonso has, if a computer that answers has said so since nothing better was known.
    fn current(&self) -> Option<&Own> {
        self.own
            .as_ref()
            .filter(|own| own.from.is_some() && own.from == self.registry.computer)
    }

    fn take(&mut self, event: Event, out: &mut Vec<Do>) {
        match event {
            Event::Computers(all) => self.meet(all, out),
            Event::Home(home) => self.home = home,
            Event::Named { agents } => {
                if let Some(own) = agents.iter().find(|one| one.id == self.fonso.id) {
                    self.fonso = own.clone();
                }
                self.agents = agents;
                self.call_again();
            }
            Event::Standing { computer, standing } => {
                self.standing.insert(computer, standing);
            }
            Event::Kept(text) => self.bring_back(text.as_deref(), out),
            Event::Opened => self.open(),
            Event::Back => self.back(out),
            Event::Closed => self.close(),
            Event::Woke => {}
            Event::Online => self.read_everything(),
            Event::Answer { number, answer } => self.answered(number, answer, out),
            Event::Changed(watched) => self.changed(watched),
            Event::Pressed(key) => {
                let works = self.page().is_some_and(|page| {
                    page.buttons()
                        .into_iter()
                        .any(|button| button.key == key && button.works && !button.waits)
                });
                if works {
                    self.pressed(key.what, out);
                }
            }
            Event::Picked(key) => self.picked(&key),
            Event::Searched(text) => {
                if let Some(picker) = self.picker.as_mut().filter(|_| self.editor.is_none()) {
                    picker.query = text.into();
                }
            }
            Event::Touching(touches) => {
                if let Some(picker) = &mut self.picker {
                    picker.is_touched = touches;
                }
            }
            Event::AddRule(field) => self.edit(|draft| draft.add(field)),
            Event::RemoveRule(field) => self.edit(|draft| draft.remove(field)),
            Event::TypedFrom(text) => {
                self.edit(|draft| draft.type_from(&text, facts::LIMITS));
            }
            Event::EndedFrom => self.edit(|draft| draft.end_from(facts::LIMITS)),
            Event::RemoveFrom(address) => self.edit(|draft| draft.remove_from(&address)),
            Event::TypedSubject(text) => self.edit(|draft| draft.type_subject(&text)),
            Event::SawEnd(BoxesKey(key)) => {
                if key == self.boxes
                    && let Some(editor) = &mut self.editor
                {
                    editor.saw_end();
                }
            }
        }
    }

    /// The list of computers is another one. Whatever was asked from one that doesn't answer any more has no answer now.
    fn meet(&mut self, all: Vec<Computer>, out: &mut Vec<Do>) {
        let before = std::mem::replace(&mut self.computers, all);
        let gone: Vec<String> = before
            .iter()
            .filter(|one| one.answers && !self.answers(&one.key))
            .map(|one| one.key.clone())
            .collect();
        let came: Vec<String> = self
            .computers
            .iter()
            .filter(|one| {
                one.answers && !before.iter().any(|old| old.key == one.key && old.answers)
            })
            .map(|one| one.key.clone())
            .collect();
        for key in gone {
            let lost: Vec<u64> = self
                .flights
                .iter()
                .filter(|(_, flight)| flight.computer == key)
                .map(|(number, _)| *number)
                .collect();
            for number in lost {
                self.answered(number, Err(Lost::MayHaveArrived), out);
            }
            self.watches.retain(|what, watch| {
                let stays = what.computer != key;
                if !stays && let Some(number) = watch.number {
                    out.push(Do::Unwatch { number });
                }
                stays
            });
            self.looks.retain(|_, look| look.computer != key);
            self.lists.retain(|(computer, _), _| *computer != key);
            self.standing.remove(&key);
            if let Some(own) = self
                .own
                .as_mut()
                .filter(|own| own.from.as_ref() == Some(&key))
            {
                own.from = None;
            }
            self.left(&key);
        }
        for key in came {
            // It may have a current list now.
            self.registry.tried.remove(&key);
            self.registry.again = None;
            self.returned(&key);
        }
        self.call_again();
    }

    /// Names can have changed, and a fact has the name that its computer or Fonso had at the time.
    fn call_again(&mut self) {
        let names = Called {
            fonso: &self.fonso,
            agents: &self.agents,
            computers: &self.computers,
        };
        if let Some(own) = &mut self.own {
            for row in &mut own.all.rows {
                row.mailbox.computer = names.computer(&row.mailbox.computer.id);
            }
            for one in &mut own.all.limit.waiting {
                one.computer = names.computer(&one.computer.id);
            }
        }
    }

    fn bring_back(&mut self, text: Option<&str>, out: &mut Vec<Do>) {
        let Some(text) = text else { return };
        match kept::read(text, &self.fonso.id, &self.called()) {
            // What a computer has said since the start is newer.
            Some(_) if self.own.is_some() => {}
            Some((all, at)) => {
                self.own = Some(Own {
                    all,
                    at,
                    number: 0,
                    from: None,
                });
            }
            None => out.push(Do::Forget),
        }
    }

    fn open(&mut self) {
        if self.is_open {
            return;
        }
        self.is_open = true;
        self.forget_settled();
        self.read_everything();
    }

    fn close(&mut self) {
        self.is_open = false;
        self.editor = None;
        self.leave_picker();
        self.refused = None;
        self.gap_seen = None;
        self.looks.clear();
        self.flights
            .retain(|_, flight| matches!(flight.asks, Asks::Own | Asks::Commit | Asks::Result));
    }

    fn back(&mut self, out: &mut Vec<Do>) {
        if !self.is_open {
            return;
        }
        let is_changing = self.sent.is_some();
        match &mut self.editor {
            // The change goes on without its page, and the list shows what becomes of it.
            Some(editor) if is_changing && editor.is_sent => {
                self.editor = None;
                self.leave_picker();
            }
            Some(editor) if editor.sheet.is_some() => editor.sheet = None,
            Some(_) => self.editor = None,
            None if self.picker.is_some() => self.leave_picker(),
            None => {
                self.close();
                out.push(Do::Close);
            }
        }
        self.flights
            .retain(|_, flight| !matches!(flight.asks, Asks::Early | Asks::Review));
    }

    /// Nothing that was read counts any more until it was read again.
    fn read_everything(&mut self) {
        if let Some(own) = &mut self.own {
            own.from = None;
        }
        self.registry.tried.clear();
        self.registry.again = None;
        self.registry.rounds = 0;
        self.ask_own_again();
        self.looks.clear();
        self.flights
            .retain(|_, flight| !matches!(flight.asks, Asks::Look(_)));
        self.read_lists_again(|_| true);
        for watch in self.watches.values_mut() {
            watch.again = 0;
        }
    }

    /// An answer that is on its way can be from before the change, so it doesn't count.
    fn ask_own_again(&mut self) {
        self.flights
            .retain(|_, flight| !matches!(flight.asks, Asks::Own | Asks::Fleet));
        self.registry.wants_own = true;
        self.wants_fleet = true;
    }

    fn changed(&mut self, watched: Watched) {
        let (Watched::New(number) | Watched::Ended(number)) = watched;
        let now = self.now.steady;
        let Some((what, watch)) = self
            .watches
            .iter_mut()
            .find(|(_, watch)| watch.number == Some(number))
        else {
            return;
        };
        match watched {
            Watched::New(_) => watch.failures = 0,
            Watched::Ended(_) => {
                watch.number = None;
                watch.again = now.saturating_add(again::pause(watch.failures));
                watch.failures = watch.failures.saturating_add(1);
            }
        }
        let what = what.clone();
        match what.source {
            None => self.ask_own_again(),
            Some(source) => {
                for look in self.looks.values_mut() {
                    if look.computer == what.computer && look.source == source {
                        look.wanted = true;
                    }
                }
                self.read_lists_again(|key| *key == (what.computer.clone(), source));
            }
        }
    }

    fn answered(&mut self, number: u64, answer: Result<Vec<u8>, Lost>, out: &mut Vec<Do>) {
        let Some(flight) = self.flights.remove(&number) else {
            // Everything else that comes too late has been asked again. A commit never is.
            self.late_commit(number, answer);
            return;
        };
        match flight.asks {
            Asks::Own => self.read_own(number, flight.computer, answer, out),
            Asks::Fleet => {
                self.fleet = answer
                    .ok()
                    .and_then(|body| wire::decode(&body).ok())
                    .map(|fleet| (flight.computer, fleet));
            }
            Asks::Look(id) => self.looked(&id, answer),
            Asks::List(source) => self.listed(&flight.computer, source, answer),
            Asks::Early => self.reviewed_early(number, &flight.computer, answer),
            Asks::Review => self.reviewed(number, &flight.computer, answer, out),
            Asks::Commit => self.committed(answer),
            Asks::Result => self.result(answer),
            Asks::GapSeen => self.gap_was_seen(&flight.computer, answer),
        }
    }

    fn read_own(
        &mut self,
        number: u64,
        computer: String,
        answer: Result<Vec<u8>, Lost>,
        out: &mut Vec<Do>,
    ) {
        let read = answer
            .ok()
            .and_then(|body| wire::decode(&body).ok())
            .and_then(|value| facts::assignments(&self.fonso.id, value, &self.called()));
        let Some(all) = read else {
            if let Some(own) = self
                .own
                .as_mut()
                .filter(|own| own.from.as_ref() == Some(&computer))
            {
                own.from = None;
            }
            self.registry.tried.insert(computer);
            return;
        };
        let all = match &self.own {
            Some(held) => all.in_places_of(&held.all),
            None => all,
        };
        out.extend(kept::write(&self.fonso.id, &all, self.now.wall).map(Do::Keep));
        // Those that couldn't say it stay passed over. Otherwise the Fonso's own computer would be asked again at once, and again after that.
        self.registry.tried.remove(&computer);
        self.own = Some(Own {
            all,
            at: self.now.wall,
            number,
            from: Some(computer),
        });
        self.registry.again = None;
        self.registry.rounds = 0;
    }

    /// Orders whose time is over.
    fn expire(&mut self, out: &mut Vec<Do>) {
        let now = self.now.steady;
        let late: Vec<u64> = self
            .flights
            .iter()
            .filter(|(_, flight)| now >= flight.until)
            .map(|(number, _)| *number)
            .collect();
        for number in late {
            self.answered(number, Err(Lost::MayHaveArrived), out);
        }
    }

    /// Everything that follows from what is known now.
    fn settle(&mut self, out: &mut Vec<Do>) {
        self.choose();
        let had_page = self.editor.is_some();
        self.settle_sent(out);
        self.settle_target();
        if had_page && self.editor.is_none() {
            // That page held on to its computer.
            self.choose();
        }
        self.ask(out);
        self.review_early(out);
        self.watch(out);
        self.show_picker();
        self.number_page();
    }

    /// Which computer is asked: the Fonso's, or else the first one that has everything, in the order of their keys. An open page stays with the one
    /// that it began with, as long as that answers.
    fn choose(&mut self) {
        let serves = |key: &str| self.computer(key).is_some_and(Computer::serves);
        let held = self
            .registry
            .computer
            .as_deref()
            .filter(|key| serves(key) && !self.registry.tried.contains(*key));
        if self.editor.is_some() && held.is_some() {
            return;
        }
        let mut all: Vec<&str> = self
            .computers
            .iter()
            .filter(|one| one.serves())
            .map(|one| one.key.as_str())
            .collect();
        all.sort_by_key(|key| (self.home.as_deref() != Some(*key), *key));
        let now = self.now.steady;
        let next = all
            .iter()
            .find(|key| !self.registry.tried.contains(**key))
            .map(|key| (*key).to_owned());
        let computer = match (next, self.registry.again) {
            (Some(next), _) => Some(next),
            (None, Some(again)) if now >= again => {
                self.registry.tried.clear();
                self.registry.again = None;
                self.registry.wants_own = true;
                all.first().map(|key| (*key).to_owned())
            }
            (None, Some(_)) => None,
            (None, None) => {
                if !all.is_empty() {
                    let pause = again::pause(self.registry.rounds.saturating_add(2));
                    self.registry.rounds = self.registry.rounds.saturating_add(1);
                    self.registry.again = Some(now.saturating_add(pause));
                }
                None
            }
        };
        if computer != self.registry.computer {
            self.registry.computer = computer;
            self.registry.wants_own = true;
            self.flights
                .retain(|_, flight| !matches!(flight.asks, Asks::Own | Asks::Fleet | Asks::Early));
            self.wants_fleet = true;
            self.fleet = None;
            self.registry_changed();
        }
    }

    fn ask(&mut self, out: &mut Vec<Do>) {
        let Some(registry) = self.registry.computer.clone() else {
            self.ask_sources(out);
            return;
        };
        let asks =
            |this: &Self, what: &Asks| this.flights.values().any(|flight| flight.asks == *what);
        if (self.registry.wants_own || self.current().is_none()) && !asks(self, &Asks::Own) {
            self.registry.wants_own = false;
            let scope = Scope {
                agent_id: Some(self.fonso.id.clone()),
            };
            self.send(&registry, scope.read(), Asks::Own, out);
        }
        if self.picker.is_some() && self.wants_fleet && !asks(self, &Asks::Fleet) {
            self.wants_fleet = false;
            self.send(&registry, Scope::default().read(), Asks::Fleet, out);
        }
        self.ask_sources(out);
    }

    fn send(&mut self, computer: &str, request: Request, asks: Asks, out: &mut Vec<Do>) -> u64 {
        self.send_for(computer, request, asks, ANSWER, false, out)
    }

    fn send_for(
        &mut self,
        computer: &str,
        request: Request,
        asks: Asks,
        time: Steady,
        checks: bool,
        out: &mut Vec<Do>,
    ) -> u64 {
        self.number += 1;
        self.flights.insert(
            self.number,
            Flight {
                asks,
                computer: computer.to_owned(),
                until: self.now.steady.saturating_add(time),
            },
        );
        out.push(Do::Ask {
            number: self.number,
            computer: computer.to_owned(),
            operation: request.operation,
            body: request.body,
            checks,
        });
        self.number
    }

    /// Opens the watches that the page needs, and closes the others.
    fn watch(&mut self, out: &mut Vec<Do>) {
        let needed = self.watched();
        self.watches.retain(|what, watch| {
            let stays = needed.contains(what);
            if !stays && let Some(number) = watch.number {
                out.push(Do::Unwatch { number });
            }
            stays
        });
        for what in needed {
            let now = self.now.steady;
            let watch = self.watches.entry(what.clone()).or_insert(Watch {
                number: None,
                again: 0,
                failures: 0,
            });
            if watch.number.is_some() || now < watch.again {
                continue;
            }
            self.number += 1;
            watch.number = Some(self.number);
            let request = match what.source {
                // All Fonsos, because a change of another one can take an address away or free it.
                None => Scope::default().watch(),
                Some(source) => wire::source_watch(source.provider()),
            };
            out.push(Do::Watch {
                number: self.number,
                computer: what.computer,
                operation: request.operation,
                body: request.body,
            });
        }
    }

    /// The person has picked an address. What the row says now counts, and not what it said under the finger.
    fn picked(&mut self, key: &AddressKey) {
        if key.visit != self.page || self.editor.is_some() || !self.can_change() {
            return;
        }
        let all = self.addresses();
        let home = self.home();
        if let Some(address) = all.get(&key.id)
            && all
                .why_not(address, &self.fonso.id, home.as_ref())
                .is_none()
        {
            self.refused = None;
            self.editor = Some(Editor::new(facts::Target::New(address.clone())));
            // The finger has done its work, whether the app says that it's gone or not.
            if let Some(picker) = &mut self.picker {
                picker.is_touched = false;
            }
        }
    }

    fn pressed(&mut self, what: What, out: &mut Vec<Do>) {
        match what {
            What::AssignAddress => {
                self.refused = None;
                self.picker = Some(Picker::default());
                self.wants_fleet = true;
            }
            What::Open(id) => {
                let row = self.own.as_ref().and_then(|own| own.all.get(&id)).cloned();
                if let Some(row) = row {
                    self.refused = None;
                    self.editor = Some(Editor::new(facts::Target::Existing(row)));
                }
            }
            What::Change | What::Unassign => self.change(out),
            What::AskUnassign => {
                if let Some(editor) = &mut self.editor {
                    editor.sheet = Some(change::Asking::default());
                }
            }
            What::Cancel => self.back(out),
            What::SignIns {
                computer,
                credential,
            } => out.push(Do::OpenSignIns {
                computer,
                credential,
            }),
            What::OpenGmail(address) => out.push(Do::OpenGmail { address }),
            What::Checked { key, gap } => self.saw_gap(&key, gap, out),
            What::Help => out.push(Do::OpenHelp),
            What::CheckAgain => self.check_again(),
            What::TryAgain => self.read_everything(),
        }
    }

    /// A page that says something else gets another number, and the buttons of the old one do nothing any more.
    fn number_page(&mut self) {
        let boxes = self.editor.as_ref().and_then(Editor::boxes);
        if let Some(editor) = &mut self.editor
            && editor.note_boxes(boxes)
        {
            self.boxes += 1;
        }
        let stands = self.page().map(|page| Stands::of(&page));
        if stands != self.stands {
            self.page += 1;
            self.stands = stands;
        }
    }
}

impl fmt::Debug for Mail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mail")
            .field("fonso", &self.fonso.id)
            .field("is_open", &self.is_open)
            .field("page", &self.page)
            .field("asks", &self.registry.computer)
            .finish_non_exhaustive()
    }
}
