//! A card about a service that has to be signed in to again. The button for it is on the computer, and both answers here
//! decline.
//!
//! `consent-sign-in-v1` has the cards about servers that the person has added, `consent-sign-in-v2` those about Google
//! and Slack. `consent-sign-in-asked-by-v1` has the ones that say which Fonso has met the missing permission.

use phone_approval::{Ending, Line, State, Who};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{Phone, SECOND, answer_of, ended, no, with};

const OPEN: State = State::Open { without: None };

fn filed() -> Value {
    sample("consent-sign-in-v1/filed.json")["apps"]["phone"]["get"]["reply"]["result"].clone()
}

/// The same card with one more permission.
fn changed() -> Value {
    let sample = sample("consent-sign-in-v1/change-in-place.json");
    sample["apps_after"]["phone"]["get"]["reply"]["result"].clone()
}

fn how(phone: &Phone) -> Ending {
    match phone.state() {
        State::Settled(settled) => settled.how,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_page_says_that_there_is_a_sign_in_and_both_answers_decline() {
    for (answer, option) in [("not-now", "not_now"), ("dont-ask", "dont_ask")] {
        let mut phone = Phone::with(&filed());
        let page = phone.page();
        assert!(page.what.unwrap().has_sign_in);
        assert_eq!((phone.state(), page.only_decline), (OPEN, None));
        assert_eq!(phone.offered(), ["not_now", "dont_ask"]);
        assert!(!phone.offer(option).allows);
        assert!(phone.approval.unknown().is_empty());

        let recorded = sample(&format!("consent-sign-in-v1/answered-{answer}.json"));
        let (number, mut params) = answer_of(&phone.taps(option)).unwrap();
        // No feature belongs to such a card, so the recorded phone has declared none.
        params.as_object_mut().unwrap().remove("clientFeatures");
        assert_eq!(params, recorded["answer"]["params"]);
        let reply = recorded["answer"]["reply"].to_string().into_bytes();
        phone.is_answered(number, reply);
        assert!(matches!(how(&phone), Ending::Declined(Some(_))));
    }
}

/// It decides nothing else. A broken one, or one on a card with a yes, leaves everything as it is.
#[test]
fn a_sign_in_changes_nothing_about_the_answers() {
    for broken in [json!(null), json!(7), json!("oauth"), json!([])] {
        let phone = Phone::with(&with(filed(), |card| card["signIn"] = broken));
        let page = phone.page();
        assert!(!page.what.unwrap().has_sign_in);
        assert_eq!(page.only_decline, None);
        assert_eq!(phone.offered(), ["not_now", "dont_ask"]);
    }
    let sign_in = filed()["signIn"].clone();
    let ordinary = with(crate::support::card(), |card| card["signIn"] = sign_in);
    let mut phone = Phone::with(&ordinary);
    assert_eq!(phone.offered(), ["allow", "deny"]);
    // With a yes on it, a changed text has to be reviewed like on every other card.
    phone.hears(&with(ordinary, |card| {
        card["prompt"] = json!("May I do more?")
    }));
    assert_eq!(phone.page().line, Some(Line::Changed));
    assert_eq!(phone.taps("allow"), []);
}

#[test]
fn a_changed_text_simply_comes_to_the_page() {
    let watched = sample("consent-sign-in-v1/change-in-place.json")["watch_item"]["card"].clone();
    assert_eq!(watched["elicitationId"], filed()["elicitationId"]);
    for card in [changed(), watched] {
        let mut phone = Phone::with(&filed());
        phone.hears(&card);
        let page = phone.page();
        assert_eq!((page.state, page.line), (OPEN, None));
        assert_eq!(
            page.what.unwrap().facts[0].value.text,
            "workers:write, d1:write"
        );
        phone.waits(SECOND);
        assert!(answer_of(&phone.taps("not_now")).is_some());
    }
}

#[test]
fn it_ends_when_somebody_has_signed_in() {
    let closed = |name: &str| {
        let sample = sample(&format!("consent-sign-in-v1/{name}.json"));
        sample["apps_get"]["phone"]["reply"]["result"].clone()
    };
    let added = closed("closed-access-added");
    for (card, expected) in [
        (added.clone(), Ending::AccessAdded),
        (closed("closed-without-reason"), Ending::Withdrawn),
        (
            with(added.clone(), |card| {
                card["withdrawnReason"] = json!("someday")
            }),
            Ending::Withdrawn,
        ),
        (
            with(added.clone(), |card| card["withdrawnReason"] = json!(7)),
            Ending::Withdrawn,
        ),
        // The reason belongs to a withdrawn card. On an expired one it changes nothing.
        (
            with(added, |card| card["state"] = json!("expired")),
            Ending::Expired,
        ),
    ] {
        let mut phone = Phone::with(&filed());
        phone.hears(&card);
        assert_eq!(how(&phone), expected, "{}", card["withdrawnReason"]);
    }
    // On a signed card nothing counts that isn't signed, and there "added" would sound as if something was allowed.
    let signed = crate::signed_support::uses(&[crate::signed_support::request(1)]);
    let mut phone = Phone::with(&signed);
    phone.hears(&with(ended(&signed, "withdrawn"), |card| {
        card["withdrawnReason"] = json!("access_added");
    }));
    assert_eq!(how(&phone), Ending::Withdrawn);
}

/// Any kind of card, signed or not, closes when the person stops the one who asked. It is no answer of the person.
#[test]
fn it_ends_when_the_person_stops_the_one_who_asked() {
    let signed = crate::signed_support::uses(&[crate::signed_support::request(1)]);
    for open in [filed(), crate::support::card(), signed] {
        for (state, expected) in [
            ("withdrawn", Ending::PersonStopped),
            ("expired", Ending::Expired),
        ] {
            let mut phone = Phone::with(&open);
            phone.hears(&with(ended(&open, state), |card| {
                card["withdrawnReason"] = json!("person_stopped");
            }));
            assert_eq!(how(&phone), expected);
            let State::Settled(settled) = phone.state() else {
                panic!("a closed card");
            };
            assert_eq!(settled.by, phone_approval::By::Nobody);
            assert!(phone.offered().is_empty());
        }
    }
}

/// The recorded cards of three kinds. A yes that comes too late is refused with the closed card, and that says the same.
#[test]
fn recorded_cards_say_that_the_person_stopped() {
    let cases = sample("consent-person-stopped-v1-pretag/cases.json");
    let cases = cases.as_object().unwrap();
    assert_eq!(cases.len(), 4);
    for (name, case) in cases {
        let closed = &case["phone_get"]["reply"]["result"];
        let open = with(closed.clone(), |card| {
            card["state"] = json!("pending");
            let card = card.as_object_mut().unwrap();
            card.remove("answeredAtMs");
            card.remove("withdrawnReason");
        });
        let mut phone = Phone::with(&open);
        assert_eq!(phone.state(), OPEN, "{name}");
        phone.hears(closed);
        assert_eq!(how(&phone), Ending::PersonStopped, "{name}");

        let mut phone = Phone::with(&open);
        phone.waits(SECOND);
        let yes = phone.offered()[0].to_owned();
        let (number, _) = answer_of(&phone.taps(&yes)).expect(name);
        let late = &case["later_answer"]["reply"]["result"];
        phone.is_answered(number, no("conflict", Some(&late["elicitation"])));
        assert_eq!(how(&phone), Ending::PersonStopped, "{name}");
    }
}

/// Their button names no address, because the vault knows it already. Nothing else is different.
#[test]
fn a_card_about_google_or_slack_is_read_like_the_others() {
    let recorded = |name: &str| sample(&format!("consent-sign-in-v2/{name}.json"));
    let phone_gets = |from: &Value| from["phone"]["get"]["reply"]["result"].clone();
    for (name, title) in [
        ("filed", "Gmail needs more access"),
        ("slack-labelled", "Slack needs more access"),
    ] {
        let sample = recorded(name);
        let card = phone_gets(&sample["apps"]);
        assert!(card["signIn"].get("resource").is_none());
        // The list and the watch bring the same card as the page's own question.
        for card in [card, sample["watch_item"]["card"].clone()] {
            let phone = Phone::with(&card);
            let what = phone.page().what.unwrap();
            assert!(what.has_sign_in);
            assert_eq!(what.title.as_ref().unwrap().text, title);
            assert_eq!((phone.state(), phone.page().only_decline), (OPEN, None));
            assert_eq!(phone.offered(), ["not_now", "dont_ask"]);
            assert!(phone.approval.unknown().is_empty());
        }
    }

    let filed = phone_gets(&recorded("filed")["apps"]);
    let changed = recorded("change-in-place");
    let mut phone = Phone::with(&filed);
    phone.hears(&changed["watch_item"]["card"]);
    let page = phone.page();
    assert_eq!((page.state, page.line), (OPEN, None));
    assert_eq!(
        page.what.unwrap().facts[0].value.text,
        "gmail.modify, gmail.labels"
    );

    let mut phone = Phone::with(&filed);
    phone.hears(&recorded("closed-access-added")["apps_get"]["phone"]["reply"]["result"]);
    assert_eq!(how(&phone), Ending::AccessAdded);
}

/// All Fonsos share one sign-in, so the card belongs to the program that filed it. It names the Fonso that needed it all the same.
#[test]
fn the_fonso_that_needs_more_access_is_named() {
    let recorded = |name: &str| sample(&format!("consent-sign-in-asked-by-v1/{name}.json"));
    let asks = |phone: &Phone| match phone.page().who.unwrap() {
        Who::Fonso(fonso) => (fonso.id, fonso.name),
        Who::Program(name) => (String::new(), Some(name.text)),
        other => panic!("{other:?}"),
    };
    let is = |id: &str, name: Option<&str>| (id.to_owned(), name.map(str::to_owned));

    let filed = recorded("filed")["apps"]["phone"]["get"]["reply"]["result"].clone();
    let mut phone = Phone::with(&filed);
    assert_eq!(asks(&phone), is("agent_5a3e000000000001", Some("Cedar")));

    // Another one needs it, too, and then one that isn't said. It's the same card, and there's nothing to look at again: it only
    // offers a no.
    let steps = recorded("passed-on")["steps"].clone();
    for (step, expected) in [
        (0, is("agent_5a3e000000000002", Some("Birch"))),
        (1, is("", Some("Service Connections"))),
    ] {
        phone.hears(&steps[step]["watch_item"]["card"]);
        assert_eq!(asks(&phone), expected);
        assert_eq!((phone.state(), phone.page().line), (OPEN, None));
        assert_eq!(phone.offered(), ["not_now", "dont_ask"]);
    }

    // The computer didn't know the Fonso's name in time, and has sent the program's in its place. That isn't shown as the Fonso's.
    let no_name = recorded("no-name")["apps"]["phone"]["get"]["reply"]["result"].clone();
    let phone = Phone::with(&no_name);
    assert_eq!(asks(&phone), is("agent_5a3e000000000003", None));
}
