//! "Always allow these programs for this project": when it's offered, what it takes, and what goes out.

use phone_approval::{
    Action, By, CheckAbout, Checked, Ending, Event, Line, OnlyDecline, Page, Programs, ProgramsAre,
    State,
};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{OWN, Phone, SECOND, answer_of, answered, check_of, with, yes};

const ALWAYS: &str = "always_programs";
const RUN: &str = "run_once";

#[test]
fn the_current_computer_can_withdraw_proof_during_a_check() {
    use phone_approval::AppProof;
    let mut phone = open(&careful());
    let check = check_of(&phone.taps(RUN)).expect("not known still offers the yes");
    let proof = |computer: &str, proof| Event::AppProof {
        computer: computer.into(),
        proof,
    };
    assert!(
        phone
            .does(proof("elsewhere", AppProof::NotProven))
            .is_empty()
    );
    assert_eq!(
        phone.does(proof(crate::support::STUDIO, AppProof::NotProven)),
        [Action::EndCheck(check)]
    );
    assert_eq!(phone.page().only_decline, Some(OnlyDecline::AppNotProven));
    assert_eq!(phone.offered(), ["decline"]);
    assert!(answer_of(&phone.is_checked(check, Checked::Verified)).is_none());
    phone.does(proof(crate::support::STUDIO, AppProof::Proven));
    assert_eq!(phone.offered(), [RUN, ALWAYS, "decline"]);

    let mut ordinary = Phone::with(&crate::support::card());
    ordinary.does(proof(crate::support::STUDIO, AppProof::NotProven));
    assert!(ordinary.offered().contains(&"allow".to_owned()));
}

/// The app hears it with the first list, long before the person opens a card.
#[test]
fn what_a_computer_thinks_of_the_app_counts_for_every_card_opened_later() {
    use phone_approval::AppProof;
    let card = careful();
    let mut phone = Phone::new();
    phone.now.real = card["createdAtMs"].as_i64().unwrap();
    phone.does(Event::AppProof {
        computer: crate::support::STUDIO.into(),
        proof: AppProof::NotProven,
    });
    for _ in 0..2 {
        phone.opens(Some(&card), "el_1");
        phone.reads(&card);
        phone.waits(SECOND);
        assert_eq!(phone.page().only_decline, Some(OnlyDecline::AppNotProven));
        assert_eq!(phone.offered(), ["decline"]);
        phone.does(Event::Close);
    }
}

/// A computer with an older version doesn't say whether the person chose the check, so the device asks. The answer says nothing of it: that
/// computer hasn't asked for a check.
#[test]
fn a_command_whose_card_says_nothing_about_a_check_gets_one() {
    let said = |check: Value| with(card(), |card| card["requirePresence"] = check);
    let nothing = with(card(), |card| {
        card.as_object_mut().unwrap().remove("requirePresence");
    });
    for (card, asks, says_so) in [
        (nothing, true, false),
        (said(json!(true)), true, true),
        (said(json!(false)), false, false),
    ] {
        let mut phone = open(&card);
        assert_eq!(phone.offer(RUN).needs_check, asks);
        assert!(!phone.offer("decline").needs_check);
        let mut actions = phone.taps(RUN);
        if asks {
            let check = check_of(&actions).expect("the device asks");
            assert!(answer_of(&actions).is_none());
            actions = phone.is_checked(check, Checked::Verified);
        }
        let (_, params) = answer_of(&actions).expect("it goes out");
        assert_eq!(params["userPresence"] == "verified", says_so);
    }
}

#[test]
fn paths_mark_lookalikes_without_removing_run_once() {
    use phone_approval::Part;
    let filed = with(card(), |card| {
        card["sandboxEscape"]["cwd"] = json!("/tmp/аbc");
        card["sandboxEscape"]["always_programs"]["programs"][0] = json!("/usr/bin/maké");
    });
    let phone = open(&filed);
    let page = phone.page();
    assert!(page.has_lookalikes);
    assert_eq!(
        page.what
            .as_ref()
            .unwrap()
            .command
            .as_ref()
            .unwrap()
            .marked
            .folder
            .parts,
        [
            Part::Words("/tmp/".into()),
            Part::Lookalike("а".into()),
            Part::Words("bc".into())
        ]
    );
    assert!(
        page.programs.unwrap().marked_programs[0]
            .parts
            .contains(&Part::Lookalike("é".into()))
    );
    assert_eq!(phone.offered(), [RUN, ALWAYS, "decline"]);
}

