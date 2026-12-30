//! What each computer has said about its packages, when it's read again, and its watch.
//!
//! A watch only says that something has changed, never what. So each notice wants a reading that begins after it.

use std::{collections::HashMap, sync::Arc};

use phone_merge::{ComputerKey, Millis};
use serde::Deserialize;

use crate::{
    events::{
        AskId, Body, Came, Computer, INSTALLED, INSTALLED_WATCH, Kept, Offers, Order, WatchId,
    },
    installed::{Installed, read_installed},
    json::Unexpected,
    limits,
    names::PackageId,
    turn::{Rest, Turn},
};

/// What the person calls a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerName {
    /// The computer.
    pub key: ComputerKey,
    /// Its name.
    pub name: Arc<str>,
    /// The first characters of its key. Only there when another paired computer has the same name.
    pub mark: Option<Arc<str>>,
}

/// Whether what a computer has said last is how it is now, and if not, why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    /// What it has said is how it is now.
    Current,
    /// It's being asked, or it will be in a moment.
    Checking,
    /// It doesn't answer.
    Silent,
    /// It answers, and doesn't tell what is installed.
    Refused,
}

/// What has changed for the rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Changed {
    #[default]
    Nothing,
    These(Vec<PackageId>),
    All,
}

impl Changed {
    pub fn add(&mut self, other: Self) {
        match (&mut *self, other) {
            (Self::All, _) | (_, Self::Nothing) => {}
            (Self::These(these), Self::These(others)) => these.extend(others),
            (_, other) => *self = other,
        }
    }
}

/// A computer's last answer that could be read.
#[derive(Debug)]
pub(crate) struct Known {
    pub installed: Arc<Installed>,
    /// The time of day at which it came.
    pub read_at: Millis,
}

/// Where a computer is in the changes that its watch tells of.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Cursor {
    incarnation: String,
    seq: u64,
}

#[derive(Debug)]
struct Reading {
    ask: AskId,
    until: Millis,
    /// It knows of so many changes.
    knows: u64,
    cursor: Option<Cursor>,
    /// The first news of a change that came after it had begun.
    changed_at: Option<Millis>,
}

#[derive(Debug)]
struct Watch {
    id: WatchId,
    /// It has said something, so it's really there.
    is_heard: bool,
}

/// One paired computer.
#[derive(Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    pub name: Arc<ComputerName>,
    pub known: Option<Known>,
    /// `None` while its operations aren't known.
    pub offers: Option<Offers>,
    pub standing: Standing,
    /// The number of the last reading that has brought something.
    pub heard: u64,
    has_session: bool,
    /// Since when a session is waited for.
    waits_since: Millis,
    reading: Option<Reading>,
    /// When the last one began.
    began_at: Option<Millis>,
    /// The last answer came in this session, while the person was looking.
    is_fresh: bool,
    /// How the last reading has failed, if it has.
    trouble: Option<Standing>,
    rest: Rest,
    /// So many changes have been told, and the last answer knows of so many.
    changes: u64,
    known_changes: u64,
    /// The first change that the last answer doesn't know of.
    changed_at: Option<Millis>,
    cursor: Option<Cursor>,
    known_cursor: Option<Cursor>,
    watch: Option<Watch>,
    watch_rest: Rest,
}

impl Lane {
    fn new(computer: Computer, name: Arc<ComputerName>, turn: &Turn) -> Self {
        Self {
            computer,
            name,
            known: None,
            offers: None,
            standing: Standing::Checking,
            heard: 0,
            has_session: false,
            waits_since: turn.now.steady,
            reading: None,
            began_at: None,
            is_fresh: false,
            trouble: None,
            rest: Rest::default(),
            changes: 1,
            known_changes: 0,
            changed_at: None,
            cursor: None,
            known_cursor: None,
            watch: None,
            watch_rest: Rest::default(),
        }
    }

    pub fn installed(&self) -> Option<&Installed> {
        self.known.as_ref().map(|known| &*known.installed)
    }

    pub fn is_current(&self) -> bool {
        self.standing == Standing::Current
    }

    /// Whether what it says about this package is how it is now, and everything that it has said about it could be read.
    pub fn is_sure_about(&self, id: &PackageId) -> bool {
        self.is_current()
            && self
                .installed()
                .is_some_and(|installed| installed.is_whole_about(id))
    }

