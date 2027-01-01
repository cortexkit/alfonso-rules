//! Several computers, updated one after the other.

use all_computers::{
    Because, FromHere, Next, Offer, Reach, Refusal, Run, RunState, Seen, Snapshot, Then, Why,
    offer, offers_all, opens, order, refused, run_in_sight, ticks, where_it_stands, words,
};
use sentences::{Language, Piece, text};
use serde_json::{Value, json};

use crate::{
    computers::{Three, computer, off, on, part, read, with, with_updates},
    invented::{Computer, HOUR, ME, MINUTE, OTHER, SECOND, World, digest},
};

/// Oak server, then Willow, then Birch, on which the app runs.
fn three() -> World {
    let mut world = World::new(vec![
        Computer {
            here: true,
            ..Computer::new("birch", "Birch", 1)
        },
        Computer::new("willow", "Willow", 2),
        Computer::new("oak", "Oak server", 3),
    ]);
    world.press(&["birch", "willow", "oak"]);
    world
}

/// The same from a phone, on which none of them is the one that the app runs on.
fn phone() -> World {
    let mut world = World::new(vec![
        Computer::new("birch", "Birch", 1),
        Computer::new("willow", "Willow", 2),
        Computer::new("oak", "Oak server", 3),
    ]);
    world.press(&["birch", "willow", "oak"]);
    world
}

fn lines(world: &World) -> Vec<String> {
    let stand = world.stand();
    let say = |line| text(&words::run_line(Language::English, line));
    stand
        .lines
        .iter()
        .map(|line| format!("{}: {}", line.name, say(line)))
        .collect()
}

fn start(id: &str) -> Next {
    Next::Start(id.into())
}

fn ask(about: &str, then: &str) -> Next {
    Next::AskToGoOn {
        about: about.into(),
        then: then.into(),
    }
}

fn question(world: &World) -> String {
    text(&words::go_on(Language::English, &world.stand()).unwrap())
}

fn state(world: &World, id: &str) -> RunState {
    let stand = world.stand();
    let line = stand.lines.iter().find(|line| line.id == id);
    line.unwrap().state.clone()
}

#[test]
fn one_after_the_other_and_the_apps_own_last() {
    let mut world = three();
    assert_eq!(
        lines(&world),
        [
            "Oak server: Starting…",
            "Willow: Waits for Oak server",
            "Birch: Waits for Willow"
        ]
    );
    assert_eq!(world.go_on(), start("oak"));
    assert_eq!(
        lines(&world),
        [
            "Oak server: Updating…",
            "Willow: Waits for Oak server",
            "Birch: Waits for Willow"
        ]
    );
    assert_eq!(world.go_on(), Next::Wait);

    world.at("oak").is_connected = false;
    world.after(SECOND);
    assert_eq!(lines(&world)[0], "Oak server: Restarting…");
    assert_eq!(world.go_on(), Next::Wait);
    world.at("oak").is_connected = true;
    world.at("oak").succeeds();
    assert_eq!(world.go_on(), start("willow"));
    assert_eq!(
        lines(&world),
        [
            "Oak server: Updated",
            "Willow: Updating…",
            "Birch: Waits for Willow"
        ]
    );
    world.at("willow").succeeds();
    assert_eq!(world.go_on(), start("birch"));
    world.at("birch").succeeds();
    assert_eq!(world.go_on(), Next::Done);
    assert_eq!(
        lines(&world),
        ["Oak server: Updated", "Willow: Updated", "Birch: Updated"]
    );
}

#[test]
fn a_phone_that_was_closed_finds_the_same_run_at_each_step() {
    let mut world = phone();
    // Each computer has a clock of its own, and they're wrong in both directions.
    world.at("oak").clock_ms = 7 * MINUTE;
    world.at("birch").clock_ms = -6 * MINUTE;
    world.run = None;
    world.press(&["birch", "willow", "oak"]);
    let same = |world: &World| {
        let mut closed = world.clone();
        closed.close_and_open();
        assert_eq!(closed.run, world.run);
        assert_eq!(closed.stand(), world.stand());
    };
    let order = ["birch", "oak", "willow"];
    for (at, id) in order.into_iter().enumerate() {
        same(&world);
        assert_eq!(world.go_on(), start(id));
        same(&world);
        world.after(3 * MINUTE);
        world.at(id).is_connected = false;
        world.after(SECOND);
        same(&world);
        world.at(id).is_connected = true;
        world.after(MINUTE);
        same(&world);
        world.at(id).succeeds();
        world.after(SECOND);
        if at < 2 {
            same(&world);
        }
    }
    // It's over, so there's nothing to show after the phone was closed.
    assert_eq!(world.go_on(), Next::Done);
    world.close_and_open();
    assert_eq!(world.run, None);
}