/// The recorded card, with two programs and two other worktrees.
fn card() -> Value {
    sample("sandbox-escape-v1/always.json")["get-with-feature"]["reply"]["result"].clone()
}

fn changed(change: impl FnOnce(&mut Value)) -> Value {
    with(card(), |card| {
        change(&mut card["sandboxEscape"]["always_programs"])
    })
}

fn without_worktrees() -> Value {
    changed(|always| {
        always.as_object_mut().unwrap().remove("worktrees");
    })
}

fn open(card: &Value) -> Phone {
    let mut phone = Phone::new();
    // The end of the recorded card is still ahead.
    phone.now.real = card["createdAtMs"].as_i64().unwrap();
    phone.opens(Some(card), "el_1");
    phone.reads(card);
    phone.waits(SECOND);
    phone
}

fn programs(phone: &Phone) -> Programs {
    phone.page().programs.expect("they are shown")
}

fn ticks(phone: &mut Phone, on: bool) {
    let version = phone.page().version;
    assert_eq!(phone.does(Event::Worktrees { version, on }), []);
}

/// Both taps, and what follows from the second one.
fn taps_twice(phone: &mut Phone) -> Vec<Action> {
    assert_eq!(phone.taps(ALWAYS), [], "a first tap does nothing");
    assert!(phone.offer(ALWAYS).is_armed);
    phone.waits(SECOND);
    phone.taps(ALWAYS)
}

fn allows(phone: &mut Phone) -> Value {
    answer_of(&taps_twice(phone)).expect("the yes goes out").1
}

/// The person has set on the computer that an ordinary yes needs the check, too.
fn careful() -> Value {
    with(card(), |card| card["requirePresence"] = json!(true))
}

fn without_features(params: &Value) -> Value {
    with(params.clone(), |params| {
        params.as_object_mut().unwrap().remove("clientFeatures");
    })
}

#[test]
fn the_yes_goes_out_as_recorded_with_the_box_and_without() {
    let recorded = sample("sandbox-escape-v1/always.json");
    let mut phone = open(&card());
    assert_eq!(phone.offered(), [RUN, ALWAYS, "decline"]);
    let shown = programs(&phone);
    assert_eq!(shown.are, ProgramsAre::Offered);
    let filed = &card()["sandboxEscape"]["always_programs"];
    assert_eq!(json!(shown.project.text), filed["project_root"]);
    let texts = |all: &[phone_approval::CardText]| -> Value {
        all.iter().map(|text| json!(text.text)).collect()
    };
    assert_eq!(texts(&shown.programs), filed["programs"]);
    let worktrees = shown.worktrees.expect("it has some");
    assert_eq!(texts(&worktrees.folders), filed["worktrees"]);
    assert!(!worktrees.is_ticked, "nothing is ticked in advance");

    ticks(&mut phone, true);
    let sent = allows(&mut phone);
    let expected = &recorded["always-with-checkbox"]["params"];
    assert_eq!(without_features(&sent), without_features(expected));

    // Not ticked is said, too. The service refuses an answer without it.
    let mut phone = open(&card());
    assert_eq!(allows(&mut phone)["includeWorktrees"], false);

    // And without worktrees it refuses one with it.
    let mut phone = open(&without_worktrees());
    assert_eq!(programs(&phone).worktrees, None);
    ticks(&mut phone, true);
    let sent = allows(&mut phone);
    let expected = with(
        recorded["always-without-checkbox"]["params"].clone(),
        |params| params["elicitationId"] = json!("el_1"),
    );
    assert_eq!(without_features(&sent), without_features(&expected));

    // The other answers have nothing to do with the box.
    let mut phone = open(&card());
    ticks(&mut phone, true);
    let (_, sent) = answer_of(&phone.taps(RUN)).unwrap();
    assert_eq!(sent.get("includeWorktrees"), None);
}

