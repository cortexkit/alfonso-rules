//! Computers that take a yes, keep it, and carry an update out, as the service is described; and an app that does what the crate says.
//!
//! No computer has ever said any of this. The clocks of the computers differ, as they do in reality.

use all_computers::{
    CountsThere, FromHere, Next, Reach, Run, RunState, Seen, Snapshot, Stand, StartEnd, order,
    ticks, where_it_stands,
};
use serde_json::{Value, json};

use crate::computers::{computer, part, report, with};

pub const SECOND: i64 = 1_000;
pub const MINUTE: i64 = 60 * SECOND;
pub const HOUR: i64 = 60 * MINUTE;

/// The fingerprint of the device whose app the tests look at, and of another one.
pub const ME: &str = "phone-1";
pub const OTHER: &str = "phone-2";

pub fn digest(plan: u64) -> String {
    format!("{plan:064x}")
}

#[derive(Clone, Debug)]
pub struct Yes {
    pub plan: u64,
    pub by: String,
    pub issued_at_ms: i64,
    /// By the computer's clock.
    pub good_until_ms: i64,
}

#[derive(Clone, Debug)]
pub struct Apply {
    pub plan: u64,
    pub by: Option<String>,
    /// The app has begun it on its own computer, which doesn't say so.
    pub is_own: bool,
    pub issued_at_ms: Option<i64>,
    pub started_at_ms: i64,
    /// `running` as long as nothing else stands here.
    pub state: &'static str,
    pub result: Option<&'static str>,
    pub worse: Option<Vec<&'static str>>,
    /// Why it failed. The disk is full if nothing else stands here.
    pub code: Option<&'static str>,
    pub finished_at_ms: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct Computer {
    pub id: &'static str,
    pub name: &'static str,
    pub here: bool,
    pub main: bool,
    /// By how much its clock differs.
    pub clock_ms: i64,
    /// Whether the app can reach it.
    pub is_connected: bool,
    /// What it would update to. `None` if it's up to date.
    pub plan: Option<u64>,
    /// The yes of this device, and that of the other one. Each has its own place there.
    pub yes: Option<Yes>,
    pub others_yes: Option<Yes>,
    /// It has accepted a start with its yes and doesn't show that yet. In truth it's at work.
    pub is_slow: bool,
    /// Somebody has unpaired it. The app doesn't know it any more, whatever goes on there.
    pub is_unpaired: bool,
    pub apply: Option<Apply>,
    /// Whether its part `broca` runs.
    pub is_well: bool,
    /// Its part `broca` starts, and isn't well before it has.
    pub is_coming_up: bool,
    /// Its answers leave out the plan of an update that was confirmed on this device, as the service may. They still say who confirmed it and when.
    pub leaves_plan_out: bool,
    /// No start ever reaches its CortexKit, and everything else does.
    pub never_starts: bool,
    /// A newer release than the computer knows itself. It finds that when an update begins, doesn't update then, and shows its new list a second later.
    pub newer: Option<u64>,
    /// What it says to a yes of this device as long as somebody hasn't allowed the device there.
    pub refuses_me: Option<&'static str>,
}

impl Computer {
    pub fn new(id: &'static str, name: &'static str, plan: u64) -> Self {
        Self {
            id,
            name,
            here: false,
            main: false,
            clock_ms: 0,
            is_connected: true,
            plan: Some(plan),
            yes: None,
            others_yes: None,
            is_slow: false,
            is_unpaired: false,
            apply: None,
            is_well: true,
            is_coming_up: false,
            leaves_plan_out: false,
            never_starts: false,
            newer: None,
            refuses_me: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.apply
            .as_ref()
            .is_some_and(|one| one.state == "running")
    }

    /// Whether it's at work in truth, whatever it says.
    pub fn is_at_work(&self) -> bool {
        self.is_running() || self.is_slow
    }

    /// The same, for an update that this device has begun.
    pub fn works_for_me(&self) -> bool {
        let by = |apply: &Apply| apply.by.as_deref() == Some(ME) || apply.is_own;
        self.is_slow || self.is_running() && self.apply.as_ref().is_some_and(by)
    }

    /// The yes of this device that it keeps now.
    pub fn kept(&self, now_ms: i64) -> Option<&Yes> {
        self.kept_of(ME, now_ms)
    }

    pub fn kept_of(&self, by: &str, now_ms: i64) -> Option<&Yes> {
        let now_ms = now_ms + self.clock_ms;
        let yes = if by == ME {
            &self.yes
        } else {
            &self.others_yes
        };
        let is_used = by == ME && self.is_slow;
        yes.as_ref()
            .filter(|yes| is_used || now_ms < yes.good_until_ms)
    }

    /// `updates.accept`.
    pub fn accept(
        &mut self,
        by: &str,
        issued_at_ms: i64,
        plan: &str,
        now_ms: i64,
    ) -> Result<(), &'static str> {
        if self.is_at_work() {
            return Err("update_running");
        }
        if let Some(code) = self.refuses_me.filter(|_| by == ME) {
            return Err(code);
        }
        let current = self.plan.ok_or("nothing_to_update")?;
        if digest(current) != plan {
            return Err("plan_stale");
        }
        if now_ms + self.clock_ms >= issued_at_ms + 2 * HOUR {
            return Err("approval_expired");
        }
        let yes = Yes {
            plan: current,
            by: by.to_owned(),
            issued_at_ms,
            good_until_ms: issued_at_ms + 2 * HOUR,
        };
        let place = if by == ME {
            &mut self.yes
        } else {
            &mut self.others_yes
        };
        *place = Some(yes);
        Ok(())
    }

