//! A change of settings that gives way to a newer one while its page is open.

use phone_approval::{
    Action, Allow, Answered, By, End, Ending, Event, Line, NEW_BUTTONS_WAIT, Settled, Silence,
    State,
};
use phone_approval_fakes::sample;
use phone_signed::Facts;
use serde_json::{Value, json};

use crate::signed_support::{parts, settings, sign_of, unverified};
use crate::support::{
    MINUTE, OTHER, OWN, Phone, SECOND, answer_of, answered, bytes, card, ended, id, no, read_of,
    with, yes,
};

const OPEN: State = State::Open { without: None };
const DAY: i64 = 24 * 60 * MINUTE;

/// What the watch of an open page has brought, in its order: the first card, its withdrawal, the second card, its withdrawal,
/// the third card.
fn watched() -> [Value; 5] {
    let sample = sample("config-plan-waiting-v1/replaced-card.json");
    let items = sample["open_page"]["items"].as_array().expect("a list");
    let cards: Vec<Value> = items.iter().map(|item| item["card"].clone()).collect();
    cards.try_into().expect("five cards")
}

/// The list afterwards. It has only the third card.
fn list() -> Vec<Value> {
    let sample = sample("config-plan-waiting-v1/replaced-card.json");
    let records = &sample["list_now"]["reply"]["result"]["records"];
    records.as_array().expect("a list").clone()
}

/// A card for changed settings that stands for these.
fn standing_for(id: &str, old: &[&str]) -> Value {
    with(settings(0), |card| {
        card["elicitationId"] = json!(id);
        card["replaces"] = json!(old);
        card.as_object_mut().unwrap().remove("expiresAtMs");
        card["configPlan"]["base_revision"] = json!(id.trim_start_matches("el_"));
    })
}

/// The version of the settings that the page would change.
fn revision(phone: &Phone) -> String {
    match phone.signed().facts.as_deref() {
        Some(Facts::Settings(settings)) => settings.base_revision.clone(),
        other => panic!("{other:?}"),
    }
}

/// Which card is open, how it stands, and what the page says about it.
fn stands(phone: &Phone) -> (String, State, Option<Line>) {
    let page = phone.page();
    let open = phone.approval.open_card().expect("one is open").0;
    assert_eq!(open, page.id);
    (page.id, page.state, page.line)
}

fn is_on(id: &str, state: State, line: Option<Line>) -> (String, State, Option<Line>) {
    (id.to_owned(), state, line)
}

fn withdrawn() -> State {
    State::Settled(Settled {
        how: Ending::Withdrawn,
        by: By::Nobody,
        at: Some(10_000),
        lasting: Vec::new(),
        outcome: None,
        replaced_by: None,
    })
}

/// The yes that the page shows now, to be tapped later.
fn yes_on(phone: &Phone) -> Event {
    let yes = phone.yes();
    Event::Allow(Allow {
        version: phone.page().version,
        length: yes.choice.id,
        things: yes.things,
    })
}

fn ends_a_signature(actions: &[Action]) -> bool {
    actions
        .iter()
        .any(|action| matches!(action, Action::EndSign(_)))
}

/// The page waits for the finger, signs what is on it, and the yes names this card and this version of the settings.
fn is_allowed(phone: &mut Phone, id: &str, base_revision: &str) {
    phone.waits(NEW_BUTTONS_WAIT);
    let (_, params) = answer_of(&phone.allows_and_signs()).expect("it goes out");
    assert_eq!(params["elicitationId"], id);
    let statement = parts(&params["statement"]);
    assert_eq!(statement["base_revision"], base_revision);
    assert_eq!(statement["elicitation_id"], id);
}

