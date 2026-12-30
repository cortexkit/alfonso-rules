//! Everything at once: a registry that changes while it's read, computers that install, forget and go away, watches that
//! break, and a switch that several devices touch. After each step the pages are held against what was really said, and when
//! everything has come to rest, against what is true.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    sync::Mutex,
};

use crate::support::*;

const PACKAGES: [&str; 9] = [
    "@cortexkit/a",
    "@cortexkit/b",
    "@example/a",
    "@example/c",
    "@example/d",
    "@local/e",
    "@other/f",
    "@other/g",
    "@z/h",
];
const COMPUTERS: usize = 3;
/// So many packages stand on one page of this registry.
const PAGE: usize = 3;

/// One version of a package on a computer.
#[derive(Clone, Debug, PartialEq)]
struct Has {
    version: usize,
    here: &'static str,
    is_pinned: bool,
    needs_approval: bool,
    update: Option<usize>,
    fonsos: Vec<&'static str>,
}

impl Has {
    fn row(&self, name: &str) -> Value {
        let mut row = with(
            held(name, &format!("1.{}.0", self.version)),
            json!({
                "here": self.here, "pinned": self.is_pinned,
                "used_by": {"agents": self.fonsos, "projects": [], "computer": []},
            }),
        );
        if self.needs_approval {
            row["approval_here"] = "needed".into();
        }
        if let Some(update) = self.update {
            row["update"] = json!({"version": format!("1.{update}.0")});
        }
        row
    }

    fn state(&self, is_going: bool) -> State {
        match self.here {
            _ if self.is_pinned && self.needs_approval => State::NeedsApproval,
            "active" => State::Ready { is_going },
            "waiting" => State::NotReady {
                waits_for: [].into(),
            },
            "skipped" => State::NotAvailable,
            _ => State::Unknown,
        }
    }
}

type Packages = BTreeMap<&'static str, Vec<Has>>;

/// What a computer says at one moment.
#[derive(Clone, Debug, PartialEq)]
struct Word {
    packages: Packages,
    /// How many changes of the switch it knows of.
    position: usize,
    /// The number of its last change.
    seq: u64,
    /// One of its rows can't be read, and nobody can say which package it's about.
    is_broken: bool,
}

struct Machine {
    now: Word,
    is_up: bool,
    /// What the phone has heard last, and what is on its way to it.
    heard: Option<Word>,
    served: HashMap<AskId, Word>,
    notices: VecDeque<u64>,
    /// The watch that the notices are for.
    watch: Option<WatchId>,
    /// When each notice has reached the phone.
    told: Vec<(u64, Millis)>,
}

struct World {
    phone: Phone,
    random: Random,
    machines: Vec<Machine>,
    /// The packages of the registry with their versions. `None` for a row that can't be read.
    registry: BTreeMap<&'static str, Option<usize>>,
    /// It rises when the registry forgets the cursors that it has given out, and each cursor names the one that it's from.
    epoch: usize,
    /// What the walk that is under way has shown so far, and what stands in the list by that.
    found: BTreeSet<&'static str>,
    unreadable: BTreeSet<&'static str>,
    listed: BTreeSet<&'static str>,
    was_whole: bool,
    /// How the switch stood after each change. The number of a change is its place.
    switch: Vec<bool>,
    /// The changes of the switch that the phone has asked for and that aren't answered: each with its end, once it's done.
    calls: Vec<(CallId, usize, SwitchChange, Option<SwitchEnd>)>,
    /// The latest change of the switch that the phone can know of.
    known: Option<usize>,
    old_taps: Vec<SwitchId>,
    taps: usize,
    changed_by_the_phone: usize,
    seen: BTreeSet<String>,
}

