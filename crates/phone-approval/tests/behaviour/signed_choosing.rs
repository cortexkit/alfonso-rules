//! What a person can choose on a signed card, and what the page says of it.

use phone_approval::{
    Action, Allow, End, Event, Kind, Names, NoYes, SignedLine, State, StaysOff, Version, Who,
};
use phone_approval::{Line, NotHere};
use phone_signed::{Clock, Facts, NothingOn, OnlyNo, TimeState};
use serde_json::{Value, json};

use crate::signed_support::{
    HOME, access, connection, fleet_request, install, on, parts, permission, request,
    request_at_home, request_id, settings, sign_of, uses,
};
use crate::support::{MINUTE, Phone, SECOND, START, answer_of, with};

const OPEN: State = State::Open { without: None };

/// What the envelope of a signature allows, and for how long.
fn signs(bytes: &[u8]) -> (Vec<String>, String) {
    let envelope: Value = serde_json::from_slice(bytes).expect("it's an envelope");
    let ids = envelope["items"].as_array().expect("a list").iter();
    let ids = ids.map(|item| item["request_id"].as_str().expect("an id").to_owned());
    (
        ids.collect(),
        envelope["duration"].as_str().expect("a word").to_owned(),
    )
}

#[test]
fn no_word_that_nobody_has_signed_reaches_the_page() {
    for card in [
        uses(&[request(1), request(2)]),
        uses(&[fleet_request(1)]),
        settings(0),
        access(),
        install(&[permission(1, START)], &[connection(2, true)]),
    ] {
        let mut phone = Phone::signs(&card);
        let page = format!("{:?}", phone.page());
        assert!(!page.contains("UNSIGNED"), "{page}");
        let sign = phone.allows_for_sure();
        assert!(!format!("{:?}", sign.words).contains("UNSIGNED"));
    }
}

/// An automation may say something about itself. That stands apart, and its prompt and target don't come along.
#[test]
fn what_an_automation_says_about_itself_stands_apart() {
    let card = install(&[permission(1, START)], &[]);
    let phone = Phone::signs(&card);
    let page = phone.page();
    let own = page.signed.as_ref().unwrap().says_itself.as_ref().unwrap();
    assert_eq!(own.title.as_ref().unwrap().text, "Install daily-fetch");
    assert_eq!(own.explanation.as_ref().unwrap().text.text, "It fetches.");
    assert_eq!(own.source.as_ref().unwrap().text.text, "fetch()");
    assert_eq!(own.facts.len(), 1);
    assert_eq!(page.what.unwrap().kind, Kind::Install);
    // Another text of it is another card, although nothing that is signed has changed.
    let mut phone = Phone::signs(&card);
    phone.allows();
    phone.hears(&with(card.clone(), |card| {
        card["title"] = json!("Install something")
    }));
    assert_eq!(
        phone.page().line,
        Some(Line::Signed(SignedLine::ChangedMeanwhile))
    );
    // Title, prompt and facts are other words for what is signed. If they can't be read, they're only missing.
    for (member, value) in [
        ("title", json!(7)),
        ("prompt", json!([])),
        ("facts", json!("none")),
    ] {
        let phone = Phone::signs(&with(card.clone(), |card| card[member] = value));
        assert_eq!(phone.signed().no_yes, None, "{member}");
    }
    // What its author has written stands nowhere else. One that can't be read leaves only the no.
    for member in ["explanation", "changes", "source", "dryRunText"] {
        let phone = Phone::signs(&with(card.clone(), |card| card[member] = json!(7)));
        assert_eq!(phone.signed().no_yes, Some(NoYes::WordsNotReadable));
        assert_eq!(phone.offered(), ["decline"]);
    }
}

#[test]
fn an_automation_without_anything_to_sign_is_an_ordinary_card() {
    let card = with(crate::support::card(), |card| {
        card["kind"] = json!("flow_install");
        card["flowInstall"] = json!({"flow": "daily-fetch"});
    });
    let mut phone = Phone::with(&card);
    assert_eq!(phone.page().signed, None);
    assert_eq!(phone.page().what.unwrap().kind, Kind::Install);
    assert!(answer_of(&phone.taps("allow")).is_some());
}