#[test]
fn the_page_follows_the_settings_step_by_step() {
    let [first, first_gone, second, second_gone, third] = watched();
    let mut phone = Phone::signs(&first);
    let before = phone.page();
    let on_the_first = yes_on(&phone);
    assert_eq!(revision(&phone), "42");

    // The list and the buttons stay where they are, nothing is said, and no button does anything.
    assert_eq!(phone.hears(&first_gone), []);
    assert_eq!(stands(&phone), is_on("el_1", State::GivesWay, None));
    let page = phone.page();
    assert_eq!(
        (&page.signed, &page.options),
        (&before.signed, &before.options)
    );
    phone.waits(NEW_BUTTONS_WAIT);
    assert_eq!(phone.allows(), []);
    assert_eq!(phone.taps("decline"), []);

    // The new card is there within the second. It's read, and nobody asks who may sign once more.
    let actions = phone.hears(&second);
    assert!(read_of(&actions).is_some());
    assert_eq!(stands(&phone), is_on("el_2", OPEN, Some(Line::Replaced)));
    assert_eq!(revision(&phone), "43");
    // The finger was on its way, for the old button or for the new one at the same place.
    assert_eq!(phone.does(on_the_first.clone()), []);
    let on_the_second = yes_on(&phone);
    phone.waits(NEW_BUTTONS_WAIT - 1);
    assert_eq!(phone.does(on_the_second), []);
    // The reading brings the same card, and the line stays.
    phone.reads(&second);
    assert_eq!(stands(&phone), is_on("el_2", OPEN, Some(Line::Replaced)));

    phone.hears(&second_gone);
    assert_eq!(stands(&phone), is_on("el_2", State::GivesWay, None));
    phone.hears(&third);
    assert_eq!(stands(&phone), is_on("el_3", OPEN, Some(Line::Replaced)));
    phone.waits(MINUTE);
    assert_eq!(phone.does(on_the_first), [], "an old tap never counts");
    is_allowed(&mut phone, "el_3", "44");
}

#[test]
fn without_a_newer_card_it_was_withdrawn_and_one_that_comes_later_still_leads_over() {
    let [first, first_gone, second, ..] = watched();
    let mut phone = Phone::signs(&first);
    phone.hears(&first_gone);
    phone.waits(SECOND - 1);
    assert_eq!(phone.state(), State::GivesWay);
    // An old reading and an old list change nothing, and neither does a computer that has forgotten the card.
    phone.hears(&first);
    phone.lists(std::slice::from_ref(&first));
    phone.lists(&[]);
    assert_eq!(phone.state(), State::GivesWay);
    phone.waits(1);
    assert_eq!(stands(&phone), is_on("el_1", withdrawn(), None));
    phone.waits(3 * DAY);
    phone.hears(&second);
    assert_eq!(stands(&phone), is_on("el_2", OPEN, Some(Line::Replaced)));
    // While nothing could be signed, nobody has kept up to date who may.
    phone.is_ready();
    is_allowed(&mut phone, "el_2", "43");
}

/// Android stops the app for a while. What has come meanwhile is handled first, and only then the time counts.
#[test]
fn the_second_is_over_only_when_nothing_else_waits() {
    let [first, first_gone, second, ..] = watched();
    let mut phone = Phone::signs(&first);
    phone.hears(&first_gone);
    phone.passes(MINUTE);
    phone.does(Event::LookAgain);
    assert_eq!(phone.state(), State::GivesWay);
    phone.hears(&second);
    assert_eq!(stands(&phone), is_on("el_2", OPEN, Some(Line::Replaced)));
}

