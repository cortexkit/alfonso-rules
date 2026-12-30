//! A plugin that is turned on for all computers: the recorded permission as it was signed, and everything that a computer could prepare
//! in its place.

use cingulate_grant::{GrantPayload, Name, Names, RecordFacts, permission_lines};
use phone_signed::{
    ChoiceGrant, OnlyNo, OwnFonso, OwnName, Place, PluginAccess, ThisComputer, history_names,
    history_names_of_all, plugin_access, sign_confirmations,
};
use serde_json::{
    Value, json,
    value::{RawValue, to_raw_value},
};
use sha2::{Digest, Sha256};

use crate::recorded::small;
use crate::support::{
    self, FILED, Phone, at, canonical, decode, encode, parts, recorded_keys, served,
};
use phone_signed::{ToolRule, ToolTarget, tool_rule};

const FONSO: &str = "agent_0000000000000001";
const NOTES: &str = "@example/plugin-notes";
const STUDIO: &str = "0000000000000000000000000000000a";
const LAPTOP: &str = "0000000000000000000000000000000b";

fn tool() -> ToolTarget<'static> {
    ToolTarget {
        fonso: "agent_cedar",
        package: "@example/plugin-mail",
        action: "save_note",
    }
}

fn rule_sample(name: &str) -> Value {
    support::sample(&format!("rules-prepare-v1/{name}.json"))
}

#[test]
fn one_tool_rule_uses_the_recorded_container_and_its_own_signing_requirement() {
    let mut result = rule_sample("prepare-tool")["reply"]["result"].take();
    let given = &rule_sample("add-tool")["request"]["params"]["container_b64url"];
    let container = parts(given);
    let key = recorded_keys()
        .remove(container["signer"]["fingerprint"].as_str().unwrap())
        .unwrap();
    result["records"][0]["lines"] = json!(["Allow a different tool"]);
    for (mode, tap) in [("check", false), ("tap", true), ("unknown", false)] {
        result["records"][0]["signing"] = json!(mode);
        let raw = to_raw_value(&result).unwrap();
        let ToolRule::Shared(grant) = tool_rule(&raw, Some(tool()), &on(STUDIO)).unwrap() else {
            panic!("expected a shared permission")
        };
        assert_eq!(grant.takes_a_tap(), tap);
        assert_eq!(
            grant.lines()[0].text,
            "Cedar ‹agent_cedar› may always use save_note with Mail."
        );
        assert_eq!(grant.permission().computers.len(), 2);
        let signing = sign_confirmations(&[*grant], key.fingerprint(), at(FILED + 1_000)).unwrap();
        let published = signing
            .publish(
                &decode(&container["signature"]),
                &key,
                history_names(&raw).as_ref(),
            )
            .unwrap();
        let mut expected = container.clone();
        expected["signature"] = small(&container["signature"]);
        assert_eq!(parts(&json!(published.containers[0])), expected);
        let params: Value = serde_json::from_str(&published.params).unwrap();
        assert_eq!(params["subject_names"], result["subject_names"]);
    }
}

fn tool_with(change: impl FnOnce(&mut Value)) -> Result<ToolRule, OnlyNo> {
    let mut reply = rule_sample("prepare-tool")["reply"]["result"].take();
    let one = &mut reply["records"][0];
    let mut record = parts(&one["record_b64url"]);
    let mut payload = parts(&one["payload_b64url"]);
    change(&mut payload);
    let payload = canonical(&payload);
    record["payload_digest"] = format!("{:x}", Sha256::digest(&payload)).into();
    one["payload_b64url"] = json!(encode(&payload));
    one["record_b64url"] = json!(encode(&canonical(&record)));
    tool_rule(&to_raw_value(&reply).unwrap(), Some(tool()), &on(STUDIO))
}

#[test]
fn a_tool_rule_checks_the_action_even_when_the_payload_and_record_agree() {
    assert!(matches!(tool_with(|_| {}), Ok(ToolRule::Shared(_))));
    for (field, value) in [("label", "Always use a_different_tool"), ("effect", "send")] {
        let changed = tool_with(|payload| payload["rows"][0]["actions"][0][field] = json!(value));
        assert!(changed.is_err(), "{field}");
    }
}

