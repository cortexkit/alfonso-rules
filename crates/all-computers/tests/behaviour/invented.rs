//! Computers that take a yes, keep it, and carry an update out, as the service is described; and an app that does what the crate says.
//!
//! No computer has ever said any of this. The clocks of the computers differ, as they do in reality.

use all_computers::{
    FromHere, Next, Reach, Run, Seen, Snapshot, Stand, order, run_in_sight, ticks, where_it_stands,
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
    pub issued_at_ms: Option<i64>,
    pub started_at_ms: i64,
    /// `running` as long as nothing else stands here.
    pub state: &'static str,
    pub result: Option<&'static str>,
    pub worse: Option<Vec<&'static str>>,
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
    pub yes: Option<Yes>,
    pub apply: Option<Apply>,
    /// Whether its part `broca` runs.
    pub is_well: bool,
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
            apply: None,
            is_well: true,
        }
    }

    pub fn is_running(&self) -> bool {
        self.apply
            .as_ref()
            .is_some_and(|one| one.state == "running")
    }

    /// The yes that it keeps now.
    pub fn kept(&self, now_ms: i64) -> Option<&Yes> {
        let now_ms = now_ms + self.clock_ms;
        self.yes.as_ref().filter(|yes| now_ms < yes.good_until_ms)
    }

    /// `updates.accept`.
    pub fn accept(
        &mut self,
        by: &str,
        issued_at_ms: i64,
        plan: &str,
        now_ms: i64,
    ) -> Result<(), &'static str> {
        if self.is_running() {
            return Err("update_running");
        }
        let current = self.plan.ok_or("nothing_to_update")?;
        if digest(current) != plan {
            return Err("plan_stale");
        }
        self.yes = Some(Yes {
            plan: current,
            by: by.to_owned(),
            issued_at_ms,
            good_until_ms: now_ms + self.clock_ms + 2 * HOUR,
        });
        Ok(())
    }

    /// `updates.start`.
    pub fn start(&mut self, by: &str, plan: &str, now_ms: i64) -> Result<(), &'static str> {
        let Some(yes) = self.kept(now_ms).filter(|yes| yes.by == by).cloned() else {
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
        self.yes = None;
        self.apply = Some(Apply {
            plan,
            by: by.map(|(by, _)| by.to_owned()),
            issued_at_ms: by.map(|(_, at)| at),
            started_at_ms: now_ms + self.clock_ms,
            state: "running",
            result: None,
            worse: None,
        });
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

    pub fn fails(&mut self, state: &'static str, result: Option<&'static str>) {
        self.end(state, result);
    }

    /// Its answer to `computer.read`.
    pub fn says(&self, now_ms: i64) -> Value {
        let broca = if self.is_well {
            json!({"name": "Model Runner"})
        } else {
            json!({"name": "Model Runner", "state": "failed", "health": "unknown"})
        };
        let parts = [part("aft", "1.0.0"), with(part("broca", "1.0.0"), broca)];
        let apply = self.apply.as_ref().map(|apply| {
            let error = (apply.state != "running" && apply.result != Some("updated"))
                .then(|| json!({"code": "x", "sentence": "The disk is full."}));
            let mut value = json!({
                "run_id": "r", "state": apply.state, "result": apply.result, "error": error,
                "plan_digest": digest(apply.plan), "started_at_ms": apply.started_at_ms,
            });
            let members = value.as_object_mut().unwrap();
            if let Some(by) = &apply.by {
                members.insert("by".into(), json!(by));
                members.insert("issued_at_ms".into(), json!(apply.issued_at_ms));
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
        if let Some(yes) = self.kept(now_ms) {
            from_here["accepted"] = json!({
                "plan_digest": digest(yes.plan), "good_until_ms": yes.good_until_ms,
                "by": yes.by, "issued_at_ms": yes.issued_at_ms,
            });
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

/// What an app keeps of one computer, also while it's closed.
#[derive(Clone, Debug, Default)]
struct Known {
    snapshot: Option<Snapshot>,
    reach: Option<Reach>,
    start_sent: bool,
}

/// The computers of one person, and the app on one device.
#[derive(Clone, Debug)]
pub struct World {
    pub now_ms: i64,
    pub computers: Vec<Computer>,
    known: Vec<Known>,
    pub run: Option<Run>,
    pub past: Vec<String>,
}

impl World {
    pub fn new(computers: Vec<Computer>) -> Self {
        let mut world = Self {
            now_ms: 1_798_800_000_000,
            known: vec![Known::default(); computers.len()],
            computers,
            run: None,
            past: Vec::new(),
        };
        world.look();
        world
    }

    pub fn at(&mut self, id: &str) -> &mut Computer {
        let found = self.computers.iter_mut().find(|one| one.id == id);
        found.unwrap()
    }

    /// The app reads every computer that it can reach.
    pub fn look(&mut self) {
        for (computer, known) in self.computers.iter().zip(&mut self.known) {
            if computer.is_connected {
                let body = computer.says(self.now_ms).to_string();
                known.snapshot = Some(Snapshot::read(body.as_bytes()).unwrap());
                known.reach = Some(Reach::Connected);
                known.start_sent = false;
            } else if known.reach == Some(Reach::Connected) || known.reach.is_none() {
                known.reach = Some(Reach::Off {
                    since_ms: known.reach.map(|_| self.now_ms),
                });
            }
        }
    }

    pub fn seen(&self) -> Vec<Seen<'_>> {
        self.computers
            .iter()
            .zip(&self.known)
            .map(|(computer, known)| Seen {
                id: computer.id,
                name: computer.name,
                here: computer.here,
                main: computer.main,
                reach: known.reach.unwrap_or(Reach::Off { since_ms: None }),
                snapshot: known.snapshot.as_ref(),
                updates_from_here: FromHere::Offered,
                counts_there: Some(true),
                clock_ahead_ms: None,
                start_sent: known.start_sent,
                start_refused: false,
            })
            .collect()
    }

    /// The person confirms the updates of these computers, and each one that can be reached takes the yes.
    pub fn press(&mut self, ids: &[&str]) {
        let plans: Vec<(String, String)> = {
            let seen = self.seen();
            let ticks = ticks(&seen);
            order(&seen, ids)
                .into_iter()
                .filter_map(|id| {
                    let tick = ticks.iter().find(|tick| tick.id == id)?;
                    Some((tick.id.clone(), tick.plan_digest.clone()?))
                })
                .collect()
        };
        let now_ms = self.now_ms;
        for (id, plan) in &plans {
            let computer = self.at(id);
            if computer.is_connected && !computer.here {
                computer.accept(ME, now_ms, plan, now_ms).ok();
            }
        }
        let plans: Vec<(&str, &str)> = plans
            .iter()
            .map(|(id, plan)| (id.as_str(), plan.as_str()))
            .collect();
        self.run = Some(match &self.run {
            Some(run) => run.confirmed_again(now_ms, &plans),
            None => Run::new(ME, now_ms, &plans),
        });
        self.look();
    }

    pub fn stand(&self) -> Stand {
        let past: Vec<&str> = self.past.iter().map(String::as_str).collect();
        let (seen, run) = (self.seen(), self.run.as_ref().unwrap());
        let stand = where_it_stands(&seen, run, &past, self.now_ms);
        // The order in which an app gives the computers doesn't count.
        let other: Vec<_> = seen.iter().rev().copied().collect();
        assert_eq!(where_it_stands(&other, run, &past, self.now_ms), stand);
        stand
    }

    /// The app sends the start, and the computer gets it.
    pub fn start(&mut self, id: &str) -> Result<(), &'static str> {
        let run = self.run.clone().unwrap();
        let plan = run.computers().find(|(one, _)| *one == id).unwrap().1;
        let now_ms = self.now_ms;
        let at = self.computers.iter().position(|one| one.id == id).unwrap();
        self.known[at].start_sent = true;
        let computer = &mut self.computers[at];
        if computer.here {
            assert_eq!(computer.plan.map(digest).as_deref(), Some(plan));
            computer.begin(computer.plan.unwrap(), None, now_ms);
            return Ok(());
        }
        computer.start(ME, plan, now_ms)
    }

    /// The app does what comes next if that's a start, and reads the computers.
    pub fn go_on(&mut self) -> Next {
        self.look();
        let next = self.stand().next;
        if let Next::Start(id) = &next {
            self.start(id).unwrap();
            self.look();
        }
        next
    }

    /// The app is closed and opened again. All that it has then is what it knew of the computers last.
    pub fn close_and_open(&mut self) {
        self.run = None;
        self.past.clear();
        self.look();
        self.run = run_in_sight(&self.seen(), ME);
    }

    pub fn after(&mut self, ms: i64) {
        self.now_ms += ms;
        self.look();
    }
}