impl World {
    fn new(random: Random) -> Self {
        let empty = Word {
            packages: Packages::new(),
            position: 0,
            seq: 0,
            is_broken: false,
        };
        let machine = || Machine {
            now: empty.clone(),
            is_up: false,
            heard: None,
            served: HashMap::new(),
            notices: VecDeque::new(),
            watch: None,
            told: Vec::new(),
        };
        let mut world = Self {
            phone: Phone::new(COMPUTERS),
            random,
            machines: (0..COMPUTERS).map(|_| machine()).collect(),
            registry: PACKAGES[..5].iter().map(|name| (*name, Some(1))).collect(),
            epoch: 0,
            found: BTreeSet::new(),
            unreadable: BTreeSet::new(),
            listed: BTreeSet::new(),
            was_whole: false,
            switch: vec![false],
            calls: Vec::new(),
            known: None,
            old_taps: Vec::new(),
            taps: 0,
            changed_by_the_phone: 0,
            seen: BTreeSet::new(),
        };
        for computer in 0..COMPUTERS {
            for _ in 0..3 {
                world.something_changes_on(computer);
            }
        }
        world.phone.event(Event::Opens);
        world
    }

    // What the computers and the registry do

    fn something_changes_on(&mut self, computer: usize) {
        let random = &mut self.random;
        let word = &mut self.machines[computer].now;
        let name = *random.one_of(&PACKAGES);
        let here = *random.one_of(&["active", "waiting", "skipped", "unknown"]);
        let fonsos: Vec<&'static str> = ["ada", "bo", "cy"]
            .into_iter()
            .filter(|_| random.once_in(3))
            .collect();
        let versions = word.packages.entry(name).or_default();
        match random.below(6) {
            // It's chosen for the first time, or in place of another version that is still in use.
            0..3 => {
                let version = versions
                    .iter()
                    .map(|one| one.version + 1)
                    .max()
                    .unwrap_or(1);
                versions.retain(|one| one.here == "active");
                versions.iter_mut().for_each(|one| {
                    one.is_pinned = false;
                    one.update = None;
                });
                versions.truncate(1);
                let update = random.once_in(2).then_some(version + 1);
                let needs_approval = random.once_in(3);
                versions.push(Has {
                    version,
                    here,
                    is_pinned: true,
                    needs_approval,
                    update,
                    fonsos,
                });
            }
            // It's ready, and the older one goes.
            3 => {
                versions.retain(|one| one.is_pinned);
                versions
                    .iter_mut()
                    .for_each(|one| (one.here, one.needs_approval) = ("active", false));
            }
            // It isn't chosen any more, or it's gone.
            4 => versions.iter_mut().for_each(|one| one.is_pinned = false),
            _ => versions.clear(),
        }
        if versions.is_empty() {
            word.packages.remove(name);
        }
        word.is_broken = random.once_in(12);
        self.tells(computer);
    }

    /// The computer has another number now, and its watch says so.
    fn tells(&mut self, computer: usize) {
        let machine = &mut self.machines[computer];
        machine.now.seq += 1;
        if machine.watch.is_some() {
            machine.notices.push_back(machine.now.seq);
        }
    }

    fn registry_changes(&mut self) {
        let name = *self.random.one_of(&PACKAGES);
        match self.random.below(8) {
            0 => _ = self.registry.remove(name),
            1 => _ = self.registry.insert(name, None),
            2 => self.epoch += 1,
            _ => {
                let version = self
                    .registry
                    .get(name)
                    .copied()
                    .flatten()
                    .unwrap_or_default()
                    + 1;
                self.registry.insert(name, Some(version));
            }
        }
    }