/// An alert or a link still has the id of the first card, or of the second one.
#[test]
fn an_old_id_leads_to_the_newest_card() {
    let [first, first_gone, _, second_gone, _] = watched();
    let old = sample("config-plan-waiting-v1/replaced-card.json");
    assert_eq!(old["first_card_now"]["reply"]["result"], first_gone);
    for gone in [&first_gone, &second_gone] {
        // The list is there first. Nobody has seen an older list, so nothing has changed for anybody.
        let mut phone = Phone::new();
        phone.opens(None, id(gone));
        let actions = phone.lists(&list());
        assert!(read_of(&actions).is_some());
        assert_eq!(stands(&phone), is_on("el_3", OPEN, None));
        assert_eq!(revision(&phone), "44");

        // The card itself is there first.
        let mut phone = Phone::new();
        phone.opens(None, id(gone));
        phone.reads(gone);
        assert_eq!(stands(&phone), is_on(id(gone), State::Looking, None));
        assert_eq!(phone.page().what, None, "nothing old is shown for a moment");
        phone.lists(&list());
        assert_eq!(stands(&phone), is_on("el_3", OPEN, None));
        phone.reads(&list()[0]);
        phone.is_ready();
        is_allowed(&mut phone, "el_3", "44");
    }
    // The computer doesn't even keep the old one any more.
    let mut phone = Phone::new();
    let number = phone.opens(None, "el_1");
    let gone = phone_approval::Reading::Refused("elicitation_not_found".to_owned(), phone.age());
    phone.does(Event::Read(number, gone));
    assert!(matches!(phone.state(), State::Gone(_)));
    phone.lists(&list());
    assert_eq!(stands(&phone), is_on("el_3", OPEN, None));

    // A list without the withdrawal of the open card leads over at once, too, and says so.
    let mut phone = Phone::signs(&first);
    phone.lists(&list());
    assert_eq!(stands(&phone), is_on("el_3", OPEN, Some(Line::Replaced)));
}

/// An answer is out when the second card comes. Its end is waited for, whatever it is.
#[test]
fn an_answer_that_is_out_comes_first() {
    let [first, first_gone, second, ..] = watched();
    type Ends = fn(&Value, &Value) -> Answered;
    let over = is_on("el_2", OPEN, Some(Line::Replaced));
    let age = Phone::new().age();
    let ends: [Ends; 5] = [
        |_, gone| Answered::Answered(no("conflict", Some(gone)), Phone::new().age()),
        |_, _| Answered::Answered(no("not_found", None), Phone::new().age()),
        |_, _| Answered::Refused {
            code: "elicitation_store_error".to_owned(),
            message: String::new(),
        },
        |_, _| Answered::NotSent,
        |_, _| Answered::NotKnown(None),
    ];
    for (place, end) in ends.into_iter().enumerate() {
        let mut phone = Phone::signs(&first);
        let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
        phone.hears(&second);
        phone.waits(20 * SECOND);
        let (id, state, _) = stands(&phone);
        assert_eq!(id, "el_1");
        assert!(matches!(state, State::Sending { .. }), "{place}: {state:?}");
        let actions = phone.does(Event::Answered(number, end(&first, &first_gone)));
        assert_eq!(stands(&phone), over, "{place}");
        assert_eq!(answer_of(&actions), None, "nothing is sent again by itself");
        is_allowed(&mut phone, "el_2", "43");
    }

    // It has counted: the old card is answered, and nothing goes over. The computer is asked once whether that still holds.
    let mut phone = Phone::signs(&first);
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    phone.hears(&second);
    let mine = answered(&first, "approve", Some(OWN));
    let reply = Answered::Answered(yes(&mine), age);
    let asks = phone.does(Event::Answered(number, reply));
    assert!(read_of(&asks).is_some());
    let is_mine = |phone: &Phone| {
        let State::Settled(settled) = phone.state() else {
            return false;
        };
        (phone.page().id.as_str(), settled.how, settled.by)
            == ("el_1", Ending::Allowed(None), By::ThisPhone)
    };
    assert!(is_mine(&phone));
    phone.reads(&mine);
    assert!(is_mine(&phone));
    assert_eq!(read_of(&phone.hears(&second)), None, "it's asked once");
    assert_eq!(phone.waits(MINUTE), []);
    assert!(is_mine(&phone));

    // The withdrawal itself is an end, too, and the reply that comes later finds nothing.
    let mut phone = Phone::signs(&first);
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    phone.hears(&first_gone);
    assert_eq!(phone.state(), State::GivesWay);
    phone.hears(&second);
    let page = phone.page();
    phone.is_answered(number, no("conflict", Some(&first_gone)));
    assert_eq!(phone.page(), page);
}