    /// `updates.start`.
    pub fn start(&mut self, by: &str, plan: &str, now_ms: i64) -> Result<(), &'static str> {
        let Some(yes) = self.kept_of(by, now_ms).cloned() else {
            let same = self
                .apply
                .as_ref()
                .is_some_and(|apply| apply.by.as_deref() == Some(by) && digest(apply.plan) == plan);
            return same.then_some(()).ok_or("not_accepted");
        };
        if digest(yes.plan) != plan {
            return Err("plan_stale");
        }
        self.begin(yes.plan, Some((by, yes.issued_at_ms)), now_ms);
        Ok(())
    }

    /// Any update ends the yes.
    pub fn begin(&mut self, plan: u64, by: Option<(&str, i64)>, now_ms: i64) {
        assert!(!self.is_running());
        (self.yes, self.others_yes, self.is_slow) = (None, None, false);
        self.apply = Some(Apply {
            plan,
            by: by.map(|(by, _)| by.to_owned()),
            is_own: false,
            issued_at_ms: by.map(|(_, at)| at),
            started_at_ms: now_ms + self.clock_ms,
            state: "running",
            result: None,
            worse: None,
            code: None,
            finished_at_ms: None,
        });
        if self.newer.is_some_and(|newer| newer != plan) {
            self.fails("failed", Some("failed"));
            let apply = self.apply.as_mut().unwrap();
            apply.code = Some("plan_stale");
            apply.finished_at_ms = Some(now_ms + self.clock_ms);
        }
    }

    /// Whether an update has just ended because there's a newer release, and its list doesn't show that yet.
    pub fn looks_for_its_list(&self) -> bool {
        let apply = self.apply.as_ref();
        self.newer.is_some() && apply.is_some_and(|apply| apply.code == Some("plan_stale"))
    }

    /// That takes a second.
    fn finds_its_list(&mut self) {
        // What it has accepted in that second begins first.
        if self.looks_for_its_list()
            && !self.is_slow
            && let Some(newer) = self.newer.take()
        {
            self.plan = Some(newer);
            (self.yes, self.others_yes) = (None, None);
        }
    }

    /// What it has accepted shows now.
    pub fn shows_its_start(&mut self, now_ms: i64) {
        if self.is_slow {
            let yes = self.yes.clone().unwrap();
            self.begin(yes.plan, Some((&yes.by, yes.issued_at_ms)), now_ms);
        }
    }

    fn end(&mut self, state: &'static str, result: Option<&'static str>) -> &mut Apply {
        let apply = self.apply.as_mut().unwrap();
        assert_eq!(apply.state, "running");
        (apply.state, apply.result) = (state, result);
        apply
    }

