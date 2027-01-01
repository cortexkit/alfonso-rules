//! The recorded runs of the service, played as an app plays them: each reply of the service becomes the event that the app makes of it.

use add_computer_page::{
    Added, Adding, Approved, Checked, Do, Event, Exchanged, Found, Member, Network, News, On,
    Place, Prepared, Press, Receipt, Refusal, Sent, Standing, TakenBack, Title,
};
use serde_json::Value;

use crate::app::{App, COMPUTER, DIGITS, PHONE, number, read, two};

fn run(name: &str) -> Vec<Value> {
    let all: Value = serde_json::from_str(include_str!("../../fixtures/whole-way.json")).unwrap();
    all["runs"][name].as_array().unwrap().clone()
}

fn step<'a>(run: &'a [Value], name: &str) -> &'a Value {
    run.iter()
        .find(|step| step["name"] == name)
        .unwrap_or_else(|| panic!("no {name:?}"))
}

fn ms(value: &Value) -> i64 {
    value.as_str().unwrap().parse().unwrap()
}

/// The moment of the run at which the new computer asked. The runs stand still until somebody has to wait.
fn begun(run: &[Value]) -> i64 {
    ms(&step(run, "the new computer asks")["reply"]["body"]["expires_at_ms"]) - 600_000
}

fn refusal(reply: &Value) -> Refusal {
    assert!(reply["status"].as_u64().unwrap() >= 400);
    Refusal::named(reply["body"]["error"].as_str().unwrap(), None)
}

fn sent(reply: &Value) -> Sent {
    match reply["status"].as_u64().unwrap() {
        200..=299 => Sent::Arrived,
        _ => Sent::Refused(refusal(reply)),
    }
}

fn network(reply: &Value) -> Option<Network> {
    let network = reply["body"].get("network")?;
    let place = Place {
        city: network["city"].as_str().map(Into::into),
        country: network["country"].as_str().map(Into::into),
    };
    Some(Network::read(network["kind"].as_str(), place))
}

fn approved(reply: &Value, now: i64) -> Approved {
    let add = &reply["body"]["add"];
    match add["state"].as_str().unwrap() {
        "cancelled" => Approved::TakenBack,
        "expired" => Approved::Expired,
        _ => Approved::Added {
            works_at: ms(&add["works_at_ms"]),
            works_in_ms: (ms(&add["works_at_ms"]) - now).max(0).unsigned_abs(),
        },
    }
}

/// Plays a run up to the approval, with a person who says yes. Gives the number of the approval.
fn play(on: On, run: &[Value]) -> (App, Vec<Do>) {
    let mut app = App::new(on);
    app.give(Event::Paired(two()));
    if on.camera {
        app.press(Press::TypeInstead);
    }
    let orders = app.give(Event::Typed(DIGITS.into()));
    let take = &step(run, "the device takes the request up")["reply"]["body"];
    let found = Found::Taken {
        request: take["request_id"].as_str().unwrap().into(),
        ends_in_ms: (ms(&take["expires_at_ms"]) - begun(run)).unsigned_abs(),
    };
    let orders = app.give(Event::Found(number!(orders, LookUp), found));

    let prepared = step(run, "the device asks for the text to sign");
    let met = Exchanged::Met {
        name: prepared["request"]["body"]["name"].as_str().unwrap().into(),
        member: Member::New,
        // One of the runs doesn't have this reading, so there the app knows nothing.
        network: run
            .iter()
            .find(|step| step["name"] == "the device reads message 2 and the network")
            .and_then(|step| network(&step["reply"])),
    };
    let orders = app.give(Event::Exchanged(number!(orders, Exchange), met));
    let far = prepared["request"]["body"]["network"] == "other";
    assert!(
        matches!(orders[..], [Do::Prepare { from_other_network, .. }] if from_other_network == far)
    );
    assert_eq!(prepared["reply"]["status"], 200);
    app.give(Event::Prepared(number!(orders, Prepare), Prepared::Ready));

    let check = app.say_yes();
    let orders = app.give(Event::Checked(check, Checked::Passed));
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let receipt = number!(orders, AwaitReceipt);
    let answer = sent(&step(run, "message 3")["reply"]);
    app.give(Event::Sent(number!(orders, Send), answer));
    assert_eq!(sent(&step(run, "message 4")["reply"]), Sent::Arrived);
    let orders = app.give(Event::Receipt(receipt, Receipt::Stored));
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let answer = sent(&step(run, "the device leaves its statement")["reply"]);
    let orders = app.give(Event::HandedOut(number!(orders, HandOut), answer));
    (app, orders)
}

