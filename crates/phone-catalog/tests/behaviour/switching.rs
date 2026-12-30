//! The switch for automatic updates.

use crate::support::*;

/// So many computers that share the switch, and say this.
fn shared(computers: usize, on: bool, position: i64) -> Phone {
    Phone::read(&[], &vec![switched(on, position); computers])
}

fn shown(phone: &Phone) -> (Option<bool>, Option<SwitchStatus>, bool) {
    let switch = phone.switch();
    assert_eq!(switch.tap.is_some(), switch.goes_to.is_some());
    (switch.on, switch.status, switch.tap.is_some())
}

fn tap(phone: &mut Phone, on: bool) -> Option<(CallId, ComputerKey, SwitchChange)> {
    let seen = phone.switch().tap.expect("it can be tapped");
    phone.event(Event::TapSwitch { seen, on });
    phone.switches.pop()
}

fn answer(on: bool, position: i64) -> SwitchEnd {
    SwitchEnd::Answer(bytes(&setting(on, position, Some(FLEET))))
}

/// Each computer that is asked says this.
fn all_say(phone: &mut Phone, computers: usize, on: bool, position: i64) {
    for computer in 0..computers {
        phone.says(computer, &switched(on, position));
    }
}

#[test]
fn a_tap_names_what_was_seen_and_the_switch_follows_the_computer_alone() {
    let mut phone = shared(2, false, 7);
    assert_eq!(shown(&phone), (Some(false), None, true));
    let switch = phone.switch();
    assert_eq!(&*switch.goes_to.expect("a computer").name, "studio");
    let changed = switch.changed.expect("it was changed");
    assert_eq!(
        (changed.at, &*changed.on.paired.expect("it's paired").name),
        (100, "mbp")
    );

    let (call, computer, change) = tap(&mut phone, true).expect("a change");
    assert_eq!(computer, key(0));
    let expected = SwitchChange {
        on: true,
        position: 7,
        fleet: Some(FLEET.into()),
    };
    assert_eq!(change, expected);
    // Only the finger has put it there.
    assert_eq!(
        shown(&phone),
        (Some(false), Some(SwitchStatus::Checking), false)
    );

    // The word of the computer itself is enough to show it, and a reading ends the wait.
    phone.event(Event::SwitchEnded(call, answer(true, 8)));
    assert_eq!(
        shown(&phone),
        (Some(true), Some(SwitchStatus::Checking), false)
    );
    phone.says(1, &switched(false, 7));
    assert_eq!(
        shown(&phone),
        (Some(true), Some(SwitchStatus::Checking), false),
        "it lags behind"
    );
    phone.says(0, &switched(true, 8));
    assert_eq!(shown(&phone), (Some(true), None, true));
}

#[test]
fn a_tap_on_something_older_does_nothing() {
    let mut phone = shared(1, false, 7);
    let seen = phone.switch().tap.expect("it can be tapped");
    // Where it stands already.
    phone.event(Event::TapSwitch { seen, on: false });
    // Another device was faster.
    phone.changes(0, 1, &switched(true, 8));
    phone.event(Event::TapSwitch { seen, on: true });
    phone.event(Event::TapSwitch { seen, on: false });
    assert_eq!(phone.switches, []);
    let seen = phone.switch().tap.expect("it can be tapped");
    phone.event(Event::Closes);
    phone.event(Event::TapSwitch { seen, on: false });
    assert_eq!(phone.switches, []);
    // A second tap while the first is on its way.
    phone.event(Event::Opens);
    phone.says(0, &switched(true, 8));
    let seen = phone.switch().tap.expect("it can be tapped");
    phone.event(Event::TapSwitch { seen, on: false });
    phone.event(Event::TapSwitch { seen, on: false });
    assert_eq!(phone.switches.len(), 1);
}