#[test]
fn alfonso_on_a_computer_finds_it_again_up_to_its_own_update() {
    let mut world = three();
    world.go_on();
    world.close_and_open();
    // Nobody knows that Birch was ticked, too, because it keeps no yes for itself. So it isn't updated.
    let ids = |world: &World| -> Vec<String> {
        let run = world.run.as_ref().unwrap();
        run.computers().map(|(id, _)| id.to_owned()).collect()
    };
    assert_eq!(ids(&world), ["oak", "willow"]);

    let mut world = three();
    for id in ["oak", "willow"] {
        assert_eq!(world.go_on(), start(id));
        world.after(2 * MINUTE);
        world.at(id).succeeds();
    }
    // The same without any update of the other computers isn't a run of several.
    let mut alone = world.clone();
    alone.now_ms += 5 * HOUR;
    assert_eq!(alone.go_on(), start("birch"));
    alone.close_and_open();
    assert_eq!(alone.run, None);

    // Alfonso restarts in the middle of its own.
    assert_eq!(world.go_on(), start("birch"));
    world.close_and_open();
    assert_eq!(ids(&world), ["oak", "willow", "birch"]);
    assert_eq!(
        lines(&world),
        ["Oak server: Updated", "Willow: Updated", "Birch: Updating…"]
    );
}

#[test]
fn a_connection_that_is_lost_at_any_step_changes_nothing() {
    // Right after the start, before anything was heard of it.
    let mut world = phone();
    assert_eq!(world.stand().next, start("birch"));
    world.start("birch").unwrap();
    world.at("birch").is_connected = false;
    world.look();
    assert_eq!(lines(&world)[0], "Birch: Restarting…");
    assert_eq!(world.stand().next, Next::Wait);
    world.close_and_open();
    assert_eq!(world.stand().next, Next::Wait);
    world.after(5 * MINUTE);
    assert_eq!(world.stand().next, ask("birch", "oak"));
    world.at("birch").is_connected = true;
    world.look();
    assert_eq!(world.stand().next, Next::Wait);

    // The start never arrived.
    let mut world = phone();
    world.at("birch").is_connected = false;
    let mut lost = world.clone();
    lost.look();
    assert_eq!(lines(&lost)[0], "Birch: Off now. Update it when it’s on.");
    assert_eq!(lost.stand().next, start("oak"));

    // All are gone at once, because the phone itself is.
    let mut world = phone();
    world.go_on();
    for id in ["birch", "oak", "willow"] {
        world.at(id).is_connected = false;
    }
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    world.after(HOUR);
    for id in ["oak", "willow"] {
        world.at(id).is_connected = true;
    }
    world.look();
    assert_eq!(world.stand().next, ask("birch", "oak"));
    world.at("birch").succeeds();
    world.at("birch").is_connected = true;
    assert_eq!(world.go_on(), start("oak"));
}

#[test]
fn a_start_that_was_sent_counts_until_the_computer_says_something() {
    let mut world = phone();
    world.start("birch").unwrap();
    // The app hasn't read anything since. Somebody asks it all the same.
    assert_eq!(world.stand().next, Next::Wait);
    assert_eq!(lines(&world)[0], "Birch: Starting…");
}

#[test]
fn one_that_stays_away_stops_the_next_one() {
    let mut world = phone();
    world.go_on();
    world.at("birch").is_connected = false;
    world.look();
    let since = world.now_ms;
    world.now_ms = since + 5 * MINUTE - 1;
    assert_eq!(world.stand().next, Next::Wait);
    world.now_ms = since + 5 * MINUTE;
    assert_eq!(world.stand().next, ask("birch", "oak"));
    assert_eq!(
        state(&world, "birch"),
        RunState::Away {
            since_ms: Some(since)
        }
    );
    assert_eq!(
        question(&world),
        "Birch hasn’t come back yet. Update Oak server all the same?"
    );
    assert_eq!(lines(&world)[1], "Oak server: Waits for Birch");
    // This device's clock was set back by a day: nothing waits for a day because of that.
    world.now_ms = since - 24 * HOUR;
    assert_eq!(world.stand().next, ask("birch", "oak"));
    world.now_ms = since + 6 * MINUTE;

    // The person says yes, and that holds for the one after the next, too.
    let mut all_the_same = world.clone();
    all_the_same.past.push("birch".into());
    assert_eq!(all_the_same.go_on(), start("oak"));
    all_the_same.at("oak").succeeds();
    assert_eq!(all_the_same.go_on(), start("willow"));
    all_the_same.at("willow").succeeds();
    assert_eq!(all_the_same.go_on(), Next::Done);
    // After the app was opened again, the question comes again.
    let mut again = world.clone();
    again.past.push("birch".into());
    again.close_and_open();
    assert_eq!(again.stand().next, ask("birch", "oak"));

    // It comes back after six minutes, and goes on with its work.
    world.at("birch").is_connected = true;
    assert_eq!(world.go_on(), Next::Wait);
    world.at("birch").succeeds();
    assert_eq!(world.go_on(), start("oak"));
}