#[test]
fn a_second_fonso_cannot_be_added_to_a_single_tool_permission() {
    let another = tool_with(|payload| {
        let mut extra = payload["rows"][0].clone();
        extra["holder"]["agent_id"] = json!("agent_willow");
        payload["rows"].as_array_mut().unwrap().push(extra);
    });
    assert_eq!(another, Err(OnlyNo::Contradiction("rows")));
}

#[test]
fn one_tool_rule_never_substitutes_another_tool_holder_or_computer() {
    let mut result = rule_sample("prepare-tool")["reply"]["result"].take();
    let raw = to_raw_value(&result).unwrap();
    for target in [
        None,
        Some(ToolTarget {
            fonso: "agent_other",
            ..tool()
        }),
        Some(ToolTarget {
            package: NOTES,
            ..tool()
        }),
        Some(ToolTarget {
            action: "send_note",
            ..tool()
        }),
        Some(ToolTarget {
            action: "*",
            ..tool()
        }),
    ] {
        assert!(tool_rule(&raw, target, &on(STUDIO)).is_err());
    }
    assert!(tool_rule(&raw, Some(tool()), &on("0000000000000000000000000000000c")).is_err());
    result["reason"] = json!("stays_here");
    assert!(tool_rule(&to_raw_value(&result).unwrap(), Some(tool()), &on(STUDIO)).is_err());
}

#[test]
fn a_local_tool_rule_distinguishes_a_delay_from_having_no_other_computer() {
    for (name, expected) in [
        ("prepare-only-this-computer", ToolRule::ThisComputerOnly),
        ("prepare-stays-here", ToolRule::StaysHere { from_ms: None }),
        (
            "prepare-stays-here-until",
            ToolRule::StaysHere {
                from_ms: Some(1_800_000_060_001),
            },
        ),
    ] {
        let raw = to_raw_value(&rule_sample(name)["reply"]["result"]).unwrap();
        assert_eq!(tool_rule(&raw, None, &on(STUDIO)), Ok(expected));
    }
    for bad in [
        json!({"records":[]}),
        json!({"reason":"stays_here"}),
        json!({"records":[],"reason":"stays_here","from_ms":-1}),
        json!({"records":[],"reason":"this_computer_only","from_ms":100}),
    ] {
        assert!(tool_rule(&to_raw_value(&bad).unwrap(), None, &on(STUDIO)).is_err());
    }
}

fn sample(name: &str) -> Value {
    support::sample(&format!("shared-permissions-writing-v1/{name}"))
}

fn on(computer: &str) -> Place {
    Place {
        this_computer: ThisComputer::Known(computer.into()),
        this_vault: None,
        own_names: Vec::new(),
        own_fonsos: vec![OwnFonso {
            agent_id: FONSO.into(),
            name: "Ada".into(),
        }],
    }
}

fn read(replies: &[(&str, &Value)], place: &Place) -> Vec<Result<PluginAccess, OnlyNo>> {
    let raw: Vec<(&str, Box<RawValue>)> = (replies.iter())
        .map(|(package, reply)| (*package, to_raw_value(reply).unwrap()))
        .collect();
    let raw: Vec<(&str, &RawValue)> = raw
        .iter()
        .map(|(package, raw)| (*package, &**raw))
        .collect();
    plugin_access(&raw, FONSO, place)
}

fn one(reply: &Value) -> Result<ChoiceGrant, OnlyNo> {
    match read(&[(NOTES, reply)], &on(STUDIO)).remove(0)? {
        PluginAccess::Shared(grant) => Ok(*grant),
        PluginAccess::OnlyHere => panic!("only on this computer"),
    }
}

/// It has to count on the computer where the person turns it on, and with two of one id nobody can say which that is.
#[test]
fn a_permission_isnt_known_to_count_here_when_another_computer_has_the_same_id() {
    let prepared = &sample("switch-prepare.json")["reply"]["result"];
    let mut place = on(STUDIO);
    let named = |id: &str, name: &str| OwnName {
        machine_id: id.into(),
        name: name.into(),
    };
    place.own_names = vec![named(STUDIO, "studio"), named(LAPTOP, "laptop")];
    assert!(read(&[(NOTES, prepared)], &place)[0].is_ok());
    let nowhere = Place {
        this_computer: ThisComputer::NotKnown,
        ..place.clone()
    };
    place.own_names.push(named(STUDIO, "attic"));
    let refused = read(&[(NOTES, prepared)], &place);
    assert!(refused[0].is_err());
    assert_eq!(refused, read(&[(NOTES, prepared)], &nowhere));
}