#[test]
fn each_refusal_says_why_and_leaves_the_switch_where_it_is() {
    for (code, status) in [
        ("setting_changed", SwitchStatus::ChangedElsewhere),
        ("operator_declined", SwitchStatus::NotVerified),
        ("operator_presence_unavailable", SwitchStatus::NotVerified),
        ("hub_not_ready", SwitchStatus::NotReady),
        ("request_key_conflict", SwitchStatus::NotChanged),
        ("a_later_one", SwitchStatus::NotChanged),
    ] {
        let mut phone = shared(1, false, 7);
        let before = phone.switch().tap;
        let (call, ..) = tap(&mut phone, true).expect("a change");
        phone.event(Event::SwitchEnded(call, SwitchEnd::Refused(code.into())));
        assert_eq!(phone.switch().status, Some(status), "{code}");
        phone.says(0, &switched(false, 7));
        // What the computer has called old is never offered again, also when it still says so itself.
        let is_offered = code != "setting_changed";
        assert_eq!(
            shown(&phone),
            (Some(false), Some(status), is_offered),
            "{code}"
        );
        assert_ne!(
            phone.switch().tap,
            before,
            "only a new tap on what is there now counts"
        );
        phone.changes(0, 1, &switched(true, 8));
        assert!(phone.switch().tap.is_some());
        // It was for the reader of this page.
        phone.event(Event::Closes);
        phone.event(Event::Opens);
        phone.says(0, &switched(true, 8));
        assert_eq!(shown(&phone), (Some(true), None, true));
    }
    let mut phone = shared(1, false, 7);
    let (call, ..) = tap(&mut phone, true).expect("a change");
    phone.event(Event::SwitchEnded(call, SwitchEnd::NotSent));
    assert_eq!(phone.switch().status, Some(SwitchStatus::NotChanged));
}

/// It's never sent again. The computers are read, and only a reading that began after the loss can know.
#[test]
fn after_a_lost_answer_the_computers_say_what_has_become_of_it() {
    let lost = |computers: usize| {
        let mut phone = shared(computers, false, 7);
        phone.wait(3 * SECOND);
        phone.notices(0, 1);
        let (call, ..) = tap(&mut phone, true).expect("a change");
        let (older, _) = phone.reads[0].clone();
        phone.event(Event::SwitchEnded(call, SwitchEnd::NotKnown));
        phone.event(Event::Heard(
            older,
            Came::Answer(bytes(&switched(false, 7))),
        ));
        assert_eq!(
            shown(&phone),
            (Some(false), Some(SwitchStatus::Checking), false)
        );
        (phone, call)
    };
    // It has arrived.
    let (mut phone, _) = lost(1);
    phone.says(0, &switched(true, 8));
    assert_eq!(shown(&phone), (Some(true), None, true));
    // Somebody else has changed it.
    let (mut phone, _) = lost(1);
    phone.says(0, &switched(false, 9));
    assert_eq!(
        shown(&phone),
        (Some(false), Some(SwitchStatus::ChangedElsewhere), true)
    );
    // The same number at the computer that was asked: it can still be on its way, and nobody knows.
    let (mut phone, _) = lost(1);
    phone.says(0, &switched(false, 7));
    assert_eq!(
        shown(&phone),
        (Some(false), Some(SwitchStatus::NotConfirmed), true)
    );
    // It comes in the end.
    phone.changes(0, 2, &switched(true, 8));
    assert_eq!(shown(&phone), (Some(true), None, true));

    // Another computer's old number is no "no": it may only lag behind. Its new one is a "yes".
    let (mut phone, _) = lost(2);
    phone.says(1, &switched(false, 7));
    assert_eq!(
        shown(&phone),
        (Some(false), Some(SwitchStatus::Checking), false)
    );
    phone.changes(1, 2, &switched(true, 8));
    assert_eq!(shown(&phone), (Some(true), None, true));

    // Nobody answers. Nobody waits without end either.
    let (mut phone, call) = lost(1);
    phone.came(0, Came::NoAnswer);
    phone.wait(30 * SECOND);
    assert_eq!(
        shown(&phone),
        (None, Some(SwitchStatus::NotConfirmed), false)
    );
    // Somebody has found out after all.
    phone.event(Event::SwitchEnded(call, answer(true, 8)));
    assert_eq!(
        shown(&phone),
        (Some(true), Some(SwitchStatus::Checking), false)
    );
    assert_eq!(phone.switches, []);
}

/// Something that isn't a proof of exactly this change is as good as no answer.
#[test]
fn an_answer_that_does_not_show_the_change_proves_nothing() {
    for body in [
        setting(false, 8, Some(FLEET)),
        setting(true, 7, Some(FLEET)),
        setting(true, 8, None),
        setting(true, 8, Some(OTHER_FLEET)),
        json!({"on": true}),
        json!("done"),
    ] {
        let mut phone = shared(1, false, 7);
        let (call, ..) = tap(&mut phone, true).expect("a change");
        phone.event(Event::SwitchEnded(call, SwitchEnd::Answer(bytes(&body))));
        assert_eq!(
            phone.switch().status,
            Some(SwitchStatus::Checking),
            "{body}"
        );
        phone.says(0, &switched(false, 7));
        assert_eq!(
            shown(&phone),
            (Some(false), Some(SwitchStatus::NotConfirmed), true),
            "{body}"
        );
    }
}

