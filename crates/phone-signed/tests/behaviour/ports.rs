//! Keys for another port than 443, or for an IP address. The port is part of what the person allows, so it's always in sight.

use cingulate_grant::Names;
use phone_signed::{Destination, Facts, OnlyNo};
use serde_json::{Value, json};

use crate::recorded::answer_as_recorded;
use crate::requests::ISSUED;
use crate::support::{
    FILED, Phone, at, by, card_of_statement, decode, install_card, parts, permission_card,
    recorded_keys, sample, signed, statement, without_features,
};

const ROUTES: [&str; 3] = ["paired-phone", "paired-desktop", "local-desktop"];

/// The owner's card for one secret with four places, and the text that every app shows for each.
#[test]
fn each_place_is_shown_whole() {
    let all = sample("secret-rule-port-v1/permission-card.json");
    for route in ROUTES {
        let served = &all[route]["get"]["reply"]["result"];
        let card = signed(served);
        assert_eq!(card.only_no(), [], "{route}");
        assert_eq!(card.choices().count(), 1);
        let Some(Facts::Permission(permission)) = card.facts() else {
            panic!("a permission")
        };
        let Some(Destination::Key { rules, .. }) = &permission.rows[0].subject.destination else {
            panic!("a key")
        };
        let ports: Vec<Option<u16>> = rules.iter().map(|rule| rule.port).collect();
        assert_eq!(ports, [None, Some(8443), None, Some(8443)]);
        let texts: Vec<&str> = rules.iter().map(|rule| &*rule.text).collect();
        let line = format!("Sent only to {}", texts.join(", "));
        let subject = &served["grant"]["card"]["rows"][0]["subject"];
        assert_eq!(line, subject["destination_line"], "{route}");
    }
}

/// The card of an automation has no text of its owner's for this. So the samples say what the owner's library writes.
#[test]
fn an_automations_card_shows_each_place_whole_and_is_answered_as_recorded() {
    let all = sample("secret-rule-port-v1/install-card.json");
    let phone = Phone::new(7);
    for route in ROUTES {
        let case = &all[route];
        let card = signed(&case["get"]["reply"]["result"]);
        assert_eq!(card.only_no(), [], "{route}");
        let Some(Facts::Install(install)) = card.facts() else {
            panic!("an automation")
        };
        let texts: Vec<&str> = (install.requests.iter())
            .flat_map(|request| match &request.goes_to {
                Destination::Key { rules, .. } => rules.iter(),
                other => panic!("a key, not {other:?}"),
            })
            .map(|rule| &*rule.text)
            .collect();
        assert_eq!(json!(texts), all["rule_texts"], "{route}");

        let made = card.prepare("install", by(&phone.key()), at(ISSUED));
        let made = made.unwrap();
        let answer = &case["approve"]["answer"]["params"];
        // The desktop on the computer itself has no key and answers without an envelope.
        assert_eq!(
            answer.get("envelope_b64url").is_some(),
            route != "local-desktop"
        );
        if let Some(envelope) = answer.get("envelope_b64url") {
            assert_eq!(made.bytes(), decode(envelope), "{route}");
        }
        let no = without_features(&case["decline"]["answer"]["params"]);
        assert_eq!(card.decline().unwrap(), no);
    }
}

#[test]
fn a_permission_with_ports_is_answered_as_recorded() {
    let all = sample("secret-rule-port-v1/permission-card.json");
    let keys = recorded_keys();
    for route in ROUTES {
        let case = &all[route];
        let card = signed(&case["get"]["reply"]["result"]);
        // It checks the recorded signature over our own bytes.
        let params = &case["approve"]["answer"]["params"];
        answer_as_recorded(&card, params, &keys, FILED).expect("its key is known");
        let no = without_features(&case["decline"]["answer"]["params"]);
        assert_eq!(card.decline().unwrap(), no);
    }
}

/// A Fonso's request carries a port in the same way, on an older computer and on a new one.
#[test]
fn a_fonsos_request_shows_the_port_too() {
    for name in ["agent-secret", "agent-secret-fleet"] {
        let cases = crate::requests::cases("statements.json", "cases");
        let mut says = cases
            .iter()
            .map(|case| parts(&case["statement_b64url"]))
            .find(|says| {
                let is_fleet = says["mode"] == "fleet";
                says["v"].as_str().unwrap().starts_with("ck-secret-use-")
                    && says["use"]["host"].is_string()
                    && is_fleet == name.ends_with("fleet")
            })
            .unwrap_or_else(|| panic!("no {name}"));
        says["use"]["host"] = json!("2001:db8::1");
        says["use"]["path_prefix"] = json!("/v1");
        says["use"]["port"] = json!(8443);
        let card = signed(&card_of_statement(&statement(&says)));
        assert_eq!(card.only_no(), [], "{name}");
        let Some(Facts::SecretUse(asked)) = card.facts() else {
            panic!("a request")
        };
        let Some(phone_signed::Wants::Secret { goes_to, .. }) =
            asked.requests[0].says.as_ref().map(|says| &says.wants)
        else {
            panic!("a saved key")
        };
        let Destination::Key { rules, .. } = goes_to else {
            panic!("a key")
        };
        assert_eq!(rules[0].text, "[2001:db8::1]:8443/v1");
    }
}

/// What the owner refuses to file can't be allowed here either, whoever has served it.
#[test]
fn whatever_the_owner_refuses_leaves_only_the_no() {
    let all = sample("secret-rule-port-v1/refusals.json");
    let mut seen = Vec::new();
    for (name, case) in all.as_object().unwrap() {
        let filed = &case["permission_card"]["params"]["grant"];
        if *filed == Value::Null {
            continue;
        }
        let card = signed(&permission_card(
            &decode(&filed["record_b64url"]),
            &decode(&filed["payload_b64url"]),
            &Names::default(),
        ));
        assert_eq!(card.only_no(), [OnlyNo::Unreadable("payload")], "{name}");
        assert_eq!(card.choices().count(), 0);
        assert!(card.decline().is_some());

        // The same on an automation's card. The owner's error names the statement that is wrong.
        let flow = &case["install_card"]["params"]["flow_install"];
        let entries = flow["secrets"].as_array().unwrap();
        let card = signed(&install_card(&flow["flow_identity"], entries));
        assert_eq!(
            card.only_no(),
            [OnlyNo::Unreadable("statement_b64url")],
            "{name}"
        );
        assert_eq!(card.choices().count(), 0);
        assert!(card.decline().is_some());
        seen.push(name.as_str());
    }
    let expected = [
        "address-in-another-spelling",
        "port-0",
        "port-443",
        "port-443-in-a-rule",
        "port-65536",
        "port-null",
        "port-on-an-origin",
        "port-string",
        "rules-in-wrong-order",
    ];
    seen.sort_unstable();
    assert_eq!(seen, expected);
}