    /// Something is different from what the last answer knows.
    fn must_read(&mut self, turn: &Turn) {
        self.changes += 1;
        self.changed_at.get_or_insert(turn.now.steady);
        if let Some(reading) = &mut self.reading {
            reading.changed_at.get_or_insert(turn.now.steady);
        }
    }

    /// Throws away what is under way, and says so to the caller.
    fn stops(&mut self, turn: &mut Turn) {
        if let Some(reading) = self.reading.take() {
            turn.act(Order::ForgetRead(reading.ask));
        }
        if let Some(watch) = self.watch.take() {
            turn.act(Order::CloseWatch(watch.id));
        }
    }

    fn opens(&mut self, turn: &Turn) {
        // Nobody was listening, so anything can have changed.
        self.must_read(turn);
        self.is_fresh = false;
        self.trouble = None;
        self.waits_since = turn.now.steady;
        self.rest = Rest::default();
        self.watch_rest = Rest::default();
        self.began_at = None;
    }

    fn session(&mut self, is_there: bool, turn: &Turn) {
        // Everything that was open in the old session is over with it.
        self.reading = None;
        self.watch = None;
        self.offers = None;
        self.has_session = is_there;
        self.opens(turn);
    }

    /// Only a reading that begins now knows it.
    fn reads_now(&mut self, turn: &mut Turn) {
        if let Some(reading) = self.reading.take() {
            turn.act(Order::ForgetRead(reading.ask));
        }
        self.must_read(turn);
        self.rest = Rest::default();
        self.began_at = None;
    }

    fn fails(&mut self, how: Standing, turn: &Turn) {
        self.is_fresh = false;
        self.trouble = Some(how);
        self.rest.failed(turn);
    }

    fn hears(&mut self, reading: Reading, came: Came, turn: &mut Turn) -> Changed {
        let installed = match came {
            Came::Refused(_) => {
                self.fails(Standing::Refused, turn);
                return Changed::Nothing;
            }
            Came::NoAnswer => {
                self.fails(Standing::Silent, turn);
                return Changed::Nothing;
            }
            Came::Answer(body) => match read_installed(&body.0) {
                Ok(installed) => installed,
                Err(unexpected) => {
                    self.notes(unexpected, turn);
                    self.fails(Standing::Silent, turn);
                    return Changed::Nothing;
                }
            },
        };
        self.is_fresh = true;
        self.trouble = None;
        self.rest = Rest::default();
        self.heard = reading.ask.0;
        self.known_changes = reading.knows;
        self.known_cursor = reading.cursor;
        self.changed_at = reading.changed_at;
        let before = self.known.take();
        let is_same = (before.as_ref()).is_some_and(|before| *before.installed == installed);
        let changed = match &before {
            _ if is_same => Changed::Nothing,
            Some(before) => {
                (installed.differs_in(&before.installed)).map_or(Changed::All, Changed::These)
            }
            None => Changed::All,
        };
        if !is_same {
            turn.act(Order::Keep(Kept::Computer(self.computer.key.clone())));
        }
        self.known = Some(Known {
            installed: match before {
                Some(before) if is_same => before.installed,
                _ => Arc::new(installed),
            },
            read_at: turn.now.real,
        });
        changed
    }

    fn notes(&self, unexpected: Unexpected, turn: &mut Turn) {
        turn.act(Order::Note(Some(self.computer.key.clone()), unexpected));
    }

    fn noticed(&mut self, body: &Body, turn: &mut Turn) {
        #[derive(Deserialize)]
        struct Notice {
            kind: String,
            cursor: Cursor,
        }
        self.watch_rest = Rest::default();
        let read = serde_json::from_slice::<Notice>(&body.0).ok();
        let cursor = read
            .filter(|notice| notice.kind == "resync")
            .map(|notice| notice.cursor);
        if cursor.is_none() {
            // Whatever it is, something has happened.
            self.notes(Unexpected::new("a notice of another kind"), turn);
        }
        let is_known = cursor.is_some()
            && cursor == self.known_cursor
            && self.known_changes == self.changes
            && self.is_fresh;
        self.cursor = cursor;
        // A watch that was opened anew says first where the computer is. If that's where the last answer came from, nothing
        // has happened meanwhile.
        if !is_known {
            self.must_read(turn);
        }
    }

