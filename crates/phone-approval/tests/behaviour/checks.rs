//! The check of the person.

use phone_approval::{Action, CardText, Checked, Event, Line, NoCheck, Place, State, Who};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{
    MINUTE, OTHER, Phone, SECOND, START, answer_of, answered, bytes, card, check_of, choosing,
    dangerous, ended, with,
};

const OPEN: State = State::Open { without: None };

fn careful(card: Value) -> Value {
    with(card, |card| card["requirePresence"] = json!(true))
}

#[test]
fn a_check_and_then_the_answer() {
    let everywhere = with(careful(card()), |card| {
        card["appliesTo"] = json!("every_computer")
    });
    let mut phone = Phone::with(&everywhere);
    assert!(phone.offer("allow").needs_check);
    let actions = phone.taps("allow");
    let [Action::Check(check)] = &actions[..] else {
        panic!("only a check: {actions:?}");
    };
    assert_eq!(
        check.question,
        CardText {
            text: "Lark wants to use the garden calendar.".to_owned(),
            at: phone_approval::At::Card("prompt".into())
        }
    );
    assert_eq!(
        check.option,
        CardText {
            text: "Allow once".to_owned(),
            at: phone_approval::At::Card("options/allow/label".into())
        }
    );
    assert!(matches!(&check.who, Who::Fonso(fonso) if fonso.name.as_deref() == Some("Lark")));
    let place = Place::EveryComputer {
        asked_on: "studio".to_owned(),
    };
    assert_eq!(check.place, place);
    let state = State::Checking {
        option: "allow".to_owned(),
    };
    assert_eq!(phone.state(), state);
    // Meanwhile no option does anything.
    phone.waits(MINUTE);
    assert_eq!(phone.taps("allow"), []);
    assert_eq!(phone.taps("deny"), []);

    let actions = phone.is_checked(check.number, Checked::Verified);
    let (_, params) = answer_of(&actions).expect("it goes out");
    assert_eq!(params["userPresence"], "verified");
    // The check counts for ten seconds and not for as long as any other answer may wait.
    let [Action::Answer { until, .. }] = &actions[..] else {
        panic!("only the answer: {actions:?}");
    };
    assert_eq!(*until, phone.now.steady + 10 * SECOND);
    // The same end once more sends nothing.
    assert_eq!(phone.is_checked(check.number, Checked::Verified), []);
}

/// Some cards ask in the title and say more about it in the prompt. The system's window has room for one of them, and that's the question.
#[test]
fn a_check_names_the_question_of_the_card() {
    for (title, prompt, asked) in [
        (
            "Let Cedar use Editor?",
            "It can read this app and act in it.",
            "title",
        ),
        ("Let Cedar use Editor?", "Allow it once?", "prompt"),
        ("Editor", "Cedar wants to use Editor.", "prompt"),
    ] {
        let card = with(careful(card()), |card| {
            card["title"] = json!(title);
            card["prompt"] = json!(prompt);
        });
        let mut phone = Phone::with(&card);
        let actions = phone.taps("allow");
        let [Action::Check(check)] = &actions[..] else {
            panic!("only a check: {actions:?}");
        };
        assert_eq!(
            check.question.at,
            phone_approval::At::Card(asked.into()),
            "{title}"
        );
    }
}

/// The app doesn't draw it below the headline once more.
#[test]
fn a_target_that_the_headline_names_whole_is_marked() {
    for (title, prompt, label, is_drawn) in [
        ("Let Cedar use Editor?", "It can read it.", "Editor", false),
        ("Let Cedar browse example.com?", "", "example.com", false),
        ("Is it example.com. Or not?", "", "example.com", false),
        (
            "Let Cedar browse shop.example.com?",
            "",
            "example.com",
            true,
        ),
        ("Let Cedar browse example.com.au?", "", "example.com", true),
        ("Let Cedar browse example.com/all?", "", "example.com", true),
        ("Let Cedar use Editors?", "", "Editor", true),
        ("Let Cedar use it?", "", "Editor", true),
        // Here the prompt is the question, and the title only a name for the card.
        ("Editor?", "Let Cedar use it?", "Editor", true),
        ("Cedar wants to use Editor", "", "Editor", true),
    ] {
        let phone = Phone::with(&with(card(), |card| {
            card["title"] = json!(title);
            card["prompt"] = json!(prompt);
            card["target"] = json!({"kind": "app", "label": label});
        }));
        let page = phone.page();
        let what = page.what.as_ref().expect("it can be read");
        let target = what.target.as_ref().expect("it stays in the card");
        assert_eq!(!target.is_named, is_drawn, "{title} {label}");
    }
}

