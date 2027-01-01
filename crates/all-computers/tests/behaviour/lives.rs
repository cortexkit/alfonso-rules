//! Random lives of several computers and one app, in which everything that can happen happens at any time.

use all_computers::{Next, RunState, run_in_sight, ticks, words};
use sentences::{Language, text};

use crate::{
    invented::{Apply, Computer, HOUR, ME, MINUTE, OTHER, SECOND, World, digest},
    random::Dice,
};

/// How often something happened, so that no rule holds only because nothing ever did.
#[derive(Debug, Default)]
struct Seldom {
    starts: u32,
    own_starts: u32,
    lost_starts: u32,
    questions: u32,
    again: u32,
    reopened: u32,
    done: u32,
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
            ..Computer::new(id, name, 10 * (at as u64 + 1))
        })
        .collect()
}

/// An update that this device began and that still goes on.
fn is_ours(computer: &Computer) -> bool {
    let apply = computer.apply.as_ref();
    computer.is_running() && apply.is_some_and(|apply| apply.by.as_deref() == Some(ME))
}

/// An update that this device began and that left something behind.
fn went_wrong(computer: &Computer) -> Option<&Apply> {
    let apply = computer.apply.as_ref()?;
    let is_bad = match apply.state {
        "running" => false,
        "succeeded" => !computer.is_well && apply.worse.as_ref().is_none_or(|all| !all.is_empty()),
        _ => apply.result != Some("nothing_changed"),
    };
    (is_bad && apply.by.as_deref() == Some(ME)).then_some(apply)
}

/// What has to hold whenever something is started.
fn check_start(world: &World, id: &str) {
    let now_ms = world.now_ms;
    let this = world.computers.iter().find(|one| one.id == id).unwrap();
    assert!(this.is_connected && !this.is_running());
    let yes = this.kept(now_ms).filter(|yes| yes.by == ME);
    assert!(this.here || yes.is_some(), "no yes is kept there: {this:?}");
    let run = world.run.as_ref().unwrap();
    let is_in_run = |id: &str| run.computers().any(|(one, _)| one == id);
    for other in world.computers.iter().filter(|other| other.id != id) {
        let said_so = world.past.iter().any(|past| past == other.id);
        // Hours later, a computer that never came back is no longer part of anything, and the person has confirmed the others anew.
        let is_forgotten = !other.is_connected
            && !is_in_run(other.id)
            && other
                .apply
                .as_ref()
                .and_then(|apply| apply.issued_at_ms)
                .is_some_and(|at| at + 3 * HOUR < now_ms);
        assert!(
            said_so || is_forgotten || !is_ours(other),
            "two at work: {other:?} {this:?}"
        );
        // What went wrong with the same confirmation, as far as the app can know it.
        let wrong = went_wrong(other).filter(|apply| {
            yes.is_none_or(|yes| apply.issued_at_ms.is_some_and(|at| at >= yes.issued_at_ms))
                && is_in_run(other.id)
        });
        assert!(said_so || wrong.is_none(), "past trouble: {other:?}");
        if this.here {
            let waits = other
                .kept(now_ms)
                .filter(|yes| yes.by == ME && Some(yes.plan) == other.plan);
            assert!(
                !other.is_connected || !is_in_run(other.id) || waits.is_none(),
                "the app's own before {other:?}"
            );
        }
    }
}

/// Something that the app has no part in.
fn something_happens(world: &mut World, dice: &mut Dice) {
    let now_ms = world.now_ms;
    let at = dice.next(world.computers.len());
    let what = dice.next(24);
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
        13 => computer.is_well = true,
        // An older computer doesn't compare.
        14 => {
            if let Some(apply) = &mut computer.apply {
                apply.worse = None;
            }
        }
        // A new release.
        15 if !computer.is_running() => {
            computer.plan = Some(computer.plan.unwrap_or(10 * (at as u64 + 1)) + 1);
            computer.yes = None;
        }
        // Somebody takes the confirmation back.
        16 => computer.yes = None,
        // Somebody updates it there.
        17 if !computer.is_running() => {
            if let Some(plan) = computer.plan {
                computer.begin(plan, None, now_ms);
            }
        }
        // Another device confirms, and perhaps starts.
        18 if !computer.here && !computer.is_running() => {
            if let Some(plan) = computer.plan.map(digest) {
                computer.accept(OTHER, now_ms, &plan, now_ms).unwrap();
                if dice.next(2) == 0 {
                    computer.start(OTHER, &plan, now_ms).unwrap();
                }
            }
        }
        _ => {}
    }
}