#[test]
fn nobody_knows_since_when_it_is_gone() {
    let mut world = phone();
    world.go_on();
    let seen: Vec<Seen<'_>> = world
        .seen()
        .into_iter()
        .map(|seen| match seen.id {
            "birch" => Seen {
                reach: Reach::Off { since_ms: None },
                ..seen
            },
            _ => seen,
        })
        .collect();
    let stand = where_it_stands(&seen, world.run.as_ref().unwrap(), &[], world.now_ms);
    assert_eq!(stand.next, ask("birch", "oak"));
    assert_eq!(stand.lines[0].state, RunState::Away { since_ms: None });
}

#[test]
fn one_that_doesnt_show_its_parts_any_more_still_counts() {
    let mut world = phone();
    world.go_on();
    for reach in [Reach::TooOld, Reach::Refused] {
        let of = |id: &str| -> Vec<Seen<'_>> {
            world
                .seen()
                .into_iter()
                .map(|seen| {
                    if seen.id == id {
                        Seen { reach, ..seen }
                    } else {
                        seen
                    }
                })
                .collect()
        };
        let run = world.run.as_ref().unwrap();
        // Its update went on when it was there last.
        let stand = where_it_stands(&of("birch"), run, &[], world.now_ms);
        assert_eq!(stand.next, ask("birch", "oak"));
        // This one hadn't begun, and it can't begin now.
        let stand = where_it_stands(&of("oak"), run, &[], world.now_ms);
        assert_eq!(stand.lines[1].state, RunState::NotStarted);
        assert_eq!(stand.next, Next::Wait);
    }
}

#[test]
fn what_got_worse_stops_the_next_one() {
    let mut world = phone();
    world.go_on();
    world.at("birch").succeeds_badly();
    world.look();
    assert_eq!(world.stand().next, ask("birch", "oak"));
    assert_eq!(
        lines(&world)[0],
        "Birch: Updated, but Model Runner doesn’t run there."
    );
    assert_eq!(
        question(&world),
        "Birch is updated, but Model Runner doesn’t run there. Update Oak server all the same?"
    );
    let mut all_the_same = world.clone();
    all_the_same.past.push("birch".into());
    assert_eq!(all_the_same.stand().next, start("oak"));
    // Somebody has repaired it.
    world.at("birch").is_well = true;
    assert_eq!(world.go_on(), start("oak"));
    assert_eq!(lines(&world)[0], "Birch: Updated");
}

/// Birch is updated, its part `broca` is as in `broca`, and `worse` is what it says.
fn after_an_update(broca: Value, worse: Option<Value>) -> RunState {
    let mut world = phone();
    world.go_on();
    world.at("birch").succeeds();
    let mut says = world.at("birch").clone().says(world.now_ms);
    says["parts"][1] = with(
        part("broca", "1.0.0"),
        with(json!({"name": "Model Runner"}), broca),
    );
    let apply = says["updates"]["apply"].as_object_mut().unwrap();
    match worse {
        Some(worse) => apply.insert("worse".into(), worse),
        None => apply.remove("worse"),
    };
    state_of_birch(&world, &read(&says))
}

fn state_of_birch(world: &World, snapshot: &Snapshot) -> RunState {
    let seen: Vec<Seen<'_>> = world
        .seen()
        .into_iter()
        .map(|seen| match seen.id {
            "birch" => Seen {
                snapshot: Some(snapshot),
                ..seen
            },
            _ => seen,
        })
        .collect();
    let run = world.run.as_ref().unwrap();
    let stand = where_it_stands(&seen, run, &[], world.now_ms);
    stand.lines[0].state.clone()
}

