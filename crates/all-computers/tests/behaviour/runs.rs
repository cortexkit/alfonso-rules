//! Several computers, updated one after the other.

use all_computers::{
    Because, CountsThere, FromHere, Next, Offer, Reach, Refusal, Run, RunLine, RunState, Seen,
    Snapshot, Stand, StartEnd, Stop, Then, TroubledPart, Why, offer, offers_all, opens, order,
    refused, ticks, where_it_stands, words,
};
use sentences::{Language, Piece, text};
use serde_json::{Value, json};

use crate::{
    computers::{Three, computer, off, on, part, read, with, with_updates},
    invented::{Computer, Fate, HOUR, ME, MINUTE, OTHER, SECOND, World, digest},
    random::Dice,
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

fn again(because: Because, ids: &[&str]) -> Next {
    Next::AskAgain {
        ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        because,
    }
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
    assert_eq!(world.go_on(), Next::Over);
    assert_eq!(
        lines(&world),
        ["Oak server: Updated", "Willow: Updated", "Birch: Updated"]
    );
}

#[test]
fn a_connection_that_is_lost_at_any_step_changes_nothing() {
    // Right after the start, before anything was heard of it.
    let mut world = phone();
    assert_eq!(world.stand().next, start("birch"));
    world.start("birch");
    world.at("birch").is_connected = false;
    world.look();
    assert_eq!(lines(&world)[0], "Birch: Restarting…");
    assert_eq!(world.stand().next, Next::Wait);
    world.close_and_open();
    world.look();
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
    world.start("birch");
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
    all_the_same.goes_on("birch");
    assert_eq!(all_the_same.go_on(), start("oak"));
    all_the_same.at("oak").succeeds();
    assert_eq!(all_the_same.go_on(), start("willow"));
    all_the_same.at("willow").succeeds();
    // Birch can still come back.
    assert_eq!(all_the_same.go_on(), Next::Done);
    // After the app was opened again, nobody is asked the same once more.
    let mut again = world.clone();
    again.goes_on("birch");
    again.close_and_open();
    again.look();
    assert_eq!(again.stand().next, start("oak"));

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
    let stand = where_it_stands(&seen, world.run.as_ref().unwrap(), world.now_ms);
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
        let stand = where_it_stands(&of("birch"), run, world.now_ms);
        assert_eq!(stand.next, ask("birch", "oak"));
        // This one hadn't begun, and it can't begin now.
        let stand = where_it_stands(&of("oak"), run, world.now_ms);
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
    all_the_same.goes_on("birch");
    assert_eq!(all_the_same.stand().next, start("oak"));
    // Somebody has repaired it.
    world.at("birch").is_well = true;
    assert_eq!(world.go_on(), start("oak"));
    assert_eq!(lines(&world)[0], "Birch: Updated");
}

#[test]
fn a_run_can_be_stopped_after_the_one_at_work() {
    let stop = |world: &World| world.stand().stop;
    let names = |world: &World| match world.stand().stop {
        Stop::No => "-".to_owned(),
        Stop::Possible(one) => text(&words::stop_after(Language::English, &one)),
        Stop::After { computer, others } => {
            text(&words::stops_after(Language::English, &computer, others))
        }
    };
    let mut world = phone();
    world.go_on();
    world.look();
    assert_eq!(names(&world), "Stop after Birch");
    let not_stopped = world.clone();
    world.stops("birch");
    assert_eq!(
        names(&world),
        "Birch is finished first. The others stay as they are."
    );
    assert_eq!(world.stand().next, Next::Wait);
    assert_eq!(
        lines(&world)[1..],
        ["Oak server: Not started.", "Willow: Not started."]
    );
    // It counts after the app was closed as well, and nobody is asked for what the others could still do.
    world.close_and_open();
    world.look();
    world.at("birch").succeeds();
    world.look();
    assert_eq!(world.stand().next, Next::Over);
    assert_eq!(stop(&world), Stop::No);
    assert_eq!(
        lines(&world),
        [
            "Birch: Updated",
            "Oak server: Not started.",
            "Willow: Not started."
        ]
    );

    // It went wrong. That's for the person to see, and there's nothing to go on with.
    let mut wrong = not_stopped.clone();
    wrong.stops("birch");
    wrong.at("birch").succeeds_badly();
    wrong.look();
    assert_eq!(wrong.stand().next, Next::Over);

    // Its start is refused, because something else is at work there. It isn't started again after that.
    let mut refused = phone();
    assert_eq!(refused.stand().next, start("birch"));
    assert_eq!(stop(&refused), Stop::No, "its start hasn't gone out yet");
    let now_ms = refused.now_ms;
    refused.at("birch").begin(9, None, now_ms);
    refused.change(|run| run.starts("birch"));
    assert_eq!(names(&refused), "Stop after Birch");
    refused.stops("birch");
    refused.change(|run| run.start_ended("birch", StartEnd::Refused("update_running")));
    refused.look();
    assert_eq!(refused.stand().next, Next::Wait);
    refused.at("birch").succeeds();
    refused.look();
    assert_eq!(refused.stand().next, Next::Over);

    // The last one has nobody after it.
    let mut last = not_stopped.clone();
    for id in ["birch", "oak"] {
        last.at(id).succeeds();
        last.go_on();
    }
    last.look();
    assert!(matches!(
        state(&last, "willow"),
        RunState::Working(_) | RunState::Starts
    ));
    assert_eq!(stop(&last), Stop::No);

    // An id that isn't in the run changes nothing.
    let mut other = not_stopped;
    other.stops("elm");
    assert_eq!(names(&other), "Stop after Birch");
}

/// The one at work doesn't come back. The others can be confirmed anew, and then the person is asked about it as always.
#[test]
fn a_stopped_run_that_waits_for_one_that_is_away_lets_others_join() {
    let mut world = phone();
    world.go_on();
    world.look();
    world.stops("birch");
    world.at("birch").is_connected = false;
    world.notice();
    world.after(10 * 60 * SECOND);
    world.look();
    assert!(matches!(state(&world, "birch"), RunState::Away { .. }));
    assert_eq!(world.stand().next, Next::Done);
    world.press(&["oak"]);
    assert_eq!(world.stand().next, ask("birch", "oak"));
    assert_eq!(state(&world, "willow"), RunState::NotStarted);
    world.goes_on("birch");
    assert_eq!(world.go_on(), start("oak"));
    world.at("oak").succeeds();
    world.look();
    assert_eq!(world.stand().next, Next::Done);
    assert_eq!(state(&world, "willow"), RunState::NotStarted);
}

/// Somebody has to allow this device there first. The app doesn't send the yes again once the person has stopped it.
#[test]
fn a_stopped_run_asks_nobody_to_allow_this_device() {
    let mut world = phone();
    world.run = world
        .run
        .as_ref()
        .map(|run| run.accept_refused("oak", "approver_waiting"));
    world.at("oak").yes = None;
    world.go_on();
    world.look();
    assert_eq!(state(&world, "oak"), RunState::AllowThere);
    world.stops("birch");
    assert_eq!(state(&world, "oak"), RunState::NotStarted);
    assert_eq!(world.stand().lines[1].refusal, None);
}

/// Right after an update the computer can already say that it's over, while a part is still starting.
#[test]
fn a_part_that_is_still_coming_up_is_no_trouble_yet() {
    let mut world = phone();
    world.go_on();
    let now_ms = world.now_ms;
    world.at("birch").clock_ms = 4 * 60 * SECOND;
    world.at("birch").succeeds_slowly(now_ms);
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    assert_eq!(
        lines(&world)[..2],
        ["Birch: Checking…", "Oak server: Waits for Birch"]
    );
    let mut soon = world.clone();
    soon.after(20 * SECOND);
    soon.at("birch").is_well = true;
    assert_eq!(soon.go_on(), start("oak"));
    assert_eq!(lines(&soon)[0], "Birch: Updated");

    // It fails surely, and nobody has to wait for that minute.
    let mut failed = world.clone();
    failed.at("birch").is_coming_up = false;
    failed.look();
    assert_eq!(failed.stand().next, ask("birch", "oak"));

    // The connection is lost meanwhile, so nobody can look any more.
    let mut gone = world.clone();
    gone.at("birch").is_connected = false;
    gone.look();
    assert_eq!(gone.stand().next, ask("birch", "oak"));

    world.after(59 * SECOND);
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    world.after(SECOND);
    world.look();
    assert_eq!(world.stand().next, ask("birch", "oak"));
    assert_eq!(
        lines(&world)[0],
        "Birch: Updated, but Model Runner needs attention there."
    );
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
    stand_with_birch(world, snapshot).lines[0].state.clone()
}

/// Where the run stands if Birch has said this.
fn stand_with_birch(world: &World, snapshot: &Snapshot) -> Stand {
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
    where_it_stands(&seen, run, world.now_ms)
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

/// It says that nothing is worse, so nobody has to look for anything there: the rest comes with the next start. Everything else has to be looked at.
#[test]
fn an_update_that_did_a_part_of_it_is_only_started_once_more() {
    for (worse, line) in [
        (
            vec![],
            "Birch: Not finished yet. Start the update once more.",
        ),
        (vec!["broca"], "Birch: Didn’t finish. Look at it there."),
    ] {
        let mut world = phone();
        world.go_on();
        world.at("birch").stops_halfway(worse);
        world.look();
        assert_eq!(lines(&world)[0], line);
        // The next computer doesn't begin by itself in either case.
        assert_eq!(world.stand().next, ask("birch", "oak"));
    }
}

/// After every release a computer shows its old list for some minutes. It finds the new one when its update begins, and doesn't update then.
#[test]
fn a_list_that_has_changed_is_asked_about_before_anything_begins() {
    let refusal = |world: &World, at: usize| world.stand().lines[at].refusal.clone();
    let mut world = phone();
    world.at("birch").newer = Some(8);
    assert_eq!(world.go_on(), start("birch"));
    // It still shows the old list. The next one doesn't begin in this second, and nobody is asked for what would be refused once more.
    assert_eq!(world.stand().next, Next::Wait);
    assert_eq!(state(&world, "birch"), RunState::NotStarted);
    assert_eq!(refusal(&world, 0), Some(Refusal::PlanChanged));
    world.after(SECOND);
    let all = ["birch", "oak", "willow"];
    assert_eq!(world.stand().next, again(Because::PlanChanged, &all));
    assert_eq!(
        lines(&world),
        [
            "Birch: Not started.",
            "Oak server: Waits for Birch",
            "Willow: Waits for Oak server"
        ]
    );
    world.press(&all);
    for id in all {
        assert_eq!(world.go_on(), start(id));
        world.at(id).succeeds();
    }
    assert_eq!(world.go_on(), Next::Over);

    // The same for the app's own computer, which waits for the other two.
    let mut world = three();
    world.at("oak").newer = Some(8);
    assert_eq!(world.go_on(), start("oak"));
    world.after(SECOND);
    let all = ["oak", "willow", "birch"];
    assert_eq!(world.stand().next, again(Because::PlanChanged, &all));

    // The person leaves it out, and isn't asked about it again before the others are updated.
    let mut world = phone();
    world.at("birch").newer = Some(8);
    world.go_on();
    world.after(SECOND);
    world.press(&["oak"]);
    for id in ["oak", "willow"] {
        assert_eq!(world.go_on(), start(id));
        world.at(id).succeeds();
    }
    world.look();
    assert_eq!(world.stand().next, again(Because::PlanChanged, &["birch"]));

    // Another one has begun already, so the rest goes on, and it's asked about at the end.
    let mut world = phone();
    world.at("oak").newer = Some(8);
    assert_eq!(world.go_on(), start("birch"));
    world.at("birch").succeeds();
    assert_eq!(world.go_on(), start("oak"));
    assert_eq!(world.go_on(), start("willow"));
    world.at("willow").succeeds();
    world.after(SECOND);
    assert_eq!(world.stand().next, again(Because::PlanChanged, &["oak"]));
}

#[test]
fn a_computer_that_never_shows_its_new_list_holds_up_nobody() {
    let mut world = phone();
    world.at("birch").newer = Some(8);
    world.go_on();
    assert_eq!(world.stand().next, Next::Wait);
    // It can't get the list any more.
    world.at("birch").newer = None;
    world.after(59 * SECOND);
    assert_eq!(world.stand().next, Next::Wait);
    world.after(SECOND);
    for id in ["oak", "willow"] {
        assert_eq!(world.go_on(), start(id));
        world.at(id).succeeds();
    }
    // It's asked for at the end all the same, because nobody can do more than that.
    world.look();
    assert_eq!(world.stand().next, again(Because::Other, &["birch"]));
    world.at("birch").is_connected = false;
    world.look();
    assert_eq!(world.stand().next, Next::Done);
    world.at("birch").is_connected = true;
    world.at("birch").plan = Some(8);
    world.look();
    assert_eq!(world.stand().next, again(Because::PlanChanged, &["birch"]));
    // Or somebody has updated it there.
    world.at("birch").plan = None;
    world.look();
    assert_eq!(world.stand().next, Next::Over);
    let refusal = world.stand().lines[0].refusal.clone();
    assert_eq!(refusal, Some(Refusal::NothingToUpdate));
}

/// It can finish or undo an earlier update first that was cut off, and say the same then.
#[test]
fn a_changed_list_doesnt_hide_a_part_that_isnt_well() {
    let mut world = phone();
    world.at("birch").newer = Some(8);
    world.go_on();
    let birch = world.at("birch");
    birch.apply.as_mut().unwrap().worse = Some(vec!["broca"]);
    birch.is_well = false;
    world.after(SECOND);
    assert!(matches!(state(&world, "birch"), RunState::Trouble { .. }));
    assert_eq!(world.stand().next, ask("birch", "oak"));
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
    world.at("birch").succeeds();
    assert_eq!(world.go_on(), Next::Over);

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
    // In which order they were confirmed doesn't count.
    let mut world = three();
    let plans = [(1, "birch"), (2, "willow"), (3, "oak")].map(|(plan, id)| (id, digest(plan)));
    let plans: Vec<_> = plans.iter().map(|(id, plan)| (*id, &**plan)).collect();
    world.run = Some(Run::new(ME, world.now_ms, &plans));
    assert_eq!(world.stand().next, start("oak"));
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
    assert_eq!(world.stand().next, Next::Over);
}

#[test]
fn the_updates_of_another_device_stay_its_own() {
    let mut world = phone();
    let now_ms = world.now_ms;
    // The other device confirms the same plan on Birch later. Its yes has a place of its own there, and ours still counts.
    world
        .at("birch")
        .accept(OTHER, now_ms, &digest(1), now_ms)
        .unwrap();
    world.look();
    assert_eq!(world.stand().next, start("birch"));
    // That device starts it first. It's the same plan, so it's the same update, and it ends both.
    world.at("birch").start(OTHER, &digest(1), now_ms).unwrap();
    world.look();
    assert!(matches!(state(&world, "birch"), RunState::Working(_)));
    world.at("birch").succeeds();
    world.look();
    assert_eq!(state(&world, "birch"), RunState::Updated);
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
}

/// Birch's new version takes it away a while after its update ended well. Then the next one mustn't lose its computer the same way.
#[test]
fn an_updated_one_that_goes_away_stops_the_next_one() {
    let mut world = phone();
    world.go_on();
    world.at("birch").succeeds();
    assert_eq!(world.go_on(), start("oak"));
    world.at("birch").is_connected = false;
    world.look();
    assert_eq!(lines(&world)[0], "Birch: Restarting…");
    world.after(MINUTE);
    world.at("oak").succeeds();
    world.look();
    // It can still be a short break.
    assert_eq!(world.stand().next, Next::Wait);
    let mut back = world.clone();
    back.at("birch").is_connected = true;
    back.look();
    assert_eq!(back.stand().next, start("willow"));

    world.after(5 * MINUTE);
    assert_eq!(world.stand().next, ask("birch", "willow"));
    world.goes_on("birch");
    assert_eq!(world.go_on(), start("willow"));
    // Nothing is left that waits for it.
    assert_eq!(state(&world, "birch"), RunState::Updated);
    world.at("willow").succeeds();
    world.look();
    assert_eq!(world.stand().next, Next::Over);
}

/// The person said so about that time, and not about the next one.
#[test]
fn going_on_without_one_ends_when_it_comes_back() {
    let mut world = phone();
    world.go_on();
    world.at("birch").is_connected = false;
    world.look();
    world.after(6 * MINUTE);
    assert_eq!(world.stand().next, ask("birch", "oak"));
    world.goes_on("birch");
    assert_eq!(world.stand().next, start("oak"));
    world.at("birch").is_connected = true;
    world.look();
    assert!(matches!(state(&world, "birch"), RunState::Working(_)));
    assert_eq!(world.stand().next, Next::Wait);
    world.at("birch").is_connected = false;
    world.look();
    world.after(6 * MINUTE);
    assert_eq!(world.stand().next, ask("birch", "oak"));
}

#[test]
fn one_that_never_starts_is_asked_about() {
    let mut world = phone();
    world.at("birch").never_starts = true;
    for _ in 0..15 {
        assert_eq!(world.stand().next, start("birch"));
        assert_eq!(world.start("birch"), StartEnd::Refused("not_ready"));
        world.after(10 * SECOND);
    }
    assert_eq!(world.stand().next, ask("birch", "oak"));
    assert_eq!(
        question(&world),
        "Birch hasn’t started its update yet. Update Oak server all the same?"
    );
    assert_eq!(
        lines(&world)[0],
        "Birch: Birch hasn’t started its update yet."
    );
    world.close_and_open();
    world.look();
    assert_eq!(world.stand().next, ask("birch", "oak"));
    world.goes_on("birch");
    for id in ["oak", "willow"] {
        assert_eq!(world.go_on(), start(id));
        world.at(id).succeeds();
    }
    // One of its starts can still arrive, and nothing else begins beside it.
    let mut late = world.clone();
    let now_ms = late.now_ms;
    late.at("birch").begin(1, Some((ME, now_ms)), now_ms);
    late.look();
    assert!(!matches!(late.stand().next, Next::Start(_)));
    // At the end, another confirmation lets it try again.
    world.look();
    let Next::AskAgain { ids, .. } = world.stand().next else {
        panic!("{:?}", world.stand())
    };
    assert_eq!(ids, ["birch"]);
    world.at("birch").never_starts = false;
    world.press(&["birch"]);
    assert_eq!(world.go_on(), start("birch"));
    assert!(matches!(state(&world, "birch"), RunState::Working(_)));
}

/// Otherwise the next computer would begin while this one is at work, or although it wasn't finished there.
#[test]
fn a_computer_that_leaves_the_plan_out_is_known_by_the_signature() {
    let mut world = phone();
    world.at("birch").leaves_plan_out = true;
    assert_eq!(world.go_on(), start("birch"));
    world.look();
    assert!(matches!(state(&world, "birch"), RunState::Working(_)));
    world.at("birch").fails("interrupted", None);
    world.look();
    let state = state(&world, "birch");
    assert!(matches!(state, RunState::NotFinished { .. }));
    assert_eq!(world.stand().next, ask("birch", "oak"));

    // An earlier one of this device has another moment.
    world.run = None;
    world.after(MINUTE);
    world.press(&["birch", "oak", "willow"]);
    assert_eq!(world.stand().next, start("birch"));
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
    assert_eq!(world.stand().next, Next::Over);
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
            if let Some(yeses) = says["update_from_here"].get_mut("approvals") {
                yeses[0].as_object_mut().unwrap().remove("issued_at_ms");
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
    let stand = where_it_stands(&seen, world.run.as_ref().unwrap(), world.now_ms);
    assert_eq!(stand, world.stand());
}

#[test]
fn a_computer_that_would_refuse_isnt_started() {
    let mut world = phone();
    let full = json!({"possible": false, "code": "no_room", "sentence": "x"});
    let mut says = world.at("birch").clone().says(world.now_ms);
    let approvals = says["update_from_here"]["approvals"].clone();
    says["update_from_here"] = with(full, json!({"approvals": approvals}));
    assert_eq!(state_of_birch(&world, &read(&says)), RunState::NotStarted);
    // There can be room again, and then it gets its turn. So the run isn't over when the others are done.
    let full = read(&says);
    for id in ["oak", "willow"] {
        world.at(id).yes = None;
        world.at(id).plan = None;
    }
    world.look();
    assert_eq!(stand_with_birch(&world, &full).next, Next::Done);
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
        counts_there: CountsThere::NotKnown,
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
    let next =
        |seen: &[Seen<'_>]| where_it_stands(seen, world.run.as_ref().unwrap(), world.now_ms).next;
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
            counts_there: CountsThere::No,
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
        ("approver_waiting", Refusal::AllowThere, Then::SendAgain),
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

/// Birch has never heard of this device. The others don't wait for it, and it gets its turn after the yes there.
#[test]
fn one_that_has_to_allow_this_device_first_is_in_nobodys_way() {
    let mut world = phone();
    world.run = None;
    world.at("birch").yes = None;
    world.at("birch").refuses_me = Some("approver_waiting");
    world.press(&["birch", "willow", "oak"]);
    assert_eq!(
        lines(&world),
        [
            "Birch: Allow this device on Birch first. The question is on its screen now.",
            "Oak server: Starting…",
            "Willow: Waits for Oak server",
        ]
    );
    assert_eq!(world.stand().lines[0].refusal, None);
    assert_eq!(world.go_on(), start("oak"));
    world.after(4 * MINUTE);
    assert_eq!(world.sends_again(), 1);
    world.look();
    assert_eq!(state(&world, "birch"), RunState::AllowThere);

    // Somebody allows it there. By itself that changes nothing, and the same yes counts when it comes again.
    world.at("birch").refuses_me = None;
    world.look();
    assert_eq!(state(&world, "birch"), RunState::AllowThere);
    assert_eq!(world.sends_again(), 1);
    world.look();
    assert_eq!(lines(&world)[0], "Birch: Waits for Oak server");
    assert_eq!(world.sends_again(), 0);
    world.at("oak").succeeds();
    assert_eq!(world.go_on(), start("birch"));
}

#[test]
fn a_permission_that_comes_too_late_or_never() {
    let mut first = phone();
    first.run = None;
    for id in ["birch", "willow", "oak"] {
        first.at(id).yes = None;
        first.at(id).refuses_me = Some("approver_waiting");
    }
    first.press(&["birch", "willow", "oak"]);
    // All wait, and nothing else is left to do but to send it again.
    assert_eq!(first.stand().next, Next::Done);

    // It's too old after ten minutes, and says so.
    let mut world = first.clone();
    world.after(10 * MINUTE - SECOND);
    assert_eq!(state(&world, "birch"), RunState::AllowThere);
    world.after(SECOND);
    assert_eq!(world.sends_again(), 0);
    let stand = world.stand();
    assert_eq!(stand.lines[0].state, RunState::NotStarted);
    assert_eq!(stand.lines[0].refusal, Some(Refusal::TooLate));
    assert!(matches!(&stand.next, Next::AskAgain { ids, .. } if ids.len() == 3));
    world.at("birch").refuses_me = None;
    world.press(&["birch"]);
    assert_eq!(world.go_on(), start("birch"));

    // Somebody says no there. Another press would end in the same place.
    let mut world = first.clone();
    world.at("birch").refuses_me = Some("not_an_approver");
    world.sends_again();
    world.look();
    let stand = world.stand();
    assert_eq!(stand.lines[0].state, RunState::NotStarted);
    assert_eq!(stand.lines[0].refusal, Some(Refusal::DoesntCount));
    world.after(10 * MINUTE);
    assert!(matches!(&world.stand().next, Next::AskAgain { ids, .. } if *ids == ["oak", "willow"]));

    // It goes off meanwhile, and comes back.
    let mut world = first;
    world.at("birch").is_connected = false;
    world.look();
    let stand = world.stand();
    assert_eq!(stand.lines[0].state, RunState::OffNow);
    assert_eq!(stand.lines[0].refusal, None);
    world.at("birch").is_connected = true;
    world.look();
    assert_eq!(state(&world, "birch"), RunState::AllowThere);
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

fn end(world: &mut World, id: &str, fate: Fate) {
    world.ends_with(id, fate);
}

fn broken(parts: &[&str]) -> RunLine {
    let part = |id: &&str| TroubledPart {
        id: (*id).into(),
        name: format!("Name of {id}"),
        not_running: true,
    };
    RunLine {
        id: "birch".into(),
        name: "Birch".into(),
        state: RunState::Trouble {
            parts: parts.iter().map(part).collect(),
        },
        refusal: None,
    }
}

#[test]
fn a_computer_that_works_on_something_else_stops_the_next_one() {
    let mut world = phone();
    let now_ms = world.now_ms;
    // Somebody begins another update there, and the app doesn't know it yet.
    world.at("birch").plan = Some(8);
    world.at("birch").begin(8, None, now_ms);
    assert_eq!(world.stand().next, start("birch"));
    end(&mut world, "birch", Fate::Refused("update_running"));
    assert_eq!(world.stand().next, Next::Wait);
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    assert_eq!(state(&world, "birch"), RunState::Busy);
    world.at("birch").succeeds();
    world.look();
    // Nothing of this run has begun there. That something else was under way isn't true any more, so the line doesn't say so.
    assert_eq!(state(&world, "birch"), RunState::NotStarted);
    assert_eq!(world.stand().lines[0].refusal, None);
    assert_eq!(world.stand().next, start("oak"));

    // It was done with that when it was read, and still keeps the yes. So it isn't left out like one that refuses for a reason that stays.
    let mut world = phone();
    end(&mut world, "birch", Fate::Refused("update_running"));
    world.look();
    assert_eq!(world.stand().next, start("birch"));
}

#[test]
fn a_lost_start_goes_out_once_more_before_all_others() {
    let mut world = phone();
    end(&mut world, "birch", Fate::IsLost);
    // Its last answer is from before the start and proves nothing.
    assert_eq!(world.stand().next, Next::Wait);
    world.look();
    let mut at_once = world.clone();
    assert_eq!(world.stand().next, start("birch"));
    assert_eq!(state(&world, "birch"), RunState::Starts);
    assert_eq!(at_once.go_on(), start("birch"));
    assert_eq!(lines(&at_once)[0], "Birch: Updating…");

    // It goes away, and it may be at work all the same.
    world.at("birch").is_connected = false;
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    world.after(5 * MINUTE);
    assert_eq!(world.stand().next, ask("birch", "oak"));
    world.goes_on("birch");
    assert_eq!(world.go_on(), start("oak"));

    // It's back while Oak server is at work, and waits for that one.
    let mut meanwhile = world.clone();
    meanwhile.at("birch").is_connected = true;
    meanwhile.look();
    assert_eq!(meanwhile.stand().next, Next::Wait);
    assert_eq!(lines(&meanwhile)[0], "Birch: Waits for Oak server");

    // It's back while nobody knows how Oak server is, which was started after it and can be at work.
    world.at("oak").is_connected = false;
    world.after(SECOND);
    world.after(5 * MINUTE);
    assert_eq!(world.stand().next, ask("oak", "willow"));
    world.at("birch").is_connected = true;
    world.look();
    assert_eq!(world.stand().next, ask("oak", "birch"));
    assert_eq!(lines(&world)[0], "Birch: Waits for Oak server");
    assert_eq!(lines(&world)[2], "Willow: Waits for Oak server");
    world.goes_on("oak");
    assert_eq!(world.stand().next, start("birch"));
    // The person went on without Birch as it was after its first start. From the second one it has to come back as well.
    world.go_on();
    world.at("oak").is_connected = true;
    world.at("oak").succeeds();
    world.at("birch").is_connected = false;
    world.after(SECOND);
    assert_eq!(world.stand().next, Next::Wait);
    world.after(5 * MINUTE);
    assert_eq!(world.stand().next, ask("birch", "willow"));
}

/// The app has updated its own computer, and the person undoes that there while another computer isn't done yet.
#[test]
fn an_undone_update_of_the_apps_own_computer_isnt_made_again() {
    let here = Computer {
        here: true,
        ..Computer::new("birch", "Birch", 1)
    };
    let mut world = World::new(vec![here, Computer::new("oak", "Oak server", 2)]);
    world.press(&["birch", "oak"]);
    world.at("oak").is_connected = false;
    world.look();
    assert_eq!(world.go_on(), start("birch"));
    world.at("birch").succeeds();
    world.after(MINUTE);
    let now_ms = world.now_ms;
    let birch = world.at("birch");
    birch.begin(7, None, now_ms);
    birch.succeeds();
    birch.plan = Some(1);
    world.look();
    assert_eq!(state(&world, "birch"), RunState::NotStarted);
    assert!(!matches!(world.stand().next, Next::Start(_)));
}

/// The start of Birch was lost, and the person went on without it. Oak server has accepted its own and doesn't show it yet when Birch comes back.
#[test]
fn of_two_unclear_starts_the_newer_one_goes_first() {
    let mut world = phone();
    end(&mut world, "birch", Fate::IsLost);
    world.at("birch").is_connected = false;
    world.look();
    world.after(5 * MINUTE);
    world.goes_on("birch");
    assert_eq!(world.stand().next, start("oak"));
    end(&mut world, "oak", Fate::ShowsLate);
    world.at("birch").is_connected = true;
    world.look();
    assert_eq!(world.stand().next, start("oak"));
    assert_eq!(
        lines(&world)[..2],
        ["Birch: Waits for Oak server", "Oak server: Starting…"]
    );
    world.close_and_open();
    world.look();
    assert_eq!(world.stand().next, start("oak"));
    let now_ms = world.now_ms;
    world.at("oak").shows_its_start(now_ms);
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    world.at("oak").succeeds();
    assert_eq!(world.go_on(), start("birch"));
}

#[test]
fn a_start_that_was_accepted_and_doesnt_show_yet_stays_the_only_one() {
    for fate in [Fate::ShowsLate, Fate::NotReady { begins: false }] {
        let mut world = phone();
        end(&mut world, "birch", fate);
        assert_eq!(world.stand().next, Next::Wait);
        world.look();
        for _ in 0..3 {
            assert_eq!(world.stand().next, start("birch"), "{fate:?}");
            end(&mut world, "birch", fate);
            world.look();
        }
        assert_eq!(world.start("birch"), StartEnd::Accepted);
        let now_ms = world.now_ms;
        world.at("birch").shows_its_start(now_ms);
        world.look();
        assert_eq!(world.stand().next, Next::Wait);
        assert_eq!(lines(&world)[0], "Birch: Updating…", "{fate:?}");
    }
}

/// `World::stand` closes and opens the app each time it's asked, too. Here it also loses what was on its way.
#[test]
fn an_app_that_is_closed_at_any_step_goes_on_as_before() {
    let mut world = phone();
    for id in ["birch", "oak", "willow"] {
        world.close_and_open();
        assert_eq!(world.stand().next, Next::Wait);
        world.look();
        assert_eq!(world.stand().next, start(id));
        // Closed right after the start was stored: nobody knows whether it went out.
        let mut unsent = world.clone();
        unsent.send(id, Fate::IsLost);
        unsent.close_and_open();
        assert_eq!(unsent.stand().next, Next::Wait);
        unsent.look();
        assert_eq!(unsent.stand().next, start(id));
        // Closed while its answer was on its way, and the computer is gone.
        world.send(id, Fate::Arrives);
        world.close_and_open();
        world.at(id).is_connected = false;
        world.look();
        assert_eq!(world.stand().next, Next::Wait);
        assert_eq!(state(&world, id), RunState::Restarting);
        world.close_and_open();
        world.at(id).is_connected = true;
        world.look();
        assert!(matches!(state(&world, id), RunState::Working(_)));
        world.at(id).succeeds();
        world.close_and_open();
        world.look();
    }
    assert_eq!(world.stand().next, Next::Over);
}

#[test]
fn to_go_on_is_about_what_the_line_said() {
    // Away, and back with a broken part.
    let mut world = phone();
    world.go_on();
    world.at("birch").is_connected = false;
    world.look();
    world.after(5 * MINUTE);
    world.goes_on("birch");
    assert_eq!(world.stand().next, start("oak"));
    world.at("birch").is_connected = true;
    world.at("birch").succeeds_badly();
    world.look();
    assert_eq!(world.stand().next, ask("birch", "oak"));
    world.goes_on("birch");
    assert_eq!(world.stand().next, start("oak"));

    // Which parts they are counts, and not how many.
    let mut world = phone();
    world.go_on();
    world.at("birch").succeeds();
    let mut says = world.at("birch").clone().says(world.now_ms);
    says["updates"]["apply"]["worse"] = json!(["one", "two"]);
    let both = read(&says);
    says["updates"]["apply"]["worse"] = json!(["two"]);
    let second = read(&says);
    world.look();
    let run = world.run.clone().unwrap();
    for (gone_on, asks_both, asks_second) in [
        (&["one", "two"][..], false, false),
        (&["two"], true, false),
        (&["one"], true, true),
        (&[], true, true),
    ] {
        world.run = Some(run.goes_on(&broken(gone_on)));
        for (snapshot, asks) in [(&both, asks_both), (&second, asks_second)] {
            let expected = if asks {
                ask("birch", "oak")
            } else {
                start("oak")
            };
            assert_eq!(
                stand_with_birch(&world, snapshot).next,
                expected,
                "{gone_on:?}"
            );
        }
    }

    // It didn't finish, and the person goes on. Confirmed again, it's a new try.
    let mut world = phone();
    world.go_on();
    world.at("birch").fails("interrupted", None);
    world.look();
    world.goes_on("birch");
    assert_eq!(world.stand().next, start("oak"));
    world.after(SECOND);
    world.press(&["birch"]);
    assert_eq!(world.go_on(), start("birch"));
    world.at("birch").fails("interrupted", None);
    world.look();
    assert_eq!(world.stand().next, ask("birch", "oak"));

    // A line in which nothing is in the way says nothing about going on.
    let run = world.run.clone().unwrap();
    let updated = RunLine {
        state: RunState::Updated,
        ..broken(&[])
    };
    assert_eq!(run.goes_on(&updated), run);
}

#[test]
fn without_one_of_its_computers_nothing_new_begins() {
    // Before the first start, and after each one has ended.
    let mut world = phone();
    for unpaired in ["birch", "oak", "willow"] {
        for gone in ["birch", "oak", "willow"] {
            let mut world = world.clone();
            world.at(gone).is_unpaired = true;
            world.look();
            let stand = world.stand();
            assert_eq!(stand.next, Next::Over, "{gone}");
            assert_eq!(stand.lines.len(), 2);
            // Nothing says that it begins or waits for its turn.
            assert!(
                stand
                    .lines
                    .iter()
                    .all(|line| matches!(line.state, RunState::NotStarted | RunState::Updated))
            );
        }
        assert_eq!(world.go_on(), start(unpaired));
        world.at(unpaired).succeeds();
        world.look();
    }

    // Another one is at work. If the app forgot that now, a new run would begin beside it.
    let mut world = phone();
    world.go_on();
    world.at("birch").succeeds();
    world.look();
    for fate in [Fate::Arrives, Fate::IsLost] {
        let mut world = world.clone();
        end(&mut world, "oak", fate);
        world.at("birch").is_unpaired = true;
        assert_eq!(world.stand().next, Next::Wait);
        let mut away = world.clone();
        away.at("oak").is_connected = false;
        away.look();
        assert_eq!(away.stand().next, Next::Wait);
        away.after(10 * MINUTE);
        assert_eq!(away.stand().next, Next::Wait);
        // The person knows that it's away, and didn't want to wait for it.
        let mut without = away.clone();
        without.at("birch").is_unpaired = false;
        without.look();
        without.goes_on("oak");
        without.at("birch").is_unpaired = true;
        assert_eq!(without.stand().next, Next::Over);
        // Nobody waits for it longer than three hours.
        away.after(3 * HOUR);
        assert_eq!(away.stand().next, Next::Over);

        // What has begun is followed to its end: the lost start goes out once more, but not on an old answer.
        world.close_and_open();
        assert_eq!(world.stand().next, Next::Wait);
        world.look();
        if matches!(fate, Fate::IsLost) {
            world.close_and_open();
            assert_eq!(world.stand().next, Next::Wait);
            assert_eq!(world.go_on(), start("oak"));
        }
        assert_eq!(world.stand().next, Next::Wait);
        world.at("oak").succeeds();
        world.look();
        assert_eq!(world.stand().next, Next::Over);
    }
}

#[test]
fn a_run_is_over_after_three_hours() {
    // Nothing is connected.
    let mut world = phone();
    let confirmed = world.now_ms;
    world.go_on();
    for id in ["birch", "oak", "willow"] {
        world.at(id).is_connected = false;
    }
    world.look();
    world.now_ms = confirmed + 3 * HOUR - 1;
    assert_eq!(world.stand().next, Next::Done);
    let before = world.stand().lines;
    world.now_ms += 1;
    assert_eq!(world.stand().next, Next::Over);
    assert_eq!(world.stand().lines, before);

    // One that was confirmed later counts from then on.
    let run = world.run.clone().unwrap();
    world.run = Some(run.confirmed_again(confirmed + HOUR, &[("oak", &digest(3))]));
    assert_eq!(world.stand().next, Next::Done);
    world.now_ms += HOUR;
    assert_eq!(world.stand().next, Next::Over);

    // One says that it's at work. Its restart belongs to that, and after five minutes it's away like any other.
    let mut world = phone();
    world.go_on();
    world.after(3 * HOUR);
    assert_eq!(world.stand().next, Next::Wait);
    world.at("birch").is_connected = false;
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    world.after(5 * MINUTE);
    assert_eq!(world.stand().next, Next::Over);

    // One is connected and never says anything again.
    let mut world = phone();
    end(&mut world, "birch", Fate::IsLost);
    world.now_ms += 3 * HOUR - 1;
    assert_eq!(world.stand().next, Next::Wait);
    world.now_ms += 1;
    assert_eq!(world.stand().next, Next::Over);

    // There's nothing to ask about any more, either.
    let mut world = phone();
    world.after(2 * HOUR);
    assert!(matches!(world.stand().next, Next::AskAgain { .. }));
    world.after(HOUR);
    assert_eq!(world.stand().next, Next::Over);
}

#[test]
fn the_main_computer_comes_nearly_last_however_it_was_confirmed() {
    let mut world = World::new(vec![
        Computer {
            here: true,
            ..Computer::new("ash", "Ash", 1)
        },
        Computer {
            main: true,
            ..Computer::new("birch", "Birch", 2)
        },
        Computer::new("oak", "Oak server", 3),
    ]);
    world.press(&["ash", "birch"]);
    world.press(&["oak"]);
    let ids: Vec<String> = world.stand().lines.into_iter().map(|one| one.id).collect();
    assert_eq!(ids, ["oak", "birch", "ash"]);
    for id in ["oak", "birch", "ash"] {
        assert_eq!(world.go_on(), start(id));
        world.at(id).succeeds();
    }
}

#[test]
fn what_is_stored_reads_back() {
    let mut world = three();
    end(&mut world, "oak", Fate::IsLost);
    world.at("oak").is_connected = false;
    world.look();
    world.after(5 * MINUTE);
    world.goes_on("oak");
    let trouble = RunLine {
        id: "willow".into(),
        ..broken(&["broca"])
    };
    let run = world.run.clone().unwrap().goes_on(&trouble);
    let run = run.accept_refused("birch", "no_room");
    let mut all = vec![run.clone(), Run::new("", i64::MIN, &[])];
    for end in [
        StartEnd::Accepted,
        StartEnd::Lost,
        StartEnd::Refused("not_ready"),
        StartEnd::Refused("update_running"),
        StartEnd::Refused("\"}\u{0}"),
    ] {
        let ended = run.starts("oak").start_ended("oak", end);
        all.push(ended.read_anew("oak"));
        all.push(ended);
    }
    for run in &all {
        assert_eq!(Run::from_kept(&run.to_kept()).as_ref(), Some(run));
        for name in ["Birch", "Oak server", "Willow", "Name of"] {
            assert!(!run.to_kept().contains(name));
        }
    }
    // Nothing is on its way any more after the app was opened.
    let sent = run.starts("oak");
    assert_eq!(
        Run::from_kept(&sent.to_kept()),
        Some(sent.start_ended("oak", StartEnd::Lost))
    );

    let text = run.to_kept();
    let changed = |change: &dyn Fn(&mut Value)| {
        let mut value: Value = serde_json::from_str(&text).unwrap();
        change(&mut value);
        Run::from_kept(&value.to_string())
    };
    assert_eq!(changed(&|_| {}), Some(run.clone()));
    assert_eq!(changed(&|value| value["version"] = json!(2)), None);
    assert_eq!(changed(&|value| value["by"] = json!({})), None);
    assert_eq!(
        changed(&|value| value["computers"][0]["start"] = json!("x")),
        None
    );
    // Nobody can say which of the two counts.
    assert_eq!(
        changed(&|value| {
            let one = value["computers"][0].clone();
            value["computers"].as_array_mut().unwrap().push(one);
        }),
        None
    );
    for broken in [
        "",
        "null",
        "[]",
        "1",
        "{}",
        &text[1..],
        &text[..text.len() - 1],
    ] {
        assert_eq!(Run::from_kept(broken), None, "{broken}");
    }
}

#[test]
fn an_old_answer_lets_nothing_begin() {
    let mut world = phone();
    world.go_on();
    world.at("birch").succeeds();
    world.look();
    assert_eq!(world.stand().next, start("oak"));
    // The app was away for ten minutes, and a part of Birch has begun to fail since.
    world.at("birch").is_well = false;
    world.at("birch").apply.as_mut().unwrap().worse = Some(vec!["broca"]);
    world.close_and_open();
    for id in ["oak", "willow"] {
        world.ask(id);
    }
    world.all_arrive();
    assert_eq!(world.stand().next, Next::Wait);
    // What was known last stands there, and what the next one waits for.
    assert_eq!(
        lines(&world)[..2],
        ["Birch: Updated", "Oak server: Waits for Birch"]
    );
    let mut off = world.clone();
    world.look();
    assert_eq!(world.stand().next, ask("birch", "oak"));
    // That question needs all of them, too.
    world.close_and_open();
    assert_eq!(world.stand().next, Next::Wait);
    // One that isn't there has no answer to wait for, and then it counts as gone.
    off.at("birch").is_connected = false;
    off.look();
    off.after(5 * MINUTE);
    assert_eq!(off.stand().next, ask("birch", "oak"));

    // To confirm once more, and the end.
    let mut world = phone();
    for id in ["birch", "oak", "willow"] {
        world.at(id).yes = None;
    }
    world.look();
    assert!(matches!(world.stand().next, Next::AskAgain { .. }));
    world.close_and_open();
    assert_eq!(world.stand().next, Next::Wait);
    for id in ["birch", "oak", "willow"] {
        world.at(id).plan = None;
    }
    world.look();
    assert_eq!(world.stand().next, Next::Over);
    world.close_and_open();
    assert_eq!(world.stand().next, Next::Wait);
    // Without one of them, and after three hours, no answer could change anything.
    let mut without = world.clone();
    without.at("birch").is_unpaired = true;
    assert_eq!(without.stand().next, Next::Over);
    world.now_ms += 3 * HOUR;
    assert_eq!(world.stand().next, Next::Over);
}

/// The start of Birch was lost, and the person went on without it. Then somebody unpairs Willow, and Birch comes back.
#[test]
fn a_start_goes_out_once_more_only_if_the_later_ones_are_fine() {
    let mut world = phone();
    end(&mut world, "birch", Fate::IsLost);
    world.at("birch").is_connected = false;
    world.look();
    world.after(5 * MINUTE);
    world.goes_on("birch");
    assert_eq!(world.go_on(), start("oak"));
    world.at("oak").succeeds();
    world.look();
    world.at("willow").is_unpaired = true;
    world.at("birch").is_connected = true;

    // Oak server was updated and is gone. Nobody can be asked about it any more.
    let mut gone = world.clone();
    gone.at("oak").is_connected = false;
    gone.look();
    assert_eq!(gone.stand().next, Next::Wait);
    gone.after(10 * MINUTE);
    assert_eq!(gone.stand().next, Next::Wait);
    gone.at("oak").is_connected = true;
    gone.look();
    assert_eq!(gone.stand().next, start("birch"));

    // It's there, and hasn't said yet how it is now.
    world.look();
    world.close_and_open();
    world.ask("birch");
    world.all_arrive();
    assert_eq!(world.stand().next, Next::Wait);
    world.look();
    assert_eq!(world.stand().next, start("birch"));
}

/// Somebody switches it off there for this phone, while the yes is still kept. The others would wait for two hours.
#[test]
fn a_computer_that_takes_no_start_any_more_holds_up_nobody() {
    let world = phone();
    for from_here in [FromHere::SwitchedOff, FromHere::TooOld] {
        let mut seen = world.seen();
        seen[0].updates_from_here = from_here;
        let run = world.run.as_ref().unwrap();
        let stand = where_it_stands(&seen, run, world.now_ms);
        assert_eq!(stand.next, start("oak"));
        assert_eq!(stand.lines[0].state, RunState::NotStarted);
        // Its start was lost, and it was read since: nothing has begun, and nothing will.
        let lost = run.starts("birch").start_ended("birch", StartEnd::Lost);
        let read = lost.read_anew("birch");
        assert_eq!(
            where_it_stands(&seen, &read, world.now_ms).next,
            start("oak")
        );
        // Before it was read, or without a connection, nobody knows that.
        assert_eq!(where_it_stands(&seen, &lost, world.now_ms).next, Next::Wait);
        seen[0].reach = Reach::Off { since_ms: None };
        let away = where_it_stands(&seen, &read, world.now_ms).next;
        assert!(matches!(away, Next::AskToGoOn { .. }), "{away:?}");
    }
}

/// A phone that the computer doesn't count as an approver would be asked for its fingerprint again and again.
#[test]
fn nobody_is_asked_again_for_a_computer_that_never_accepts_this_device() {
    for (code, is_asked) in [
        ("not_an_approver", false),
        ("bad_approval", false),
        ("approval_expired", true),
    ] {
        let mut world = phone();
        for one in &mut world.computers {
            one.yes = None;
        }
        let run = world.run.take().unwrap();
        world.run = Some(run.accept_refused("birch", code));
        world.look();
        let Next::AskAgain { ids, .. } = world.stand().next else {
            panic!("{code}");
        };
        assert_eq!(ids.contains(&"birch".to_owned()), is_asked, "{code}");
        // With nobody else to ask for, the run is over, and its line still says why.
        let all = ["birch", "oak", "willow"];
        let run = all.iter().fold(world.run.take().unwrap(), |run, id| {
            run.accept_refused(id, code)
        });
        world.run = Some(run);
        let stand = world.stand();
        assert_eq!(stand.next == Next::Over, !is_asked, "{code}");
        assert!(stand.lines.iter().all(|line| line.refusal.is_some()));
    }
}

#[test]
fn why_a_computer_refused_stays_with_its_line() {
    let of = |world: &World, id: &str| {
        let lines = world.stand().lines;
        let line = lines.into_iter().find(|line| line.id == id).unwrap();
        line.refusal
    };
    // It refused the yes.
    let mut world = phone();
    world.at("birch").yes = None;
    world.run = world
        .run
        .map(|run| run.accept_refused("birch", "plan_stale"));
    world.close_and_open();
    world.look();
    assert_eq!(state(&world, "birch"), RunState::NotStarted);
    assert_eq!(of(&world, "birch"), Some(Refusal::PlanChanged));
    assert_eq!(of(&world, "oak"), None);
    // Confirmed again, and the new yes didn't get through: that's not why.
    let run = world.run.as_ref().unwrap();
    let again = run.confirmed_again(world.now_ms + 1, &[("birch", &digest(1))]);
    let line = where_it_stands(&world.seen(), &again, world.now_ms).lines[0].clone();
    assert_eq!((line.state, line.refusal), (RunState::NotStarted, None));
    // The others go on, and it's asked about at the end.
    assert_eq!(world.stand().next, start("oak"));
    world.at("birch").is_connected = false;
    world.look();
    assert_eq!(of(&world, "birch"), Some(Refusal::PlanChanged));

    // It refused the start, and keeps the yes.
    let mut world = phone();
    end(&mut world, "birch", Fate::Refused("no_room"));
    assert_eq!(world.stand().next, Next::Wait);
    world.look();
    world.close_and_open();
    world.look();
    let refusal = of(&world, "birch").unwrap();
    assert_eq!(refusal, Refusal::Not(Why::NoRoom));
    let sentence = words::refused(Language::English, &refusal, "birch", "Birch");
    assert_eq!(
        text(&sentence),
        "Its disk has no room for the backup before the update."
    );
    assert_eq!(world.stand().next, start("oak"));
    // To confirm the same once more would end in the same place, so nobody is asked.
    for id in ["oak", "willow"] {
        end(&mut world, id, Fate::Refused("no_room"));
        world.look();
    }
    assert_eq!(world.stand().next, Next::Over);
    // With a new yes it can begin, and nothing is said about the old one.
    world.press(&["birch"]);
    assert_eq!(of(&world, "birch"), None);
    assert_eq!(world.stand().next, start("birch"));
    // The yes is gone, so a new one is worth asking for.
    world.at("oak").yes = None;
    world.at("birch").yes = None;
    world.look();
    assert!(matches!(world.stand().next, Next::AskAgain { ids, .. } if ids == ["birch", "oak"]));
}

#[test]
fn the_apps_own_update_never_begins_twice() {
    // Alfonso restarts in the middle of it.
    let own = || {
        let mut world = three();
        for id in ["oak", "willow"] {
            assert_eq!(world.go_on(), start(id));
            world.at(id).succeeds();
        }
        world.look();
        assert_eq!(world.stand().next, start("birch"));
        world
    };
    let mut world = own();
    world.send("birch", Fate::Arrives);
    world.close_and_open();
    assert_eq!(world.stand().next, Next::Wait);
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    assert!(matches!(state(&world, "birch"), RunState::Working(_)));
    for is_well in [true, false] {
        let mut world = world.clone();
        if is_well {
            world.at("birch").succeeds();
        } else {
            world.at("birch").fails("failed", Some("partly"));
        }
        world.close_and_open();
        assert_eq!(world.stand().next, Next::Wait);
        world.look();
        assert_eq!(world.stand().next, Next::Over, "{is_well}");
    }

    // The clock is set back right before it begins, by as little as two seconds. By its time it's older than what was confirmed.
    for back in [2 * SECOND, HOUR] {
        let mut world = own();
        world.clock_is_set_back(back);
        world.start("birch");
        world.at("birch").fails("failed", Some("partly"));
        world.close_and_open();
        world.look();
        assert_eq!(world.stand().next, Next::Over);
        assert!(matches!(
            state(&world, "birch"),
            RunState::NotFinished { .. }
        ));
    }

    // Alfonso was closed before the update had begun, so it has to begin still.
    let mut world = own();
    world.send("birch", Fate::IsLost);
    world.close_and_open();
    assert_eq!(world.go_on(), start("birch"));

    // The same rules hold for it: not beside another one, not without a question, not after the run.
    let mut world = three();
    world.go_on();
    world.at("oak").succeeds();
    world.go_on();
    world.at("willow").is_connected = false;
    world.look();
    assert_eq!(world.stand().next, Next::Wait);
    world.after(5 * MINUTE);
    assert_eq!(world.stand().next, ask("willow", "birch"));
    let mut without = world.clone();
    without.at("willow").is_unpaired = true;
    assert_eq!(without.stand().next, Next::Over);
    world.after(3 * HOUR);
    assert_eq!(world.stand().next, Next::Over);
}

#[test]
fn any_call_in_any_order_ends_in_a_stand() {
    let world = phone();
    let seen = world.seen();
    let run = Run::new(ME, 0, &[]);
    assert_eq!(where_it_stands(&seen, &run, 0).next, Next::Over);
    let run = world.run.clone().unwrap();
    let nobody = RunLine {
        id: "nobody".into(),
        ..broken(&["x"])
    };
    for same in [
        run.starts("nobody"),
        run.start_ended("nobody", StartEnd::Lost),
        run.read_anew("nobody"),
        run.goes_on(&nobody),
        run.accept_refused("nobody", "x"),
        run.read_anew("birch"),
    ] {
        assert_eq!(same, run);
    }
    // A start that ended without having been reported counts as well.
    let ended = run.start_ended("birch", StartEnd::Accepted);
    assert_eq!(
        where_it_stands(&seen, &ended, world.now_ms).next,
        Next::Wait
    );
    // The read came before the start had ended, so it can be from before the start.
    let early = run.starts("birch").read_anew("birch");
    assert_eq!(early, run.starts("birch"));
    for at_ms in [i64::MIN, -1, 0, i64::MAX] {
        let run = run.confirmed_again(at_ms, &[("birch", &digest(1)), ("birch", "")]);
        assert_eq!(run.computers().count(), 3);
        for now_ms in [i64::MIN, 0, i64::MAX] {
            assert_eq!(where_it_stands(&seen, &run, now_ms).lines.len(), 3);
            let twice = [seen[0], seen[0]];
            assert_eq!(where_it_stands(&twice, &run, now_ms).lines.len(), 1);
            assert!(where_it_stands(&[], &run, now_ms).lines.is_empty());
        }
    }
}

#[test]
fn an_earlier_yes_for_the_same_plan_isnt_the_last_one() {
    let mut world = phone();
    world.after(MINUTE);
    // The person confirms Birch once more, and the app is closed before that reaches it.
    let ticked = world.ticked(&["birch"]);
    world.confirm(&ticked);
    world.close_and_open();
    world.look();
    // With the earlier yes it would begin, and what became of that would count as an earlier try.
    assert_eq!(state(&world, "birch"), RunState::NotStarted);
    assert_eq!(world.stand().next, start("oak"));
    for id in ["oak", "willow"] {
        assert_eq!(world.go_on(), start(id));
        world.at(id).succeeds();
    }
    world.look();
    assert!(matches!(world.stand().next, Next::AskAgain { ids, .. } if ids == ["birch"]));
    world.press(&["birch"]);
    assert_eq!(world.go_on(), start("birch"));
}

/// One row for each device, sorted by the device.
#[test]
fn each_device_has_its_own_yes_there() {
    let world = phone();
    let says = world.computers[0].says(world.now_ms);
    let ours = says["update_from_here"]["approvals"][0].clone();
    let state = |rows: Value| {
        let mut says = says.clone();
        says["update_from_here"]["approvals"] = rows;
        state_of_birch(&world, &read(&says))
    };
    let other = with(ours.clone(), json!({"by": OTHER}));
    assert_eq!(ours["by"], ME);
    assert_eq!(state(json!([ours])), RunState::Starts);
    assert_eq!(state(json!([other, ours])), RunState::Starts);
    assert_eq!(state(json!([other])), RunState::NotStarted);
    // One that can't be read costs only itself.
    for broken in [
        json!(null),
        json!(3),
        json!({"by": ME}),
        with(ours.clone(), json!({"plan_digest": "x"})),
    ] {
        assert_eq!(state(json!([broken, ours, broken])), RunState::Starts);
        assert_eq!(state(json!([broken])), RunState::NotStarted, "{broken}");
    }
    for none in [json!([]), json!({}), json!(null), ours.clone()] {
        assert_eq!(state(none), RunState::NotStarted);
    }
    // It was good until a moment ago, by its own clock.
    let over = with(ours, json!({"good_until_ms": world.now_ms}));
    assert_eq!(state(json!([over])), RunState::NotStarted);
}

#[test]
fn a_new_confirmation_doesnt_forget_a_start_that_nobody_has_read() {
    let mut world = phone();
    let ticked = world.ticked(&["birch", "willow"]);
    world.send("birch", Fate::Arrives);
    world.at("birch").is_connected = false;
    let run = world.run.clone().unwrap();
    for ended in [
        run.clone(),
        run.start_ended("birch", StartEnd::Accepted),
        run.start_ended("birch", StartEnd::Refused("update_running")),
    ] {
        // The window still showed Birch as one that can be ticked.
        let mut world = world.clone();
        world.run = Some(ended);
        world.now_ms += SECOND;
        world.confirm(&ticked);
        world.look();
        assert_eq!(world.stand().next, Next::Wait);
        assert_eq!(state(&world, "birch"), RunState::Restarting);
    }
    // What became of it still counts as this update.
    world.now_ms += SECOND;
    world.confirm(&ticked);
    world.at("birch").succeeds_badly();
    world.at("birch").is_connected = true;
    world.look();
    assert_eq!(world.stand().next, ask("birch", "oak"));
}

#[test]
fn random_calls_at_random_times_end_nothing() {
    let mut dice = Dice(7);
    let mut world = phone();
    let ids = ["birch", "oak", "willow", "nobody", ""];
    let times = [i64::MIN, -HOUR, 0, HOUR, world.now_ms, i64::MAX];
    let codes = ["not_ready", "update_running", "no_room", "", "\u{0}"];
    for _ in 0..3_000 {
        let run = world.run.clone().unwrap();
        let id = dice.one(&ids);
        let code = dice.one(&codes);
        let end = dice.one(&[StartEnd::Accepted, StartEnd::Lost, StartEnd::Refused(code)]);
        let stand = where_it_stands(&world.seen(), &run, dice.one(&times));
        let run = match dice.next(8) {
            0 => run.confirmed_again(dice.one(&times), &[(id, &digest(1))]),
            1 | 2 => run.starts(id),
            3 => run.start_ended(id, end),
            4 => run.read_anew(id),
            5 => stand.lines.iter().fold(run, |run, line| run.goes_on(line)),
            6 => run.accept_refused(id, code),
            _ => Run::from_kept(&run.to_kept()).unwrap(),
        };
        world.run = Some(run);
        let computer = dice.next(3);
        let computer = &mut world.computers[computer];
        computer.is_connected = dice.next(4) > 0;
        if dice.next(6) == 0 && !computer.is_running() {
            computer.begin(dice.next(3) as u64, Some((ME, dice.one(&times))), 0);
        } else if computer.is_running() {
            computer.fails("failed", Some("partly"));
        }
        world.look();
    }
}