#[test]
fn the_same_network_approved_on_a_computer() {
    let run = run("same network, approved on a computer");
    // The service takes no approval before the receipt, and the crate never gives one that early.
    let early = step(&run, "an approval before message 4 is refused");
    assert_eq!(refusal(&early["reply"]), Refusal::Mistake);
    let (mut app, orders) = play(COMPUTER, &run);
    let now = begun(&run);
    // The first answer gets lost, and the same bytes get the same one.
    app.give(Event::Approved(
        number!(orders, Approve),
        Approved::NoAnswer,
    ));
    app.assert_reads("Almost done. This computer still has to reach CortexKit.");
    let orders = app.wait(1_000);
    let first = approved(&step(&run, "the device approves")["reply"], now);
    let again = approved(&step(&run, "the same approval again")["reply"], now);
    assert_eq!(first, again);
    let orders = app.give(Event::Approved(number!(orders, Approve), again));
    app.assert_reads("“Juniper studio” is added");
    assert!(
        orders
            .iter()
            .any(|order| matches!(order, Do::TakeIn { .. }))
    );
    assert!(!app.reads().concat().contains("18:"));
}

#[test]
fn another_network_approved_on_a_phone() {
    let run = run("another network, approved on a phone");
    let differs = step(&run, "the device may not call it the same network");
    assert_eq!(refusal(&differs["reply"]), Refusal::NetworkDiffers);
    let (mut app, orders) = play(PHONE, &run);
    let answer = approved(&step(&run, "the device approves")["reply"], begun(&run));
    let orders = app.give(Event::Approved(number!(orders, Approve), answer));
    assert_eq!(app.adding.page().title, Title::Added);
    assert!(app.button(Press::Remove).works);
    assert!(
        !orders
            .iter()
            .any(|order| matches!(order, Do::TakeIn { .. }))
    );
    assert!(app.wait(599_999).is_empty());
    // Another device may have taken it back by now, so the same approval goes out once more and only tells how it stands.
    let look = number!(app.wait(1), Approve);
    let add = &step(&run, "the device approves")["reply"];
    let now = ms(&add["body"]["add"]["works_at_ms"]);
    assert!(
        app.give(Event::Approved(look, approved(add, now)))
            .iter()
            .any(|order| matches!(order, Do::TakeIn { .. }))
    );
}

#[test]
fn taken_back_during_the_ten_minutes() {
    let run = run("taken back during the ten minutes");
    let (mut app, orders) = play(PHONE, &run);
    let answer = approved(&step(&run, "the device approves")["reply"], begun(&run));
    app.give(Event::Approved(number!(orders, Approve), answer));
    let cancel = &step(&run, "another device takes it back")["reply"]["body"]["add"];
    let request = || cancel["request_id"].as_str().unwrap().to_owned();
    // The other device, with its card.
    let news = News {
        request: request(),
        name: cancel["name"].as_str().unwrap().into(),
        by: cancel["approved_by"]["name"].as_str().map(Into::into),
        works_at: None,
    };
    let mut card = Added::new(COMPUTER, news);
    let main = card.page().main.unwrap();
    let orders = card.handle(0, Event::Pressed(main.key));
    let waiting = step(&run, "the device approves")["reply"]["body"]["add"]["state"].as_str();
    let orders = card.handle(
        1,
        Event::Standing(number!(orders, ReadAdds), Standing::read(waiting)),
    );
    assert_eq!(
        approved(&step(&run, "another device takes it back")["reply"], 0),
        Approved::TakenBack
    );
    card.handle(
        2,
        Event::TakenBack(number!(orders, TakeBack), TakenBack::Done),
    );
    assert_eq!(read(&card.page())[0], "“Somebody’s computer” was removed");
    // And the phone hears of it.
    let orders = app.give(Event::RemovedElsewhere { request: request() });
    assert!(orders.contains(&Do::TakeOut { request: request() }));
    app.assert_reads("“Somebody’s computer” was removed");
    let over = step(&run, "the new computer hears that it is over");
    assert_eq!(refusal(&over["reply"]), Refusal::NoRequest);
    assert_eq!(Standing::read(cancel["state"].as_str()), Standing::Gone);
}

#[test]
fn each_state_of_a_recorded_list_is_known() {
    for name in [
        "same network, approved on a computer",
        "another network, approved on a phone",
    ] {
        let run = run(name);
        for listed in run
            .iter()
            .filter(|step| step["name"] == "another device lists what was added")
        {
            let state = listed["reply"]["body"]["adds"][0]["state"].as_str();
            assert_ne!(Standing::read(state), Standing::NotListed);
        }
    }
    let _ = Adding::new(PHONE);
}