    pub fn succeeds(&mut self) {
        self.end("succeeded", Some("updated")).worse = Some(Vec::new());
        self.plan = None;
    }

    /// It's updated, and its part `broca` doesn't run any more.
    pub fn succeeds_badly(&mut self) {
        self.end("succeeded", Some("updated")).worse = Some(vec!["broca"]);
        self.plan = None;
        self.is_well = false;
    }

    /// It's updated, and its part `broca` is still starting.
    pub fn succeeds_slowly(&mut self, now_ms: i64) {
        self.succeeds_badly();
        self.is_coming_up = true;
        self.apply.as_mut().unwrap().finished_at_ms = Some(now_ms + self.clock_ms);
    }

    pub fn fails(&mut self, state: &'static str, result: Option<&'static str>) {
        self.end(state, result);
    }

    /// Some parts are updated, and it says which ones aren't well any more.
    pub fn stops_halfway(&mut self, worse: Vec<&'static str>) {
        self.end("failed", Some("partly")).worse = Some(worse);
    }

    /// Its answer to `computer.read`.
    pub fn says(&self, now_ms: i64) -> Value {
        let broca = if self.is_well {
            json!({"name": "Model Runner"})
        } else if self.is_coming_up {
            json!({"name": "Model Runner", "state": "starting", "health": "unknown"})
        } else {
            json!({"name": "Model Runner", "state": "failed", "health": "unknown"})
        };
        let parts = [part("aft", "1.0.0"), with(part("broca", "1.0.0"), broca)];
        let apply = self.apply.as_ref().map(|apply| {
            let error = (apply.state != "running" && apply.result != Some("updated")).then(
                || json!({"code": apply.code.unwrap_or("x"), "sentence": "The disk is full."}),
            );
            let mut value = json!({
                "run_id": "r", "state": apply.state, "result": apply.result, "error": error,
                "plan_digest": digest(apply.plan), "started_at_ms": apply.started_at_ms,
                "finished_at_ms": apply.finished_at_ms,
            });
            let members = value.as_object_mut().unwrap();
            if let Some(by) = &apply.by {
                members.insert("by".into(), json!(by));
                members.insert("issued_at_ms".into(), json!(apply.issued_at_ms));
                if self.leaves_plan_out && by == ME {
                    members.insert("plan_digest".into(), Value::Null);
                }
            }
            if let Some(worse) = &apply.worse {
                members.insert("worse".into(), json!(worse));
            }
            value
        });
        let rows: &[_] = if self.plan.is_some() {
            &[("aft", Some("1.0.0"), "2.0.0")]
        } else {
            &[]
        };
        let report = with(
            report(rows),
            json!({"plan_digest": digest(self.plan.unwrap_or(0))}),
        );
        let mut from_here = if self.is_running() {
            json!({"possible": false, "code": "update_running", "sentence": "x"})
        } else if self.plan.is_none() {
            json!({"possible": false, "code": "nothing_to_update", "sentence": "x"})
        } else {
            json!({"possible": true})
        };
        let kept = [ME, OTHER].map(|by| self.kept_of(by, now_ms));
        let rows = kept.into_iter().flatten().map(|yes| {
            json!({
                "plan_digest": digest(yes.plan), "good_until_ms": yes.good_until_ms,
                "by": yes.by, "issued_at_ms": yes.issued_at_ms,
            })
        });
        let rows: Vec<Value> = rows.collect();
        if !rows.is_empty() {
            from_here["approvals"] = json!(rows);
        }
        with(
            computer(&parts),
            json!({
                "read_at_ms": now_ms + self.clock_ms,
                "updates": {"report": report, "apply": apply},
                "update_from_here": from_here,
            }),
        )
    }
}

