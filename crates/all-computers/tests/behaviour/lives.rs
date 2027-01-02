//! Random lives of several computers and one app, in which everything that can happen happens at any time.
//!
//! The sentence that they check is in [`check_start`]: a second computer never begins while an earlier one is at work, or while nobody knows whether
//! it is, unless the person said so. It's checked against what the invented computers really do and against what really became of each call,
//! never against what the crate says.

use all_computers::{Next, Reach, RunState, Stand, StartEnd, Stop, ticks, words};
use sentences::{Language, text};

use crate::{
    invented::{Apply, Computer, Fate, HOUR, Known, ME, MINUTE, OTHER, SECOND, World, digest},
    random::Dice,
};

/// How often something happened, so that no rule holds only because nothing ever did.
#[derive(Debug, Default)]
struct Seldom {
    starts: u32,
    own_starts: u32,
    /// The same start once more.
    repeated: u32,
    lost_starts: u32,
    refused_starts: u32,
    shown_late: u32,
    refused_yes: u32,
    lost_yes: u32,
    /// A yes that went out once more, because somebody had to allow this device there first.
    sent_again: u32,
    old_answers: u32,
    unpaired: u32,
    /// The same start once more, without one of the computers.
    followed: u32,
    /// What was confirmed when nothing could join the run any more.
    dropped: u32,
    questions: u32,
    /// One of the questions was about a computer that never starts.
    never_started: u32,
    /// Or about one that was updated and has gone since.
    gone_since: u32,
    again: u32,
    /// An update that didn't begin, because the computer had found a newer release.
    another_list: u32,
    /// The person has stopped the run.
    stopped: u32,
    /// Before the first start of all.
    asked_first: u32,
    reopened: u32,
    clock_back: u32,
    done: u32,
    over: u32,
    /// A computer that was at work in truth when the run was over.
    given_up: u32,
}

fn computers(dice: &mut Dice) -> Vec<Computer> {
    let names = [
        ("1", "Birch"),
        ("2", "Oak server"),
        ("3", "Willow"),
        ("4", "Elm"),
    ];
    let count = 2 + dice.next(3);
    let here = dice.next(8);
    let main = dice.next(count);
    let clocks = [0, 8 * MINUTE, -8 * MINUTE, 40 * SECOND];
    names[..count]
        .iter()
        .enumerate()
        .map(|(at, (id, name))| Computer {
            here: at == here,
            main: at == main,
            clock_ms: if at == here { 0 } else { dice.one(&clocks) },
            leaves_plan_out: dice.next(3) == 0,
            never_starts: dice.next(8) == 0,
            refuses_me: (dice.next(6) == 0).then_some("approver_waiting"),
            ..Computer::new(id, name, 10 * (at as u64 + 1))
        })
        .collect()
}

/// A life, and what the test keeps of it besides.
struct Life<'d> {
    world: World,
    dice: &'d mut Dice,
    count: &'d mut Seldom,
    /// The computers that were at work when a run was over, which was right then.
    given_up: Vec<&'static str>,
    /// The same, and it was three hours after the last confirmation. Nobody counts on them any more.
    given_up_late: Vec<&'static str>,
    /// When the run was confirmed last, by the clock of the device then.
    newest_ms: i64,
    /// For which confirmation the app has updated its own computer.
    own_begun: Option<u64>,
    /// On which ones nothing may begin any more, because the person has stopped the run.
    stopped: Vec<&'static str>,
    /// These, and the one that was still followed to its end. Nobody is asked to confirm them once more.
    not_asked: Vec<&'static str>,
    /// Nobody has confirmed anything since then.
    is_stopping: bool,
}

/// An update that this device began and that left something behind, as far as the computer has said so.
fn went_wrong(known: &Known) -> Option<&Apply> {
    let computer = known.as_read.as_ref()?;
    let apply = computer.apply.as_ref()?;
    let is_bad = match apply.state {
        "running" => false,
        "succeeded" => match &apply.worse {
            Some(all) => !computer.is_well && !all.is_empty(),
            // An older computer doesn't compare, so only what surely doesn't run counts.
            None => !computer.is_well && !computer.is_coming_up,
        },
        _ => apply.result != Some("nothing_changed") && apply.code != Some("plan_stale"),
    };
    let is_mine = apply.by.as_deref() == Some(ME) || apply.is_own;
    (is_bad && is_mine).then_some(apply)
}

/// What a line says of a computer that may be at work without showing it.
fn is_about_nothing_known(state: &RunState) -> bool {
    matches!(state, RunState::Away { .. } | RunState::DoesntStart)
}