/// Everything is on at first, with the narrowest length. A yes is for exactly what is on.
#[test]
fn a_yes_is_for_the_things_that_are_on_and_the_length_that_is_chosen() {
    let mut phone = Phone::signs(&uses(&[request(1), request(2), request(3)]));
    assert_eq!(on(&phone.signed().things), [true, true, true]);
    assert_eq!(phone.lengths(), ["once", "hour", "session", "permanent"]);
    assert_eq!(phone.yes().choice.id, "once");
    phone.switches(2, false);
    phone.chooses("session");
    phone.waits(SECOND);
    let yes = phone.yes();
    assert_eq!(yes.things, [request_id(1), request_id(3)]);
    let sign = phone.allows_for_sure();
    let expected = (vec![request_id(1), request_id(3)], "session".to_owned());
    assert_eq!(signs(&sign.bytes), expected);
    let state = State::Signing {
        length: "session".to_owned(),
    };
    assert_eq!(phone.state(), state);
}

#[test]
fn with_nothing_on_there_is_no_yes() {
    let mut phone = Phone::signs(&uses(&[request(1), request(2)]));
    phone.switches(1, false);
    phone.switches(2, false);
    let signed = phone.signed();
    assert_eq!(signed.yes, None);
    assert_eq!(signed.no_yes, Some(NoYes::NothingOn(NothingOn::NoneOn)));
    assert_eq!(phone.offered(), ["decline"], "the no doesn't depend on it");
    phone.switches(2, true);
    assert_eq!(phone.yes().things, [request_id(2)]);
}

/// A length that not all of them offer goes, and the narrowest is chosen in its place. It isn't chosen again by itself.
#[test]
fn a_switch_can_take_the_chosen_length_away() {
    let only = |number, lengths: Value| with(request(number), |says| says["durations"] = lengths);
    let mut phone = Phone::signs(&uses(&[
        only(1, json!(["once", "hour", "session", "permanent"])),
        only(2, json!(["once", "session"])),
        only(3, json!(["hour"])),
    ]));
    let signed = phone.signed();
    assert_eq!((signed.lengths.len(), signed.length), (0, None));
    assert_eq!(
        signed.no_yes,
        Some(NoYes::NothingOn(NothingOn::NoLengthInCommon))
    );
    phone.switches(3, false);
    phone.switches(2, false);
    phone.chooses("hour");
    phone.switches(2, true);
    assert_eq!(phone.lengths(), ["once", "session"]);
    assert_eq!(phone.signed().length.as_deref(), Some("once"));
    phone.switches(2, false);
    assert_eq!(phone.signed().length.as_deref(), Some("once"));
    // One that isn't offered can't be chosen.
    phone.chooses("version");
    assert_eq!(phone.signed().length.as_deref(), Some("once"));
}

#[test]
fn a_thing_that_cannot_be_read_stays_off_and_the_others_can_be_allowed() {
    let mut card = uses(&[request(1), request(2)]);
    card["secretUse"]["items"][0]["statement_b64url"] = json!("AAAA");
    let mut phone = Phone::signs(&card);
    let things = phone.signed().things;
    assert_eq!(on(&things), [false, true]);
    let why = OnlyNo::Unreadable("statement_b64url");
    assert_eq!(things[0].stays_off, Some(StaysOff::CannotBeAllowed(why)));
    assert_eq!(boxes(&things), [false, true]);
    phone.switches(1, true);
    assert_eq!(on(&phone.signed().things), [false, true]);
    assert_eq!(signs(&phone.allows_for_sure().bytes).0, [request_id(2)]);
}

#[test]
fn requests_that_contradict_each_other_leave_only_the_no() {
    for card in [
        uses(&[request(1), request_at_home(2)]),
        uses(&[
            request(1),
            with(request(2), |says| says["agent_id"] = json!("agent-B")),
        ]),
        uses(&[request(1), fleet_request(2)]),
        uses(&[request(1), request(1)]),
    ] {
        let mut phone = Phone::with(&card);
        let signed = phone.signed();
        assert_eq!((signed.no_yes, signed.yes), (Some(NoYes::OnlyNo), None));
        assert!(!signed.only_no.is_empty());
        assert!(!on(&signed.things).contains(&true));
        assert!(!boxes(&signed.things).contains(&true), "no yes can follow");
        assert_eq!(
            phone.approval.signs_for(),
            None,
            "nobody has to set anything up"
        );
        assert!(answer_of(&phone.taps("decline")).is_some());
    }
}

/// Which of them have a box beside them.
fn boxes(things: &[phone_approval::Switch]) -> Vec<bool> {
    things.iter().map(|thing| thing.can_change).collect()
}