/// The approval counted at first and came to nothing later. The notices of that were lost, and only the newer card is there.
#[test]
fn an_answered_card_is_read_once_more_when_another_stands_for_it() {
    let [first, first_gone, second, ..] = watched();
    let mut phone = Phone::signs(&first);
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    phone.is_answered(number, yes(&answered(&first, "approve", Some(OWN))));
    assert!(matches!(phone.state(), State::Settled(_)));
    let actions = phone.lists(std::slice::from_ref(&second));
    assert!(read_of(&actions).is_some());
    assert!(matches!(phone.state(), State::Settled(_)));
    phone.reads(&with(first_gone, |card| card["round"] = json!(1)));
    assert_eq!(stands(&phone), is_on("el_2", OPEN, Some(Line::Replaced)));
}

#[test]
fn what_was_begun_for_the_old_card_ends() {
    let [first, first_gone, second, ..] = watched();
    for is_told in [true, false] {
        let mut phone = Phone::signs(&first);
        let sign = phone.allows_for_sure();
        if is_told {
            assert!(ends_a_signature(&phone.hears(&first_gone)));
            assert_eq!(stands(&phone), is_on("el_1", State::GivesWay, None));
            assert_eq!(phone.gives(&sign), [], "it's thrown away");
            phone.hears(&second);
        } else {
            assert!(ends_a_signature(&phone.hears(&second)));
        }
        assert_eq!(stands(&phone), is_on("el_2", OPEN, Some(Line::Replaced)));
        phone.waits(SECOND);
        assert_eq!(phone.gives(&sign), []);
        is_allowed(&mut phone, "el_2", "43");
    }
}

#[test]
fn a_newer_card_that_has_ended_already() {
    let [first, first_gone, second, second_gone, third] = watched();
    // The person has approved the new list on the computer a moment ago. "Withdrawn" would sound as if the changes were gone.
    let approved = answered(&second, "approve", Some(OTHER));
    let mut phone = Phone::signs(&first);
    phone.hears(&first_gone);
    phone.hears(&approved);
    let (id, state, line) = stands(&phone);
    let State::Settled(settled) = state else {
        panic!("{state:?}")
    };
    assert_eq!((id.as_str(), line), ("el_2", None));
    assert_eq!(
        (settled.how, settled.by),
        (Ending::Allowed(None), By::AnotherDevice)
    );

    // One that was withdrawn itself says nothing better.
    let mut phone = Phone::signs(&first);
    phone.hears(&first_gone);
    phone.hears(&second_gone);
    // An old list doesn't bring it back.
    let old = phone_approval::Listed {
        computer: crate::support::STUDIO.to_owned(),
        cards: vec![crate::support::json_of(&second)],
        age: phone_approval::Age {
            asked: phone.now.steady - SECOND,
            clock_ahead: None,
        },
    };
    phone.does(Event::Listed(old));
    phone.waits(SECOND);
    assert_eq!(stands(&phone), is_on("el_1", withdrawn(), None));
    phone.hears(&third);
    assert_eq!(stands(&phone), is_on("el_3", OPEN, Some(Line::Replaced)));
}