#[test]
fn worse_can_be_empty_named_or_missing() {
    let stopped = || json!({"state": "stopped", "health": "unknown"});
    let ill = || json!({"health": "failing"});
    let starting = || json!({"state": "starting", "health": "unknown"});
    let off = || json!({"state": "disabled", "enabled": false});
    let trouble = |state: &RunState| match state {
        RunState::Updated => None,
        RunState::Trouble { parts } => {
            let parts: Vec<_> = parts
                .iter()
                .map(|part| (part.id.as_str(), part.name.as_str(), part.not_running))
                .collect();
            Some(format!("{parts:?}"))
        }
        other => panic!("{other:?}"),
    };
    let broca = |not_running: bool| Some(format!("[(\"broca\", \"Model Runner\", {not_running})]"));
    // It stood still before, so the update isn't to blame.
    assert_eq!(trouble(&after_an_update(stopped(), Some(json!([])))), None);
    assert_eq!(
        trouble(&after_an_update(stopped(), Some(json!(["broca"])))),
        broca(true)
    );
    assert_eq!(
        trouble(&after_an_update(ill(), Some(json!(["broca"])))),
        broca(false)
    );
    // One that crashes again and again is starting most of the time.
    assert_eq!(
        trouble(&after_an_update(starting(), Some(json!(["broca"])))),
        broca(false)
    );
    for fine in [json!({}), off()] {
        assert_eq!(
            trouble(&after_an_update(fine, Some(json!(["broca"])))),
            None
        );
    }
    // A part that isn't there any more doesn't run.
    assert_eq!(
        trouble(&after_an_update(json!({}), Some(json!(["gone"])))),
        Some("[(\"gone\", \"gone\", true)]".into())
    );
    // The computer is too old to compare. Then every part counts that should run and doesn't, and no other.
    for missing in [None, Some(json!("broca"))] {
        assert_eq!(
            trouble(&after_an_update(stopped(), missing.clone())),
            broca(true)
        );
        for fine in [ill(), starting(), off(), json!({})] {
            assert_eq!(trouble(&after_an_update(fine, missing.clone())), None);
        }
    }
}

#[test]
fn only_a_computer_that_says_so_has_changed_nothing() {
    let after = |state, result| {
        let mut world = phone();
        world.go_on();
        world.at("birch").fails(state, result);
        world.look();
        world
    };
    let world = after("failed", Some("nothing_changed"));
    assert_eq!(
        lines(&world)[0],
        "Birch: Didn’t work. Nothing changed there."
    );
    let RunState::NothingChanged { says: Some(says) } = state(&world, "birch") else {
        panic!("its own words");
    };
    assert_eq!(says.text(), "The disk is full.");
    assert_eq!(world.stand().next, start("oak"));
    for (state, result) in [
        ("failed", Some("partly")),
        ("succeeded", Some("partly")),
        ("failed", Some("stopped")),
        ("failed", Some("failed")),
        ("failed", None),
        ("interrupted", None),
        ("new", Some("new")),
    ] {
        let world = after(state, result);
        assert_eq!(
            lines(&world)[0],
            "Birch: Didn’t finish. Look at it there.",
            "{state} {result:?}"
        );
        assert_eq!(world.stand().next, ask("birch", "oak"));
        assert_eq!(
            question(&world),
            "Birch didn’t finish its update. Update Oak server all the same?"
        );
    }
}

#[test]
fn one_that_is_off_at_its_turn_gets_it_later() {
    let mut world = phone();
    world.at("birch").is_connected = false;
    assert_eq!(world.go_on(), start("oak"));
    assert_eq!(
        lines(&world),
        [
            "Birch: Off now. Update it when it’s on.",
            "Oak server: Updating…",
            "Willow: Waits for Oak server"
        ]
    );
    // It's back while another one is at work.
    world.at("birch").is_connected = true;
    assert_eq!(world.go_on(), Next::Wait);
    assert_eq!(lines(&world)[0], "Birch: Waits for Oak server");
    world.at("oak").succeeds();
    assert_eq!(world.go_on(), start("birch"));
    world.at("birch").succeeds();
    assert_eq!(world.go_on(), start("willow"));

    // It comes back after all others.
    let mut world = phone();
    world.at("birch").is_connected = false;
    for id in ["oak", "willow"] {
        assert_eq!(world.go_on(), start(id));
        world.at(id).succeeds();
    }
    assert_eq!(world.go_on(), Next::Done);
    world.close_and_open();
    world.at("birch").is_connected = true;
    assert_eq!(world.go_on(), start("birch"));

    // It comes back too late.
    let mut world = phone();
    world.at("birch").is_connected = false;
    world.after(2 * HOUR);
    world.at("birch").is_connected = true;
    world.look();
    assert_eq!(state(&world, "birch"), RunState::NotStarted);
}