/// With one request there's nothing to choose among, and nothing any more once the yes is on its way.
#[test]
fn a_box_stands_only_where_something_can_be_chosen() {
    assert_eq!(
        boxes(&Phone::signs(&uses(&[request(1)])).signed().things),
        [false]
    );
    let mut phone = Phone::signs(&uses(&[request(1), request(2)]));
    assert_eq!(boxes(&phone.signed().things), [true, true]);
    let sign = phone.allows_for_sure();
    assert_eq!(boxes(&phone.signed().things), [true, true]);
    phone.gives(&sign);
    assert_eq!(boxes(&phone.signed().things), [false, false]);
}

/// The tap says for what it was made. When a switch has moved under the finger, it signs nothing.
#[test]
fn a_tap_for_something_else_signs_nothing() {
    let mut phone = Phone::signs(&uses(&[request(1), request(2)]));
    let version = phone.page().version;
    let allow = |version, length: &str, things: &[u32]| {
        Event::Allow(Allow {
            version,
            length: length.to_owned(),
            things: things.iter().map(|number| request_id(*number)).collect(),
        })
    };
    for wrong in [
        allow(version, "hour", &[1, 2]),
        allow(version, "once", &[1]),
        allow(version, "once", &[]),
        allow(version, "once", &[1, 2, 3]),
        allow(version, "once", &[1, 1]),
        allow(version, "once", &[1, 2, 2]),
        allow(Version(version.0 + 1), "once", &[1, 2]),
    ] {
        assert_eq!(phone.does(wrong.clone()), [], "{wrong:?}");
        assert_eq!(phone.state(), OPEN);
    }
    // The order means nothing.
    assert!(sign_of(&phone.does(allow(version, "once", &[2, 1]))).is_some());
    // And while the phone signs, nothing can be tapped, switched or declined.
    let version = phone.page().version;
    phone.waits(SECOND);
    assert_eq!(phone.does(allow(version, "once", &[1, 2])), []);
    assert_eq!(phone.taps("decline"), []);
    phone.switches(1, false);
    assert_eq!(on(&phone.signed().things), [true, true]);
}

/// Another length makes another button. A finger that was on its way to the last one does nothing.
#[test]
fn a_button_with_other_words_does_not_react_at_once() {
    let mut phone = Phone::signs(&uses(&[request(1), request(2)]));
    phone.chooses("hour");
    assert_eq!(phone.allows(), []);
    phone.waits(600);
    assert_eq!(phone.allows(), []);
    phone.waits(100);
    // Without another length the button is the same one.
    phone.switches(1, false);
    assert!(sign_of(&phone.allows()).is_some());
}

/// What reaches further than what the person sees takes two taps, and the second only on the button that says so.
#[test]
fn what_reaches_far_takes_two_taps() {
    let workers = with(request(1), |says| {
        says["coverage"] = json!("agent_and_workers");
        says["durations"] = json!(["permanent"]);
    });
    let mut lasting = Phone::signs(&uses(&[request(1)]));
    lasting.chooses("permanent");
    lasting.waits(SECOND);
    for mut phone in [
        lasting,
        Phone::signs(&uses(&[workers])),
        Phone::signs(&access()),
    ] {
        assert!(phone.yes().choice.reaches_far);
        let first = phone.page();
        assert_eq!(phone.allows(), []);
        assert!(phone.yes().is_armed);
        // A double tap, and one on the button from before.
        assert_eq!(phone.allows(), []);
        phone.waits(SECOND);
        let yes = first.signed.unwrap().yes.unwrap();
        let old = Allow {
            version: first.version,
            length: yes.choice.id,
            things: yes.things,
        };
        assert_eq!(phone.does(Event::Allow(old)), []);
        assert!(phone.yes().is_armed);
        // After a while it's forgotten.
        phone.waits(10 * SECOND);
        assert!(!phone.yes().is_armed);
        phone.waits(SECOND);
        phone.allows();
        phone.waits(700);
        assert!(sign_of(&phone.allows()).is_some());
    }
    // Everything else takes one, an automation too.
    let mut phone = Phone::signs(&install(&[], &[connection(1, false)]));
    assert!(sign_of(&phone.allows()).is_some());
}

#[test]
fn another_choice_forgets_the_first_of_two_taps() {
    let mut phone = Phone::signs(&uses(&[request(1), request(2)]));
    phone.chooses("permanent");
    phone.waits(SECOND);
    phone.allows();
    phone.waits(SECOND);
    phone.switches(1, false);
    assert!(!phone.yes().is_armed);
    phone.waits(SECOND);
    assert_eq!(phone.allows(), [], "it's a first tap again");
}

