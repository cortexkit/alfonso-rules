//! Two computers, a person who taps on what they saw a moment ago, and folders that change under the finger.
//!
//! After every step: "Approved" stands only where the newest list says it, and an approval names exactly the folder of the sheet.
//! When everything is quiet, the page says what the computer says.

use std::collections::{BTreeMap, BTreeSet};

use phone_folders::*;
use serde_json::Value;

use crate::support::*;

#[derive(Clone)]
struct Place {
    kind: Kind,
    owner: String,
    name: String,
    path: String,
    number: u32,
    is_approved: bool,
}

impl Place {
    /// How the request names it.
    fn registration(&self) -> String {
        match self.kind {
            Kind::Project => epoch(self.number),
            Kind::Workspace => format!("f{}", self.number),
        }
    }
}

fn list_of(places: &[Place]) -> Value {
    let word = |place: &Place| {
        if place.is_approved {
            "approved"
        } else {
            "unapproved"
        }
    };
    let mut projects: BTreeMap<&str, (&str, Vec<Value>)> = BTreeMap::new();
    let mut workspaces = Vec::new();
    for place in places {
        match place.kind {
            Kind::Project => {
                let its = projects
                    .entry(&place.owner)
                    .or_insert((&place.name, vec![]));
                its.1.push(record(&place.path, place.number, word(place)));
            }
            Kind::Workspace => {
                let file = place.registration();
                let (id, name) = (&place.owner, &place.name);
                workspaces.push(workspace(id, name, &place.path, &file, word(place)));
            }
        }
    }
    let projects = projects.into_iter();
    list(
        workspaces,
        projects
            .map(|(id, (name, its))| project(id, name, its))
            .collect(),
    )
}

/// A computer as it really is.
struct Studio {
    key: ComputerKey,
    session: Option<Session>,
    /// It doesn't take the path of a workspace's folder yet.
    is_older: bool,
    places: Vec<Place>,
}

/// Something that is on its way to a computer or back.
enum Flight {
    Ask(AskId, ComputerKey),
    Answer(AskId, ComputerKey, Option<(String, Vec<Place>)>),
    Call(Call),
    /// The computer asks the person for the check.
    Check(Call),
    End(CallId, Ended),
}

enum Ended {
    Answer(String),
    Refused(&'static str),
    NotSent,
}

struct World {
    random: Random,
    folders: Folders,
    computers: Vec<Studio>,
    flights: Vec<Flight>,
    next: u32,
    sessions: u64,
    open: Option<ComputerKey>,
    /// What the person looks at. It can be a little older than the page.
    seen: Option<Page>,
    /// The newest list that the open page has got, and its number.
    newest: Option<(AskId, Vec<Place>)>,
    /// The newest reading of each computer that has ended while its page was open.
    heard: BTreeMap<ComputerKey, AskId>,
    /// The folders for which the person has said yes on a sheet: kind, path and registration.
    wished: BTreeSet<(Kind, String, String)>,
    pressed: Option<AskId>,
    reached: BTreeSet<String>,
}

impl World {
    fn new(seed: u64) -> Self {
        let mut world = Self {
            random: Random(seed),
            folders: Folders::new(),
            computers: Vec::new(),
            flights: Vec::new(),
            next: 1,
            sessions: 0,
            open: None,
            seen: None,
            newest: None,
            heard: BTreeMap::new(),
            wished: BTreeSet::new(),
            pressed: None,
            reached: BTreeSet::new(),
        };
        for name in ["studio", "home"] {
            world.computers.push(Studio {
                key: key(name),
                session: None,
                is_older: name == "home",
                places: Vec::new(),
            });
            for _ in 0..3 {
                world.adds(name);
            }
        }
        world.connects(0);
        world
    }

    fn adds(&mut self, computer: &str) {
        self.next += 1;
        let number = self.next;
        let kind = [Kind::Project, Kind::Workspace][self.random.below(2)];
        let place = Place {
            kind,
            owner: match kind {
                // Some projects have several folders.
                Kind::Project if self.random.once_in(2) => "pj-many".into(),
                _ => format!("id-{number}"),
            },
            name: "Garden".into(),
            // Few enough that a folder is registered again where another one was.
            path: format!("/work/{}", self.random.below(4)),
            number,
            is_approved: self.random.once_in(3),
        };
        let its = self.computer(computer);
        if !its
            .places
            .iter()
            .any(|it| it.kind == kind && it.path == place.path)
        {
            its.places.push(place);
        }
    }

    fn computer(&mut self, name: &str) -> &mut Studio {
        let mut all = self.computers.iter_mut();
        all.find(|it| it.key.as_str() == name).expect("it's there")
    }