/// An update that this device began since the last confirmation, and that ended well.
fn went_well(known: &Known) -> bool {
    let apply = known.as_read.as_ref().and_then(|one| one.apply.as_ref());
    apply.is_some_and(|apply| {
        let is_mine = apply.by.as_deref() == Some(ME) || apply.is_own;
        let is_this_one = Some(apply.started_at_ms) > known.earlier;
        is_mine && is_this_one && apply.state == "succeeded"
    })
}

impl Life<'_> {
    fn is_in_run(&self, id: &str) -> bool {
        let run = self.world.run.as_ref();
        run.is_some_and(|run| run.computers().any(|(one, _)| one == id))
    }

    fn said(&self, id: &str, is: fn(&RunState) -> bool) -> bool {
        let mut said = self.world.said.iter();
        said.any(|(one, state)| *one == id && is(state))
    }

    /// What has to hold whenever something is started.
    fn check_start(&self, id: &str) {
        let world = &self.world;
        let now_ms = world.now_ms;
        let at = world.computers.iter().position(|one| one.id == id).unwrap();
        let (this, known) = (&world.computers[at], &world.known[at]);
        assert!(!self.stopped.contains(&this.id), "stopped: {this:?}");
        let sent = known.sent;
        assert_eq!(known.reach, Some(Reach::Connected));
        assert!(known.is_current(), "on an old answer: {this:?}");
        // The same start once more, because nobody knows what became of the last one.
        let is_repeated = known.called > 0 && known.is_unclear()
            || this.here && matches!(known.end, Some(StartEnd::Accepted | StartEnd::Lost));
        if this.here {
            assert_ne!(self.own_begun, Some(known.confirmed), "its own twice");
        }
        let others = world.computers.iter().zip(&world.known);
        for (other, known) in others.filter(|(other, _)| other.id != id) {
            let went_on_without = self.said(other.id, is_about_nothing_known);
            // The app knows nothing any more of one that somebody has unpaired. Nothing new begins after that, and a start that was decided before
            // goes on as beside one that's away.
            let shows_work = known.shows_work(now_ms) && !other.is_unpaired;
            let run = world.run.as_ref().unwrap().to_kept();
            let what = || format!("{other:?}\n{known:?}\nbeside {this:?}\nin {run}");
            if !self.is_in_run(other.id) {
                let is_given_up = self.given_up.contains(&other.id);
                let is_seen =
                    shows_work && !other.is_unpaired && known.reach == Some(Reach::Connected);
                assert!(
                    !other.works_for_me() || is_given_up && !is_seen,
                    "forgotten at work: {}",
                    what()
                );
                continue;
            }
            assert!(is_repeated || !other.is_unpaired, "after: {}", what());
            // Nobody else's update either, if it's known.
            assert!(!shows_work, "two at work: {}", what());
            // Another one that was started since then can be at work, and nobody decided about the two together.
            let is_repeated = is_repeated && known.sent < sent;
            if is_repeated {
                // It was decided before. Only one that's there, or was just now, has to be waited for.
                let is_unread = known.called > known.asked || known.end.is_none();
                let is_there = known.reach == Some(Reach::Connected) && !other.is_unpaired;
                assert!(
                    !(is_there && known.called > 0 && is_unread),
                    "before it has answered: {}",
                    what()
                );
                continue;
            }
            let is_forgotten = self.given_up_late.contains(&other.id);
            assert!(
                went_on_without || is_forgotten || !other.works_for_me(),
                "two at work: {}",
                what()
            );
            // Its new version can have taken it away after the update had ended.
            assert!(
                went_on_without
                    || known.reach == Some(Reach::Connected)
                    || !went_well(known)
                    || self.said(other.id, |said| matches!(said, RunState::Trouble { .. })),
                "past one that's gone: {}",
                what()
            );
            assert!(
                went_on_without || !known.is_unclear(),
                "nobody knows: {}",
                what()
            );
            assert!(
                known.reach != Some(Reach::Connected) || known.is_current(),
                "an old answer: {}",
                what()
            );
            // What went wrong since it was confirmed, as far as the app can know it.
            let wrong = went_wrong(known).filter(|apply| Some(apply.started_at_ms) > known.earlier);
            let went_on = self.said(other.id, |said| {
                matches!(
                    said,
                    RunState::Trouble { .. } | RunState::NotFinished { .. }
                )
            });
            assert!(
                went_on
                    // Away and not read since the start: its line says that nobody knows, and the person went on with that.
                    || went_on_without && known.asked < known.called
                    || wrong.is_none(),
                "past trouble: {}",
                what()
            );
            if this.here {
                let has_refused = matches!(known.end, Some(StartEnd::Refused(_)));
                let as_read = known.as_read.as_ref().unwrap();
                // An earlier one for the same plan doesn't count.
                let waits = as_read.kept(known.read_ms).filter(|yes| {
                    let is_last = Some(yes.issued_at_ms) == known.confirmed_ms;
                    is_last && Some(yes.plan) == as_read.plan
                });
                let is_there = known.reach == Some(Reach::Connected);
                assert!(
                    !is_there
                        || has_refused
                        || waits.is_none()
                        || went_on_without
                        || self.stopped.contains(&other.id),
                    "the app's own before {}",
                    what()
                );
            }
        }
    }

    /// Forgets the run, if that was right.
    fn is_over(&mut self) {
        let now_ms = self.world.now_ms;
        let is_late = now_ms - self.newest_ms >= 3 * HOUR;
        let all = self.world.computers.iter().zip(&self.world.known);
        for (computer, known) in all {
            if !self.is_in_run(computer.id) || !computer.works_for_me() {
                continue;
            }
            let went_on_without = self.said(computer.id, is_about_nothing_known);
            assert!(
                computer.is_unpaired
                    || went_on_without
                    || is_late && !known.shows_work(now_ms)
                    || self.given_up_late.contains(&computer.id),
                "over while it's at work: {computer:?}\n{known:?}"
            );
            self.given_up.push(computer.id);
            if is_late {
                self.given_up_late.push(computer.id);
            }
            self.count.given_up += 1;
        }
        self.count.over += 1;
        self.world.run = None;
    }

    /// Something that the app has no part in.
    fn something_happens(&mut self) {
        let (world, dice) = (&mut self.world, &mut *self.dice);
        let now_ms = world.now_ms;
        let at = dice.next(world.computers.len());
        let what = dice.next(34);
        let computer = &mut world.computers[at];
        match what {
            0..=4 if !computer.here => computer.is_connected = !computer.is_connected,
            5..=10 if computer.is_running() => computer.succeeds(),
            11 if computer.is_running() => computer.succeeds_badly(),
            12 if computer.is_running() => {
                let (state, result) = dice.one(&[
                    ("failed", Some("nothing_changed")),
                    ("failed", Some("partly")),
                    ("failed", Some("failed")),
                    ("interrupted", None),
                ]);
                computer.fails(state, result);
            }
            32 if computer.is_running() => computer.succeeds_slowly(now_ms),
            // It has crashed instead.
            33 => computer.is_coming_up = false,
            13 => computer.is_well = true,
            // An older computer doesn't compare.
            14 => {
                if let Some(apply) = &mut computer.apply {
                    apply.worse = None;
                }
            }
            // A new release.
            15 | 23 | 24 if !computer.is_at_work() => {
                computer.plan = Some(computer.plan.unwrap_or(10 * (at as u64 + 1)) + 1);
                computer.newer = None;
                (computer.yes, computer.others_yes) = (None, None);
            }
            // Or one that the computer doesn't know of yet.
            30 | 31 if !computer.is_at_work() => {
                computer.newer = computer.plan.map(|plan| plan + 1);
            }
            // Somebody takes the confirmation back.
            16 if !computer.is_slow => computer.yes = None,
            // Somebody updates it there.
            17 if !computer.is_at_work() => {
                if let Some(plan) = computer.plan {
                    computer.begin(plan, None, now_ms);
                }
            }
            // Another device confirms, and perhaps starts.
            18 if !computer.here && !computer.is_at_work() => {
                if let Some(plan) = computer.plan.map(digest) {
                    computer.accept(OTHER, now_ms, &plan, now_ms).unwrap();
                    if dice.next(2) == 0 {
                        computer.start(OTHER, &plan, now_ms).unwrap();
                    }
                }
            }
            19 | 20 => computer.shows_its_start(now_ms),
            21 | 25 if !computer.here && (computer.is_unpaired || dice.next(3) == 0) => {
                computer.is_unpaired = !computer.is_unpaired;
                self.count.unpaired += u32::from(computer.is_unpaired);
            }
            26 | 27 => computer.refuses_me = None,
            28 if computer.refuses_me.is_some() => computer.refuses_me = Some("not_an_approver"),
            22 if dice.next(4) == 0 => {
                world.clock_is_set_back(dice.one(&[2 * SECOND, 20 * MINUTE]));
                self.count.clock_back += 1;
            }
            _ => {}
        }
    }

    /// The person confirms. Any yes can be refused or get lost, and the app can be closed in between.
    fn confirm(&mut self, ids: &[&str]) {
        let plans = self.world.ticked(ids);
        // While the person is being checked, life goes on, and so does the app.
        for _ in 0..self.dice.next(3) {
            self.something_happens();
            self.answers_arrive();
            self.world.passes(SECOND);
            self.world.notice();
            if self.world.run.is_some() && self.dice.next(2) == 0 {
                let stand = self.world.stand();
                if let Next::Start(id) = &stand.next {
                    self.sends(id);
                }
            }
        }
        if self.world.run.is_some() {
            match self.world.stand().next {
                Next::Done | Next::AskAgain { .. } | Next::AskToGoOn { .. } => {}
                Next::Over => self.is_over(),
                Next::Start(_) | Next::Wait => {
                    self.count.dropped += 1;
                    return;
                }
            }
        }
        let now_ms = self.world.now_ms;
        self.world.confirm(&plans);
        if !plans.is_empty() {
            self.newest_ms = now_ms;
            self.is_stopping = false;
        }
        for (id, plan) in plans {
            self.given_up.retain(|one| *one != id);
            self.stopped.retain(|one| *one != id);
            self.not_asked.retain(|one| *one != id);
            let code = match self.dice.next(16) {
                0 => Some("not_an_approver"),
                1 => {
                    self.count.lost_yes += 1;
                    continue;
                }
                _ => None,
            };
            let computer = self.world.at(id);
            if computer.here || !computer.is_connected {
                continue;
            }
            let answer = match code {
                Some(code) => Err(code),
                None => computer.accept(ME, now_ms, &plan, now_ms),
            };
            if let Err(code) = answer {
                let run = self.world.run.as_ref();
                self.world.run = run.map(|run| run.accept_refused(id, code));
                self.count.refused_yes += 1;
            }
        }
        if self.dice.next(12) == 0 {
            self.world.close_and_open();
        } else {
            self.world.look();
        }
    }

    /// Some of the answers that are on their way arrive, in any order.
    fn answers_arrive(&mut self) {
        for _ in 0..self.dice.next(5) {
            if self.world.on_the_way() > 0 {
                let at = self.dice.next(self.world.on_the_way());
                self.count.old_answers += u32::from(self.world.arrives(at));
            }
        }
    }

    fn sends(&mut self, id: &str) {
        self.check_start(id);
        self.count.starts += 1;
        let at = self.world.computers.iter().position(|one| one.id == id);
        let known = &self.world.known[at.unwrap()];
        let confirmed = known.confirmed;
        self.count.repeated += u32::from(known.called > 0);
        let fates = [
            Fate::IsLost,
            Fate::ShowsLate,
            Fate::Refused("no_room"),
            Fate::Refused("not_detached"),
            Fate::NotReady { begins: true },
            Fate::NotReady { begins: false },
        ];
        let fate = match self.dice.next(2) {
            0 => self.dice.one(&fates),
            _ => Fate::Arrives,
        };
        let run = self.world.run.as_ref().unwrap();
        let plan = run.computers().find(|(one, _)| *one == id).unwrap().1;
        let plan = plan.to_owned();
        let computer = self.world.at(id);
        let is_here = computer.here;
        let fate = match fate {
            // It's at work with something else, and says so now.
            _ if computer.is_running() && (is_here || !computer.works_for_me()) => {
                Fate::Refused("update_running")
            }
            // The app's own computer refuses like any other what it has no plan for.
            _ if is_here && computer.plan.map(digest).as_ref() != Some(&plan) => {
                Fate::Refused("plan_stale")
            }
            Fate::Refused(_) if computer.is_at_work() => Fate::Arrives,
            Fate::ShowsLate | Fate::NotReady { .. } if is_here => Fate::Arrives,
            fate => fate,
        };
        match fate {
            Fate::IsLost => self.count.lost_starts += 1,
            Fate::Refused(_) => self.count.refused_starts += 1,
            Fate::ShowsLate => self.count.shown_late += 1,
            _ => {}
        }
        if is_here {
            self.count.own_starts += 1;
            if matches!(fate, Fate::Arrives) {
                self.own_begun = Some(confirmed);
            }
        }
        self.world.send(id, fate);
        let apply = self.world.at(id).apply.as_ref();
        let has_found = apply.is_some_and(|apply| apply.code == Some("plan_stale"));
        self.count.another_list += u32::from(has_found);
        // Somebody unpairs another one.
        let other = self.dice.next(self.world.computers.len());
        let other = &mut self.world.computers[other];
        if self.dice.next(4) == 0 && other.id != id && !other.here {
            other.is_unpaired = true;
            self.count.unpaired += 1;
        }
        // The connection is lost right after it, and its answer with that.
        if !is_here && self.dice.next(4) == 0 {
            self.world.at(id).is_connected = false;
            self.world.notice();
        }
    }

    /// What the app and the person do with what comes next. Returns where the run stood.
    fn goes_on(&mut self) -> Option<Stand> {
        self.world.run.as_ref()?;
        let stand = self.world.stand();
        let language = self.dice.one(&Language::ALL);
        for line in &stand.lines {
            assert!(!text(&words::run_line(language, line)).is_empty());
        }
        assert!(
            !self.is_stopping
                || !matches!(stand.next, Next::AskToGoOn { .. } | Next::AskAgain { .. }),
            "it asks after the person has stopped it: {stand:?}"
        );
        if let Stop::Possible(after) = &stand.stop
            && self.dice.next(12) == 0
        {
            self.not_asked = self.world.computers.iter().map(|one| one.id).collect();
            self.stopped = self.not_asked.clone();
            self.stopped.retain(|id| *id != after.id);
            self.is_stopping = true;
            self.count.stopped += 1;
            self.world.stops(&after.id);
            return Some(self.world.stand());
        }
        let is_question = matches!(stand.next, Next::AskToGoOn { .. });
        assert_eq!(words::go_on(language, &stand).is_some(), is_question);
        match &stand.next {
            Next::Start(id) => {
                let run = self.world.run.as_ref().unwrap();
                let is_missing = run.computers().count() > stand.lines.len();
                self.count.followed += u32::from(is_missing);
                self.sends(id);
                // The app goes on trying while nothing else happens.
                while self.world.at(id).never_starts && self.dice.next(30) > 0 {
                    self.world.after(10 * SECOND);
                    if self.world.stand().next != stand.next {
                        break;
                    }
                    self.check_start(id);
                    self.world.send(id, Fate::Arrives);
                }
            }
            Next::AskToGoOn { about, then } => {
                assert_ne!(about, then);
                self.count.questions += 1;
                let line = stand.lines.iter().find(|line| line.id == *about).unwrap();
                self.count.never_started += u32::from(line.state == RunState::DoesntStart);
                let known = self.world.known_of(about);
                let has_gone = known.reach != Some(Reach::Connected) && went_well(known);
                self.count.gone_since += u32::from(has_gone);
                if self.dice.next(3) == 0 {
                    self.world.goes_on(about);
                }
            }
            Next::AskAgain { ids, .. } => {
                self.count.again += 1;
                let waits = |line: &all_computers::RunLine| {
                    matches!(line.state, RunState::Waits(_)) && ids.contains(&line.id)
                };
                self.count.asked_first += u32::from(stand.lines.iter().any(waits));
                assert!(words::ask_again(language, &stand).is_some());
                if self.dice.next(3) == 0 {
                    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
                    self.confirm(&ids);
                }
            }
            Next::Wait => {}
            Next::Done => self.count.done += 1,
            Next::Over => self.is_over(),
        }
        // The button that updates more computers stands there again, and they join this run.
        let can_join = matches!(
            stand.next,
            Next::Done | Next::AskAgain { .. } | Next::AskToGoOn { .. }
        );
        if can_join && self.world.stand() == stand && self.dice.next(12) == 0 {
            self.confirms_some();
        }
        Some(stand)
    }

    fn confirms_some(&mut self) {
        let ids: Vec<&str> = self.world.computers.iter().map(|one| one.id).collect();
        let ids: Vec<&str> = ids.into_iter().filter(|_| self.dice.next(4) > 0).collect();
        self.confirm(&ids);
    }

    fn lives(&mut self) {
        for _ in 0..40 {
            for _ in 0..self.dice.next(3) {
                self.something_happens();
            }
            let pause = self.dice.one(&[
                SECOND,
                20 * SECOND,
                2 * MINUTE,
                2 * MINUTE,
                6 * MINUTE,
                50 * MINUTE,
            ]);
            self.world.passes(pause);
            if self.dice.next(6) == 0 {
                self.world.close_and_open();
                self.count.reopened += 1;
                self.goes_on();
            }
            self.world.notice();
            // The app asks often enough, and the answers take their time.
            for at in 0..self.world.computers.len() {
                if self.dice.next(3) > 0 {
                    self.world.ask(self.world.computers[at].id);
                }
            }
            if self.world.run.is_none() {
                self.world.look();
                self.confirms_some();
            }
            for _ in 0..3 {
                if self.world.run.is_some() && self.dice.next(2) == 0 {
                    self.count.sent_again += self.world.sends_again();
                }
                self.goes_on();
                self.answers_arrive();
            }
        }
        self.ends_well();
    }

    /// From now on everything goes well, all computers are back, and the person says yes to everything.
    fn ends_well(&mut self) {
        for computer in &mut self.world.computers {
            (computer.is_connected, computer.is_unpaired) = (true, false);
            (computer.never_starts, computer.refuses_me) = (false, None);
        }
        if self.world.run.is_none() {
            return;
        }
        for _ in 0..60 {
            self.world.after(MINUTE);
            let stand = self.world.stand();
            match &stand.next {
                Next::Start(id) => {
                    self.check_start(id);
                    self.world.start(id);
                }
                Next::Wait => {
                    for computer in &mut self.world.computers {
                        if computer.is_running() {
                            computer.succeeds();
                        }
                    }
                }
                Next::AskToGoOn { about, .. } => self.world.goes_on(about),
                Next::AskAgain { ids, .. } => {
                    self.newest_ms = self.world.now_ms;
                    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
                    self.world.press(&ids);
                }
                Next::Done if self.world.sends_again() > 0 => {}
                // A start that went out before can still arrive, and nobody is asked about that.
                Next::Done if !self.not_asked.is_empty() => self.world.after(3 * HOUR),
                Next::Done
                    if self
                        .world
                        .computers
                        .iter()
                        .any(Computer::looks_for_its_list) => {}
                Next::Done => panic!("nobody is away, and nobody has to come back: {stand:?}"),
                Next::Over => {
                    let is_late = self.world.now_ms - self.newest_ms >= 3 * HOUR;
                    // Nobody is left who was confirmed and could still be updated.
                    let open = ticks(&self.world.seen());
                    let run = self.world.run.as_ref().unwrap();
                    for line in &stand.lines {
                        let plan = run.computers().find(|(id, _)| *id == line.id).unwrap().1;
                        let tick = open.iter().find(|tick| tick.id == line.id);
                        let now = tick.and_then(|tick| tick.plan_digest.as_deref());
                        let has_ended = matches!(
                            line.state,
                            RunState::NothingChanged { .. }
                                | RunState::NotFinished { .. }
                                | RunState::Updated
                                | RunState::Trouble { .. }
                        );
                        let has_refused = line.refusal.is_some();
                        assert!(
                            has_ended
                                || has_refused
                                || is_late
                                || now != Some(plan)
                                || self.not_asked.contains(&line.id.as_str()),
                            "{line:?}"
                        );
                    }
                    self.is_over();
                    return;
                }
            }
        }
        panic!("it never ends: {:?}", self.world.stand());
    }
}