/// A computer that was away says what was true then.
#[test]
fn the_latest_change_counts_whoever_says_it_and_an_old_word_never_comes_back() {
    let mut phone = Phone::read(&[], &[switched(false, 7), switched(true, 9)]);
    assert_eq!(shown(&phone), (Some(true), None, true));
    // It goes to the first that knows the latest.
    assert_eq!(&*phone.switch().goes_to.expect("a computer").name, "mbp");
    phone.no_session(1);
    // Nobody who answers knows how it stands now.
    assert_eq!(shown(&phone), (None, Some(SwitchStatus::Checking), false));
    phone.wait(30 * SECOND);
    assert_eq!(
        shown(&phone),
        (None, Some(SwitchStatus::Unavailable), false)
    );
    phone.event(Event::TryAgain);
    phone.says(0, &switched(true, 9));
    assert_eq!(shown(&phone), (Some(true), None, true));
}

#[test]
fn without_one_setting_for_all_there_is_no_position_and_no_tap() {
    let alone = |on, position| json!({"packages": [], "auto_updates": setting(on, position, None)});
    let other = json!({"packages": [], "auto_updates": setting(false, 7, Some(OTHER_FLEET))});
    let unavailable = (None, Some(SwitchStatus::Unavailable), false);
    for answers in [
        // Another group, one that stands for itself, and two that do. The same number says nothing.
        vec![switched(false, 7), other],
        vec![switched(false, 7), alone(false, 7)],
        vec![alone(false, 0), alone(false, 0)],
        // The same number of the same group, and two different things.
        vec![switched(false, 7), switched(true, 7)],
        // It isn't said.
        vec![json!({"packages": []})],
    ] {
        assert_eq!(
            shown(&Phone::read(&[], &answers)),
            unavailable,
            "{answers:?}"
        );
    }
    // One that doesn't say it doesn't hold up the others.
    let phone = Phone::read(&[], &[json!({"packages": []}), switched(false, 7)]);
    assert_eq!(shown(&phone), (Some(false), None, true));
    // A single one can stand for itself, and then its tap names no group.
    let mut phone = Phone::read(&[], &[alone(false, 0)]);
    assert_eq!(phone.switch().changed, None);
    let (_, _, change) = tap(&mut phone, true).expect("a change");
    assert_eq!((change.position, change.fleet), (0, None));
    assert_eq!(Phone::read(&[], &[]).list().switch, None);
}

/// "Off" would be a promise that nothing comes by itself.
#[test]
fn a_setting_that_cannot_be_read_is_never_off() {
    let whole = setting(true, 7, Some(FLEET));
    for wrong in [
        json!(null),
        json!(false),
        with(whole.clone(), json!({"on": 0})),
        with(whole.clone(), json!({"log_position": -1})),
        with(whole.clone(), json!({"log_position": 0})),
        without(whole.clone(), "changed_on"),
        with(whole.clone(), json!({"changed_on": "short"})),
        with(whole.clone(), json!({"fleet": null})),
        with(whole.clone(), json!({"fleet": "AF".repeat(16)})),
        with(setting(false, 0, None), json!({"changed_at_ms": 5})),
    ] {
        let phone = Phone::read(&[], &[json!({"packages": [], "auto_updates": wrong})]);
        assert_eq!(phone.switch().on, None, "{wrong}");
        assert_eq!(phone.switch().tap, None, "{wrong}");
    }
}

#[test]
fn a_tap_goes_only_to_a_computer_that_offers_it() {
    let mut phone = shared(2, false, 7);
    let none = Offers {
        review: true,
        switch: false,
    };
    phone.event(Event::Offers(key(0), none));
    assert_eq!(&*phone.switch().goes_to.expect("a computer").name, "mbp");
    phone.event(Event::Offers(key(1), none));
    assert_eq!(shown(&phone), (Some(false), None, false));
}

/// The change is under way for minutes, because the computer asks the person to verify that it's them.
#[test]
fn a_change_goes_on_while_the_person_looks_elsewhere() {
    let mut phone = shared(1, false, 7);
    let (call, ..) = tap(&mut phone, true).expect("a change");
    phone.event(Event::Closes);
    phone.wait(MINUTE);
    phone.event(Event::Opens);
    phone.lists(&[]);
    all_say(&mut phone, 1, false, 7);
    assert_eq!(
        shown(&phone),
        (Some(false), Some(SwitchStatus::Checking), false)
    );
    phone.event(Event::Closes);
    phone.event(Event::SwitchEnded(call, answer(true, 8)));
    phone.event(Event::Opens);
    // What was read before that is older than what the computer has answered.
    assert_eq!(phone.switch().on, Some(true));
    all_say(&mut phone, 1, true, 8);
    assert_eq!(shown(&phone), (Some(true), None, true));
}