/// A card names at most sixteen others. Whoever has seen one between can still follow.
#[test]
fn a_long_chain() {
    let names: Vec<String> = (1..=30)
        .rev()
        .map(|number| format!("el_{number}"))
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    // The newest stand first: 30, 29, … 1.
    let between = ended(&standing_for("el_17", &names[14..30]), "withdrawn");
    let newest = standing_for("el_31", &names[..16]);
    assert_eq!(newest["replaces"][15], "el_15");

    let mut phone = Phone::signs(&settings(0));
    phone.hears(&newest);
    assert_eq!(phone.page().id, "el_1", "nobody knows of a way there");
    phone.hears(&between);
    assert_eq!(stands(&phone), is_on("el_31", OPEN, Some(Line::Replaced)));

    // The seventeenth name doesn't count. What does is still followed, and no button is lost for it.
    for (first, leads) in [("el_15", true), ("el_14", false)] {
        let mut phone = Phone::new();
        phone.opens(None, first);
        phone.hears(&standing_for("el_31", &names[..17]));
        assert_eq!(phone.page().id == "el_31", leads);
        if leads {
            assert_eq!(phone.approval.unknown(), ["replaces.more"]);
            phone.is_ready();
            is_allowed(&mut phone, "el_31", "31");
        }
    }
}

#[test]
fn names_that_cannot_be_read_are_left_out() {
    let odd = with(standing_for("el_2", &[]), |card| {
        card["replaces"] = json!([7, "", null, "el_1", {"id": "el_0"}]);
    });
    let mut phone = Phone::signs(&settings(0));
    phone.hears(&odd);
    assert_eq!(stands(&phone), is_on("el_2", OPEN, Some(Line::Replaced)));
    assert_eq!(phone.approval.unknown(), ["replaces.entry"; 4]);
    is_allowed(&mut phone, "el_2", "2");

    let broken = with(standing_for("el_2", &[]), |card| {
        card["replaces"] = json!("el_1");
    });
    let mut phone = Phone::signs(&broken);
    assert_eq!(phone.approval.unknown(), ["replaces"]);
    is_allowed(&mut phone, "el_2", "2");
}

#[test]
fn only_changed_settings_of_the_same_computer_take_over() {
    let is_elsewhere = |phone: &Phone| phone.page().id != "el_1";
    // Another sort of card names it. Its page has no word of that.
    let ordinary = with(card(), |card| {
        card["elicitationId"] = json!("el_2");
        card["replaces"] = json!(["el_1"]);
    });
    let mut phone = Phone::signs(&settings(0));
    phone.hears(&ordinary);
    assert!(!is_elsewhere(&phone));
    let phone = Phone::with(&ordinary);
    assert!(phone.approval.unknown().is_empty());
    assert_eq!(phone.offered(), ["allow", "deny"]);
    // The open card is another sort.
    let mut phone = Phone::with(&card());
    phone.hears(&standing_for("el_2", &["el_1"]));
    phone.lists(&[card(), standing_for("el_2", &["el_1"])]);
    assert!(!is_elsewhere(&phone));
    // Each computer counts its cards for itself.
    let mut phone = Phone::signs(&settings(0));
    let mut came = phone.came(&standing_for("el_2", &["el_1"]));
    came.computer = "computer-attic".to_owned();
    phone.does(Event::Came(came));
    assert!(!is_elsewhere(&phone));

    // An older service names nothing. Then the newer card is only offered, as on every other card.
    let named = |id: &str| {
        with(settings(0), |card| {
            card["elicitationId"] = json!(id);
            card["dedupKey"] = json!("config-plan:cd");
        })
    };
    let mut phone = Phone::signs(&named("el_1"));
    phone.hears(&ended(&named("el_1"), "withdrawn"));
    phone.lists(&[named("el_2")]);
    phone.waits(SECOND);
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.how, Ending::Withdrawn);
    assert_eq!(settled.replaced_by.as_deref(), Some("el_2"));
}