/// Says which life it was when one of them fails.
struct Seed(u64);

impl Drop for Seed {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("in the life {}", self.0);
        }
    }
}

/// For many more of them: `LIVES=5000 cargo test --release -p all-computers lives`. `FROM=4711 LIVES=4712` is a single one.
#[test]
fn whatever_happens_one_computer_follows_the_other() {
    let mut count = Seldom::default();
    let lives = std::env::var("LIVES").map_or(600, |lives| lives.parse().unwrap());
    let from = std::env::var("FROM").map_or(0, |from| from.parse().unwrap());
    for seed in from..lives {
        let _says_which = Seed(seed);
        let mut dice = Dice(seed);
        let world = World::new(computers(&mut dice));
        let mut life = Life {
            newest_ms: world.now_ms,
            world,
            dice: &mut dice,
            count: &mut count,
            given_up: Vec::new(),
            given_up_late: Vec::new(),
            own_begun: None,
            stopped: Vec::new(),
            not_asked: Vec::new(),
            is_stopping: false,
        };
        life.lives();
    }
    let said = format!("{count:?}");
    let counts = said.split(|ch: char| !ch.is_ascii_digit());
    let is_often = |count: &str| count.parse::<u32>().unwrap() > 5;
    let all_often = counts.filter(|one| !one.is_empty()).all(is_often);
    assert!(all_often || from > 0, "{said}");
}