    fn connects(&mut self, which: usize) {
        self.sessions += 1;
        let mut session = session(self.sessions);
        session.approves_projects = !self.random.once_in(8);
        session.approves_workspaces = !self.random.once_in(8);
        self.computers[which].session = Some(session);
        self.tells_computers();
    }

    fn tells_computers(&mut self) {
        let all = self.computers.iter().map(|it| Computer {
            key: it.key.clone(),
            session: it.session,
        });
        let all = all.collect();
        self.event(Event::Computers(all));
    }

    fn event(&mut self, event: Event<'_>) {
        let is_yes = matches!(event, Event::Approve(_));
        let is_refused = matches!(event, Event::Ended(_, End::Refused("invalid_params", _)));
        for order in self.folders.handle(event) {
            match order {
                Order::Ask { id, computer } => {
                    assert!(
                        self.computers
                            .iter()
                            .any(|it| it.key == computer && it.session.is_some())
                    );
                    assert_eq!(self.open.as_ref(), Some(&computer));
                    self.flights.push(Flight::Ask(id, computer));
                }
                Order::Approve(call) => {
                    let is_second = call.kind == Kind::Workspace && !call.params.contains("_root");
                    assert_eq!((is_yes, is_refused), (!is_second, is_second));
                    if is_second {
                        assert!(self.computer(call.computer.as_str()).is_older);
                        self.reached.insert("without the path".into());
                    } else {
                        self.is_what_the_person_saw(&call);
                    }
                    self.flights.push(Flight::Call(call));
                }
            }
        }
        self.check();
    }

    /// The path of the sheet, and the number that the newest list has for this path. That list was asked for after the tap.
    fn is_what_the_person_saw(&mut self, call: &Call) {
        let seen = self.seen.as_ref().expect("they saw a page");
        let sheet = seen.sheet.as_ref().expect("they saw a sheet");
        assert_eq!(call.kind, sheet.kind);
        assert_eq!(Some(&call.computer), self.open.as_ref());
        let shown = path(&sheet.path);
        let (asked, places) = self.newest.as_ref().expect("there is a list");
        assert!(Some(*asked) > self.pressed, "it was read after the tap");
        let mut its = places
            .iter()
            .filter(|it| it.kind == call.kind && it.path == shown);
        let place = its.next().expect("the list has it");
        assert!(!place.is_approved);
        let params: Value = serde_json::from_str(&call.params).unwrap();
        match call.kind {
            Kind::Project => {
                assert_eq!(params["root"], shown.as_str());
                assert_eq!(params["expected_registration_epoch"], place.registration());
            }
            Kind::Workspace => {
                assert_eq!(params["workspaceId"], place.owner.as_str());
                assert_eq!(params["expected_file_id"], place.registration());
                assert_eq!(params["expected_root"], shown.as_str());
            }
        }
        self.wished.insert((call.kind, shown, place.registration()));
    }

    fn check(&mut self) {
        let page = self.folders.page();
        assert_eq!(page.as_ref().map(|page| &page.computer), self.open.as_ref());
        let Some(page) = page else {
            return;
        };
        for (kind, rows) in [
            (Kind::Workspace, &page.workspaces),
            (Kind::Project, &page.projects),
        ] {
            for row in rows {
                let shown = path(&row.path);
                let places = &self.newest.as_ref().expect("rows come from a list").1;
                let place = places.iter().find(|it| it.kind == kind && it.path == shown);
                let place = place.expect("the newest list has it");
                assert_eq!(row.state == State::Approved, place.is_approved, "{shown}");
                self.reached.insert(format!("{:?}", row.state));
                self.reached
                    .extend(row.why.map(|why| format!("why {why:?}")));
            }
        }
        self.reached.extend(
            page.tapped
                .iter()
                .map(|it| format!("tapped {:?}", it.state)),
        );
        self.reached
            .extend(page.sheet.iter().map(|it| format!("sheet {:?}", it.state)));
        if page.was_changed {
            self.reached.insert("was changed".into());
        }
    }

