//! The readers against the recorded answers, and what they refuse.

use mail_page::wire::*;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::recorded::{self, APPLE, FROM_A_PHONE, GMAIL, REGISTRY};

fn typed<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

fn read<T: DeserializeOwned>(value: &Value) -> Result<T, Error> {
    decode(value.to_string().as_bytes())
}

/// Reads an answer as what it is, and returns it unless it's a refusal.
fn replay<T: DeserializeOwned>(reply: &Value, name: &str) -> Option<T> {
    let decoded = read::<T>(reply);
    if let Some(code) = reply["error"]["code"].as_str() {
        let Err(Error::Refused(error)) = decoded else {
            panic!("expected a refusal for {name}");
        };
        assert_eq!(error.code, RefusalCode::from(code.to_owned()));
        None
    } else {
        Some(decoded.unwrap_or_else(|error| panic!("{name}: {error:?}")))
    }
}

fn agrees(request: &Request, want: &Value, part: &str) {
    assert_eq!(request.operation.part, part);
    assert_eq!(want["method"], request.operation.name);
    assert_eq!(serde_json::from_str::<Value>(&request.body).unwrap(), *want);
}

#[test]
fn the_registrys_answers_and_requests_are_read_as_recorded() {
    assert_eq!(agrees_with_the_registry(REGISTRY), 28);
    assert_eq!(agrees_with_the_registry(FROM_A_PHONE), 18);
}

fn agrees_with_the_registry(folder: &str) -> usize {
    let mut count = 0;
    for (name, sample) in recorded::all(folder) {
        // A watch that stands has no answer, only its first notice.
        if sample["reply"].is_null() {
            assert_eq!(sample["frames"][0]["kind"], "resync", "{name}");
        }
        let (asked, reply) = (&sample["request"], &sample["reply"]);
        let params = &asked["params"];
        let request = match asked["method"].as_str().unwrap() {
            "mail.assignments_read" => {
                replay::<Assignments>(reply, &name);
                typed::<Scope>(params).read()
            }
            "mail.assignments_watch" => {
                if !reply.is_null() {
                    replay::<Empty>(reply, &name);
                }
                typed::<Scope>(params).watch()
            }
            "mail.prepare" => {
                if let Some(reply) = replay::<Prepared>(reply, &name) {
                    assert_eq!(reply.change, typed::<Prepare>(params).change);
                }
                typed::<Prepare>(params).request()
            }
            "mail.commit" => {
                replay::<Outcome>(reply, &name);
                typed::<Commit>(params).request()
            }
            "mail.result" => {
                replay::<Outcome>(reply, &name);
                typed::<ResultRequest>(params).request()
            }
            // These are for other parts of CortexKit. No app asks for them.
            "mail.access" | "mail.restrictions" | "mail.restriction_ack" | "mail.active" => {
                continue;
            }
            method => panic!("unexpected {method} in {name}"),
        };
        count += 1;
        agrees(&request, asked, "entorhinal");
    }
    count
}

/// Turning the limit off isn't on a phone. Its reader is here for the page on a computer.
#[test]
fn a_lifted_limit_is_read_on_both_sides_of_its_confirmation() {
    let reply = |name| recorded::registry(name)["reply"].clone();
    let prepared = read::<Prepared>(&reply("prepare-lift-limit")).unwrap();
    assert_eq!(prepared.change, Change::LiftLimit);
    assert!(prepared.needs_presence);
    assert!(prepared.address.is_none());
    for (name, code) in [
        (
            "prepare-lift-limit-assignments-present",
            RefusalCode::AssignmentsPresent,
        ),
        (
            "prepare-lift-limit-not-restricted",
            RefusalCode::NotRestricted,
        ),
        (
            "commit-lift-limit-stale-after-assign-unassign",
            RefusalCode::Changed,
        ),
    ] {
        let Err(Error::Refused(error)) = read::<Empty>(&reply(name)) else {
            panic!("expected a refusal for {name}")
        };
        if code == RefusalCode::AssignmentsPresent {
            assert_eq!(
                error.detail.unwrap().addresses.unwrap(),
                ["billing@example.com"]
            );
        }
        assert_eq!(error.code, code);
    }
    let held = read::<Assignments>(&reply("assignments-read-after-lift-waiting"))
        .unwrap()
        .limit
        .unwrap();
    for name in ["commit-lift-limit", "result-lift-limit-done"] {
        let Outcome::Done {
            change: Completed::LiftLimit { agent_id, limit },
        } = read::<Outcome>(&reply(name)).unwrap()
        else {
            panic!("expected a lift in {name}")
        };
        assert_eq!(agent_id, prepared.agent_id);
        assert!(!limit.restricted);
        assert_eq!(limit.restriction_revision.as_str(), "2");
        assert_eq!(limit.waiting[0].reason, WaitingReason::NotConfirmed);
        assert_eq!(limit.waiting[0].computer_id, held.waiting[0].computer_id);
    }
    assert!(!held.restricted);
    assert_eq!(held.restriction_revision.as_str(), "2");
    let Outcome::Done {
        change:
            Completed::Assignment {
                restriction_revision,
                state,
                ..
            },
    } = read::<Outcome>(&reply("commit-assign-after-lift")).unwrap()
    else {
        panic!("expected a new assignment")
    };
    assert_eq!(restriction_revision.as_str(), "3");
    assert_eq!(state, AssignmentState::Pending);
}