#[test]
fn the_apps_own_doesnt_wait_for_one_that_is_off() {
    let mut world = three();
    world.at("willow").is_connected = false;
    assert_eq!(world.go_on(), start("oak"));
    world.at("oak").succeeds();
    assert_eq!(world.go_on(), start("birch"));
    // The run was given in another order, and the app's own is last all the same.
    let mut world = three();
    let plans = [(1, "birch"), (2, "willow"), (3, "oak")].map(|(plan, id)| (id, digest(plan)));
    let plans: Vec<_> = plans.iter().map(|(id, plan)| (*id, &**plan)).collect();
    world.run = Some(Run::new(ME, world.now_ms, &plans));
    assert_eq!(world.stand().next, start("willow"));
    assert_eq!(world.stand().lines[2].id, "birch");
}

#[test]
fn a_yes_is_good_for_two_hours() {
    let mut world = phone();
    world.go_on();
    world.after(2 * HOUR);
    world.at("birch").succeeds();
    world.look();
    let again = |because, ids: &[&str]| Next::AskAgain {
        ids: ids.iter().map(|&id| id.into()).collect(),
        because,
    };
    assert_eq!(
        world.stand().next,
        again(Because::TooLate, &["oak", "willow"])
    );
    assert_eq!(lines(&world)[1], "Oak server: Not started.");
    let say = |world: &World| text(&words::ask_again(Language::English, &world.stand()).unwrap());
    assert_eq!(
        say(&world),
        "More time has passed than one confirmation allows. Confirm once more for Oak server and Willow."
    );
    let mut closed = world.clone();
    closed.close_and_open();
    assert_eq!(closed.run, None);
    world.press(&["oak", "willow"]);
    assert_eq!(world.go_on(), start("oak"));
    assert_eq!(lines(&world)[0], "Birch: Updated");

    // Another release came in between.
    let mut world = phone();
    world.at("willow").plan = Some(9);
    world.at("willow").yes = None;
    for id in ["birch", "oak"] {
        assert_eq!(world.go_on(), start(id));
        world.at(id).succeeds();
    }
    world.look();
    assert_eq!(world.stand().next, again(Because::PlanChanged, &["willow"]));
    assert_eq!(
        say(&world),
        "The updates have changed. Confirm once more for Willow."
    );

    // Somebody took it back.
    let mut world = phone();
    for id in ["birch", "oak", "willow"] {
        world.at(id).yes = None;
    }
    world.look();
    assert_eq!(
        world.stand().next,
        again(Because::Other, &["birch", "oak", "willow"])
    );
    // Nothing to confirm is left there, so nobody is asked about it.
    for id in ["birch", "oak", "willow"] {
        world.at(id).plan = None;
    }
    world.look();
    assert_eq!(world.stand().next, Next::Done);
}

#[test]
fn the_updates_of_another_device_stay_its_own() {
    let mut world = phone();
    let now_ms = world.now_ms;
    // The other device confirms the same plan on Birch later. Only the last yes is kept, and only that device can start it.
    world
        .at("birch")
        .accept(OTHER, now_ms, &digest(1), now_ms)
        .unwrap();
    world.look();
    assert_eq!(state(&world, "birch"), RunState::NotStarted);
    assert_eq!(world.stand().next, start("oak"));

    // It begins with another plan on Oak server.
    world.at("oak").plan = Some(8);
    world.at("oak").begin(8, Some((OTHER, now_ms)), now_ms);
    world.look();
    assert_eq!(
        lines(&world)[1],
        "Oak server: Another update is under way there."
    );
    assert_eq!(world.stand().next, Next::Wait);
    // Its restart isn't ours, and a computer that doesn't come back from it is as much in the way.
    world.at("oak").is_connected = false;
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    world.after(5 * MINUTE);
    assert_eq!(world.stand().next, ask("oak", "willow"));
    world.at("oak").is_connected = true;
    world.at("oak").succeeds();
    assert_eq!(world.go_on(), start("willow"));

    // The same plan is the same update, whoever began it.
    let mut world = phone();
    let now_ms = world.now_ms;
    world.at("birch").begin(1, None, now_ms);
    world.look();
    assert_eq!(lines(&world)[0], "Birch: Updating…");
    assert_eq!(
        world.at("birch").start(ME, &digest(1), now_ms),
        Err("not_accepted")
    );
    world.at("birch").succeeds();
    world.look();
    assert_eq!(state(&world, "birch"), RunState::Updated);

    // And from there only its own run is in sight.
    let mut world = phone();
    let now_ms = world.now_ms;
    world
        .at("oak")
        .accept(OTHER, now_ms, &digest(3), now_ms)
        .unwrap();
    world.at("oak").start(OTHER, &digest(3), now_ms).unwrap();
    world.look();
    let ids = |me| -> Vec<String> {
        let run = run_in_sight(&world.seen(), me).unwrap();
        run.computers().map(|(id, _)| id.to_owned()).collect()
    };
    assert_eq!(ids(OTHER), ["oak"]);
    assert_eq!(ids(ME), ["birch", "willow"]);
    assert_eq!(run_in_sight(&world.seen(), "phone-3"), None);
}