#[test]
fn a_check_that_comes_to_nothing() {
    for (end, line) in [
        (Checked::Cancelled, Line::NothingApproved),
        (
            Checked::NotPossible(NoCheck::NoScreenLock),
            Line::NoCheck(NoCheck::NoScreenLock),
        ),
        (
            Checked::NotPossible(NoCheck::KeyGone),
            Line::NoCheck(NoCheck::KeyGone),
        ),
    ] {
        let mut phone = Phone::with(&careful(card()));
        let check = check_of(&phone.taps("allow")).unwrap();
        assert_eq!(phone.is_checked(check, end), []);
        assert_eq!((phone.state(), phone.page().line), (OPEN, Some(line)));
        // A late yes for the old check is no yes for anything.
        assert_eq!(phone.is_checked(check, Checked::Verified), []);
        phone.waits(SECOND);
        let next = check_of(&phone.taps("allow")).expect("it's offered again");
        assert_ne!(next, check);
        assert_eq!(phone.is_checked(check, Checked::Verified), []);
    }
}

/// Whatever happens to the card during the check: the check is closed, and its yes counts for nothing.
#[test]
fn the_card_changes_during_the_check() {
    let changes = [
        with(careful(card()), |card| {
            card["prompt"] = json!("Another question")
        }),
        answered(&careful(card()), "deny", Some(OTHER)),
        ended(&careful(card()), "expired"),
        ended(&careful(card()), "withdrawn"),
        json!({"elicitationId": "el_1"}),
    ];
    for change in changes {
        let mut phone = Phone::with(&careful(card()));
        let check = check_of(&phone.taps("allow")).unwrap();
        let actions = phone.hears(&change);
        assert_eq!(actions, [Action::EndCheck(check)], "{change}");
        phone.waits(SECOND);
        assert_eq!(phone.is_checked(check, Checked::Verified), [], "{change}");
    }

    let mut phone = Phone::with(&careful(card()));
    let check = check_of(&phone.taps("allow")).unwrap();
    assert_eq!(phone.lists(&[])[0], Action::EndCheck(check));
    assert_eq!(phone.is_checked(check, Checked::Verified), []);

    for event in [
        Event::Close,
        Event::Open(phone_approval::Opening {
            computer: crate::support::STUDIO.to_owned(),
            id: "el_2".to_owned(),
            card: None,
            names: crate::support::names(),
            own_device: None,
        }),
    ] {
        let mut phone = Phone::with(&careful(card()));
        let check = check_of(&phone.taps("allow")).unwrap();
        assert_eq!(phone.does(event)[0], Action::EndCheck(check));
        assert_eq!(phone.is_checked(check, Checked::Verified), []);
    }
}

/// Too strict, and every approval would end in "Review it again".
#[test]
fn what_does_not_end_a_check() {
    let mut phone = Phone::with(&careful(card()));
    let check = check_of(&phone.taps("allow")).unwrap();
    let same = with(careful(card()), |card| {
        card["blockUntilMs"] = json!(START + MINUTE);
        card["servedAtMs"] = json!(START + SECOND);
        card["noAnswer"] = json!("It waits.");
        card["someday"] = json!(true);
    });
    assert_eq!(phone.hears(&same), []);
    assert_eq!(phone.lists(&[same]), []);
    assert!(answer_of(&phone.is_checked(check, Checked::Verified)).is_some());
}

/// The end of the card comes while Android asks, and nobody wakes the machine before the person has shown who they are.
#[test]
fn the_time_runs_out_during_the_check() {
    let mut phone = Phone::with(&careful(card()));
    let check = check_of(&phone.taps("allow")).unwrap();
    phone.passes(10 * MINUTE);
    let actions = phone.is_checked(check, Checked::Verified);
    assert_eq!(answer_of(&actions), None);
    assert_eq!(phone.state(), State::Over);
}

/// Android can stop the whole app right after its check. When the app goes on, somebody else may have the phone.
#[test]
fn a_check_counts_from_the_moment_at_which_android_has_said_it() {
    for (late, arrives) in [
        (9 * SECOND, true),
        (10 * SECOND, false),
        (25 * MINUTE, false),
    ] {
        let mut phone = Phone::with(&with(careful(card()), |card| {
            card["expiresAtMs"] = json!(START + 60 * MINUTE);
        }));
        let check = check_of(&phone.taps("allow")).unwrap();
        let at = phone.now.steady;
        phone.passes(late);
        let actions = phone.does(Event::Checked(check, Checked::Verified, at));
        assert_eq!(answer_of(&actions).is_some(), arrives);
        if let [Action::Answer { until, .. }] = &actions[..] {
            assert_eq!(*until, at + 10 * SECOND);
        } else {
            assert_eq!(phone.state(), State::Open { without: None });
            assert_eq!(phone.page().line, Some(Line::NothingApproved));
        }
    }
}