#[test]
fn apple_mails_answers_and_requests_are_read_as_recorded() {
    let source = Provider::AppleMail;
    let mut count = 0;
    for file in ["addresses", "state", "refusals"] {
        for sample in recorded::apple(file) {
            let (asked, reply) = (&sample["request"], &sample["reply"]);
            let name = sample["case"].as_str().unwrap();
            let request = match asked["method"].as_str().unwrap() {
                "mail.source_addresses" => {
                    if let Some(read) = replay::<Addresses>(reply, name) {
                        assert!(!read.left_out && !read.not_yet, "{name}");
                        let rows = reply["result"]["addresses"].as_array().unwrap();
                        assert_eq!(read.addresses.len(), rows.len());
                        let known = |row: &Address| !matches!(row.reason, Some(Reason::Other(_)));
                        assert!(read.addresses.iter().all(known), "{name}");
                    }
                    addresses_request(source)
                }
                "mail.source_state" => {
                    if let Some(read) = replay::<SourceState>(reply, name) {
                        assert!(!matches!(read.state.code, StateCode::Other(_)));
                    }
                    typed::<SourceStateRequest>(&asked["params"]).request(source)
                }
                // The next mail is for Automations. No app asks for it.
                "mail.next_batch" => continue,
                method => panic!("unexpected {method}"),
            };
            count += 1;
            agrees(&request, asked, "cerebellum");
        }
    }
    assert_eq!(count, 11);
    assert!(recorded::folder(APPLE).is_dir());
}

#[test]
fn gmails_answers_and_requests_are_read_as_recorded() {
    let source = Provider::Gmail;
    let mut count = 0;
    for (name, sample) in recorded::all(GMAIL) {
        let asked = &sample["request"];
        let reply = &sample["reply"]["body"];
        let request = match asked["method"].as_str() {
            Some("mail.source_addresses") => {
                assert_eq!(replay::<Addresses>(reply, &name).unwrap().source, source);
                addresses_request(source)
            }
            Some("mail.source_state") => {
                let request = typed::<SourceStateRequest>(&asked["params"]);
                let state = replay::<SourceState>(reply, &name).unwrap();
                assert_eq!(state.assignment_id, request.assignment_id);
                assert_eq!(state.revision, request.revision);
                request.request(source)
            }
            Some("mail.gap_seen") => {
                replay::<GapAcknowledged>(reply, &name).unwrap();
                typed::<GapSeen>(&asked["params"]).request(source)
            }
            // What Automations and a Fonso's own tool ask for.
            _ => continue,
        };
        count += 1;
        agrees(&request, asked, "plexus");
    }
    assert_eq!(count, 11);
}

/// A source whose addresses come with a later version says so in its rows, or for itself when it has none to list.
#[test]
fn a_source_that_gives_no_address_yet_says_so() {
    let read = |result: Value| read::<Addresses>(&json!({ "result": result })).unwrap();
    let row = |can: bool, reason: Value| {
        json!({"address_id": "a".repeat(64), "address": "billing@example.com",
            "account_name": "Office", "can_assign": can, "reason": reason})
    };
    let reply = read(json!({"source": "gmail", "addresses": [row(false, json!("not_yet"))]}));
    assert!(reply.not_yet && !reply.left_out);
    assert_eq!(reply.addresses[0].reason, Some(Reason::NotYet));
    assert!(read(json!({"source": "gmail", "addresses": [], "not_yet": true})).not_yet);
    assert!(!read(json!({"source": "gmail", "addresses": []})).not_yet);
    assert!(!read(json!({"source": "gmail", "addresses": [row(true, Value::Null)]})).not_yet);
}