#[test]
fn an_earlier_try_of_the_same_plan_doesnt_count() {
    let mut world = phone();
    world.go_on();
    world.at("birch").fails("failed", Some("nothing_changed"));
    world.after(MINUTE);
    // The person confirms all of it again a minute later.
    world.run = None;
    world.press(&["birch", "oak", "willow"]);
    assert_eq!(world.stand().next, start("birch"));
    // And its yes is taken back before its turn.
    world.at("birch").yes = None;
    world.look();
    assert_eq!(state(&world, "birch"), RunState::NotStarted);

    // The same on the computer that the app runs on, which has no yes to go by.
    let mut world = World::new(vec![Computer {
        here: true,
        ..Computer::new("birch", "Birch", 1)
    }]);
    world.press(&["birch"]);
    assert_eq!(world.go_on(), start("birch"));
    world.at("birch").fails("interrupted", None);
    world.after(MINUTE);
    assert_eq!(world.stand().next, Next::Done);
    world.run = None;
    world.press(&["birch"]);
    assert_eq!(world.go_on(), start("birch"));
}

#[test]
fn without_the_signed_moment_the_times_of_the_computers_count_roughly() {
    let mut world = phone();
    world.at("oak").clock_ms = -7 * MINUTE;
    world.go_on();
    world.at("birch").succeeds();
    assert_eq!(world.go_on(), start("oak"));
    world.look();
    let older: Vec<Snapshot> = ["birch", "willow", "oak"]
        .iter()
        .map(|id| {
            let mut says = world.at(id).clone().says(world.now_ms);
            if let Some(apply) = says["updates"]["apply"].as_object_mut() {
                apply.remove("issued_at_ms");
            }
            if let Some(yes) = says["update_from_here"].get_mut("accepted") {
                yes.as_object_mut().unwrap().remove("issued_at_ms");
            }
            read(&says)
        })
        .collect();
    let seen: Vec<Seen<'_>> = world
        .seen()
        .into_iter()
        .zip(&older)
        .map(|(seen, snapshot)| Seen {
            snapshot: Some(snapshot),
            ..seen
        })
        .collect();
    let run = run_in_sight(&seen, ME).unwrap();
    let same: Vec<_> = world.run.as_ref().unwrap().computers().collect();
    assert_eq!(run.computers().collect::<Vec<_>>(), same);
    let stand = where_it_stands(&seen, &run, &[], world.now_ms);
    assert_eq!(stand, world.stand());
}

#[test]
fn an_old_run_of_one_that_is_off_isnt_shown_forever() {
    for has_begun in [true, false] {
        let mut world = phone();
        if has_begun {
            world.go_on();
        }
        world.at("birch").is_connected = false;
        world.look();
        for id in ["oak", "willow"] {
            world.at(id).yes = None;
        }
        world.look();
        world.close_and_open();
        assert!(world.run.is_some());
        world.after(4 * HOUR);
        world.close_and_open();
        assert_eq!(world.run, None, "{has_begun}");
        // It's back, and its update goes on.
        world.at("birch").is_connected = true;
        world.close_and_open();
        assert_eq!(world.run.is_some(), has_begun);
    }
}