/// What becomes of a start on its way.
#[derive(Clone, Copy, Debug)]
pub enum Fate {
    Arrives,
    /// Nobody gets it.
    IsLost,
    /// The computer takes it and doesn't show that yet.
    ShowsLate,
    Refused(&'static str),
    /// Connected Devices gets no answer from CortexKit there, which may have taken it all the same.
    NotReady {
        begins: bool,
    },
}

/// What an app knows of one computer, and what the tests know about that.
#[derive(Clone, Debug, Default)]
pub struct Known {
    snapshot: Option<Snapshot>,
    /// The computer as it was in truth when it gave that answer.
    pub as_read: Option<Computer>,
    pub read_ms: i64,
    pub reach: Option<Reach>,
    /// Since when it was gone, as the app has stored it, while nobody knows yet whether it's back.
    gone_since: Option<i64>,
    /// When the app asked for that answer. All of these count the steps of the world.
    pub asked: u64,
    /// Since when it's connected, or since when the app is open.
    pub since: u64,
    /// When something became known of its start last: that it goes out, or how it ended. 0 if there was none with this yes.
    pub called: u64,
    /// When the start went out last. 0 if there was none with this yes.
    pub sent: u64,
    /// How that start ended, if it has.
    pub end: Option<StartEnd<'static>>,
    /// When it was confirmed last.
    pub confirmed: u64,
    /// The same moment as it was signed.
    pub confirmed_ms: Option<i64>,
    /// When the update had begun that was its last one at that moment.
    pub earlier: Option<i64>,
}

impl Known {
    pub fn is_current(&self) -> bool {
        self.asked > self.since
    }

    /// Whether the app can't know that the start of this computer came to nothing or to its end.
    pub fn is_unclear(&self) -> bool {
        if self.called == 0 {
            return false;
        }
        if self.asked < self.called || self.end.is_none() {
            return true;
        }
        let may_have_begun = matches!(
            self.end,
            Some(StartEnd::Accepted | StartEnd::Lost | StartEnd::Refused("not_ready"))
        );
        let as_read = self.as_read.as_ref().unwrap();
        may_have_begun
            && !as_read.here
            && !as_read.is_running()
            && as_read.kept(self.read_ms).is_some()
    }

    /// Whether it's there, or was just now, and said last that it's at work.
    pub fn shows_work(&self, now_ms: i64) -> bool {
        let is_there = match self.reach {
            Some(Reach::Connected) => true,
            Some(Reach::Off {
                since_ms: Some(since),
            }) => (now_ms - since).abs() < 5 * MINUTE,
            _ => false,
        };
        is_there && self.as_read.as_ref().is_some_and(Computer::is_running)
    }
}

/// An answer on its way to the app.
#[derive(Clone, Debug)]
enum Flight {
    Read {
        id: &'static str,
        asked: u64,
        as_read: Box<Computer>,
        at_ms: i64,
    },
    Start {
        id: &'static str,
        end: StartEnd<'static>,
    },
}

impl Flight {
    fn id(&self) -> &'static str {
        match self {
            Self::Read { id, .. } | Self::Start { id, .. } => id,
        }
    }
}

/// The computers of one person, and the app on one device.
#[derive(Clone, Debug)]
pub struct World {
    pub now_ms: i64,
    pub computers: Vec<Computer>,
    pub known: Vec<Known>,
    pub run: Option<Run>,
    /// What the person went on with, as it stood on the screen. It counts until the computer is started or confirmed again.
    pub said: Vec<(&'static str, RunState)>,
    step: u64,
    flights: Vec<Flight>,
}

impl World {
    pub fn new(computers: Vec<Computer>) -> Self {
        let mut world = Self {
            now_ms: 1_798_800_000_000,
            known: vec![Known::default(); computers.len()],
            computers,
            run: None,
            said: Vec::new(),
            step: 0,
            flights: Vec::new(),
        };
        world.look();
        world
    }

    fn place(&self, id: &str) -> usize {
        self.computers.iter().position(|one| one.id == id).unwrap()
    }

    pub fn at(&mut self, id: &str) -> &mut Computer {
        let at = self.place(id);
        &mut self.computers[at]
    }

    pub fn known_of(&mut self, id: &str) -> &mut Known {
        let at = self.place(id);
        &mut self.known[at]
    }

    fn step(&mut self) -> u64 {
        self.step += 1;
        self.step
    }

    pub fn change(&mut self, change: impl FnOnce(&Run) -> Run) {
        self.run = self.run.as_ref().map(change);
    }

