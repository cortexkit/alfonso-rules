//! From the tap to "Installed", with everything that can come between.

use phone_install::{
    Action, Aspect, Ended, Event, Failure, Here, Installed, InstalledPackage, Line, NotSent,
    PackageKind, Refusal, Reply, State, What,
};

use crate::support::*;

fn skill() -> Value {
    review("plain-skill.json", "phone-prepare-skill")
}

fn body(value: Value) -> Reply {
    answer(&value)
}

/// A phone whose request is out.
fn sending() -> (Phone, phone_install::ApplyId, Value) {
    let mut phone = Phone::with(&skill());
    phone.says_yes();
    let (id, params) = phone.apply();
    assert_eq!(phone.state(), State::Saving);
    (phone, id, params)
}

/// A phone that doesn't know what became of its request, and asks.
fn in_doubt() -> (Phone, phone_install::AskId, Value) {
    let (mut phone, id, params) = sending();
    phone.ends(id, Ended::NotKnown);
    let (ask, status) = phone.ask("catalog.review_status");
    assert_eq!(status, json!({"request_key": params["request_key"]}));
    assert_eq!(phone.state(), State::NoReply { is_asking: true });
    (phone, ask, params)
}

#[test]
fn the_sheet_is_there_at_once_and_opening_it_installs_nothing() {
    let mut phone = Phone::new();
    let asked = asked_for(&skill()).expect("tapped");
    phone.event(Event::Open(asked.clone()));
    let page = phone.page();
    assert_eq!(
        (page.asked, page.state, page.review),
        (asked, State::Checking, None)
    );
    assert!(phone.is_quiet());
    let (id, _) = phone.ask("catalog.review_prepare");
    phone.replies(id, body(skill()));
    assert_eq!(phone.page().no_yes, None);
    phone.wait(MINUTE);
    assert!(phone.records.is_empty());
}