#[test]
fn the_recorded_permission_is_signed_as_it_was() {
    let prepared = &sample("switch-prepare.json")["reply"]["result"];
    let mut place = on(STUDIO);
    place.own_names = vec![OwnName {
        machine_id: LAPTOP.into(),
        name: "my laptop".into(),
    }];
    let [Ok(PluginAccess::Shared(grant))] = &read(&[(NOTES, prepared)], &place)[..] else {
        panic!("it can be signed");
    };
    let lines: Vec<&str> = grant.lines().iter().map(|line| &*line.text).collect();
    assert_eq!(
        lines,
        ["Ada may read, and change things after asking you, with Notes (@example)."]
    );
    // The computer calls it Ada, too, and that alone would count for nothing.
    let mut another = place.clone();
    another.own_fonsos[0].name = "Juno".into();
    let [Ok(PluginAccess::Shared(its))] = &read(&[(NOTES, prepared)], &another)[..] else {
        panic!("it can be signed");
    };
    assert!(its.lines()[0].text.starts_with("Juno may "));
    let computers = grant.permission().computers.iter();
    let names: Vec<_> = computers.map(|its| its.name.as_deref()).collect();
    assert_eq!(names, [Some("Studio"), Some("my laptop")]);

    let recorded = &sample("switch-grant.json")["request"]["params"]["container_b64url"];
    let container = parts(recorded);
    let signer = container["signer"]["fingerprint"].as_str().unwrap();
    let key = recorded_keys().remove(signer).unwrap();
    let to_sign =
        sign_confirmations(&[(**grant).clone()], key.fingerprint(), at(FILED + 1_000)).unwrap();
    let names = history_names(&to_raw_value(prepared).unwrap());
    let signature = decode(&container["signature"]);
    let published = (to_sign.publish(&signature, &key, names.as_ref())).unwrap();
    // Every signature has two forms, and a phone writes the smaller one. All else is the same byte for byte.
    let smaller = small(&container["signature"]);
    let text = String::from_utf8(decode(recorded)).unwrap();
    let expected = text.replace(
        container["signature"].as_str().unwrap(),
        smaller.as_str().unwrap(),
    );
    let [made] = &published.containers[..] else {
        panic!("one permission");
    };
    assert_eq!(
        String::from_utf8(decode(&made.as_str().into())).unwrap(),
        expected
    );
    let params: Value = serde_json::from_str(&published.params).unwrap();
    assert_eq!(
        params,
        json!({"containers_b64url": [made], "subject_names": prepared["subject_names"]})
    );
    assert!(!format!("{published:?}").contains(made.as_str()));
}

#[test]
fn a_computer_without_others_has_nothing_to_sign() {
    let prepared = &sample("switch-prepare-only-this-computer.json")["reply"]["result"];
    assert_eq!(
        read(&[(NOTES, prepared)], &on(STUDIO)),
        [Ok(PluginAccess::OnlyHere)]
    );
    // For another reason nobody can say what it would be.
    for reply in [
        json!({"records": []}),
        json!({"records": [], "reason": "tomorrow"}),
        json!({"reason": "this_computer_only"}),
        json!({}),
    ] {
        assert!(read(&[(NOTES, &reply)], &on(STUDIO))[0].is_err(), "{reply}");
    }
}

fn names() -> Names {
    let named = |id: &str, name: &str, source: &str| {
        let name = Name {
            name: name.into(),
            source: source.into(),
        };
        (id.to_owned(), name)
    };
    Names {
        computers: [
            named(STUDIO, "Studio", "paired"),
            named(LAPTOP, "Laptop", "paired"),
        ]
        .into(),
        agents: [named(FONSO, "Ada", "directory")].into(),
        subjects: [named(NOTES, "Notes (@example)", "guard")].into(),
        ..Names::default()
    }
}