#[test]
fn choices_stay_with_the_same_card_and_go_with_another() {
    let card = uses(&[request(1), request(2)]);
    let mut phone = Phone::signs(&card);
    phone.switches(1, false);
    phone.chooses("session");
    let page = phone.page();
    phone.hears(&with(card.clone(), |card| {
        card["expiresAtMs"] = json!(START + 20 * MINUTE);
        card["title"] = json!("Another title");
        card["options"][0]["label"] = json!("Another word");
    }));
    let after = phone.page();
    assert_eq!((after.version, &after.signed), (page.version, &page.signed));
    phone.hears(&uses(&[request(1), request(3)]));
    assert_eq!(phone.page().line, Some(Line::Changed));
    assert_eq!(on(&phone.signed().things), [true, true]);
    assert_eq!(phone.signed().length.as_deref(), Some("once"));
}

/// The end is that of the first thing to end which is on, by the clock of its vault.
#[test]
fn each_thing_has_an_end_of_its_own() {
    let ends = |number, minutes| {
        with(request(number), |says| {
            says["request_expires_at_ms"] = json!(START + minutes * MINUTE)
        })
    };
    let mut phone = Phone::signs(&uses(&[ends(1, 2), ends(2, 5)]));
    let begin = phone.now.steady - (phone.now.real - START);
    assert_eq!(phone.page().end, End::At(begin + 2 * MINUTE));
    phone.switches(1, false);
    assert_eq!(phone.page().end, End::At(begin + 5 * MINUTE));
    phone.switches(1, true);
    phone.waits(2 * MINUTE);
    let things = phone.signed().things;
    assert_eq!(on(&things), [false, true]);
    assert_eq!(things[0].stays_off, Some(StaysOff::Over));
    assert_eq!(boxes(&things), [false, true]);
    phone.switches(1, true);
    assert_eq!(on(&phone.signed().things), [false, true]);
    assert_eq!(phone.state(), OPEN);
    phone.waits(3 * MINUTE);
    // Nothing is left, and the card still waits. The no is still a true answer.
    assert_eq!(phone.signed().no_yes, Some(NoYes::RequestOver));
    assert_eq!(phone.offered(), ["decline"]);
    phone.waits(5 * MINUTE);
    assert_eq!(phone.state(), State::Over);
}

/// While the phone signs, the time of one thing is over. What would be signed isn't what is on the page any more.
#[test]
fn a_thing_that_ends_while_the_phone_signs() {
    let short = with(request(1), |says| {
        says["request_expires_at_ms"] = json!(START + MINUTE)
    });
    let mut phone = Phone::signs(&uses(&[short, request(2)]));
    let sign = phone.allows_for_sure();
    let actions = phone.waits(MINUTE);
    assert!(actions.contains(&Action::EndSign(sign.id)));
    let line = Line::Signed(SignedLine::ChangedMeanwhile);
    assert_eq!((phone.state(), phone.page().line), (OPEN, Some(line)));
    assert_eq!(phone.gives(&sign), []);
}

/// The computer is unpaired while Android asks for the finger. Nobody has to give it for a yes that can't go anywhere.
#[test]
fn a_computer_goes_while_the_phone_signs() {
    let mut phone = Phone::signs(&settings(1));
    let sign = phone.allows_for_sure();
    let actions = phone.does(Event::Names(Names::default()));
    assert_eq!(actions, [Action::EndSign(sign.id)]);
    assert_eq!(phone.gives(&sign), []);
    assert_eq!(phone.offered(), ["decline"]);
}

/// Without the clock of the vault's computer nothing is switched off, because the phone's own can be hours fast. The tap then
/// says why, and by whose clock.
#[test]
fn a_fast_phone_switches_nothing_off() {
    for (jump, state) in [
        (60 * MINUTE, TimeState::RequestOver),
        (-60 * MINUTE, TimeState::CheckClock),
    ] {
        // The card's own end is told by the time that comes with it, and that one is right.
        let card = with(uses(&[request(1)]), |card| {
            card["servedAtMs"] = json!(START)
        });
        let mut phone = Phone::new();
        phone.now.real += jump;
        phone.opens(Some(&card), "el_1");
        phone.reads(&card);
        let signer = Box::new(crate::signed_support::signer());
        phone.may_sign_at(phone_approval::SigningHere::Ready(signer), None);
        phone.waits(SECOND);
        assert_eq!(on(&phone.signed().things), [true]);
        assert_eq!(phone.allows(), []);
        let Some(Line::Signed(SignedLine::Time(timing))) = phone.page().line else {
            panic!("{:?}", phone.page().line)
        };
        assert_eq!((timing.state, timing.by), (state, Clock::Phone));
        assert_eq!(phone.offered(), ["decline"]);
    }
}