    fn step(&mut self) {
        match self.random.below(13) {
            0 | 1 => self.somebody_changes_a_folder(),
            2 => {
                let which = self.random.below(2);
                match self.computers[which].session {
                    Some(_) => {
                        self.computers[which].session = None;
                        self.tells_computers();
                    }
                    None => self.connects(which),
                }
            }
            3 if self.open.is_none() || self.random.once_in(3) => {
                let which = self.random.below(2);
                self.newest = None;
                self.open = Some(self.computers[which].key.clone());
                self.event(Event::Open(self.computers[which].key.clone()));
            }
            4 if self.random.once_in(4) => {
                self.newest = None;
                self.open = None;
                self.event(Event::Close);
            }
            5 => self.event(Event::Look),
            6 | 7 => {
                let rows = self.seen.iter();
                let rows = rows.flat_map(|page| page.workspaces.iter().chain(&page.projects));
                let keys: Vec<RowKey> = rows.map(|row| row.key.clone()).collect();
                if !keys.is_empty() {
                    let row = keys[self.random.below(keys.len())].clone();
                    self.pressed = self.newest.as_ref().map(|(id, _)| *id);
                    self.event(Event::Press(row));
                }
            }
            8 | 9 => {
                // They answer to what they see, which may have changed just now.
                let sheet = self.seen.as_ref().and_then(|page| page.sheet.as_ref());
                if let Some(sheet) = sheet {
                    let id = sheet.id;
                    self.event(Event::Approve(id));
                }
            }
            10 if self.random.once_in(6) => self.event(Event::Dismiss),
            _ => self.something_arrives(),
        }
        if !self.random.once_in(4) {
            self.seen = self.folders.page();
        }
    }

    fn somebody_changes_a_folder(&mut self) {
        let which = self.random.below(2);
        self.next += 1;
        let number = self.next;
        if self.computers[which].places.is_empty() || self.random.once_in(4) {
            let name = self.computers[which].key.clone();
            return self.adds(name.as_str());
        }
        let count = self.computers[which].places.len();
        let at = self.random.below(count);
        let other = format!("/work/{}", self.random.below(4));
        let what = self.random.below(5);
        let places = &mut self.computers[which].places;
        let kind = places[at].kind;
        let is_free = !places.iter().any(|it| it.kind == kind && it.path == other);
        let place = &mut places[at];
        match what {
            // Replaced, or registered anew.
            0 => (place.number, place.is_approved) = (number, false),
            // Moved. A workspace's folder keeps its file.
            1 if is_free => {
                place.path = other;
                if kind == Kind::Project {
                    place.number = number;
                    place.is_approved = false;
                }
            }
            2 => drop(places.remove(at)),
            3 => place.is_approved = !place.is_approved,
            // All folders of a project have its name.
            _ if place.owner != "pj-many" => place.name = format!("Name {number}"),
            _ => {}
        }
    }

    fn something_arrives(&mut self) {
        if self.flights.is_empty() {
            return;
        }
        let at = self.random.below(self.flights.len());
        let flight = self.flights.swap_remove(at);
        let is_lost = self.random.once_in(8);
        self.lands(flight, is_lost);
    }

    fn lands(&mut self, flight: Flight, is_lost: bool) {
        match flight {
            Flight::Ask(id, computer) => {
                let its = self.computer(computer.as_str());
                let list = || (list_of(&its.places).to_string(), its.places.clone());
                let answer = its.session.map(|_| list());
                self.flights.push(Flight::Answer(id, computer, answer));
            }
            Flight::Answer(id, computer, answer) => {
                let came = answer.as_ref().filter(|_| !is_lost);
                let body = came.map(|(body, _)| body.clone());
                let places = came.map(|(_, places)| places.clone());
                // The page takes nothing that was asked for before what it knows already.
                let last = self.heard.get(&computer).copied();
                if self.open.as_ref() == Some(&computer) && last < Some(id) {
                    self.heard.insert(computer, id);
                    self.newest = places.map(|places| (id, places)).or(self.newest.take());
                }
                self.event(Event::Heard(
                    id,
                    body.as_ref()
                        .map_or(Came::NoAnswer, |body| Came::Answer(body.as_bytes())),
                ));
            }
            Flight::Call(call) => {
                let its = self.computer(call.computer.as_str());
                if its.session.is_none() {
                    return self.flights.push(Flight::End(call.id, Ended::NotSent));
                }
                if its.is_older && call.params.contains("expected_root") {
                    let refused = Ended::Refused("invalid_params");
                    return self.flights.push(Flight::End(call.id, refused));
                }
                let end = match self.place_of(&call) {
                    None => Ended::Refused("operator_approval_stale"),
                    Some(_) if self.random.once_in(8) => {
                        Ended::Refused("operator_confirmation_busy")
                    }
                    Some(_) => return self.flights.push(Flight::Check(call)),
                };
                self.flights.push(Flight::End(call.id, end));
            }
            Flight::Check(call) => {
                let end = match self.place_of(&call) {
                    _ if self.random.once_in(6) => Ended::Refused("operator_declined"),
                    // It was changed while the check was open.
                    None => Ended::Refused("operator_approval_stale"),
                    Some(at) => Ended::Answer(self.approves(&call, at)),
                };
                self.flights.push(Flight::End(call.id, end));
            }
            Flight::End(id, end) => {
                let end = match &end {
                    Ended::NotSent => End::NotSent,
                    _ if is_lost => End::NotKnown,
                    Ended::Answer(body) => End::Answer(body.as_bytes()),
                    Ended::Refused(code) => End::Refused(code, None),
                };
                self.event(Event::Ended(id, end));
            }
        }
    }