/// What the app and the person do with what comes next.
fn the_app_goes_on(world: &mut World, dice: &mut Dice, count: &mut Seldom) -> Next {
    let stand = world.stand();
    let language = dice.one(&Language::ALL);
    for line in &stand.lines {
        assert!(!text(&words::run_line(language, line)).is_empty());
    }
    let starts = stand
        .lines
        .iter()
        .filter(|line| line.state == RunState::Starts);
    assert!(starts.count() <= 1);
    let is_question = matches!(stand.next, Next::AskToGoOn { .. });
    assert_eq!(words::go_on(language, &stand).is_some(), is_question);
    match &stand.next {
        Next::Start(id) => {
            check_start(world, id);
            count.starts += 1;
            world.start(id).unwrap();
            let computer = world.at(id);
            count.own_starts += u32::from(computer.here);
            // Its answer is lost, and the connection with it.
            if !computer.here && dice.next(4) == 0 {
                computer.is_connected = false;
                count.lost_starts += 1;
            }
        }
        Next::AskToGoOn { about, then } => {
            assert_ne!(about, then);
            count.questions += 1;
            if dice.next(3) == 0 {
                world.past.push(about.clone());
            }
        }
        Next::AskAgain { ids, .. } => {
            count.again += 1;
            assert!(words::ask_again(language, &stand).is_some());
            if dice.next(3) == 0 {
                let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
                world.press(&ids);
            }
        }
        Next::Wait => {}
        Next::Done => count.done += 1,
    }
    stand.next
}

/// Everybody who keeps a yes of this device or works for it is in the run that the app finds.
fn finds_all(world: &World) {
    let run = run_in_sight(&world.seen(), ME);
    for one in world
        .computers
        .iter()
        .filter(|one| one.is_connected && !one.here)
    {
        let keeps = one.kept(world.now_ms).is_some_and(|yes| yes.by == ME);
        if keeps || is_ours(one) {
            let is_in = run
                .as_ref()
                .is_some_and(|run| run.computers().any(|(id, _)| id == one.id));
            assert!(is_in, "{one:?}");
        }
    }
}

fn live(dice: &mut Dice, count: &mut Seldom) {
    let mut world = World::new(computers(dice));
    for _ in 0..40 {
        for _ in 0..dice.next(3) {
            something_happens(&mut world, dice);
        }
        let pause = dice.one(&[
            SECOND,
            20 * SECOND,
            2 * MINUTE,
            2 * MINUTE,
            6 * MINUTE,
            50 * MINUTE,
        ]);
        world.after(pause);
        finds_all(&world);
        if dice.next(6) == 0 {
            world.close_and_open();
            count.reopened += u32::from(world.run.is_some());
        }
        if world.run.is_none() {
            let ids: Vec<&str> = world.computers.iter().map(|one| one.id).collect();
            let ids: Vec<&str> = ids.into_iter().filter(|_| dice.next(4) > 0).collect();
            world.press(&ids);
        }
        // Sometimes the app doesn't read again before it asks.
        the_app_goes_on(&mut world, dice, count);
        if dice.next(3) == 0 {
            the_app_goes_on(&mut world, dice, count);
        }
        world.look();
    }

    // From now on everything goes well, all computers are back, and the person says yes to everything.
    for computer in &mut world.computers {
        computer.is_connected = true;
    }
    for _ in 0..60 {
        world.after(MINUTE);
        let stand = world.stand();
        match &stand.next {
            Next::Start(id) => {
                check_start(&world, id);
                world.start(id).unwrap();
            }
            Next::Wait => {
                for computer in &mut world.computers {
                    if computer.is_running() {
                        computer.succeeds();
                    }
                }
            }
            Next::AskToGoOn { about, .. } => world.past.push(about.clone()),
            Next::AskAgain { ids, .. } => {
                let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
                world.press(&ids);
            }
            Next::Done => {
                // Nobody is left who was confirmed and could still be updated.
                let open = ticks(&world.seen());
                let run = world.run.as_ref().unwrap();
                for line in &stand.lines {
                    let plan = run.computers().find(|(id, _)| *id == line.id).unwrap().1;
                    let tick = open.iter().find(|tick| tick.id == line.id);
                    let is_same = tick.and_then(|tick| tick.plan_digest.as_deref()) == Some(plan);
                    let has_ended = matches!(
                        line.state,
                        RunState::NothingChanged { .. }
                            | RunState::NotFinished { .. }
                            | RunState::Updated
                            | RunState::Trouble { .. }
                    );
                    assert!(has_ended || !is_same, "{line:?}");
                }
                return;
            }
        }
    }
    panic!("it never ends: {:?}", world.stand());
}

/// For many more of them: `LIVES=5000 cargo test --release -p all-computers lives`.
#[test]
fn whatever_happens_one_computer_follows_the_other() {
    let mut count = Seldom::default();
    let lives = std::env::var("LIVES").map_or(250, |lives| lives.parse().unwrap());
    for seed in 0..lives {
        live(&mut Dice(seed), &mut count);
    }
    let Seldom {
        starts,
        own_starts,
        lost_starts,
        questions,
        again,
        reopened,
        done,
    } = count;
    let all = [
        starts,
        own_starts,
        lost_starts,
        questions,
        again,
        reopened,
        done,
    ];
    assert!(all.iter().all(|one| *one > 40), "{all:?}");
}