#[test]
fn an_option_with_a_check_of_its_own() {
    let mut phone = Phone::with(&with(dangerous(), |card| {
        card["options"][2]["require_presence"] = json!(true);
    }));
    assert!(!phone.offer("allow").needs_check);
    assert!(phone.offer("all").needs_check);
    // Two taps, a check, and only then the answer.
    assert_eq!(phone.taps("all"), []);
    phone.waits(SECOND);
    let check = check_of(&phone.taps("all")).expect("a check");
    let (_, params) = answer_of(&phone.is_checked(check, Checked::Verified)).unwrap();
    assert_eq!(
        (&params["choiceId"], &params["userPresence"]),
        (&json!("all"), &json!("verified"))
    );
}

/// The person says on the computer whether an ordinary yes needs the check, and the card has the outcome, also for a command.
#[test]
fn whether_a_yes_is_checked_is_a_setting_of_the_person() {
    for set in ["card-check-setting-v1", "card-check-setting-v1-0.98.0"] {
        check_setting(sample(&format!("{set}/phone.json")));
    }
}

fn check_setting(recorded: Value) {
    for (what, yes, no) in [
        ("website", "allow", "deny"),
        ("sandbox", "run_once", "decline"),
    ] {
        for setting in ["tap", "tap_and_check"] {
            let case = &recorded[what][setting];
            let card = &case["get"]["reply"]["result"];
            let mut phone = Phone::with(card);
            let mut actions = phone.taps(yes);
            let check = check_of(&actions);
            assert_eq!(check.is_some(), setting == "tap_and_check", "{what}");
            if let Some(check) = check {
                assert_eq!(answer_of(&actions), None);
                actions = phone.is_checked(check, Checked::Verified);
            }
            let (_, params) = answer_of(&actions).unwrap();
            let of_the_answer = &case["answer"]["params"];
            for name in ["choiceId", "elicitationId", "userPresence"] {
                assert_eq!(params[name], of_the_answer[name], "{what}, {setting}");
            }
            // A no needs none.
            let mut phone = Phone::with(card);
            assert!(answer_of(&phone.taps(no)).is_some());
        }
    }
}

/// The setting changes while the card is open. A yes from before is refused then, and the page asks for the check.
#[test]
fn the_setting_changes_while_the_card_is_open() {
    let recorded = sample("card-check-setting-v1/switch-while-open.json");
    let steps = recorded["steps"].as_array().unwrap();
    let mut cards = steps.iter().filter_map(|step| {
        let card = &step["watch_item"]["card"];
        (card["state"] == "pending").then_some(card)
    });
    let listed = steps
        .iter()
        .find(|step| step["reply"]["result"]["records"].is_array());
    let without = &listed.unwrap()["reply"]["result"]["records"][0];
    let mut answers = steps
        .iter()
        .filter(|step| step["method"] == "consent.answer");
    let refused = answers.next().unwrap();

    // The yes is on its way when the setting changes.
    let mut phone = Phone::with(without);
    let (number, params) = answer_of(&phone.taps("allow")).unwrap();
    assert_eq!(params["userPresence"], refused["params"]["userPresence"]);
    phone.is_answered(number, bytes(&refused["reply"]));
    let page = phone.page();
    assert_eq!(page.line, Some(Line::ConfirmationNowNeeded));
    assert!(phone.offer("allow").needs_check);

    // It changes before anybody taps, and once more.
    let mut phone = Phone::with(without);
    for card in cards.by_ref() {
        phone.hears(card);
        let is_asked = card["requirePresence"] == true;
        assert_eq!(phone.offer("allow").needs_check, is_asked);
    }
    phone.waits(SECOND);
    let check = check_of(&phone.taps("allow")).expect("it's switched on in the end");
    let (_, params) = answer_of(&phone.is_checked(check, Checked::Verified)).unwrap();
    let counted = answers.next().unwrap();
    assert_eq!(params["userPresence"], counted["params"]["userPresence"]);
}

/// The card asks for a check only now, after the person saw it without one.
#[test]
fn the_check_is_asked_for_later() {
    let mut phone = Phone::with(&choosing());
    phone.picks("calendars", "a", true);
    let page = phone.page();
    phone.hears(&careful(choosing()));
    let tap = phone_approval::Tap {
        version: page.version,
        choices: page.choices,
        option: "allow".to_owned(),
    };
    // The tap counts, and it can't go out without the check.
    let actions = phone.does(Event::Tap(tap));
    assert_eq!(answer_of(&actions), None);
    assert!(check_of(&actions).is_some());
    assert_eq!(phone.page().sections[0].chosen, ["a"]);
}