    /// Does what is due.
    fn go_on(&mut self, is_open: bool, turn: &mut Turn) {
        if !is_open {
            self.standing = Standing::Checking;
            return;
        }
        if self.has_session {
            if self.watch.is_none() && self.watch_rest.is_over(turn) {
                let id = WatchId(turn.number());
                self.watch = Some(Watch {
                    id,
                    is_heard: false,
                });
                turn.act(Order::OpenWatch {
                    watch: id,
                    computer: self.computer.key.clone(),
                    call: INSTALLED_WATCH,
                });
            }
            let until = self.reading.as_ref().map(|reading| reading.until);
            if until.is_some_and(|until| turn.is_overdue(until)) {
                let reading = self.reading.take().expect("it was there");
                turn.act(Order::ForgetRead(reading.ask));
                self.fails(Standing::Silent, turn);
            }
            if self.reading.is_none() && self.rest.is_over(turn) && self.is_due(turn) {
                self.reads(turn);
            }
        }
        self.standing = self.stands(turn);
    }

    fn is_due(&mut self, turn: &mut Turn) -> bool {
        let Some(began_at) = self.began_at else {
            return true;
        };
        // Also when the last reading has failed and nothing has changed since. The watch has nothing to tell then, so nobody else would
        // ever have the computer asked again.
        if self.known_changes < self.changes || !self.is_fresh {
            return turn.has_come(began_at.saturating_add(limits::BETWEEN_READINGS));
        }
        let is_watched = self.watch.as_ref().is_some_and(|watch| watch.is_heard);
        !is_watched && turn.has_come(began_at.saturating_add(limits::WITHOUT_A_WATCH))
    }

    fn reads(&mut self, turn: &mut Turn) {
        let ask = AskId(turn.number());
        self.began_at = Some(turn.now.steady);
        self.reading = Some(Reading {
            ask,
            until: turn.lost_at(),
            knows: self.changes,
            cursor: self.cursor.clone(),
            changed_at: None,
        });
        turn.act(Order::Read {
            ask,
            computer: self.computer.key.clone(),
            call: INSTALLED,
            time: limits::CALL,
        });
        // It mustn't be waited for without end.
        turn.has_come(turn.lost_at());
    }

    fn stands(&self, turn: &mut Turn) -> Standing {
        if let Some(trouble) = self.trouble {
            return trouble;
        }
        if !self.has_session {
            // It may come in a moment.
            let is_over = turn.has_come(self.waits_since.saturating_add(limits::SESSION));
            return if is_over {
                Standing::Silent
            } else {
                Standing::Checking
            };
        }
        let is_believed = match self.changed_at {
            None => true,
            // Counted from the first change that the last answer doesn't know of, and not from the latest.
            Some(at) => !turn.has_come(at.saturating_add(limits::CHANGE_MAY_WAIT)),
        };
        if self.is_fresh && is_believed {
            Standing::Current
        } else {
            Standing::Checking
        }
    }
}

/// All paired computers, in the order of pairing.
#[derive(Debug, Default)]
pub(crate) struct Computers {
    pub lanes: Vec<Lane>,
    /// Which of them has this id of its own. `None` if several have it: after a restore from a backup, two computers can.
    machines: HashMap<Arc<str>, Option<Arc<ComputerName>>>,
}

impl Computers {
    /// Returns whether anything is different.
    pub fn set(&mut self, computers: Vec<Computer>, turn: &mut Turn) -> bool {
        if self.lanes.iter().map(|lane| &lane.computer).eq(&computers) {
            return false;
        }
        let names = names(&computers);
        let mut old = std::mem::take(&mut self.lanes);
        self.machines.clear();
        for (computer, name) in computers.into_iter().zip(names) {
            if let Some(machine) = &computer.machine {
                (self.machines.entry(machine.clone()))
                    .and_modify(|known| *known = None)
                    .or_insert_with(|| Some(name.clone()));
            }
            let known = old
                .iter()
                .position(|lane| lane.computer.key == computer.key);
            let lane = match known.map(|at| old.remove(at)) {
                Some(mut lane) => {
                    lane.computer = computer;
                    lane.name = name;
                    lane
                }
                None => Lane::new(computer, name, turn),
            };
            self.lanes.push(lane);
        }
        for mut lane in old {
            lane.stops(turn);
        }
        true
    }