/// No genuine computer sends this. The page stays somewhere all the same.
#[test]
fn cards_that_name_each_other_come_to_rest() {
    let mut phone = Phone::signs(&settings(0));
    let first = with(standing_for("el_1", &["el_2", "el_1"]), |card| {
        card["round"] = json!(3);
    });
    phone.lists(&[standing_for("el_2", &["el_1", "el_2"]), first.clone()]);
    let page = phone.page().id;
    for _ in 0..4 {
        phone.hears(&first);
        phone.hears(&standing_for("el_2", &["el_1"]));
        phone.hears(&standing_for("el_1", &["el_2"]));
    }
    assert!(["el_1", "el_2"].contains(&page.as_str()));
    assert_eq!(phone.page().id, "el_2");
}

/// The recorded card without an end: it has waited for three days, was approved, couldn't be checked and waits again.
#[test]
fn a_card_without_an_end_waits_as_long_as_it_takes() {
    let sample = sample("config-plan-waiting-v1/waiting-card.json");
    let on_the_phone = |reads: &str| {
        let read = &sample[reads][1];
        assert_eq!(
            (&read["method"], &read["route"]),
            (&json!("consent.get"), &json!("phone"))
        );
        read["reply"]["result"].clone()
    };
    let has_no_end = |phone: &Phone| {
        let page = phone.page();
        assert_eq!((&page.state, page.end), (&OPEN, End::Never));
        assert_eq!(
            (page.continue_until, page.silence),
            (None, Silence::NotSaid)
        );
    };
    let first = on_the_phone("operator_reads");
    assert_eq!(first.get("expiresAtMs"), None);
    let mut phone = Phone::signs(&first);
    has_no_end(&phone);
    let page = phone.page();
    assert_eq!(phone.waits(3 * DAY), [], "nothing wakes the phone for it");
    phone.lists(std::slice::from_ref(&first));
    assert_eq!(phone.page(), page);

    let (number, params) = answer_of(&phone.allows_and_signs()).unwrap();
    assert_eq!(params["expectedRound"], 0);
    let reply = with(sample["answer"]["reply"].clone(), |reply| {
        reply["result"]["elicitation"]["answeredDevice"] = json!(OWN);
    });
    phone.is_answered(number, bytes(&reply));
    assert!(matches!(phone.state(), State::Settled(settled) if settled.by == By::ThisPhone));

    let again = on_the_phone("operator_reads_asked_again");
    assert_eq!(
        (&again["round"], again.get("expiresAtMs")),
        (&json!(1), None)
    );
    phone.hears(&again);
    phone.is_ready();
    has_no_end(&phone);
    let line = Line::Signed(phone_approval::SignedLine::NotVerified);
    assert_eq!(phone.page().line, Some(line));
    phone.waits(3 * DAY);
    has_no_end(&phone);
    let (_, params) = answer_of(&phone.allows_and_signs()).unwrap();
    assert_eq!(params["expectedRound"], 1);
}

/// The answer got lost, and what was read afterwards is a copy from the round before. It doesn't say that nothing was answered.
#[test]
fn a_copy_of_an_old_round_does_not_settle_a_lost_answer() {
    let mut phone = Phone::signs(&settings(1));
    phone.is_ready();
    let (number, _) = answer_of(&phone.taps("decline")).unwrap();
    phone.waits(SECOND);
    let old = phone.came(&settings(0));
    phone.does(Event::Answered(number, Answered::NotKnown(Some(old))));
    assert_eq!(phone.state(), State::Unsure);
    assert_eq!(phone.offered(), [""; 0]);
    phone.reads(&settings(1));
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::NotAnswered))
    );
}

/// The settings are filed again under the same id while the page gives way. That is news, and an old round isn't.
#[test]
fn a_new_round_ends_the_wait() {
    let mut phone = Phone::signs(&settings(1));
    phone.hears(&ended(&settings(1), "withdrawn"));
    phone.hears(&settings(0));
    phone.hears(&settings(1));
    assert_eq!(phone.state(), State::GivesWay);
    phone.hears(&unverified(2));
    phone.is_ready();
    assert_eq!(phone.state(), OPEN);
    phone.waits(SECOND);
    assert!(sign_of(&phone.allows()).is_some());
}