/// The recorded permission with something else in it, and everything around it as a computer would make it for that.
fn prepared(change: impl Fn(&mut Value, &mut Value)) -> Value {
    let mut reply = sample("switch-prepare.json")["reply"]["result"].clone();
    let old = &reply["records"][0];
    let mut record = parts(&old["record_b64url"]);
    let mut payload = parts(&old["payload_b64url"]);
    change(&mut record, &mut payload);
    let computers: Vec<String> = serde_json::from_value(payload["computers"].clone()).unwrap();
    let payload = canonical(&payload);
    record["payload_digest"] = format!("{:x}", Sha256::digest(&payload)).into();
    let mut one = served(&encode(&canonical(&record)), &encode(&payload), &names());
    let read = GrantPayload::decode(
        &payload,
        RecordFacts {
            id: record["id"].as_str().unwrap(),
            computers: &computers,
            payload_digest: record["payload_digest"].as_str().unwrap(),
            issued_at_ms: record["issued_at_ms"].as_i64().unwrap(),
        },
    );
    one["lines"] =
        json!(read.map_or_else(|_| Vec::new(), |read| permission_lines(&read, &names())));
    one["signing"] = "check".into();
    reply["records"] = json!([one]);
    reply
}

#[test]
fn a_permission_that_is_not_what_was_pressed_on_is_never_signed() {
    one(&prepared(|_, _| {})).unwrap();
    let both = |record: &mut Value, payload: &mut Value, member: &str, value: Value| {
        record[member] = value.clone();
        payload[member] = value;
    };
    for (reply, what) in [
        (
            prepared(|_, payload| {
                payload["rows"][0]["holder"]["agent_id"] = "agent_0000000000000002".into();
            }),
            "holder",
        ),
        (
            prepared(|_, payload| {
                payload["rows"][0]["subject"]["id"] = "@example/plugin-mail".into();
            }),
            "subject",
        ),
        (
            prepared(|_, payload| {
                let mut more = payload["rows"][0].clone();
                more["holder"]["agent_id"] = "agent_0000000000000002".into();
                payload["rows"].as_array_mut().unwrap().push(more);
            }),
            "rows",
        ),
        (
            prepared(|record, payload| both(record, payload, "computers", json!([LAPTOP]))),
            "computers",
        ),
        (
            prepared(|_, payload| payload["expires_at_ms"] = (FILED + 3_600_000).into()),
            "expires_at_ms",
        ),
        (
            prepared(|_, payload| payload["replaces"] = json!(["0".repeat(32)])),
            "replaces",
        ),
        (
            prepared(|record, payload| both(record, payload, "issuer", "cerebellum".into())),
            "issuer",
        ),
    ] {
        assert_eq!(one(&reply), Err(OnlyNo::Contradiction(what)), "{what}");
    }

    // With the Fonso's workers it's more than the Fonso. The library itself doesn't take that for a plugin.
    let workers = prepared(|_, payload| payload["rows"][0]["holder"]["workers"] = true.into());
    assert_eq!(one(&workers), Err(OnlyNo::Unreadable("payload")));

    // The computer's own words about it are never shown, so they can be others.
    let good = prepared(|_, _| {});
    let mut lines = good.clone();
    lines["records"][0]["lines"][0] = "Ada may read with Notes (@example).".into();
    let mut card = good.clone();
    card["records"][0]["card"]["rows"][0]["changes"] = json!([]);
    for reply in [lines, card] {
        assert_eq!(one(&reply), one(&good));
    }
    let mut twice = good.clone();
    let its = twice["records"][0].clone();
    twice["records"].as_array_mut().unwrap().push(its);
    assert_eq!(one(&twice), Err(OnlyNo::Contradiction("records")));
    let mut unknown = good.clone();
    unknown["records"][0]["also"] = "something".into();
    assert_eq!(one(&unknown), Err(OnlyNo::Unreadable("records")));
    // Nobody knows whether it would count where the person turns it on.
    let nowhere = Place::default();
    assert_eq!(
        read(&[(NOTES, &good)], &nowhere),
        [Err(OnlyNo::Contradiction("computers"))]
    );
}