    /// The app sees which connections stand. With one that breaks, every answer on it is lost.
    pub fn notice(&mut self) {
        for at in 0..self.computers.len() {
            let (id, is_connected) = (self.computers[at].id, self.computers[at].is_connected);
            let was = self.known[at].reach;
            if is_connected {
                self.known[at].gone_since = None;
            }
            if is_connected && was != Some(Reach::Connected) {
                self.known[at].reach = Some(Reach::Connected);
                self.known[at].since = self.step();
            } else if !is_connected && matches!(was, None | Some(Reach::Connected)) {
                self.known[at].reach = Some(Reach::Off {
                    since_ms: self.known[at].gone_since.or(was.map(|_| self.now_ms)),
                });
                let (gone, rest) = self.flights.drain(..).partition(|one| one.id() == id);
                self.flights = rest;
                let gone: Vec<Flight> = gone;
                if gone.iter().any(|one| matches!(one, Flight::Start { .. })) {
                    self.start_ended(id, StartEnd::Lost);
                }
            }
        }
    }

    /// The app asks this computer how it is. The answer is from this moment, however late it comes.
    pub fn ask(&mut self, id: &str) {
        let asked = self.step();
        let as_read = self.at(id).clone();
        if as_read.is_connected && !as_read.is_unpaired {
            self.flights.push(Flight::Read {
                id: as_read.id,
                asked,
                as_read: Box::new(as_read),
                at_ms: self.now_ms,
            });
        }
    }

    pub fn on_the_way(&self) -> usize {
        self.flights.len()
    }

    /// One of the answers on their way is there. Returns whether it's older than what the app has already.
    pub fn arrives(&mut self, at: usize) -> bool {
        match self.flights.remove(at) {
            Flight::Start { id, end } => self.start_ended(id, end),
            Flight::Read {
                id,
                asked,
                as_read,
                at_ms,
            } => {
                let known = self.known_of(id);
                if asked < known.asked {
                    return true;
                }
                let body = as_read.says(at_ms).to_string();
                known.snapshot = Some(Snapshot::read(body.as_bytes()).unwrap());
                known.as_read = Some(*as_read);
                (known.asked, known.read_ms) = (asked, at_ms);
                if asked > known.called {
                    self.change(|run| run.read_anew(id));
                    self.said.retain(|(one, state)| {
                        *one != id || !matches!(state, RunState::Away { .. })
                    });
                }
            }
        }
        false
    }

    pub fn all_arrive(&mut self) {
        while self.on_the_way() > 0 {
            self.arrives(0);
        }
    }

    /// The app reads every computer that it can reach.
    pub fn look(&mut self) {
        self.notice();
        self.all_arrive();
        for at in 0..self.computers.len() {
            self.ask(self.computers[at].id);
        }
        self.all_arrive();
    }

    pub fn seen(&self) -> Vec<Seen<'_>> {
        self.computers
            .iter()
            .zip(&self.known)
            .filter(|(computer, _)| !computer.is_unpaired)
            .map(|(computer, known)| Seen {
                id: computer.id,
                name: computer.name,
                here: computer.here,
                main: computer.main,
                reach: known.reach.unwrap_or(Reach::Off { since_ms: None }),
                snapshot: known.snapshot.as_ref(),
                updates_from_here: FromHere::Offered,
                counts_there: CountsThere::Yes,
                clock_ahead_ms: None,
                is_current: known.is_current(),
            })
            .collect()
    }

    /// Those of these computers that can be ticked now, each with its plan.
    pub fn ticked(&self, ids: &[&str]) -> Vec<(&'static str, String)> {
        let seen = self.seen();
        let ticks = ticks(&seen);
        order(&seen, ids)
            .into_iter()
            .filter_map(|id| {
                let tick = ticks.iter().find(|tick| tick.id == id)?;
                let id = self.computers[self.place(id)].id;
                Some((id, tick.plan_digest.clone()?))
            })
            .collect()
    }