#[test]
fn who_asks_is_told_by_what_is_signed() {
    let nobody = |says: &mut Value| says["agent_id"] = Value::Null;
    // On a new computer the vault always knows the Fonso. If it doesn't, nobody can say who would be allowed.
    let fleet = Phone::with(&uses(&[with(fleet_request(1), nobody)]));
    assert_eq!(fleet.signed().only_no, [OnlyNo::NoFonso]);
    assert_eq!(fleet.offered(), ["decline"]);
    // On an older one a program asks, and that's an ordinary thing.
    let program = Phone::signs(&uses(&[with(request(1), nobody)]));
    assert_eq!(program.page().who, Some(Who::NotNamed));
    assert_eq!(program.yes().things, [request_id(1)]);
    let who = Phone::signs(&uses(&[request(1)])).page().who;
    let Some(Who::Fonso(fonso)) = who else {
        panic!("{who:?}")
    };
    assert_eq!(
        (fonso.id.as_str(), fonso.name.as_deref()),
        ("agent-lark", Some("Lark"))
    );
    let worker = with(request(1), |says| says["scope"]["kind"] = json!("worker"));
    let who = Phone::signs(&uses(&[worker])).page().who;
    assert!(
        matches!(who, Some(Who::Worker { title: None, .. })),
        "{who:?}"
    );
    // Settings, automations and plugins say it in their facts.
    for card in [settings(0), access(), install(&[permission(1, START)], &[])] {
        assert_eq!(Phone::with(&card).page().who, None);
    }
}

/// Which vault is asked is there before the prompt.
#[test]
fn the_page_says_which_vault() {
    let phone = Phone::signs(&install(
        &[permission(1, START), permission(2, START)],
        &[connection(3, true)],
    ));
    assert_eq!(
        phone.signed().vault.unwrap().name.as_deref(),
        Some("studio")
    );
    let home = Phone::signs(&uses(&[request_at_home(1)]))
        .signed()
        .vault
        .unwrap();
    assert_eq!(
        (home.id.as_deref(), home.name.as_deref()),
        (Some(HOME), Some("home"))
    );
    assert_eq!(
        Phone::signs(&uses(&[fleet_request(1)])).signed().vault,
        None
    );
}

/// A computer's name comes later. The facts of a permission have it, and the page moves only when they change.
#[test]
fn a_name_of_a_computer_that_comes_later() {
    let mut phone = Phone::signs(&install(&[permission(1, START)], &[]));
    let before = phone.page();
    let mut names = crate::signed_support::all_names();
    phone.does(Event::Names(names.clone()));
    assert_eq!(phone.page(), before);
    names.computers.own_names = vec![phone_signed::OwnName {
        machine_id: format!("{:0<32}", "1"),
        name: "Garden shed".to_owned(),
    }];
    phone.does(Event::Names(names));
    let page = phone.page();
    assert!(page.version > before.version);
    let Some(Facts::Install(install)) = page.signed.as_ref().unwrap().facts.as_deref() else {
        panic!("an install")
    };
    let computer = install.automation.computer.as_ref().unwrap();
    assert_eq!(computer.name.as_deref(), Some("Garden shed"));
    assert_eq!(phone.allows(), [], "it can't have been read yet");
    phone.waits(SECOND);
    assert!(sign_of(&phone.allows()).is_some());
}

/// The statement of a card names what it's about. A test that would sign something else than the page shows would pass all
/// others, so here the bytes themselves are looked at.
#[test]
fn the_bytes_are_about_what_is_on_the_page() {
    let mut phone = Phone::signs(&uses(&[request(1), request(2)]));
    let items = &uses(&[request(1), request(2)])["secretUse"]["items"];
    let envelope: Value = serde_json::from_slice(&phone.allows_for_sure().bytes).unwrap();
    let digests = [0, 1].map(|at: usize| {
        let statement = crate::signed_support::decode(&items[at]["statement_b64url"]);
        json!(crate::signed_support::digest(&statement))
    });
    let signed = [0, 1].map(|at: usize| envelope["items"][at]["statement_sha256"].clone());
    assert_eq!(signed, digests);
    assert_eq!(
        parts(&items[0]["statement_b64url"])["request_id"],
        request_id(1)
    );
    assert_eq!(phone.signed().no_yes, None::<NoYes>);
    phone.cannot(NotHere::Preparing);
}