/// A wrong one costs only itself, and the others go under one signature.
#[test]
fn several_plugins_are_signed_together() {
    let another = |package: &'static str, digit: &str| {
        let id = digit.repeat(32);
        prepared(move |record, payload| {
            record["id"] = id.clone().into();
            payload["grant_id"] = id.clone().into();
            payload["rows"][0]["subject"]["id"] = package.into();
        })
    };
    let (notes, mail) = (prepared(|_, _| {}), another("@example/plugin-mail", "4"));
    let only_here = json!({"records": [], "reason": "this_computer_only"});
    let replies = [
        ("@example/plugin-old", &only_here),
        (NOTES, &notes),
        ("@example/plugin-tasks", &mail),
        ("@example/plugin-mail", &mail),
    ];
    let all = read(&replies, &on(STUDIO));
    let [
        Ok(PluginAccess::OnlyHere),
        Ok(PluginAccess::Shared(first)),
        Err(OnlyNo::Contradiction("subject")),
        Ok(PluginAccess::Shared(second)),
    ] = &all[..]
    else {
        panic!("{all:?}");
    };
    let grants = [(**first).clone(), (**second).clone()];
    let phone = Phone::new(7);
    let to_sign = sign_confirmations(&grants, &phone.key(), at(FILED + 1_000)).unwrap();
    let signature = phone.sign(to_sign.bytes());
    let raw = [&notes, &mail].map(|reply| to_raw_value(reply).unwrap());
    let names = history_names_of_all(raw.iter().map(|raw| &**raw));
    let published = (to_sign.publish(&signature, &phone.public(), names.as_ref())).unwrap();
    let packages: Vec<Value> = (published.containers.iter())
        .map(|its| parts(&parts(&its.as_str().into())["payload"]))
        .map(|payload| payload["rows"][0]["subject"]["id"].clone())
        .collect();
    assert_eq!(packages, [NOTES, "@example/plugin-mail"]);
    let params: Value = serde_json::from_str(&published.params).unwrap();
    assert_eq!(params["containers_b64url"], json!(published.containers));

    let mut elsewhere = mail.clone();
    let mut record = parts(&elsewhere["records"][0]["record_b64url"]);
    record["fleet_id"] = "fleet-other".into();
    elsewhere["records"][0]["record_b64url"] = encode(&canonical(&record));
    let replies = [(NOTES, &notes), ("@example/plugin-mail", &elsewhere)];
    let wrong = Err(OnlyNo::Contradiction("fleet_id"));
    assert_eq!(read(&replies, &on(STUDIO)), [wrong.clone(), wrong]);
}

/// A single map goes back as it came. Several become one, without those that the computer doesn't want back.
#[test]
fn the_names_of_several_answers_become_one_map() {
    let raw = |text: &str| RawValue::from_string(text.to_owned()).unwrap();
    let with = |names: &str| {
        raw(&format!(
            r#"{{"publish_accepts":["subject_names"],"subject_names":{names}}}"#
        ))
    };
    let grants = [one(&prepared(|_, _| {})).unwrap()];
    let phone = Phone::new(7);
    let to_sign = sign_confirmations(&grants, &phone.key(), at(FILED)).unwrap();
    let signature = phone.sign(to_sign.bytes());
    let sent = |replies: &[Box<RawValue>]| {
        let names = history_names_of_all(replies.iter().map(|raw| &**raw));
        let published = to_sign.publish(&signature, &phone.public(), names.as_ref());
        let params = published.unwrap().params;
        let at = params.find(",\"subject_names\":");
        at.map(|at| params[at + 17..params.len() - 1].to_owned())
    };
    let (first, second) = (
        with(r#"{ "b" : "Gm\u0061il" }"#),
        with(r#"{"a":"Notes","b":"Mail"}"#),
    );
    let unwanted = raw(r#"{"subject_names":{"c":"Tasks"}}"#);
    assert_eq!(sent(&[]), None);
    assert_eq!(
        sent(&[unwanted.clone(), first.clone()]).as_deref(),
        Some(r#"{ "b" : "Gm\u0061il" }"#)
    );
    assert_eq!(
        sent(&[first, second, unwanted]).as_deref(),
        Some(r#"{"a":"Notes","b":"Gmail"}"#)
    );
    let long = |id: &str| with(&format!(r#"{{"{id}":"{}"}}"#, "x".repeat(40_000)));
    assert_eq!(sent(&[long("a"), long("b")]), None);
}