    fn rows_of(page: &[(&'static str, Option<usize>)]) -> Vec<Value> {
        let row = |(name, version): &(&'static str, Option<usize>)| match version {
            Some(version) => with(
                listing(name),
                json!({"latest_version": format!("1.{version}.0")}),
            ),
            None => without(listing(name), "latest_version"),
        };
        page.iter().map(row).collect()
    }

    /// The registry answers the request that is out. What the list has to hold after that is worked out here a second time, to
    /// compare it later.
    fn registry_answers(&mut self, is_well: bool) {
        let Some((_, path)) = self.phone.fetches.first().cloned() else {
            return;
        };
        let query = path
            .strip_prefix("/v1/browse?limit=50")
            .expect("no other path");
        let after = match query {
            "" => {
                self.found.clear();
                self.unreadable.clear();
                None
            }
            query => {
                let cursor = query.strip_prefix("&cursor=").expect("nothing else");
                let (name, epoch) = cursor.split_once('~').expect("a cursor of this registry");
                let known = PACKAGES[name.parse::<usize>().expect("a place")];
                if epoch != self.epoch.to_string() {
                    self.breaks_off();
                    self.seen.insert("the cursor was old".into());
                    return self
                        .phone
                        .fetched(Fetched::Answer(400, Body(b"{}".to_vec())));
                }
                Some(known)
            }
        };
        if !is_well {
            let end = match self.random.below(5) {
                0 => Fetched::Answer(500, Body(Vec::new())),
                1 => Fetched::Answer(200, Body(b"<html>".to_vec())),
                2 => Fetched::Answer(
                    200,
                    bytes(&json!({"schema": "ck-catalog-browse/v1", "packages": {}})),
                ),
                _ => Fetched::NoAnswer,
            };
            self.breaks_off();
            return self.phone.fetched(end);
        }
        let rest = self
            .registry
            .iter()
            .filter(|(name, _)| after.is_none_or(|after| **name > after));
        let page: Vec<_> = rest
            .clone()
            .take(PAGE)
            .map(|(name, version)| (*name, *version))
            .collect();
        for (name, version) in &page {
            match version {
                Some(_) => self.found.insert(name),
                None => self.unreadable.insert(name),
            };
        }
        let last = page.last().filter(|_| rest.count() > PAGE);
        let cursor = last.map(|(name, _)| {
            let place = PACKAGES
                .iter()
                .position(|one| one == name)
                .expect("it's one of them");
            format!("{place}~{}", self.epoch)
        });
        if cursor.is_none() {
            let stays: Vec<_> = self
                .listed
                .intersection(&self.unreadable)
                .copied()
                .collect();
            self.listed = self.found.iter().copied().chain(stays).collect();
            self.was_whole = true;
        } else if !self.was_whole {
            self.listed.extend(&self.found);
        }
        self.phone.page(&Self::rows_of(&page), cursor.as_deref());
    }

    fn breaks_off(&mut self) {
        self.listed.extend(&self.found);
    }

    // What reaches the phone

    /// A computer has read the question, and its answer is on the way.
    fn serves(&mut self, computer: usize) {
        let asks = self
            .phone
            .reads
            .iter()
            .filter(|(_, one)| *one == key(computer));
        let machine = &mut self.machines[computer];
        for (ask, _) in asks.filter(|_| machine.is_up) {
            machine
                .served
                .entry(*ask)
                .or_insert_with(|| machine.now.clone());
        }
    }

    fn answer_of(&self, word: &Word) -> Value {
        let mut rows: Vec<Value> = (word.packages.iter())
            .flat_map(|(name, versions)| versions.iter().map(|one| one.row(name)))
            .collect();
        if word.is_broken {
            rows.push(json!({"version": "1.0.0"}));
        }
        with(
            installed(&rows),
            json!({"auto_updates": self.setting(word.position)}),
        )
    }

    fn setting(&self, position: usize) -> Value {
        setting(self.switch[position], position as i64, Some(FLEET))
    }

    fn answers(&mut self, computer: usize, is_well: bool) {
        self.serves(computer);
        let asks = self
            .phone
            .reads
            .iter()
            .find(|(_, one)| *one == key(computer));
        let Some((ask, _)) = asks.cloned() else {
            return;
        };
        let Some(word) = self.machines[computer].served.remove(&ask) else {
            return;
        };
        if !is_well {
            let came = match self.random.below(3) {
                0 => Came::Refused("busy".into()),
                1 => Came::Answer(Body(b"[]".to_vec())),
                _ => Came::NoAnswer,
            };
            return self.phone.came(computer, came);
        }
        let answer = self.answer_of(&word);
        self.known = self.known.max(Some(word.position));
        self.machines[computer].heard = Some(word);
        self.phone.says(computer, &answer);
    }

    /// The watch that the phone has open there now, with its first notice.
    fn looks_at_the_watch(&mut self, computer: usize) {
        let watch = self.phone.watch(computer);
        let machine = &mut self.machines[computer];
        if machine.is_up && machine.watch != watch {
            machine.watch = watch;
            machine.notices.clear();
            if watch.is_some() {
                machine.notices.push_back(machine.now.seq);
            }
        }
    }

    fn a_notice_comes(&mut self, computer: usize) {
        self.looks_at_the_watch(computer);
        let machine = &mut self.machines[computer];
        if let (Some(watch), Some(seq)) = (machine.watch, machine.notices.pop_front()) {
            machine.told.push((seq, self.phone.now));
            self.phone.event(Event::Noticed(watch, notice(seq)));
        }
    }

    fn a_watch_breaks(&mut self, computer: usize) {
        if let Some(watch) = self.phone.watch(computer) {
            self.phone.watches.retain(|(one, _)| *one != watch);
            self.machines[computer].watch = None;
            self.machines[computer].notices.clear();
            self.phone.event(Event::WatchEnded(watch));
        }
    }

    fn comes_or_goes(&mut self, computer: usize, is_up: bool) {
        let machine = &mut self.machines[computer];
        machine.is_up = is_up;
        machine.served.clear();
        machine.notices.clear();
        machine.watch = None;
        match is_up {
            true => self.phone.session(computer),
            false => self.phone.no_session(computer),
        }
    }

    // The switch

    fn another_device_switches(&mut self) {
        let on = !self.switch.last().expect("the first");
        self.switch.push(on);
        let computer = self.random.below(COMPUTERS);
        self.catches_up(computer);
    }

    fn catches_up(&mut self, computer: usize) {
        let latest = self.switch.len() - 1;
        if self.machines[computer].now.position != latest {
            self.machines[computer].now.position = latest;
            self.tells(computer);
        }
    }

    fn the_person_taps(&mut self) {
        let switch = self.phone.switch();
        let on = match switch.on {
            Some(on) => !on,
            None => self.random.once_in(2),
        };
        // An old one stays on the screen for a moment.
        let old = self
            .random
            .once_in(4)
            .then(|| self.old_taps.last().copied())
            .flatten();
        let Some(seen) = old.or(switch.tap) else {
            return;
        };
        self.old_taps.push(seen);
        self.phone.event(Event::TapSwitch { seen, on });
        let order = self.phone.switches.pop();
        assert_eq!(
            order.is_some(),
            switch.tap == Some(seen),
            "only a tap on what is there now counts"
        );
        if let Some((call, computer, change)) = order {
            assert_eq!(
                self.known,
                Some(change.position as usize),
                "it names the last change that was heard of"
            );
            let computer = (0..COMPUTERS)
                .find(|index| key(*index) == computer)
                .expect("it's paired");
            self.taps += 1;
            self.calls.push((call, computer, change, None));
        }
    }

    /// The computer that has got a change does it or refuses.
    fn a_change_arrives(&mut self) {
        let Some(at) = self.calls.iter().position(|(.., end)| end.is_none()) else {
            return;
        };
        let (_, computer, change, _) = self.calls[at].clone();
        let end = if !self.machines[computer].is_up {
            self.random
                .one_of(&[SwitchEnd::NotSent, SwitchEnd::NotKnown])
                .clone()
        } else if self.random.once_in(5) {
            SwitchEnd::Refused("operator_declined".into())
        } else {
            let is_latest = change.position as usize + 1 == self.switch.len();
            if is_latest {
                self.switch.push(change.on);
                self.changed_by_the_phone += 1;
            }
            self.catches_up(computer);
            match is_latest {
                true => SwitchEnd::Answer(bytes(
                    &json!({"result": self.setting(self.switch.len() - 1)}),
                )),
                false => SwitchEnd::Refused("setting_changed".into()),
            }
        };
        self.calls[at].3 = Some(end);
    }

    fn a_change_ends(&mut self, is_well: bool) {
        let done = self.calls.iter().position(|(.., end)| end.is_some());
        let Some((call, _, _, Some(end))) = done.map(|at| self.calls.remove(at)) else {
            return;
        };
        let end = if is_well { end } else { SwitchEnd::NotKnown };
        if let SwitchEnd::Answer(body) = &end {
            let body: Value = serde_json::from_slice(&body.0).expect("JSON");
            let position = body["result"]["log_position"]
                .as_u64()
                .map(|at| at as usize);
            self.known = self.known.max(position);
        }
        self.phone.event(Event::SwitchEnded(call, end));
    }

    // One step, and what has to hold after it

    fn step(&mut self) {
        let computer = self.random.below(COMPUTERS);
        let is_well = !self.random.once_in(6);
        match self.random.below(24) {
            0..2 => self.something_changes_on(computer),
            2 => self.registry_changes(),
            3..7 => self.registry_answers(is_well),
            7..9 => self.serves(computer),
            9..13 => self.answers(computer, is_well),
            13..15 => self.a_notice_comes(computer),
            15 => self.a_watch_breaks(computer),
            16 => {
                let is_up = !self.random.once_in(4);
                self.comes_or_goes(computer, is_up);
            }
            17 => self.another_device_switches(),
            18 => self.catches_up(computer),
            19 => self.the_person_taps(),
            20 => self.a_change_arrives(),
            21 => self.a_change_ends(is_well),
            22 if self.random.once_in(3) => {
                self.phone.event(Event::Closes);
                self.listed.extend(&self.found);
                self.phone.wait(MINUTE);
                self.phone.event(Event::Opens);
            }
            22 => self.phone.event(Event::TryAgain),
            _ => {
                let review = !self.random.once_in(3);
                if self.machines[computer].is_up {
                    self.phone.event(Event::Offers(
                        key(computer),
                        Offers {
                            review,
                            switch: true,
                        },
                    ));
                }
            }
        }
        let time = match self.random.below(12) {
            0 => self.random.below(45_000),
            1..5 => self.random.below(3_000),
            _ => 0,
        };
        // A walk that nobody has answered breaks off by itself.
        let had = self.phone.fetches.first().map(|(fetch, _)| *fetch);
        self.phone.wait(time as Millis);
        if had.is_some() && self.phone.fetches.first().map(|(fetch, _)| *fetch) != had {
            self.breaks_off();
        }
        self.holds();
    }

    /// The row in the page of the catalog has to be what that computer has said, and nothing else.
    fn holds(&mut self) {
        let list = self.phone.list();
        assert!(self.phone.fetches.len() <= 1 && self.phone.reads.len() <= COMPUTERS);

        // Each package once, and none lost: what the registry has shown, and what each computer has said.
        let names: Vec<&str> = list.rows.iter().map(|row| &*row.id.name).collect();
        let is_there: BTreeSet<&str> = names.iter().copied().collect();
        assert_eq!(is_there.len(), names.len(), "{names:?}");
        let heard = self
            .machines
            .iter()
            .filter_map(|machine| machine.heard.as_ref());
        let expected: BTreeSet<&str> = (heard.flat_map(|word| word.packages.keys()).copied())
            .chain(self.listed.iter().copied())
            .collect();
        assert_eq!(is_there, expected);

        for row in &list.rows {
            let page = self.phone.catalog.package(&row.id).expect("a page");
            let mut has_update = false;
            for (machine, on) in self.machines.iter().zip(&page.computers) {
                has_update |= Self::is_said(machine, row, on, self.phone.now, &mut self.seen);
            }
            assert_eq!(row.update, has_update);
            self.seen.insert(match &page.button {
                Button::None(why) => format!("{why:?}"),
                Button::Install { .. } => "Install".into(),
                Button::Update { .. } => "Update".into(),
            });
            if let Button::Install { computer, .. } | Button::Update { computer, .. } = &page.button
            {
                let on = page
                    .computers
                    .iter()
                    .find(|on| on.computer == *computer)
                    .expect("it's paired");
                assert_eq!(on.seen, Seen::Now);
                assert!(
                    page.published
                        .as_ref()
                        .is_some_and(|published| published.is_new)
                );
            }
        }

        // The switch stands where a computer has said it stands after the last change that the phone can know of.
        let switch = list.switch.expect("computers");
        if let Some(on) = switch.on {
            assert_eq!(on, self.switch[self.known.expect("somebody has said it")]);
        }
        self.seen.insert(format!("{:?}", switch.status));
        assert!(self.changed_by_the_phone <= self.taps);
    }

    /// What stands on the page about one computer. Returns whether there's an update.
    fn is_said(
        machine: &Machine,
        row: &Row,
        on: &OnComputer,
        now: Millis,
        seen: &mut BTreeSet<String>,
    ) -> bool {
        let nothing = Vec::new();
        let heard = machine.heard.as_ref();
        let said = heard
            .and_then(|word| word.packages.get(&*row.id.name))
            .unwrap_or(&nothing);
        let versions: Vec<String> = on
            .versions
            .iter()
            .map(|one| one.version.to_string())
            .collect();
        let expected: Vec<String> = said
            .iter()
            .map(|one| format!("1.{}.0", one.version))
            .collect();
        assert_eq!(versions, expected);
        seen.insert(format!("{:?}", std::mem::discriminant(&on.state)));

        let is_now = on.seen == Seen::Now;
        assert_eq!(on.seen == Seen::Never, heard.is_none());
        if is_now {
            // Nothing has reached the phone more than ten seconds ago that this doesn't know of.
            let seq = heard.expect("it was heard").seq;
            let newer = machine.told.iter().find(|(told, _)| *told > seq);
            assert!(
                newer.is_none_or(|(_, at)| now < at + 10 * SECOND),
                "{newer:?} {now}"
            );
            assert!(machine.is_up);
        }
        let is_sure = is_now && heard.is_some_and(|word| !word.is_broken);
        let pinned = said.iter().find(|one| one.is_pinned);
        let state = match (pinned, &said[..]) {
            (None, []) if is_sure => State::NotInstalled,
            (None, []) => State::Unknown,
            (Some(one), _) => one.state(false),
            (None, versions) => versions
                .iter()
                .find(|one| one.here == "active")
                .map_or(State::Unknown, |one| one.state(is_sure)),
        };
        assert!(
            on.state == state || on.state == State::Offline && !is_now,
            "{:?} isn't {state:?}",
            on.state
        );
        let can_be_approved = is_sure && state == State::NeedsApproval;
        assert!(on.approve.is_none() || can_be_approved);
        is_sure && pinned.is_some_and(|one| one.update.is_some())
    }

    /// Everybody is there, nothing changes any more, and everything arrives.
    fn comes_to_rest(&mut self) {
        for version in self.registry.values_mut() {
            version.get_or_insert(1);
        }
        for computer in 0..COMPUTERS {
            self.machines[computer].now.is_broken = false;
            self.tells(computer);
            self.comes_or_goes(computer, true);
        }
        while !self.calls.is_empty() {
            self.a_change_arrives();
            self.a_change_ends(true);
        }
        (0..COMPUTERS).for_each(|computer| self.catches_up(computer));
        self.phone.event(Event::Closes);
        self.listed.extend(&self.found);
        self.phone.wait(MINUTE);
        self.phone.event(Event::Opens);
        for _ in 0..40 {
            self.registry_answers(true);
            for computer in 0..COMPUTERS {
                self.a_notice_comes(computer);
                self.answers(computer, true);
            }
            self.phone.wait(SECOND);
            self.holds();
        }
        assert_eq!(
            (self.phone.fetches.len(), self.phone.reads.len()),
            (0, 0),
            "it's quiet"
        );
        self.is_true();
    }

    fn is_true(&self) {
        let list = self.phone.list();
        assert_eq!(list.notes, []);
        assert!(
            !list.public.is_partial && !list.public.is_reading && list.public.trouble.is_none()
        );
        let elsewhere = self
            .machines
            .iter()
            .flat_map(|machine| machine.now.packages.keys());
        let elsewhere: BTreeSet<&&str> = elsewhere
            .filter(|name| !self.registry.contains_key(**name))
            .collect();
        let expected: Vec<&str> = (self.registry.keys().copied())
            .chain(elsewhere.into_iter().copied())
            .collect();
        assert_eq!(self.phone.names(), expected);

        for name in expected {
            let page = self.phone.package(name);
            let mut fonsos: BTreeSet<&str> = BTreeSet::new();
            for (machine, on) in self.machines.iter().zip(&page.computers) {
                assert_eq!(on.seen, Seen::Now);
                assert_eq!(machine.heard.as_ref(), Some(&machine.now));
                let versions = machine.now.packages.get(name);
                assert_eq!(on.state == State::NotInstalled, versions.is_none());
                fonsos.extend(
                    versions
                        .into_iter()
                        .flatten()
                        .flat_map(|one| one.fonsos.iter().copied()),
                );
            }
            let used = match fonsos.len() {
                0 if page.computers.iter().all(|on| on.versions.is_empty()) => Used::NotInstalled,
                0 => Used::ByNobody,
                count => Used::By {
                    fonsos: count as u32,
                    projects: 0,
                    computers: [].into(),
                    is_all: true,
                },
            };
            assert_eq!(page.row.used, used);

            let first = self.machines[0].now.packages.get(name);
            let pinned = first.and_then(|versions| versions.iter().find(|one| one.is_pinned));
            let button = match (self.registry.get(name).copied().flatten(), first, pinned) {
                (None, ..) => "NotInTheCatalog".into(),
                (Some(latest), None, _) => format!("1.{latest}.0"),
                (
                    _,
                    _,
                    Some(Has {
                        update: Some(update),
                        ..
                    }),
                ) => format!("1.{update}.0"),
                (_, _, Some(_)) => "Installed".into(),
                (_, _, None) => "Unclear".into(),
            };
            let shown = match page.button {
                Button::Install { version, .. } | Button::Update { to: version, .. } => {
                    version.to_string()
                }
                Button::None(why) => format!("{why:?}"),
            };
            assert_eq!(shown, button, "{name}");
        }
        let switch = list.switch.expect("computers");
        assert_eq!(switch.on, self.switch.last().copied());
        assert_ne!(switch.status, Some(SwitchStatus::Checking));
        assert_eq!(
            self.phone.catalog.to_keep(&Kept::Public).is_some(),
            !self.phone.kept.is_empty()
        );
    }
}

#[test]
fn whatever_happens_the_pages_say_what_was_said_and_in_the_end_what_is_true() {
    let seen = Mutex::new(BTreeSet::new());
    let steps = 250;
    cases(400, |random| {
        let mut world = World::new(Random(random.below(usize::MAX) as u64));
        for _ in 0..steps {
            world.step();
        }
        world.comes_to_rest();
        seen.lock()
            .expect("no other thread panicked")
            .extend(world.seen);
    });
    // A world in which something never happens proves nothing about it.
    let seen = seen.into_inner().expect("no thread panicked");
    for thing in [
        "the cursor was old",
        "Install",
        "Update",
        "Installed",
        "Checking",
        "NotInTheCatalog",
        "ListingIsOld",
        "NoComputerAnswers",
        "NotFromThePhone",
        "Unclear",
        "None",
        "Some(Checking)",
        "Some(Unavailable)",
        "Some(ChangedElsewhere)",
        "Some(NotConfirmed)",
        "Some(NotChanged)",
        "Some(NotVerified)",
    ] {
        assert!(seen.contains(thing), "never seen: {thing}");
    }
    let states = seen
        .iter()
        .filter(|one| one.starts_with("Discriminant"))
        .count();
    assert_eq!(states, 7, "every state was seen");
}