    /// The person has confirmed these plans, and the app stores that before it sends anything.
    pub fn confirm(&mut self, plans: &[(&'static str, String)]) {
        let listed: Vec<(&str, &str)> = plans.iter().map(|(id, plan)| (*id, &**plan)).collect();
        self.run = Some(match &self.run {
            Some(run) => run.confirmed_again(self.now_ms, &listed),
            None => Run::new(ME, self.now_ms, &listed),
        });
        for (id, _) in plans {
            let confirmed = self.step();
            let apply = self.at(id).apply.as_ref();
            let earlier = apply.map(|apply| apply.started_at_ms);
            let now_ms = self.now_ms;
            let known = self.known_of(id);
            (known.earlier, known.confirmed_ms) = (earlier, Some(now_ms));
            (known.called, known.end, known.confirmed) = (0, None, confirmed);
            known.sent = 0;
            self.said.retain(|(one, _)| one != id);
        }
    }

    /// The same, and each computer that can be reached takes the yes.
    pub fn press(&mut self, ids: &[&str]) {
        let now_ms = self.now_ms;
        let plans = self.ticked(ids);
        self.confirm(&plans);
        for (id, plan) in plans {
            let computer = self.at(id);
            if computer.is_connected && !computer.here {
                let answer = computer.accept(ME, now_ms, &plan, now_ms);
                self.takes_the_answer(id, answer);
            }
        }
        self.look();
    }

    fn takes_the_answer(&mut self, id: &str, answer: Result<(), &'static str>) {
        if let Err(code) = answer {
            self.change(|run| run.accept_refused(id, code));
        }
    }

    /// The app sends the same yes again to each computer that waits for a permission, and reads it after that. Returns to how many.
    pub fn sends_again(&mut self) -> u32 {
        let now_ms = self.now_ms;
        let lines = self.stand().lines.into_iter();
        let waiting: Vec<_> = lines
            .filter(|line| line.state == RunState::AllowThere)
            .collect();
        for line in &waiting {
            let run = self.run.as_ref().unwrap();
            let plan = run.computers().find(|(one, _)| *one == line.id).unwrap().1;
            let plan = plan.to_owned();
            let signed_ms = self.known_of(&line.id).confirmed_ms.unwrap();
            let computer = self.at(&line.id);
            // With five minutes more, because the clocks of two computers differ.
            let is_late = now_ms + computer.clock_ms >= signed_ms + 15 * MINUTE;
            let answer = if is_late {
                Err("approval_expired")
            } else {
                computer.accept(ME, signed_ms, &plan, now_ms)
            };
            let id = computer.id;
            self.takes_the_answer(id, answer);
            self.ask(id);
        }
        u32::try_from(waiting.len()).unwrap()
    }

    pub fn stand(&self) -> Stand {
        let (seen, run) = (self.seen(), self.run.as_ref().unwrap());
        let stand = where_it_stands(&seen, run, self.now_ms);
        // The order in which an app gives the computers doesn't count.
        let other: Vec<_> = seen.iter().rev().copied().collect();
        assert_eq!(where_it_stands(&other, run, self.now_ms), stand);
        // At no moment does the app lose anything when it's closed.
        let kept = Run::from_kept(&run.to_kept()).unwrap();
        assert_eq!(where_it_stands(&seen, &kept, self.now_ms), stand);
        stand
    }

    /// The person says "go on all the same" about this one, as its line stands there.
    pub fn goes_on(&mut self, id: &str) {
        let stand = self.stand();
        let line = stand.lines.iter().find(|line| line.id == id).unwrap();
        self.change(|run| run.goes_on(line));
        let id = self.at(id).id;
        self.said.retain(|(one, _)| *one != id);
        self.said.push((id, line.state.clone()));
    }

    /// The person stops the run after this one.
    pub fn stops(&mut self, after: &str) {
        self.change(|run| run.stops(after));
    }

    /// The app sends the start, and this becomes of it. Its answer is on its way then.
    pub fn send(&mut self, id: &str, fate: Fate) {
        let run = self.run.as_ref().unwrap();
        let plan = run.computers().find(|(one, _)| *one == id).unwrap().1;
        let plan = plan.to_owned();
        self.change(|run| run.starts(id));
        let (called, now_ms) = (self.step(), self.now_ms);
        let known = self.known_of(id);
        (known.called, known.end) = (called, None);
        known.sent = called;
        let computer = self.at(id);
        let id = computer.id;
        self.said.retain(|(one, _)| *one != id);
        let computer = self.at(id);
        let sent = |computer: &mut Computer| match computer.start(ME, &plan, now_ms) {
            Ok(()) => StartEnd::Accepted,
            Err(code) => StartEnd::Refused(code),
        };
        let end = match fate {
            _ if computer.never_starts && !computer.here => StartEnd::Refused("not_ready"),
            Fate::IsLost => StartEnd::Lost,
            Fate::Refused(code) => StartEnd::Refused(code),
            _ if computer.here => {
                assert_eq!(computer.plan.map(digest).as_deref(), Some(&*plan));
                computer.begin(computer.plan.unwrap(), None, now_ms);
                computer.apply.as_mut().unwrap().is_own = true;
                StartEnd::Accepted
            }
            _ if computer.is_slow => StartEnd::Accepted,
            Fate::Arrives => sent(computer),
            Fate::ShowsLate => {
                let has_yes = computer.kept(now_ms).is_some();
                computer.is_slow = has_yes;
                sent_late(has_yes)
            }
            Fate::NotReady { begins } => {
                if begins {
                    sent(computer);
                }
                StartEnd::Refused("not_ready")
            }
        };
        self.flights.push(Flight::Start { id, end });
    }

    fn start_ended(&mut self, id: &str, end: StartEnd<'static>) {
        self.change(|run| run.start_ended(id, end));
        let called = self.step();
        let known = self.known_of(id);
        (known.called, known.end) = (called, Some(end));
    }

    /// The app sends the start, the computer gets it, and its answer arrives.
    pub fn start(&mut self, id: &str) -> StartEnd<'static> {
        self.ends_with(id, Fate::Arrives)
    }

    /// The same with any end. The computer isn't read after that.
    pub fn ends_with(&mut self, id: &str, fate: Fate) -> StartEnd<'static> {
        self.send(id, fate);
        self.all_arrive();
        self.known_of(id).end.unwrap()
    }