/// Android's prompt says what the yes is about, which is more for all later runs than for one.
#[test]
fn the_check_says_what_is_allowed() {
    for with_worktrees in [true, false] {
        let mut phone = open(&careful());
        ticks(&mut phone, with_worktrees);
        let actions = taps_twice(&mut phone);
        let [Action::Check(check)] = &actions[..] else {
            panic!("{actions:?}")
        };
        assert_eq!(check.about, CheckAbout::Programs { with_worktrees });
        let sent = answer_of(&phone.is_checked(check.number, Checked::Verified));
        let (_, sent) = sent.expect("the yes goes out");
        assert_eq!(sent["includeWorktrees"], with_worktrees);
        assert_eq!(sent["userPresence"], "verified");
    }
    let actions = open(&careful()).taps(RUN);
    let [Action::Check(check)] = &actions[..] else {
        panic!("{actions:?}")
    };
    assert_eq!(check.about, CheckAbout::TheCard);
}

#[test]
fn programs_of_a_windows_computer() {
    for pretag in [false, true] {
        let path = crate::recording("windows-paths-v1/sandbox-escape.json", pretag);
        let recorded = &sample(&path)["phone"];
        let get = &recorded["get"]["reply"]["result"];
        let mut phone = open(get);
        assert_eq!(programs(&phone).are, ProgramsAre::Offered, "{path}");
        ticks(&mut phone, true);
        let sent = allows(&mut phone);
        let expected = &recorded["answer"]["params"];
        assert_eq!(
            without_features(&sent),
            without_features(expected),
            "{path}"
        );
    }
}

/// The button that says "Tap again" is a new one, and the box says what the second tap would allow.
#[test]
fn the_box_takes_the_first_tap_back() {
    let mut phone = open(&card());
    phone.taps(ALWAYS);
    // Too soon for a new button.
    assert_eq!(phone.taps(ALWAYS), []);
    phone.waits(SECOND);
    ticks(&mut phone, true);
    assert!(!phone.offer(ALWAYS).is_armed);
    phone.waits(SECOND);
    let old = phone.page();
    ticks(&mut phone, false);
    // A tap from the page on which it was still ticked.
    let tap = phone_approval::Tap {
        version: old.version,
        choices: old.choices,
        option: ALWAYS.to_owned(),
    };
    assert_eq!(phone.does(Event::Tap(tap)), []);
    assert!(!phone.offer(ALWAYS).is_armed);
    assert_eq!(phone.taps(ALWAYS), [], "that's a first tap again");
    assert!(phone.offer(ALWAYS).is_armed);
}

#[test]
fn paths_that_are_not_clear_leave_only_the_single_run() {
    let set = |name: &'static str, value: Value| changed(move |always| always[name] = value);
    for (card, are) in [
        (
            set("programs", json!(["/bin/a\u{202e}b"])),
            ProgramsAre::NotVisible,
        ),
        (
            set("project_root", json!("/a\n/b")),
            ProgramsAre::NotVisible,
        ),
        (
            set("worktrees", json!(["/a\u{a0}b"])),
            ProgramsAre::NotVisible,
        ),
        (set("programs", json!([])), ProgramsAre::NotPlain),
        (
            set("programs", json!(["/bin/a", "/bin/a"])),
            ProgramsAre::NotPlain,
        ),
        (set("programs", json!(["/bin/../a"])), ProgramsAre::NotPlain),
        (set("programs", json!(["bin/a"])), ProgramsAre::NotPlain),
        (set("worktrees", json!([])), ProgramsAre::NotPlain),
        (set("worktrees", json!(["/a", "/a"])), ProgramsAre::NotPlain),
        (
            set("worktrees", json!(["/example/orchard"])),
            ProgramsAre::NotPlain,
        ),
        (set("project_root", json!("/")), ProgramsAre::NotPlain),
        (
            set("project_root", json!(r"c:\garden")),
            ProgramsAre::NotPlain,
        ),
    ] {
        let mut phone = open(&card);
        assert_eq!(programs(&phone).are, are, "{card}");
        assert_eq!(phone.offered(), [RUN, "decline"]);
        assert_eq!(phone.page().only_decline, None);
        // The box belongs to a yes that isn't there.
        ticks(&mut phone, true);
        let worktrees = programs(&phone).worktrees;
        assert!(worktrees.is_none_or(|its| !its.is_ticked));
    }
}