#[test]
fn a_computer_that_would_refuse_isnt_started() {
    let mut world = phone();
    let full = json!({"possible": false, "code": "no_room", "sentence": "x"});
    let mut says = world.at("birch").clone().says(world.now_ms);
    let accepted = says["update_from_here"]["accepted"].clone();
    says["update_from_here"] = with(full, json!({"accepted": accepted}));
    assert_eq!(state_of_birch(&world, &read(&says)), RunState::NotStarted);
    // One that the app doesn't know any more has no line.
    world.look();
    let seen = world.seen();
    let stand = where_it_stands(&seen[1..], world.run.as_ref().unwrap(), &[], world.now_ms);
    assert_eq!(stand.lines.len(), 2);
    assert_eq!(stand.next, start("oak"));
}

/// It still keeps the yes and says that an update from here is possible, so without the mark the same start would go out again and again.
#[test]
fn a_start_that_was_refused_isnt_sent_again_and_the_next_one_begins() {
    let world = phone();
    let run = world.run.as_ref().unwrap();
    let refused = |which: &[usize]| {
        let mut seen = world.seen();
        for &at in which {
            seen[at].start_refused = true;
        }
        where_it_stands(&seen, run, &[], world.now_ms)
    };
    assert_eq!(refused(&[]).next, start("birch"));
    let stand = refused(&[0]);
    assert_eq!(stand.lines[0].state, RunState::NotStarted);
    assert_eq!(stand.next, start("oak"));
    // To confirm once more would end in the same place.
    assert_eq!(refused(&[0, 1, 2]).next, Next::Done);

    // The yes is gone since, so a new one is worth asking for, also if the app still has its mark.
    let without = read(&with_updates());
    let mut seen = world.seen();
    for one in &mut seen {
        one.start_refused = true;
    }
    seen[0].snapshot = Some(&without);
    let stand = where_it_stands(&seen, run, &[], world.now_ms);
    assert!(matches!(stand.next, Next::AskAgain { ids, .. } if ids == ["birch"]));
}

#[test]
fn one_computer_has_a_button_with_its_name() {
    let snapshot = read(&with_updates());
    let named = |id, name| Seen {
        name,
        ..on(id, &snapshot)
    };
    let birch = named("1", "Birch");
    let oak = named("2", "Oak server");
    // It can't be updated from here, so it has no button.
    let silent = Seen {
        counts_there: None,
        ..named("3", "Willow")
    };
    let button = |seen: &[Seen<'_>]| {
        let opens = opens(seen)?;
        let l = Language::English;
        Some([words::open(l, &opens), words::open_title(l, &opens)].map(|one| text(&one)))
    };
    let said = |one: &str, two: &str| Some([one.to_owned(), two.to_owned()]);
    let all = said("Update all computers…", "Update all computers?");
    assert_eq!(button(&[birch, oak]), all);
    let one = said("Update Birch…", "Update Birch?");
    assert_eq!(button(&[birch]), one);
    assert_eq!(button(&[silent, birch]), one);
    assert_eq!(button(&[silent]), None);
    assert_eq!(button(&[]), None);
}

#[test]
fn one_that_says_nothing_yet_is_waited_for() {
    let world = phone();
    let silent = |reach| -> Vec<Seen<'_>> {
        let mut seen = world.seen();
        seen[0] = Seen {
            snapshot: None,
            reach,
            ..seen[0]
        };
        seen
    };
    let next = |seen: &[Seen<'_>]| {
        where_it_stands(seen, world.run.as_ref().unwrap(), &[], world.now_ms).next
    };
    assert_eq!(next(&silent(Reach::Connected)), Next::Wait);
    let off = silent(Reach::Off { since_ms: None });
    assert_eq!(next(&off), ask("birch", "oak"));
}

#[test]
fn the_order_is_the_others_the_main_one_and_this_one() {
    let snapshot = read(&with_updates());
    let named = |id, name, here, main| Seen {
        name,
        here,
        main,
        ..on(id, &snapshot)
    };
    let all = [
        named("1", "Ash", true, false),
        named("2", "Beech", false, true),
        named("3", "willow", false, false),
        named("4", "Élan", false, false),
        named("5", "Elm", false, false),
    ];
    let ids = ["5", "4", "3", "2", "1"];
    assert_eq!(order(&all, &ids), ["4", "5", "3", "2", "1"]);
    assert_eq!(order(&all, &["2", "9", "3", "3"]), ["3", "2"]);
    // The app runs on the main computer.
    let both = [
        named("1", "Ash", true, true),
        named("3", "Willow", false, false),
    ];
    assert_eq!(order(&both, &["1", "3"]), ["3", "1"]);
    assert!(order(&[], &ids).is_empty());
}