#[test]
fn installed_is_said_when_the_computer_has_said_it() {
    let (mut phone, id, params) = sending();
    assert_eq!(params["review_digest"], skill()["review_digest"]);
    assert!(
        params.get("selections").is_none(),
        "there was nothing to choose"
    );
    assert_eq!(phone.records.len(), 1);
    phone.ends(id, applied());
    let State::Saved(saved) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!(saved.version, "1.0.0");
    let states = |phone: &Phone| match phone.state() {
        State::Saved(saved) => saved
            .computers
            .into_iter()
            .map(|(_, here)| here)
            .collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    assert_eq!(states(&phone), [Here::NotKnown, Here::NotKnown]);

    let list = |computer: &str, asked, version: &str, is_selected, state| {
        Event::Installed(Installed {
            computer: computer.to_owned(),
            asked,
            packages: vec![InstalledPackage {
                kind: PackageKind::Skill,
                name: "@example/hello-skill".to_owned(),
                version: version.to_owned(),
                is_selected,
                state,
            }],
        })
    };
    let now = phone.now.steady;
    // A list from before says nothing about it, and neither does another version.
    phone.event(list(STUDIO, now - 1, "1.0.0", true, Here::Ready));
    phone.event(list(ATTIC, now, "0.9.0", true, Here::Ready));
    assert_eq!(states(&phone), [Here::NotKnown, Here::NotKnown]);
    phone.event(list(STUDIO, now, "1.0.0", true, Here::Ready));
    phone.event(list(ATTIC, now, "1.0.0", false, Here::Ready));
    assert_eq!(states(&phone), [Here::Ready, Here::NotKnown]);
    let waits = Here::Waiting {
        modules: vec!["basal".to_owned()],
    };
    phone.event(list(ATTIC, now + 5, "1.0.0", true, waits.clone()));
    phone.event(list(ATTIC, now + 1, "1.0.0", true, Here::Ready));
    assert_eq!(states(&phone), [Here::Ready, waits]);
    phone.event(Event::Connected(ATTIC.to_owned(), false));
    assert_eq!(states(&phone)[1], Here::Offline);

    phone.event(Event::Close);
    assert!(phone.records.is_empty());
    assert_eq!(phone.install.under_way().count(), 0);
}

#[test]
fn a_finger_that_is_too_quick_or_late_installs_nothing() {
    // The review comes under the finger.
    let mut phone = Phone::with(&skill());
    let yes = phone.yes();
    phone.wait(699);
    phone.event(Event::Yes(yes.clone()));
    assert!(phone.is_quiet());
    phone.wait(1);

    // The button named something else.
    for wrong in 0..4 {
        let mut other = yes.clone();
        match wrong {
            0 => other.review = "another".to_owned(),
            1 => other.digest = "ab".repeat(32),
            2 => other.version.0 += 1,
            _ => other.choices.0 += 1,
        }
        phone.event(Event::Yes(other));
        assert!(phone.is_quiet());
    }
    phone.event(Event::Yes(yes.clone()));
    assert_eq!(phone.applies().len(), 1);
    // The second tap.
    phone.event(Event::Yes(yes.clone()));
    assert!(phone.is_quiet());

    // The same package on another sheet, while the first request is out.
    phone.event(Event::Close);
    phone.event(Event::Open(asked_for(&skill()).expect("tapped")));
    assert_eq!(phone.state(), State::Saving);
    assert!(phone.asks().is_empty());
    phone.event(Event::Yes(yes));
    assert!(phone.is_quiet());
}

/// A choice that has just been changed isn't what the button said.
#[test]
fn a_yes_names_what_was_chosen() {
    let review = review(
        "plugin-update-picks-preselected.json",
        "phone-plugin-update-picks-preselected-one_of_three-prepare",
    );
    let mut phone = Phone::with(&review);
    phone.reads();
    let yes = phone.yes();
    let ticked = phone.page().choosing[0].chosen[0].clone();
    phone.chooses("alfonsos", &ticked, false);
    phone.event(Event::Yes(yes));
    assert!(phone.is_quiet());
    phone.says_yes();
    assert_eq!(phone.apply().1["selections"], json!({"alfonsos": []}));
}

#[test]
fn nothing_leaves_before_it_is_written_down() {
    let mut phone = Phone::with(&skill());
    phone.stores = false;
    phone.says_yes();
    let [Action::Keep { key, record, .. }] = &phone.said[..] else {
        panic!("{:?}", phone.said);
    };
    let (key, record) = (key.clone(), record.clone());
    assert_eq!(phone.state(), State::Saving);
    assert!(!record.0.is_empty());
    phone.event(Event::NotKept(key));
    let page = phone.page();
    assert_eq!(
        (page.state, page.line),
        (State::Reviewing, Some(Line::NotSent(NotSent::NotStored)))
    );

    // The storage is slow, and the review runs out meanwhile.
    phone.says_yes();
    let key = phone.said.iter().find_map(|action| match action {
        Action::Keep { key, .. } => Some(key.clone()),
        _ => None,
    });
    phone.wait(10 * MINUTE);
    phone.event(Event::Kept(key.expect("it's to be kept")));
    assert!(phone.applies().is_empty());
    assert_eq!(phone.page().line, Some(Line::NotSent(NotSent::Expired)));
}

/// A program that was still on its way shows that the review doesn't hold, just when the yes is written down.
#[test]
fn a_bad_file_stops_a_yes_that_has_not_left() {
    let tidy = "@example/flow-remind-at";
    let mut phone = Phone::with(&review("refusals.json", "prepare-flow"));
    phone.stores = false;
    phone.reads();
    let version = phone.page().version;
    phone.event(Event::OpenSource {
        version,
        package: tidy.to_owned(),
    });
    let (ask, _) = phone.ask("catalog.review_source");
    let yes = phone.yes();
    let key = yes.key.clone();
    phone.event(Event::Yes(yes));
    phone.replies(ask, refused("source_mismatch", &Value::Null));
    phone.event(Event::Kept(key));
    assert!(phone.applies().is_empty());
    assert!(phone.records.is_empty());
    assert!(
        matches!(phone.state(), State::Failed(Failure::FileMismatch { .. })),
        "{:?}",
        phone.state()
    );
}

#[test]
fn a_request_that_never_left_can_be_given_again() {
    let (mut phone, id, params) = sending();
    phone.ends(id, Ended::NotSent);
    let page = phone.page();
    assert_eq!(
        (page.state, page.line),
        (State::Reviewing, Some(Line::NotSent(NotSent::NoWay)))
    );
    assert!(phone.records.is_empty());
    phone.says_yes();
    let (_, again) = phone.apply();
    assert_ne!(
        again["request_key"], params["request_key"],
        "it's another yes"
    );
    assert_eq!(again["review_digest"], params["review_digest"]);

    // When it's the phone's storage, the computer isn't blamed.
    let (mut phone, id, _) = sending();
    phone.ends(id, Ended::NotStored);
    assert_eq!(phone.page().line, Some(Line::NotSent(NotSent::NotStored)));
    assert!(phone.records.is_empty());

    // Somebody who has closed the sheet hears of it at the next opening.
    let (mut phone, id, _) = sending();
    phone.event(Event::Close);
    phone.ends(id, Ended::NotSent);
    phone.event(Event::Open(asked_for(&skill()).expect("tapped")));
    assert_eq!(phone.state(), State::NotSent(NotSent::NoWay));
    phone.event(Event::CheckAgain);
    phone.ask("catalog.review_prepare");
    assert!(phone.records.is_empty());
}

#[test]
fn after_a_lost_answer_the_same_computer_is_asked_by_itself() {
    let (mut phone, ask, _) = in_doubt();
    phone.replies(ask, body(json!({"state": "applied", "generation": 7})));
    assert!(matches!(phone.state(), State::Saved(_)));

    let (mut phone, ask, _) = in_doubt();
    phone.replies(
        ask,
        body(json!({"state": "refused", "code": "operator_declined"})),
    );
    assert_eq!(phone.state(), State::Refused(Refusal::Declined));

    // The computer still asks the person, says something new, or doesn't answer: it's asked again, and nothing else happens.
    for reply in [
        body(json!({"state": "pending"})),
        body(json!({"state": "something_new"})),
        body(json!({"state": "applied", "generation": 7, "something_new": 1})),
        refused("busy", &Value::Null),
        Reply::NoAnswer,
    ] {
        let (mut phone, ask, _) = in_doubt();
        phone.replies(ask, reply.clone());
        if matches!(phone.state(), State::Saved(_)) {
            // The word for it is clear, whatever stands beside it.
            continue;
        }
        assert_eq!(
            phone.state(),
            State::NoReply { is_asking: false },
            "{reply:?}"
        );
        phone.wait(5 * SECOND);
        let (again, _) = phone.ask("catalog.review_status");
        assert!(phone.is_quiet());
        phone.replies(again, body(json!({"state": "applied", "generation": 7})));
        assert!(matches!(phone.state(), State::Saved(_)));
    }

    // Without a way it waits, and asks as soon as there is one.
    let (mut phone, id, _) = sending();
    phone.event(Event::Connected(STUDIO.to_owned(), false));
    phone.ends(id, Ended::NotKnown);
    assert!(phone.asks().is_empty());
    phone.event(Event::CheckAgain);
    assert!(phone.asks().is_empty());
    phone.wait(60 * MINUTE);
    phone.event(Event::Connected(ATTIC.to_owned(), true));
    assert!(
        phone.asks().is_empty(),
        "the other computer knows nothing of it"
    );
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    phone.ask("catalog.review_status");
}

#[test]
fn only_a_request_that_never_arrived_goes_again_and_only_with_a_new_yes() {
    let chosen = review(
        "plugin-update-picks-preselected.json",
        "phone-plugin-update-picks-preselected-one_of_three-prepare",
    );
    let mut phone = Phone::with(&chosen);
    let ticked = phone.page().choosing[0].chosen[0].clone();
    phone.chooses("alfonsos", &ticked, false);
    phone.says_yes();
    let (id, params) = phone.apply();
    phone.ends(id, Ended::NotKnown);
    let (ask, _) = phone.ask("catalog.review_status");
    phone.replies(ask, body(json!({"state": "unknown"})));
    assert_eq!(phone.state(), State::NeverArrived);
    phone.wait(5 * MINUTE);
    assert!(
        phone.said.is_empty(),
        "nothing goes by itself: {:?}",
        phone.said
    );

    // The review comes back, with what was chosen, and that can't be another thing now.
    phone.event(Event::CheckAgain);
    let (ask, get) = phone.ask("catalog.review_get");
    let accepts = [
        "picks.packages",
        "picks.grant",
        "flow.growth_text",
        "flow.template_text",
        "flow.template_words",
        "package.changelog",
    ];
    assert_eq!(
        get,
        json!({"review_id": chosen["review_id"], "accepts": accepts})
    );
    phone.replies(ask, body(chosen.clone()));
    let page = phone.page();
    assert_eq!(
        (page.state, page.choices_are_fixed, page.changed),
        (State::Reviewing, true, None)
    );
    assert_eq!(page.choosing[0].chosen, [""; 0]);
    phone.chooses("alfonsos", &ticked, true);
    assert_eq!(phone.page().choosing[0].chosen, [""; 0]);
    phone.says_yes();
    let (id, again) = phone.apply();
    assert_eq!(again, params, "the very same request");
    phone.ends(id, applied());
    assert!(matches!(phone.state(), State::Saved(_)));
}

#[test]
fn a_review_that_is_another_one_meanwhile_does_not_take_the_old_yes() {
    let never_arrived = || {
        let (mut phone, ask, params) = in_doubt();
        phone.replies(ask, body(json!({"state": "unknown"})));
        phone.event(Event::CheckAgain);
        let (ask, _) = phone.ask("catalog.review_get");
        (phone, ask, params)
    };
    // The same number and digest, and yet something else in it.
    let mut other = skill();
    other["packages"][0]["summary"] = json!("Something else");
    for reply in [
        body(other),
        refused("review_expired", &Value::Null),
        refused("review_unknown", &Value::Null),
        refused("review_replaced", &json!({"review_id": "a new one"})),
    ] {
        let (mut phone, ask, params) = never_arrived();
        phone.replies(ask, reply);
        let (ask, prepare) = phone.ask("catalog.review_prepare");
        assert_eq!(prepare["replaces"], params["review_id"]);
        let mut new = skill();
        new["review_id"] = json!("the new one");
        phone.replies(ask, body(new));
        assert!(
            phone.records.is_empty(),
            "the old request can't be taken any more"
        );
        assert!(!phone.page().choices_are_fixed);
        phone.says_yes();
        let (_, again) = phone.apply();
        assert_eq!(again["review_id"], "the new one");
        assert_ne!(again["request_key"], params["request_key"]);
    }

    // It arrived after all, just now.
    let (mut phone, ask, _) = never_arrived();
    phone.replies(ask, refused("review_expired", &Value::Null));
    let (ask, _) = phone.ask("catalog.review_prepare");
    phone.replies(ask, refused("review_applying", &Value::Null));
    assert_eq!(phone.state(), State::NoReply { is_asking: true });
    let (ask, _) = phone.ask("catalog.review_status");
    phone.replies(ask, body(json!({"state": "applied", "generation": 7})));
    assert!(matches!(phone.state(), State::Saved(_)));
}

#[test]
fn the_new_review_says_what_is_different_and_the_old_yes_is_gone() {
    let refusal = exchange("refusals.json", "apply-changed");
    let mut phone = Phone::with(&review("refusals.json", "prepare-flow"));
    phone.says_yes();
    let yes = phone.yes();
    let (id, _) = phone.apply();
    phone.ends(id, no("review_changed", &refusal.reply["detail"]));
    let page = phone.page();
    assert_eq!(
        (page.state, page.line),
        (State::Reviewing, Some(Line::ReviewChanged))
    );
    let changed = page.changed.expect("it says what");
    assert_eq!(changed.packages[0].package, "@example/flow-remind-at");
    assert!(
        changed.packages[0].aspects.contains(&Aspect::Warnings),
        "{changed:?}"
    );
    assert!(phone.records.is_empty());
    phone.reads();
    phone.event(Event::Yes(yes));
    assert!(phone.is_quiet(), "the old yes is gone");
    phone.says_yes();
    assert_eq!(
        phone.apply().1["review_id"],
        refusal.reply["detail"]["review_id"]
    );

    // A newer one has taken its place: it's read, and nobody has said yes to it.
    let (mut phone, id, _) = sending();
    phone.ends(
        id,
        no("review_replaced", &json!({"review_id": "a newer one"})),
    );
    let (ask, get) = phone.ask("catalog.review_get");
    assert_eq!(get["review_id"], "a newer one");
    let mut newer = skill();
    newer["review_id"] = json!("a newer one");
    phone.replies(ask, body(newer));
    assert_eq!(phone.page().no_yes, None);
    assert!(phone.is_quiet());

    // An approval says only what has changed, and not to what.
    let refusal = exchange("approve-here.json", "phone-apply-after-release-change");
    let mut phone = Phone::with(&review(
        "approve-here.json",
        "phone-prepare-before-release-change",
    ));
    phone.says_yes();
    let (id, _) = phone.apply();
    phone.ends(id, no(refusal.code(), &refusal.reply["detail"]));
    assert_eq!(phone.state(), State::Refused(Refusal::Changed));
    phone.event(Event::CheckAgain);
    phone.ask("catalog.review_prepare");
}

/// The computer can write a request down and then fail. So a code that isn't known is a doubt, and never "nothing was installed".
#[test]
fn an_unknown_refusal_of_a_request_is_a_doubt() {
    for code in [
        "consent_lost",
        "internal_error",
        "review_applying",
        "a_new_code",
    ] {
        let (mut phone, id, _) = sending();
        phone.ends(id, no(code, &Value::Null));
        assert_eq!(phone.state(), State::NoReply { is_asking: true }, "{code}");
        let (ask, _) = phone.ask("catalog.review_status");
        phone.replies(ask, body(json!({"state": "applied", "generation": 7})));
        assert!(matches!(phone.state(), State::Saved(_)));
    }
    // And an answer that isn't clearly "applied" isn't one.
    for answer in [
        json!({"state": "saved"}),
        json!({}),
        json!({"state": ["applied"]}),
    ] {
        let (mut phone, id, _) = sending();
        phone.ends(
            id,
            Ended::Answered(json!({"result": answer}).to_string().into_bytes()),
        );
        assert_eq!(phone.state(), State::NoReply { is_asking: true });
    }
}

#[test]
fn an_open_request_outlives_the_sheet_and_the_app() {
    let (mut phone, _, params) = sending();
    phone.event(Event::Close);
    let under_way: Vec<_> = phone.install.under_way().collect();
    assert_eq!(under_way[0].state, State::Saving);
    assert!(under_way[0].is_about(&PackageKind::Skill, "@example/hello-skill", None));

    let mut phone = phone.restarts();
    // The way was there at once.
    let under_way: Vec<_> = phone.install.under_way().collect();
    assert_eq!(under_way[0].state, State::NoReply { is_asking: true });
    let ask = phone.said.iter().find_map(|action| match action {
        Action::Ask { id, call, .. } => Some((*id, call.params.clone())),
        _ => None,
    });
    // The last event was the other computer's.
    assert_eq!(ask, None);
    phone.event(Event::Connected(STUDIO.to_owned(), false));
    phone.wait(MINUTE);
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    let (ask, status) = phone.ask("catalog.review_status");
    assert_eq!(status["request_key"], params["request_key"]);
    assert!(phone.is_quiet(), "a start of the app installs nothing");
    phone.replies(
        ask,
        body(json!({"state": "refused", "code": "review_changed"})),
    );
    // The person hasn't seen that yet, so it stays, also over the next start.
    let phone = phone.restarts();
    assert_eq!(phone.records.len(), 1);
    let mut phone = phone;
    phone.event(Event::Open(asked_for(&skill()).expect("tapped")));
    assert_eq!(phone.state(), State::NoReply { is_asking: true });
    phone.event(Event::Close);
    assert_eq!(phone.records.len(), 1, "nobody knows its end yet");
}

#[test]
fn the_same_request_goes_again_after_a_new_start_only_with_the_review_on_the_page() {
    let (phone, _, params) = in_doubt();
    let mut phone = phone.restarts();
    phone.event(Event::Open(asked_for(&skill()).expect("tapped")));
    phone.event(Event::Connected(STUDIO.to_owned(), false));
    phone.wait(MINUTE);
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    let (ask, _) = phone.ask("catalog.review_status");
    phone.replies(ask, body(json!({"state": "unknown"})));
    let page = phone.page();
    assert_eq!((page.state, page.review), (State::NeverArrived, None));
    phone.event(Event::CheckAgain);
    let (ask, _) = phone.ask("catalog.review_get");
    phone.replies(ask, body(skill()));
    assert!(phone.page().review.is_some());
    phone.says_yes();
    assert_eq!(phone.apply().1, params);
}

/// The request comes to its computer only after the phone was told that it never did, while its review is on the page once more. When that
/// one has run out, no yes can bring the answer any more, so the computer is asked.
#[test]
fn a_late_request_is_heard_of_after_its_review_has_run_out() {
    let (mut phone, ask, _) = in_doubt();
    phone.replies(ask, body(json!({"state": "unknown"})));
    phone.event(Event::CheckAgain);
    let (ask, _) = phone.ask("catalog.review_get");
    phone.replies(ask, body(skill()));
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    assert_eq!(phone.asks(), [], "a yes would bring the same answer");
    phone.wait(11 * MINUTE);
    assert_eq!(phone.page().no_yes, Some(phone_install::NoYes::Expired));
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    let (ask, _) = phone.ask("catalog.review_status");
    phone.replies(ask, body(json!({"state": "applied", "generation": 3})));
    assert_eq!(phone.install.under_way().count(), 0);
    assert!(phone.records.is_empty());
}

#[test]
fn an_old_record_and_a_broken_one_are_let_go() {
    let (phone, _, _) = in_doubt();
    let (key, record) = phone.records[0].clone();
    let mut now = phone.now;
    now.lasting += 29 * 24 * 60 * MINUTE;
    let records = vec![
        (key.clone(), record),
        ("broken".to_owned(), "{}".to_owned()),
    ];
    let (install, said) = phone_install::Install::start(records, now);
    assert_eq!(
        said,
        [Action::Forget(key), Action::Forget("broken".to_owned())]
    );
    assert_eq!(install.under_way().count(), 0);
}

#[test]
fn a_computer_that_is_not_paired_any_more_takes_its_requests_along() {
    let (mut phone, id, _) = sending();
    phone.event(Event::Computers(names()[1..].to_vec()));
    assert_eq!(phone.install.page(), None);
    assert!(phone.records.is_empty());
    phone.ends(id, applied());
    assert_eq!(phone.install.under_way().count(), 0);
}

/// What a computer had before it was unpaired says nothing about what it has when it's paired again, even if that reading ends late.
#[test]
fn a_computer_that_is_paired_again_has_said_nothing_yet() {
    let (mut phone, id, _) = sending();
    phone.ends(id, applied());
    let list = |phone: &Phone| {
        Event::Installed(Installed {
            computer: ATTIC.to_owned(),
            asked: phone.now.steady,
            packages: vec![InstalledPackage {
                kind: PackageKind::Skill,
                name: "@example/hello-skill".to_owned(),
                version: "1.0.0".to_owned(),
                is_selected: true,
                state: Here::Ready,
            }],
        })
    };
    let attic = |phone: &Phone| match phone.state() {
        State::Saved(saved) => (saved.computers.into_iter())
            .find(|(computer, _)| computer.id == ATTIC)
            .map(|(_, here)| here),
        other => panic!("{other:?}"),
    };
    let known = list(&phone);
    phone.event(known);
    assert_eq!(attic(&phone), Some(Here::Ready));
    // A short interruption keeps what is known.
    phone.event(Event::Connected(ATTIC.to_owned(), false));
    phone.event(Event::Connected(ATTIC.to_owned(), true));
    assert_eq!(attic(&phone), Some(Here::Ready));

    for ends_late in [false, true] {
        let without = names().into_iter().filter(|one| one.id != ATTIC);
        phone.event(Event::Computers(without.collect()));
        assert_eq!(attic(&phone), None);
        if ends_late {
            let late = list(&phone);
            phone.event(late);
        }
        phone.event(Event::Computers(names()));
        assert_eq!(attic(&phone), Some(Here::NotKnown), "late: {ends_late}");
    }
    let new = list(&phone);
    phone.event(new);
    assert_eq!(attic(&phone), Some(Here::Ready));
}

/// Each answer belongs to the visit and to the review that it was asked for.
#[test]
fn an_answer_for_an_earlier_visit_changes_nothing() {
    let mut phone = Phone::new();
    let asked = asked_for(&skill()).expect("tapped");
    phone.event(Event::Open(asked.clone()));
    let (old, _) = phone.ask("catalog.review_prepare");
    phone.event(Event::Close);
    phone.event(Event::Open(asked));
    let (new, _) = phone.ask("catalog.review_prepare");
    phone.replies(old, body(skill()));
    assert_eq!(phone.state(), State::Checking);
    phone.replies(new, body(skill()));
    assert_eq!(phone.state(), State::Reviewing);
    phone.replies(new, refused("review_expired", &Value::Null));
    assert_eq!(phone.state(), State::Reviewing);
}

#[test]
fn a_review_that_did_not_come_is_asked_for_when_the_computer_is_there_again() {
    let mut phone = Phone::new();
    phone.event(Event::Open(asked_for(&skill()).expect("tapped")));
    let (id, _) = phone.ask("catalog.review_prepare");
    phone.replies(id, Reply::NoAnswer);
    assert_eq!(phone.state(), State::Failed(Failure::NoAnswer));
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    phone.ask("catalog.review_prepare");

    // Nobody ever answers.
    phone.wait(2 * MINUTE);
    assert_eq!(phone.state(), State::Failed(Failure::NoAnswer));
    assert_eq!(phone.install.wake_at(), None);
}

/// Two computers can each need an approval of the same package.
#[test]
fn an_approval_for_one_computer_does_not_stand_in_the_way_of_another() {
    let approval = review("approve-here.json", "phone-prepare-on-target");
    let mut phone = Phone::with(&approval);
    phone.says_yes();
    phone.apply();
    phone.event(Event::Close);
    let mut asked = asked_for(&approval).expect("tapped");
    assert_eq!(asked.what, What::ApproveHere);
    asked.computer = ATTIC.to_owned();
    phone.opens_as(asked, &approval);
    phone.says_yes();
    assert_eq!(phone.applies().len(), 1);
    assert_eq!(phone.install.under_way().count(), 2);
}

/// What has been written into a log can be read by somebody.
#[test]
fn no_choice_and_no_text_gets_into_a_log() {
    let (phone, _, params) = sending();
    let said = format!("{:?}", phone.said);
    let key = params["request_key"].as_str().expect("a key");
    assert!(
        said.contains("catalog.review_apply_checked") && !said.contains("review_digest"),
        "{said}"
    );
    assert!(!format!("{:?}", body(skill())).contains("hello"), "{key}");
}

/// The page offers the yes, so it has to count. A request that never arrived isn't in its way, however many tries the new review takes.
#[test]
fn a_new_review_after_a_failed_one_can_be_installed() {
    for first in [
        Reply::NoAnswer,
        refused("consumer_unavailable", &Value::Null),
    ] {
        let (mut phone, ask, params) = in_doubt();
        phone.replies(ask, body(json!({"state": "unknown"})));
        phone.event(Event::CheckAgain);
        let (ask, _) = phone.ask("catalog.review_get");
        phone.replies(ask, refused("review_expired", &Value::Null));
        let (ask, _) = phone.ask("catalog.review_prepare");
        phone.replies(ask, first);
        assert!(matches!(phone.state(), State::Failed(_)));
        phone.event(Event::CheckAgain);
        let (ask, prepare) = phone.ask("catalog.review_prepare");
        assert_eq!(prepare["replaces"], params["review_id"]);
        let mut new = skill();
        new["review_id"] = json!("the new one");
        phone.replies(ask, body(new));
        assert_eq!(phone.page().no_yes, None);
        phone.says_yes();
        assert_eq!(phone.apply().1["review_id"], "the new one");
        assert_eq!(phone.records.len(), 1, "the old request is given up");
    }
}

/// "Never heard of it" was true when the computer said it. The request was still on its way.
#[test]
fn a_request_that_arrives_late_is_not_said_to_have_never_arrived() {
    let (mut phone, ask, _) = in_doubt();
    phone.replies(ask, body(json!({"state": "unknown"})));
    assert_eq!(phone.state(), State::NeverArrived);
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    let (ask, _) = phone.ask("catalog.review_status");
    phone.replies(ask, body(json!({"state": "applied", "generation": 7})));
    assert!(matches!(phone.state(), State::Saved(_)));

    // While its review is on the page again, the new yes gets the same answer, and nothing is moved under the finger.
    let (mut phone, ask, params) = in_doubt();
    phone.replies(ask, body(json!({"state": "unknown"})));
    phone.event(Event::CheckAgain);
    let (ask, _) = phone.ask("catalog.review_get");
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    assert!(phone.asks().is_empty());
    phone.replies(ask, body(skill()));
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    assert!(phone.asks().is_empty());
    phone.says_yes();
    let (id, again) = phone.apply();
    assert_eq!(again, params);
    phone.ends(id, applied());
    assert!(matches!(phone.state(), State::Saved(_)));
}

/// The answer of a computer from before there was a list of what an app understands.
fn not_understood() -> Reply {
    refused("invalid_params", &json!({"field": "accepts"}))
}

/// The same question without the list.
fn plain(mut params: Value) -> Value {
    let its = params.as_object_mut().expect("an object").remove("accepts");
    assert_eq!(
        its,
        Some(json!([
            "picks.packages",
            "picks.grant",
            "flow.growth_text",
            "flow.template_text",
            "flow.template_words",
            "package.changelog"
        ]))
    );
    params
}

#[test]
fn an_older_computer_is_asked_once_more_and_then_remembered() {
    let split = review(
        "plugin-picks-packages.json",
        "phone-three-new-split-prepare",
    );
    let asked = asked_for(&split).expect("tapped");
    let mut phone = Phone::new();
    phone.event(Event::Open(asked.clone()));
    let before = phone.page();
    let (id, first) = phone.ask("catalog.review_prepare");
    phone.replies(id, not_understood());
    let (id, second) = phone.ask("catalog.review_prepare");
    assert_eq!(second, plain(first));
    assert_eq!(phone.page(), before, "nobody sees anything of it");
    phone.replies(id, body(split.clone()));
    let page = phone.page();
    assert_eq!((page.state, page.no_yes), (State::Reviewing, None));
    assert_eq!(page.choosing.len(), 3, "one question for each plugin");

    // From now on it's asked in its own form, on this sheet and on the next.
    phone.event(Event::CheckAgain);
    let (id, params) = phone.ask("catalog.review_prepare");
    assert_eq!(params.get("accepts"), None);
    phone.replies(
        id,
        refused("review_replaced", &json!({"review_id": "a newer one"})),
    );
    let (_, params) = phone.ask("catalog.review_get");
    assert_eq!(params, json!({"review_id": "a newer one"}));
    phone.event(Event::Open(asked.clone()));
    assert_eq!(phone.ask("catalog.review_prepare").1.get("accepts"), None);

    // What one computer doesn't understand says nothing about the others.
    let mut there = asked;
    there.computer = ATTIC.to_owned();
    phone.event(Event::Open(there));
    plain(phone.ask("catalog.review_prepare").1);
}

/// The review of a request that never arrived comes back from an older computer, too.
#[test]
fn an_older_computer_gives_a_review_back_with_what_was_chosen() {
    let (mut phone, ask, params) = in_doubt();
    phone.replies(ask, body(json!({"state": "unknown"})));
    phone.event(Event::CheckAgain);
    let (ask, first) = phone.ask("catalog.review_get");
    phone.replies(ask, not_understood());
    let (ask, second) = phone.ask("catalog.review_get");
    assert_eq!(second, plain(first));
    phone.replies(ask, body(skill()));
    assert!(phone.page().choices_are_fixed);
    phone.says_yes();
    assert_eq!(phone.apply().1, params);
}

#[test]
fn a_computer_that_refuses_both_forms_has_refused() {
    let mut phone = Phone::new();
    phone.event(Event::Open(asked_for(&skill()).expect("tapped")));
    let (id, _) = phone.ask("catalog.review_prepare");
    phone.replies(id, not_understood());
    let (id, _) = phone.ask("catalog.review_prepare");
    phone.replies(id, not_understood());
    assert!(phone.asks().is_empty());
    assert_eq!(
        phone.state(),
        State::Failed(Failure::Refused(Refusal::NotAllowed))
    );
}

/// An update ends the session. So with each new one, the phone tries again what the computer didn't understand before.
#[test]
fn an_updated_computer_is_asked_in_the_new_form_again() {
    let shared = review("plugin-picks-packages.json", "phone-three-new-prepare");
    let asked = asked_for(&shared).expect("tapped");
    let mut phone = Phone::new();
    phone.event(Event::Open(asked.clone()));
    let (id, _) = phone.ask("catalog.review_prepare");
    phone.replies(id, not_understood());
    phone.event(Event::Connected(STUDIO.to_owned(), false));
    phone.event(Event::Connected(ATTIC.to_owned(), true));
    phone.event(Event::Open(asked.clone()));
    assert_eq!(phone.ask("catalog.review_prepare").1.get("accepts"), None);
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    phone.event(Event::Open(asked.clone()));
    let (id, params) = phone.ask("catalog.review_prepare");
    plain(params);
    phone.replies(id, body(shared.clone()));
    assert_eq!(phone.page().choosing.len(), 1, "one question for all three");

    // The refusal of the old version comes when the new one is there already. It says nothing about that one.
    phone.event(Event::Open(asked));
    let (id, params) = phone.ask("catalog.review_prepare");
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    phone.replies(id, not_understood());
    let (id, again) = phone.ask("catalog.review_prepare");
    assert_eq!(again, params);
    phone.replies(id, not_understood());
    assert_eq!(phone.ask("catalog.review_prepare").1, plain(params));
}

/// A screen can't ask the machine, so the page itself says when its button is ready.
#[test]
fn the_page_says_from_when_on_a_yes_counts() {
    let review = review("plain-skill.json", "phone-prepare-skill");
    let mut phone = Phone::with(&review);
    let page = phone.page();
    assert!(page.can_say_yes);
    assert_eq!(page.ready_at, phone.now.steady + 700);
    let yes = phone.yes();
    phone.wait(page.ready_at - phone.now.steady - 1);
    phone.event(Event::Yes(yes.clone()));
    assert!(phone.is_quiet() && phone.page().can_say_yes);
    phone.wait(1);
    phone.event(Event::Yes(yes));
    assert!(!phone.is_quiet() && !phone.page().can_say_yes);
    let under_way: Vec<_> = phone.install.under_way().collect();
    assert!(under_way[0].is_installing);
    let (id, _) = phone.apply();
    phone.ends(id, no("operator_declined", &Value::Null));
    assert!(!phone.page().can_say_yes);
    assert!(!phone.install.under_way().any(|its| its.is_installing));
}