/// What can't be read belongs only to the wider yes. The page has no paths to show then, and the app's record gets the name.
#[test]
fn programs_that_cannot_be_read_do_not_hide_the_command() {
    for always in [
        json!(null),
        json!([]),
        json!({"programs": ["/bin/a"]}),
        json!({"project_root": "/a", "programs": [1]}),
        json!({"project_root": "/a", "programs": ["/bin/a"], "worktrees": null}),
    ] {
        let card = with(card(), |card| {
            card["sandboxEscape"]["always_programs"] = always;
        });
        let phone = open(&card);
        assert_eq!(phone.offered(), [RUN, "decline"]);
        let page = phone.page();
        assert_eq!((page.programs, page.only_decline), (None, None));
        let unknown = phone.approval.unknown();
        assert_eq!(unknown, ["sandboxEscape.always_programs"]);
    }
    // A card that can't be allowed at all doesn't show them as if they could be.
    let card = with(card(), |card| {
        card["sandboxEscape"]["cwd"] = json!("/a\u{200b}")
    });
    let page: Page = open(&card).page();
    assert_eq!(page.only_decline, Some(OnlyDecline::HiddenCharacters));
    assert_eq!(page.programs, None);
}

/// Other programs, another project or other folders are another request.
#[test]
fn other_programs_end_the_check_and_take_the_tick_back() {
    for other in [
        changed(|always| always["programs"] = json!(["/bin/other"])),
        changed(|always| always["project_root"] = json!("/other")),
        changed(|always| always["worktrees"] = json!(["/other"])),
        without_worktrees(),
    ] {
        let other = with(other, |card| card["requirePresence"] = json!(true));
        let mut phone = open(&careful());
        ticks(&mut phone, true);
        let check = check_of(&taps_twice(&mut phone)).expect("a check");
        let actions = phone.hears(&other);
        assert_eq!(actions, [Action::EndCheck(check)]);
        assert_eq!(phone.is_checked(check, Checked::Verified), []);
        assert_eq!(phone.page().line, Some(Line::Changed));
        let worktrees = programs(&phone).worktrees;
        assert!(worktrees.is_none_or(|its| !its.is_ticked));
        assert!(!phone.offer(ALWAYS).is_armed);
    }
}

#[test]
fn a_settled_card_says_which_yes_it_was() {
    let settled = |phone: &Phone| {
        let State::Settled(settled) = phone.state() else {
            panic!("{:?}", phone.state())
        };
        (settled, phone.page().programs)
    };
    let end = |option: &str, ticked: Option<bool>| {
        with(answered(&card(), option, Some(OWN)), |card| {
            if let Some(ticked) = ticked {
                card["includeWorktrees"] = json!(ticked);
            }
        })
    };
    let answers = |ticked: bool, reply: &Value| {
        let mut phone = open(&card());
        ticks(&mut phone, ticked);
        let (number, _) = answer_of(&taps_twice(&mut phone)).unwrap();
        phone.is_answered(number, yes(reply));
        phone
    };
    for ticked in [true, false] {
        let (how, programs) = settled(&answers(ticked, &end(ALWAYS, Some(ticked))));
        assert!(matches!(how.how, Ending::Allowed(_)));
        assert_eq!(how.by, By::ThisPhone);
        let programs = programs.expect("they are shown");
        assert_eq!(programs.are, ProgramsAre::Allowed);
        assert_eq!(programs.worktrees.unwrap().is_ticked, ticked);
    }
    // The computer has recorded the same yes with other folders. Somebody has given it, but not here.
    let (how, _) = settled(&answers(false, &end(ALWAYS, Some(true))));
    assert_ne!(how.by, By::ThisPhone);
    // After any other answer the programs were never allowed.
    for option in [RUN, "decline"] {
        let mut phone = open(&card());
        phone.hears(&end(option, None));
        assert_eq!(settled(&phone).1, None, "{option}");
    }
}