#[test]
fn an_answer_is_exactly_one_of_a_result_and_a_refusal() {
    for body in [
        r#"{}"#,
        r#"{"result":{},"error":{"code":"oops","message":"oops"}}"#,
        r#"{"error":{"code":"oops"}}"#,
        r#"{"result":null}"#,
        r#"[]"#,
        "",
    ] {
        assert!(
            matches!(decode::<Empty>(body.as_bytes()), Err(Error::Unreadable)),
            "{body}"
        );
    }
    // A member that nobody knows is no reason to refuse an answer.
    for body in [
        r#"{"result":{}}"#,
        r#"{"result":{},"new_member":1}"#,
        r#"{"result":{"new_member":1}}"#,
    ] {
        assert!(decode::<Empty>(body.as_bytes()).is_ok(), "{body}");
    }
    let refused = decode::<Empty>(
        br#"{"error":{"code":"review_ended","message":"","new_member":1,"detail":{"new_member":2}}}"#,
    );
    assert!(
        matches!(refused, Err(Error::Refused(refusal)) if refusal.code == RefusalCode::Expired)
    );
}

#[test]
fn a_counter_is_exact_and_an_unknown_code_stays_unknown() {
    for revision in ["1", "\"-1\"", "\"01\"", "\"18446744073709551616\"", "\"\""] {
        assert!(serde_json::from_str::<Decimal>(revision).is_err());
    }
    let decimal: Decimal = serde_json::from_str("\"18446744073709551615\"").unwrap();
    assert_eq!(
        serde_json::to_value(decimal).unwrap(),
        "18446744073709551615"
    );
    assert_eq!(
        typed::<State>(&json!({"code":"new_kind"})).code,
        StateCode::Other("new_kind".into())
    );
    assert_eq!(
        typed::<Reason>(&json!("new_reason")),
        Reason::Other("new_reason".into())
    );
    assert!(matches!(
        decode::<Empty>(br#"{"error":{"code":"new_error","message":"untrusted"}}"#),
        Err(Error::Refused(Refusal { code: RefusalCode::Other(code), .. })) if code == "new_error"
    ));
}

/// A condition that somebody leaves out because they don't know it would make the rule wider.
#[test]
fn a_rule_is_read_whole_or_not_at_all() {
    for rule in recorded::matching()["invalid_rules"].as_array().unwrap() {
        let read = serde_json::from_value::<Rule>(rule.clone());
        let is_about_form = ["Hi\n", "ADA@EXAMPLE.ORG", "Ada <"]
            .iter()
            .any(|one| rule.to_string().contains(&one.replace('\n', "\\n")));
        // These three are only wrong in what they say about a sender or a subject. The service refuses such a rule before it stores it, so the
        // reader doesn't look for that.
        assert!(
            is_about_form || !read.is_ok_and(|rule| rule.valid()),
            "{rule}"
        );
    }
    assert!(
        serde_json::from_value::<Rule>(json!({"from":["ada@example.org"],"body":"x"})).is_err()
    );
}

#[test]
fn for_all_fonsos_the_request_names_none() {
    for (request, method) in [
        (Scope::default().read(), "mail.assignments_read"),
        (Scope::default().watch(), "mail.assignments_watch"),
    ] {
        agrees(
            &request,
            &json!({"method":method,"params":{}}),
            "entorhinal",
        );
    }
    for source in [Provider::AppleMail, Provider::Gmail] {
        for call in [
            SourceCall::Addresses,
            SourceCall::State,
            SourceCall::Watch,
            SourceCall::GapSeen,
        ] {
            assert_eq!(call.of(source).part, source.module());
        }
    }
}

#[test]
fn nothing_private_is_in_a_debug_of_an_answer() {
    let all = [
        format!(
            "{:?}",
            read::<Addresses>(&recorded::gmail("source-addresses"))
        ),
        format!(
            "{:?}",
            read::<Addresses>(&recorded::apple_reply("addresses", "duplicate-address"))
        ),
        format!(
            "{:?}",
            read::<Assignments>(&recorded::registry("assignments-read")["reply"])
        ),
        format!(
            "{:?}",
            read::<Prepared>(&recorded::registry("prepare-assign")["reply"])
        ),
        format!(
            "{:?}",
            read::<Empty>(&recorded::registry("prepare-lift-limit-assignments-present")["reply"])
        ),
        format!(
            "{:?}",
            read::<Empty>(&json!({"error":{"code":"ada@example.org","message":"ada@example.org"}}))
        ),
    ];
    for text in all {
        assert!(!text.contains('@') && !text.contains("Office"), "{text}");
    }
}