    fn place_of(&mut self, call: &Call) -> Option<usize> {
        let params: Value = serde_json::from_str(&call.params).unwrap();
        let places = &self.computer(call.computer.as_str()).places;
        places.iter().position(|it| {
            it.kind == call.kind
                && match call.kind {
                    Kind::Project => {
                        params["root"] == it.path.as_str()
                            && params["expected_registration_epoch"] == it.registration()
                    }
                    Kind::Workspace => {
                        let root = params.get("expected_root");
                        params["workspaceId"] == it.owner.as_str()
                            && params["expected_file_id"] == it.registration()
                            && root.is_none_or(|root| *root == it.path.as_str())
                    }
                }
        })
    }

    fn approves(&mut self, call: &Call, at: usize) -> String {
        let computer = self.computer(call.computer.as_str());
        let is_older = computer.is_older;
        let place = &mut computer.places[at];
        place.is_approved = true;
        let place = place.clone();
        let mut wished = self.wished.iter();
        let is_wished = wished.any(|(kind, path, registration)| {
            let is_path = *path == place.path || (is_older && place.kind == Kind::Workspace);
            *kind == place.kind && is_path && *registration == place.registration()
        });
        assert!(is_wished, "somebody else's folder");
        let answer = match place.kind {
            Kind::Project => serde_json::json!({
                "canonicalRoot": place.path, "registrationEpoch": place.registration(),
            }),
            Kind::Workspace => serde_json::json!({
                "workspaceId": place.owner, "root": place.path, "approval": {"state": "approved"},
            }),
        };
        answer.to_string()
    }

    /// Everything that is on its way arrives, and nobody changes anything any more.
    fn becomes_quiet(&mut self) {
        for which in 0..2 {
            self.sessions += 1;
            self.computers[which].session = Some(session(self.sessions));
        }
        self.tells_computers();
        while !self.flights.is_empty() {
            let flight = self.flights.remove(0);
            self.lands(flight, false);
        }
        for name in ["studio", "home"] {
            self.newest = None;
            self.open = Some(key(name));
            self.event(Event::Open(key(name)));
            while !self.flights.is_empty() {
                let flight = self.flights.remove(0);
                self.lands(flight, false);
            }
            let page = self.folders.page().expect("it's open");
            assert!(!page.is_reading && page.trouble.is_none() && page.sheet.is_none());
            for place in self.computer(name).places.clone() {
                let rows = match place.kind {
                    Kind::Workspace => &page.workspaces,
                    Kind::Project => &page.projects,
                };
                let row = rows.iter().find(|row| path(&row.path) == place.path);
                let expected = match place.is_approved {
                    true => State::Approved,
                    false => State::ToApprove,
                };
                assert_eq!(row.expect("each folder has its row").state, expected);
            }
            let count = page.workspaces.len() + page.projects.len();
            assert_eq!(count, self.computer(name).places.len());
            let is_over = |it: &Tapped| matches!(it.state, TappedState::Ended(_));
            assert!(page.tapped.iter().all(is_over));
        }
    }
}

#[test]
fn whatever_happens_only_the_folder_on_the_screen_is_approved() {
    let mut reached = BTreeSet::new();
    for case in 0..2_000 {
        struct Name(u64);
        impl Drop for Name {
            fn drop(&mut self) {
                if std::thread::panicking() {
                    eprintln!("this was case {}", self.0);
                }
            }
        }
        let _name = Name(case);
        let mut world = World::new(case);
        for _ in 0..120 {
            world.step();
        }
        world.becomes_quiet();
        reached.append(&mut world.reached);
    }
    // A world in which something never happens proves nothing about it.
    for what in [
        "Approved",
        "ToApprove",
        "Waiting",
        "Reading",
        "NotNow(Away)",
        "NotNow(NotOffered)",
        "NotNow(NotRead)",
        "why Changed",
        "why Declined",
        "why NoCheck",
        "why NotSent",
        "why NotConfirmed",
        "tapped Waiting",
        "tapped Reading",
        "tapped Ended(Changed)",
        "tapped Ended(Declined)",
        "sheet Reading",
        "sheet Ready",
        "sheet NotRead",
        "sheet Away",
        "without the path",
        "sheet NotOffered",
        "sheet Changed",
        "was changed",
    ] {
        assert!(reached.contains(what), "never seen: {what}");
    }
}