#[test]
fn what_can_be_ticked() {
    let three = Three::read();
    let say = |seen: &[Seen<'_>]| -> Vec<String> {
        ticks(seen)
            .iter()
            .map(|tick| {
                let mark = if tick.plan_digest.is_some() { "x" } else { " " };
                let line = text(&words::tick(Language::English, tick));
                format!("[{mark}] {}: {line}", tick.name)
            })
            .collect()
    };
    assert_eq!(
        say(&three.seen()),
        [
            "[x] Oak server: 4 updates",
            "[ ] Willow: Off now. Update it when it’s on.",
            "[x] Birch: 2 updates",
        ]
    );
    assert!(offers_all(&three.seen()));
    assert!(!offers_all(&three.seen()[..2]));

    let (waiting, well) = (read(&with_updates()), read(&computer(&[])));
    let full = read(&with(
        with_updates(),
        json!({"update_from_here": {"possible": false, "code": "no_room"}}),
    ));
    let all = [
        on("A", &well),
        off("B", &well),
        Seen {
            updates_from_here: FromHere::SwitchedOff,
            ..on("C", &well)
        },
        Seen {
            updates_from_here: FromHere::SwitchedOff,
            ..on("D", &waiting)
        },
        Seen {
            counts_there: Some(false),
            ..on("E", &waiting)
        },
        Seen {
            updates_from_here: FromHere::TooOld,
            ..on("F", &waiting)
        },
        on("G", &full),
        Seen {
            snapshot: None,
            ..off("H", &well)
        },
        Seen {
            reach: Reach::TooOld,
            ..on("I", &waiting)
        },
    ];
    assert_eq!(
        say(&all),
        [
            "[ ] D: Updates from here are switched off on D.",
            "[ ] E: E doesn’t count what you confirm here yet.",
            "[ ] F: It can’t be updated from here at the moment.",
            "[ ] G: Its disk has no room for the backup before the update.",
            "[ ] H: Off now. Update it when it’s on.",
            "[ ] I: Its CortexKit is too old to show its parts here.",
        ]
    );
    assert!(matches!(
        offer(&all[5]),
        Offer::Updates {
            plan_digest: None,
            ..
        }
    ));
}

#[test]
fn what_a_refusal_means() {
    for (code, refusal, then) in [
        ("plan_stale", Refusal::PlanChanged, Then::ReadAndAskAgain),
        ("approval_expired", Refusal::TooLate, Then::AskAgain),
        ("clocks_differ", Refusal::ClocksDiffer, Then::AskAgain),
        ("not_accepted", Refusal::NotKept, Then::AskAgain),
        ("update_running", Refusal::UpdateRunning, Then::ReadAnew),
        ("not_an_approver", Refusal::DoesntCount, Then::Stop),
        ("bad_approval", Refusal::NotValid, Then::Stop),
        (
            "nothing_to_update",
            Refusal::NothingToUpdate,
            Then::ReadAnew,
        ),
        ("no_room", Refusal::Not(Why::NoRoom), Then::ReadAnew),
        (
            "not_detached",
            Refusal::Not(Why::StartThere),
            Then::ReadAnew,
        ),
        (
            "service_too_old",
            Refusal::Not(Why::StartThere),
            Then::ReadAnew,
        ),
        ("tomorrow", Refusal::Not(Why::Other(None)), Then::ReadAnew),
    ] {
        assert_eq!(refused(code), refusal, "{code}");
        assert_eq!(refusal.then(), then, "{code}");
    }
}

#[test]
fn a_time_is_handed_out_as_a_value() {
    let mut world = phone();
    world.go_on();
    world.at("birch").is_connected = false;
    world.look();
    let since = world.now_ms;
    world.after(HOUR);
    let sentence = words::run_line(Language::English, &world.stand().lines[0]);
    let time = sentence
        .pieces
        .iter()
        .any(|piece| matches!(piece, Piece::Time { at, .. } if *at == since));
    assert!(time, "{sentence:?}");
}

#[test]
fn an_update_from_this_device_outside_of_the_run_is_in_the_way_too() {
    let mut world = phone();
    world.go_on();
    world.run = None;
    world.press(&["oak", "willow"]);
    assert_eq!(world.stand().next, Next::Wait);
    assert_eq!(lines(&world)[0], "Oak server: Waits for Birch");
    world.at("birch").succeeds();
    assert_eq!(world.go_on(), start("oak"));
}