    /// The app does what comes next if that's a start, and reads the computers.
    pub fn go_on(&mut self) -> Next {
        self.look();
        let next = self.stand().next;
        if let Next::Start(id) = &next {
            assert_eq!(self.start(id), StartEnd::Accepted);
            self.look();
        }
        next
    }

    /// The app is closed and opened again. It has what it has stored, and nobody knows yet which computers are there.
    pub fn close_and_open(&mut self) {
        let run = self.run.as_ref();
        self.run = run.map(|run| Run::from_kept(&run.to_kept()).unwrap());
        // Nothing that was on its way reaches it any more.
        for flight in std::mem::take(&mut self.flights) {
            if let Flight::Start { id, .. } = flight {
                let called = self.step();
                let known = self.known_of(id);
                (known.called, known.end) = (called, Some(StartEnd::Lost));
            }
        }
        for at in 0..self.known.len() {
            if let Some(Reach::Off { since_ms }) = self.known[at].reach {
                self.known[at].gone_since = since_ms;
            }
            self.known[at].reach = Some(Reach::Connected);
            self.known[at].since = self.step();
        }
    }

    pub fn after(&mut self, ms: i64) {
        self.passes(ms);
        self.look();
    }

    /// Time passes, and the app doesn't look.
    pub fn passes(&mut self, ms: i64) {
        self.now_ms += ms;
        let now_ms = self.now_ms;
        if ms >= SECOND {
            self.computers.iter_mut().for_each(Computer::finds_its_list);
        }
        // However slow it is, what it has accepted shows before the yes would have ended.
        for computer in &mut self.computers {
            let until = computer.yes.as_ref().map(|yes| yes.good_until_ms);
            if until.is_some_and(|until| until <= now_ms + computer.clock_ms + MINUTE) {
                computer.shows_its_start(now_ms);
            }
        }
        if ms >= MINUTE {
            for computer in &mut self.computers {
                computer.shows_its_start(now_ms);
            }
        }
    }

    /// The clock of this device is set back. Those of the other computers go on as before.
    pub fn clock_is_set_back(&mut self, ms: i64) {
        self.now_ms -= ms;
        for computer in self.computers.iter_mut().filter(|one| !one.here) {
            computer.clock_ms += ms;
        }
    }
}

fn sent_late(has_yes: bool) -> StartEnd<'static> {
    if has_yes {
        StartEnd::Accepted
    } else {
        StartEnd::Refused("not_accepted")
    }
}