    pub fn lane(&self, key: &ComputerKey) -> Option<&Lane> {
        self.lanes.iter().find(|lane| lane.computer.key == *key)
    }

    fn lane_mut(&mut self, key: &ComputerKey) -> Option<&mut Lane> {
        self.lanes.iter_mut().find(|lane| lane.computer.key == *key)
    }

    /// The paired computer with this id, if there's exactly one.
    pub fn by_machine(&self, machine: &str) -> Option<Arc<ComputerName>> {
        self.machines.get(machine).cloned().flatten()
    }

    pub fn opens(&mut self, turn: &Turn) {
        self.lanes.iter_mut().for_each(|lane| lane.opens(turn));
    }

    pub fn closes(&mut self, turn: &mut Turn) {
        self.lanes.iter_mut().for_each(|lane| lane.stops(turn));
    }

    pub fn session(&mut self, key: &ComputerKey, is_there: bool, turn: &Turn) {
        if let Some(lane) = self.lane_mut(key) {
            lane.session(is_there, turn);
        }
    }

    pub fn offers(&mut self, key: &ComputerKey, offers: Offers) {
        if let Some(lane) = self.lane_mut(key).filter(|lane| lane.has_session) {
            lane.offers = Some(offers);
        }
    }

    pub fn reads_now(&mut self, key: &ComputerKey, turn: &mut Turn) {
        if let Some(lane) = self.lane_mut(key) {
            lane.reads_now(turn);
        }
    }

    pub fn all_read_now(&mut self, turn: &mut Turn) {
        self.lanes.iter_mut().for_each(|lane| lane.reads_now(turn));
    }

    /// What has changed by it. Nothing, if nobody waits for it any more.
    pub fn heard(&mut self, ask: AskId, came: Came, turn: &mut Turn) -> Changed {
        for lane in &mut self.lanes {
            if let Some(reading) = lane.reading.take_if(|reading| reading.ask == ask) {
                return lane.hears(reading, came, turn);
            }
        }
        Changed::Nothing
    }

    pub fn noticed(&mut self, id: WatchId, body: &Body, turn: &mut Turn) {
        for lane in &mut self.lanes {
            if let Some(watch) = lane.watch.as_mut().filter(|watch| watch.id == id) {
                watch.is_heard = true;
                return lane.noticed(body, turn);
            }
        }
    }

    pub fn watch_ended(&mut self, id: WatchId, turn: &Turn) {
        for lane in &mut self.lanes {
            if lane.watch.take_if(|watch| watch.id == id).is_some() {
                lane.watch_rest.failed(turn);
            }
        }
    }

    /// Does what is due at each computer. Returns whether the answer of one has become current or has ceased to be.
    pub fn go_on(&mut self, is_open: bool, turn: &mut Turn) -> bool {
        let mut is_other = false;
        for lane in &mut self.lanes {
            let before = lane.is_current();
            lane.go_on(is_open, turn);
            is_other |= before != lane.is_current();
        }
        is_other
    }

    /// Takes what a computer said before the app was started. It never counts as current.
    pub fn restore(&mut self, key: &ComputerKey, installed: Installed, read_at: Millis) -> bool {
        let Some(lane) = self.lane_mut(key).filter(|lane| lane.known.is_none()) else {
            return false;
        };
        lane.known = Some(Known {
            installed: Arc::new(installed),
            read_at,
        });
        true
    }
}

/// How many characters of a key a mark has, unless more are needed.
const MARK: usize = 4;

/// The names of the paired computers, in their order. Two with the same name get the first characters of their keys, as many
/// as are needed to tell them apart.
fn names(computers: &[Computer]) -> Vec<Arc<ComputerName>> {
    let start =
        |key: &ComputerKey, length: usize| key.as_str().chars().take(length).collect::<String>();
    let name = |one: &Computer| {
        let others: Vec<&ComputerKey> = (computers.iter())
            .filter(|other| other.key != one.key && other.name == one.name)
            .map(|other| &other.key)
            .collect();
        let mut length = MARK;
        while length < one.key.as_str().len()
            && (others.iter()).any(|other| start(other, length) == start(&one.key, length))
        {
            length += 1;
        }
        Arc::new(ComputerName {
            key: one.key.clone(),
            name: one.name.clone(),
            mark: (!others.is_empty()).then(|| start(&one.key, length).into()),
        })
    };
    computers.iter().map(name).collect()
}
