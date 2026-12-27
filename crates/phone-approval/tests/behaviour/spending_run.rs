//! An extra amount for one step, or for all steps of one run.

use phone_approval::{Checked, Ending, GlanceLine, Kind, Silence, SpendingFor, State, glance};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{Phone, answer_of, bytes, check_of, names};

const SET: &str = "consent-requester-astrocyte-run-v1";

fn card(name: &str) -> Value {
    sample(&format!("{SET}/{name}-phone-get-reply.json"))["result"].clone()
}

/// The amount stands in the card's own words, on the button as well, and nothing of them is changed or left out.
#[test]
fn the_card_says_itself_how_much_and_for_what() {
    for (name, choice, button) in [
        ("once", "allow_once", "Allow once"),
        ("over", "allow_run", "Allow up to $1.00 extra"),
        ("remaining", "allow_run", "Allow up to $5.00 extra"),
    ] {
        let card = card(name);
        let phone = Phone::with(&card);
        let page = phone.page();
        assert_eq!(page.only_decline, None, "{name}");
        let what = page.what.expect("it can be read");
        assert_eq!((&what.kind, &what.media), (&Kind::Consent, &None));
        assert_eq!(what.title.as_ref().unwrap().text, card["title"]);
        assert_eq!(what.prompt.as_ref().unwrap().text, card["prompt"]);
        let facts: Vec<_> = (what.facts.iter())
            .map(|fact| (fact.label.text.as_str(), fact.value.text.as_str()))
            .collect();
        let sent: Vec<_> = (card["facts"].as_array().unwrap().iter())
            .map(|fact| {
                (
                    fact["label"].as_str().unwrap(),
                    fact["value"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(facts, sent, "{name}");
        assert!(
            matches!(&page.silence, Silence::Words(text) if text.text == card["noAnswer"]),
            "{:?}",
            page.silence
        );
        let offer = phone.offer(choice);
        assert_eq!(offer.label.text, button);
        assert!(offer.allows && offer.needs_check, "{name}");
    }
}

#[test]
fn a_no_needs_no_check() {
    let mut phone = Phone::with(&card("remaining"));
    let sent = phone.taps("deny");
    assert_eq!(check_of(&sent), None);
    let (number, params) = answer_of(&sent).expect("it goes out");
    let recorded = sample(&format!("{SET}/remaining-phone-answer-request.json"));
    for (name, value) in recorded["params"].as_object().unwrap() {
        assert_eq!(params[name], *value, "{name}");
    }
    let reply = sample(&format!("{SET}/remaining-phone-answer-reply.json"));
    phone.is_answered(number, bytes(&reply));
    assert!(
        matches!(phone.state(), State::Settled(settled) if matches!(settled.how, Ending::Declined(_)))
    );
}

/// The computer takes no yes without the check, and the card stays open.
#[test]
fn a_yes_without_the_check_leaves_the_card_open() {
    let mut phone = Phone::with(&card("once"));
    let check = check_of(&phone.taps("allow_once")).expect("a check");
    let (number, _) = answer_of(&phone.is_checked(check, Checked::Verified)).expect("it goes out");
    let reply = sample(&format!("{SET}/once-phone-answer-without-check-reply.json"));
    phone.is_answered(number, bytes(&reply));
    assert_eq!(phone.state(), State::Open { without: None });
    assert!(phone.offer("allow_once").needs_check);
}

#[test]
fn a_list_says_that_a_limit_is_reached() {
    let list = sample(&format!("{SET}/phone-list-reply.json"));
    let records = list["result"]["records"].as_array().expect("a list");
    assert_eq!(records.len(), 3);
    for record in records {
        let raw = serde_json::value::to_raw_value(record).unwrap().into();
        assert_eq!(glance(&raw, &names()).glance().line, GlanceLine::Spending);
    }
}

/// The words of the card say only "This Alfonso". Whose limit it is stands beside them, and the page needs it to name somebody.
#[test]
fn a_spending_limit_says_whose_it_is() {
    let recorded =
        sample("consent-requester-astrocyte-v1/alfonso-limit-paired-get-reply.json")["result"]
            .clone();
    let spending = |card: &Value| Phone::with(card).page().what.unwrap().spending.clone();
    let of = |agent: Option<&str>, project: Option<&str>, credential: Option<&str>| {
        Some(SpendingFor {
            agent_id: agent.map(str::to_owned),
            project_id: project.map(str::to_owned),
            credential_id: credential.map(str::to_owned),
        })
    };
    assert_eq!(spending(&recorded), of(Some("alfa"), None, None));
    let scoped = |scope: Value| {
        let mut card = recorded.clone();
        card["scope"] = scope;
        card
    };
    let all = |limit: &str| {
        scoped(
            json!({"spend_kind": "limit", "limit": limit, "agent_id": "ada", "project_id": "orchard",
            "credential_id": "apikey:openrouter:work"}),
        )
    };
    let key = Some("apikey:openrouter:work");
    assert_eq!(
        spending(&all("project")),
        of(Some("ada"), Some("orchard"), None)
    );
    assert_eq!(spending(&all("sign_in")), of(Some("ada"), None, key));
    assert_eq!(spending(&all("overall")), of(Some("ada"), None, None));

    // Whatever can't be read costs a name, and never the yes.
    for scope in [
        json!({}),
        json!({"agent_id": 7, "limit": ["project"]}),
        json!({"agent_id": " "}),
        json!("ada"),
    ] {
        let phone = Phone::with(&scoped(scope.clone()));
        assert_eq!(phone.page().what.unwrap().spending, None, "{scope}");
        assert!(phone.offer("allow_once").allows, "{scope}");
    }
    // The same scope on a request of somebody else is nothing about money.
    let mut other = recorded.clone();
    other["requesterLabel"] = json!("reserved:other");
    assert_eq!(spending(&other), None);
}
