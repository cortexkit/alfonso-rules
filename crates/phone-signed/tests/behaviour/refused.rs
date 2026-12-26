//! Cards that can only be declined, one reason at a time.

use cingulate_grant::Names;
use phone_signed::{
    Applies, Compared, Computer, Facts, Holder, OnlyNo, OwnName, Place, Reading, RunsOn,
    SignedCard, Source, ThisComputer, Value as Shown, read,
};
use serde_json::{Value, json, value::to_raw_value};

use crate::support::{
    FILED, MINUTE, Phone, alternatives_card, at, bare, canonical, decode, encode, item, parts,
    permission_card, record_for, sample, settings_card, signed, statement,
};

/// The no is always there, whatever the card is like, and nothing can be signed.
fn only_no(card: &Value) -> Vec<OnlyNo> {
    let card = signed(card);
    assert!(!card.only_no().is_empty(), "it can be allowed");
    assert_eq!(card.choices().count(), 0);
    for choice in ["approve", "install", "once"] {
        assert!(
            card.prepare(choice, bare(&Phone::new(7).key()), at(FILED))
                .is_err()
        );
        assert_eq!(card.timing(choice, at(FILED)), None);
    }
    card.only_no().to_vec()
}

fn choice_card() -> Value {
    sample("grant-card-alternatives-v1/cases.json")["served"]["get"]["reply"]["result"].clone()
}

fn install_card() -> Value {
    sample("flow-install-grants-v1/two-keys.json")["routes"]["paired-phone"]["get"]["reply"]["result"].clone()
}

fn bot_card() -> Value {
    let cases = sample("grant-card-v2.3/cases.json");
    let case = (cases["cases"].as_array().unwrap().iter())
        .find(|case| case["case"] == "use-one-repository");
    case.unwrap()["get"]["reply"]["result"].clone()
}

fn put(card: &Value, path: &str, value: Value) -> Value {
    let mut card = card.clone();
    let (parent, name) = path.rsplit_once('/').unwrap();
    match card.pointer_mut(parent).unwrap() {
        Value::Object(members) => {
            members.insert(name.to_owned(), value);
        }
        Value::Array(entries) => entries[name.parse::<usize>().unwrap()] = value,
        _ => panic!("nothing can be put there"),
    }
    card
}

/// What Approvals refuses when the vault files it, served all the same. The phone must not depend on Approvals.
#[test]
fn no_refused_filing_of_a_choice_can_be_allowed() {
    // These four are about the time and can be read. Signing them is another matter.
    let about_time = [
        "expired-record",
        "expiry-after-record",
        "expiry-after-local-statement",
        "local-statement-expired",
    ];
    let mut looked_at = 0;
    let mut allowed: Vec<String> = Vec::new();
    for case in sample("grant-card-alternatives-v1/cases.json")["filing_refusals"]
        .as_array()
        .unwrap()
    {
        let name = case["case"].as_str().unwrap();
        let grant = &case["exchange"]["params"]["grant"];
        // A batch is somebody else's, and a card without any part isn't one with a choice.
        if about_time.contains(&name) || grant.get("records").is_some() {
            continue;
        }
        let mut card = alternatives_card(grant);
        // The options are what the card would need. So nothing but its content can be the reason.
        if grant.get("alternatives").is_none() {
            card["grant"] = grant.clone();
        }
        let why = signed(&card).only_no().to_vec();
        assert!(
            why != [OnlyNo::Choices],
            "{name} is refused only for its options"
        );
        if why.is_empty() {
            allowed.push(name.to_owned());
        }
        looked_at += 1;
    }
    assert!(looked_at >= 38, "{looked_at}");
    assert_eq!(allowed, [""; 0]);
}

/// The page is made from the bytes. A newer computer may draw them in other words, and that takes no yes away.
#[test]
fn what_the_computer_has_drawn_never_refuses_a_card() {
    let same = |before: &Value, after: &Value| {
        let (before, after) = (signed(before), signed(after));
        assert_eq!(after.only_no(), []);
        assert_eq!(after.facts(), before.facts());
        assert_eq!(after.choices().count(), before.choices().count());
    };
    let line = "/grant/card/rows/0/subject/name";
    // A secret's id is its name, and no other one counts.
    let secret = "/grant/alternatives/1/card/rows/0/subject/name";
    same(
        &choice_card(),
        &put(&choice_card(), secret, json!("Secret other")),
    );
    let (bot, install) = (bot_card(), install_card());
    for changed in [
        put(&bot, "/grant/card/title", json!("Allow it?")),
        // A member that nobody knows yet.
        put(&bot, "/grant/card/note", json!("harmless")),
        put(&bot, "/grant/card/rows/0/reads", json!(["Something else"])),
        put(&bot, "/grant/card/expires_at_ms", json!(7)),
    ] {
        same(&bot, &changed);
    }
    let rows = "/flowInstall/secrets/0/grant/rows/0";
    for (member, value) in [
        ("subject/destination_line", json!("Sent nowhere")),
        ("sends", json!(["Something else"])),
        ("row_key", json!("another")),
    ] {
        same(&install, &put(&install, &format!("{rows}/{member}"), value));
    }
    // A bot's name isn't signed, and another one is only another name.
    let named = put(&bot, line, json!("cedar-bot"));
    let named = put(
        &named,
        "/grant/card/rows/0/subject/name_source",
        json!("guard"),
    );
    assert_eq!(signed(&named).only_no(), []);
}

/// Approvals takes such a card only from the service that guards the thing. One that comes from elsewhere all the same can be
/// read and declined.
#[test]
fn only_the_service_that_guards_a_thing_may_ask_for_it() {
    use OnlyNo::{Choices, Contradiction, UnknownWord};
    let batch = sample("grant-card-batch-v2/six-records.json");
    let batch = &batch.pointer("/get/reply");
    let cards = [Some(&bot_card()), Some(&choice_card()), *batch].map(|card| card.unwrap().clone());
    for card in &cards {
        assert_eq!(signed(card).only_no(), []);
        for (path, value, why) in [
            (
                "/requesterLabel",
                json!("reserved:aft"),
                Contradiction("requesterLabel"),
            ),
            (
                "/requesterLabel",
                json!("claustrum"),
                Contradiction("requesterLabel"),
            ),
            (
                "/requesterLabel",
                Value::Null,
                Contradiction("requesterLabel"),
            ),
            (
                "/target",
                json!({"kind": "command", "label": "Grant"}),
                Contradiction("target"),
            ),
            ("/default", json!("approve"), Choices),
            ("/default", Value::Null, Choices),
        ] {
            assert_eq!(only_no(&put(card, path, value)), [why], "{path}");
        }
    }
    // A service that may ask for nothing doesn't become one that may by saying its own name in both places.
    let case = sample("grant-secrets-v1/valid.json")["cases"][0].clone();
    let payload = case["payload_utf8"].as_str().unwrap();
    let payload = payload.replace("\"issuer\":\"claustrum\"", "\"issuer\":\"aft\"");
    let record = record_for(payload.as_bytes(), FILED - 1_000, FILED + MINUTE);
    let card = permission_card(&record, payload.as_bytes(), &Names::default());
    assert_eq!(card["requesterLabel"], "reserved:aft");
    assert_eq!(only_no(&card), [UnknownWord("issuer")]);
}

#[test]
fn options_that_do_not_fit_leave_only_the_no() {
    let card = choice_card();
    let options = card["options"].as_array().unwrap().clone();
    let with_options = |options: Vec<Value>| put(&card, "/options", options.into());
    // The same in another order is the same.
    let mut turned = options.clone();
    turned.reverse();
    assert_eq!(signed(&with_options(turned)).only_no(), []);
    // One is missing, one is there twice, one more.
    assert_eq!(
        only_no(&with_options(options[1..].to_vec())),
        [OnlyNo::Choices]
    );
    let mut twice = options.clone();
    twice[0] = options[1].clone();
    assert_eq!(only_no(&with_options(twice)), [OnlyNo::Choices]);
    let mut more = options.clone();
    more.push(json!({"id": "forever", "label": "Forever", "effect": "grant"}));
    assert_eq!(only_no(&with_options(more)), [OnlyNo::Choices]);
    // One says something else than what would be signed.
    for (path, value) in [
        ("/options/2/duration", json!("lasting")),
        ("/options/3/workers", json!(true)),
        ("/options/2/grant_id", json!("23".repeat(16))),
        ("/options/0/grant_id", json!("23".repeat(16))),
        ("/options/0/effect", json!("bless")),
    ] {
        assert_eq!(
            only_no(&put(&card, path, value)),
            [OnlyNo::Choices],
            "{path}"
        );
    }
    // A member that nobody knows says nothing about what is signed.
    assert_eq!(
        signed(&put(&card, "/options/0/hint", json!("new"))).only_no(),
        []
    );
}

#[test]
fn everything_that_a_card_can_have_goes_under_one_signature() {
    let card = install_card();
    let one = &card["flowInstall"]["secrets"][0];
    let payload: Value = serde_json::from_slice(&decode(&one["grant"]["payload_b64url"])).unwrap();
    let install = |count: usize| {
        let secrets: Vec<Value> = (0..count)
            .map(|number| {
                let mut payload = payload.clone();
                payload["grant_id"] = format!("{number:032x}").into();
                payload["rows"][0]["subject"]["id"] = format!("key-{number}").into();
                let payload = canonical(&payload);
                let record = record_for(&payload, FILED - 1_000, FILED + MINUTE);
                let mut rows = one["grant"]["rows"].clone();
                let row = &mut rows[0];
                row["subject"]["id"] = format!("key-{number}").into();
                row["subject"]["name"] = format!("Secret key-{number}").into();
                row["row_key"] = row["row_key"].as_str().unwrap().replace("github-token", &format!("key-{number}")).into();
                json!({
                    "request_id": format!("01HF7YAT0000000000000009{number:02}"),
                    "grant": {"record_b64url": encode(&record), "payload_b64url": encode(&payload), "rows": rows},
                })
            })
            .collect();
        put(&card, "/flowInstall/secrets", secrets.into())
    };
    let most = signed(&install(16));
    assert_eq!(most.only_no(), []);
    let Some(Facts::Install(facts)) = most.facts().cloned() else {
        panic!("an install")
    };
    assert_eq!(facts.permissions.len(), 16);
    // Nobody serves an automation with more parts, so such a card isn't believed at all. One signature could be over 32.
    assert_eq!(only_no(&install(17)), [OnlyNo::Unreadable("secrets")]);
    assert_eq!(
        (phone_signed::MAX_THINGS, phone_signed::MAX_PICKED),
        (32, 64)
    );

    // An envelope beside them is one more in the same list.
    let statements = sample("vault-statements-v1.1/statements.json");
    let connection = (statements["cases"].as_array().unwrap().iter())
        .find(|case| case["name"] == "flow-connect-v2")
        .unwrap();
    let mut connection = parts(&connection["statement_b64url"]);
    connection["flow"] = card["flowInstall"]["flow_identity"].clone();
    connection["request_expires_at_ms"] = json!(FILED + MINUTE);
    let with_envelope = |count: usize| {
        let mut card = install(count);
        let entries = card["flowInstall"]["secrets"].as_array_mut().unwrap();
        entries.push(item(&statement(&connection)));
        card
    };
    let card = signed(&with_envelope(15));
    assert_eq!(card.only_no(), []);
    let phone = Phone::new(7);
    let made = card
        .prepare("install", bare(&phone.key()), at(FILED))
        .unwrap();
    let list: Value = serde_json::from_slice(made.bytes()).unwrap();
    assert_eq!(list["digests"].as_array().unwrap().len(), 16);
}

#[test]
fn an_install_is_about_one_automation_and_nothing_else() {
    let card = install_card();
    for (path, value) in [
        ("/flowInstall/flow_identity/version", json!(8)),
        ("/flowInstall/flow_identity/install_id", json!("install-B")),
        ("/flowInstall/flow_identity/more", json!(1)),
        ("/flowInstall/code_hash", json!("00".repeat(32))),
        ("/flowInstall/version", json!("7")),
        ("/flowInstall/flow_id", json!("other")),
    ] {
        assert_eq!(
            only_no(&put(&card, path, value)),
            [OnlyNo::Contradiction("flow_identity")],
            "{path}"
        );
    }
    let first = card["flowInstall"]["secrets"][0].clone();
    assert_eq!(
        only_no(&put(&card, "/flowInstall/secrets/1", first)),
        [OnlyNo::Contradiction("secrets")]
    );
    assert_eq!(
        only_no(&put(&card, "/flowInstall/secrets/0/note", json!("x"))),
        [OnlyNo::Unreadable("secrets")]
    );
    assert_eq!(
        only_no(&put(&card, "/flowInstall/secrets", json!([]))),
        [OnlyNo::Unreadable("secrets")]
    );
}

fn read_at(card: &Value, place: &Place) -> SignedCard {
    match read(&to_raw_value(card).unwrap(), place) {
        Reading::Here(card) => *card,
        Reading::NotHere(why) => panic!("{why:?}"),
    }
}

#[test]
fn an_automation_has_to_run_on_the_computer_that_asks() {
    let id = "1".to_owned() + &"0".repeat(31);
    let named = |name: &str| OwnName {
        machine_id: id.clone(),
        name: name.to_owned(),
    };
    let among = |this_computer, own_names| {
        let card = read_at(
            &install_card(),
            &Place {
                this_computer,
                this_vault: None,
                own_names,
                own_fonsos: Vec::new(),
            },
        );
        let Some(Facts::Install(install)) = card.facts() else {
            panic!("an install")
        };
        (install.runs_on.clone(), card.only_no().to_vec())
    };
    let at_computer = |this_computer| among(this_computer, Vec::new());
    assert_eq!(
        at_computer(ThisComputer::Known(id.clone())),
        (RunsOn::ThisComputer, Vec::new())
    );
    // It's certain only as long as no other paired computer says that this is its id.
    let names = vec![named("studio")];
    assert_eq!(
        among(ThisComputer::Known(id.clone()), names).0,
        RunsOn::ThisComputer
    );
    let names = vec![named("studio"), named("attic")];
    assert_eq!(
        among(ThisComputer::Known(id.clone()), names),
        (RunsOn::NotKnown, Vec::new())
    );
    assert_eq!(
        at_computer(ThisComputer::NotKnown),
        (RunsOn::NotKnown, Vec::new())
    );
    let other = ThisComputer::Known("2".repeat(32));
    assert_eq!(
        at_computer(other),
        (RunsOn::OtherComputer, vec![OnlyNo::OtherComputer])
    );
}

#[test]
fn what_a_signature_cannot_replace_leaves_only_the_no() {
    for (name, value) in [
        ("requirePresence", json!(true)),
        ("cardPicks", json!({"sections": []})),
        ("inputs", json!([])),
        ("transientPreview", json!({"label": "Draft", "bytes": 3})),
    ] {
        let card = put(&install_card(), &format!("/{name}"), value);
        assert_eq!(only_no(&card), [OnlyNo::NeedsMore], "{name}");
    }
    let card = put(&install_card(), "/options/0/require_presence", json!(true));
    assert_eq!(only_no(&card), [OnlyNo::NeedsMore]);
    assert_eq!(
        signed(&put(&install_card(), "/requirePresence", json!(false))).only_no(),
        []
    );
}

/// A permission whose rows, record or picture of it is `change`d.
fn garden(change: impl FnOnce(&mut Value)) -> Value {
    let mut payload = json!({
        "kind": "grant-payload/v1", "grant_id": "a1".repeat(16), "issuer": "plexus", "decision": "use",
        "computers": ["10".repeat(16)], "expires_at_ms": null, "replaces": [],
        "rows": [{
            "holder": {"kind": "project", "project_root": "/garden"},
            "subject": {"kind": "connection", "id": "calendar"},
            "actions": [{"id": "read", "definition_digest": "00".repeat(32), "label": "Read it", "effect": "read"}],
        }],
    });
    change(&mut payload);
    let payload = canonical(&payload);
    permission_card(
        &record_for(&payload, FILED, FILED + MINUTE),
        &payload,
        &Names::default(),
    )
}

/// The owner's library lets such characters pass in some places. The page still shows all of the card, and each of them
/// written out, so that the person sees why there's only the no.
#[test]
fn characters_that_nobody_sees_are_written_out_and_leave_only_the_no() {
    assert_eq!(signed(&garden(|_| ())).only_no(), []);
    let row = |card: &Value| {
        assert_eq!(only_no(card), [OnlyNo::HiddenCharacters]);
        match signed(card).facts() {
            Some(Facts::Permission(permission)) => permission.rows[0].clone(),
            _ => panic!("a permission"),
        }
    };
    let folder =
        garden(|rows| rows["rows"][0]["holder"]["project_root"] = "/gar\u{202e}den".into());
    let Holder::Project(folder) = row(&folder).holder else {
        panic!("a project")
    };
    assert_eq!(folder.id, "/gar⟨U+202E⟩den");
    let label = garden(|rows| rows["rows"][0]["actions"][0]["label"] = "Read\u{200b} it".into());
    assert_eq!(row(&label).abilities[0].label, "Read⟨U+200B⟩ it");

    let path = change_of("path", json!("/bright\u{2060}ness\n"));
    assert_eq!(only_no(&path), [OnlyNo::HiddenCharacters]);
    let value = change_of("new", json!({"na\u{ad}me": ["\u{3164}"]}));
    assert_eq!(only_no(&value), [OnlyNo::HiddenCharacters]);
    let change = |card: &Value| match signed(card).facts() {
        Some(Facts::Settings(settings)) => settings.changes[0].clone(),
        _ => panic!("settings"),
    };
    assert_eq!(change(&path).path, "/bright⟨U+2060⟩ness⟨U+000A⟩");
    let text = Shown::List(vec![Shown::Text("⟨U+3164⟩".to_owned())]);
    assert_eq!(
        change(&value).new,
        Shown::Object(vec![("na⟨U+00AD⟩me".to_owned(), text)])
    );
}

#[test]
fn a_frame_that_no_guard_would_take_leaves_only_the_no() {
    let card = garden(|_| ());
    let payload = decode(&card["grant"]["payload_b64url"]);
    let mut record: Value =
        serde_json::from_slice(&decode(&card["grant"]["record_b64url"])).unwrap();
    let with = |record: &Value| permission_card(&canonical(record), &payload, &Names::default());
    let week = 7 * 24 * 60 * MINUTE;
    record["deliver_until_ms"] = (FILED + week).into();
    assert_eq!(signed(&with(&record)).only_no(), []);
    record["deliver_until_ms"] = (FILED + week + 1).into();
    assert_eq!(
        only_no(&with(&record)),
        [OnlyNo::Contradiction("deliver_until_ms")]
    );
    record["deliver_until_ms"] = (FILED + MINUTE).into();
    record["issuer"] = "claustrum".into();
    assert_eq!(only_no(&with(&record)), [OnlyNo::Contradiction("issuer")]);
}

fn bot_computer(card: &Value, place: &Place) -> Computer {
    let card = read_at(card, place);
    assert_eq!(card.only_no(), []);
    match card.facts() {
        Some(Facts::Permission(permission)) => permission.computers[0].clone(),
        _ => panic!("a permission"),
    }
}

#[test]
fn this_phones_own_name_for_a_computer_wins() {
    let card = bot_card();
    let id = card["grant"]["card"]["computers"][0]["machine_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let place = |name: &str| Place {
        this_computer: ThisComputer::NotKnown,
        this_vault: None,
        own_names: vec![OwnName {
            machine_id: id.clone(),
            name: name.to_owned(),
        }],
        own_fonsos: Vec::new(),
    };
    let own = bot_computer(&card, &place("studio"));
    assert_eq!(
        (own.name.as_deref(), own.named_by.as_str()),
        (Some("studio"), "this phone")
    );
    let served = bot_computer(&card, &place("\u{200b}"));
    assert_ne!(served.named_by, "this phone");
}

#[test]
fn a_name_that_cannot_be_read_or_looks_like_another_shows_the_id() {
    let served = |name: &str| {
        let card = garden(|_| ());
        let payload = decode(&card["grant"]["payload_b64url"]);
        let mut names = Names::default();
        let name = cingulate_grant::Name {
            name: name.to_owned(),
            source: "directory".to_owned(),
        };
        names.projects.insert("/garden".to_owned(), name);
        let card = signed(&permission_card(
            &decode(&card["grant"]["record_b64url"]),
            &payload,
            &names,
        ));
        assert_eq!(card.only_no(), []);
        let Some(Facts::Permission(permission)) = card.facts() else {
            panic!("a permission")
        };
        match &permission.rows[0].holder {
            Holder::Project(named) => (named.name.clone(), named.needs_id),
            _ => panic!("a project"),
        }
    };
    assert_eq!(served("Garden"), (Some("Garden".to_owned()), true));
    // Names aren't signed. So a bad one costs the name and not the yes.
    assert_eq!(served("Gar\u{202e}den"), (None, true));
    assert_eq!(served("  "), (None, true));
    assert_eq!(
        served("Ge\u{301}rard"),
        (Some("Ge\u{301}rard".to_owned()), true)
    );
}

fn plan(more: Value) -> Value {
    let mut plan = json!({
        "plan_digest": "sha256:ab", "base_revision": "7",
        "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null},
        "changes": [{
            "module_id": "lamp", "path": "/brightness", "old": 1, "new": 4,
            "old_source": "default", "new_source": "user", "apply": "live",
        }],
    });
    plan.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    plan
}

fn change_of(name: &str, value: Value) -> Value {
    let mut plan = plan(json!({}));
    plan["changes"][0][name] = value;
    settings_card(&plan)
}

#[test]
fn an_unknown_word_is_shown_and_leaves_only_the_no() {
    let first = |card: &Value| match signed(card).facts() {
        Some(Facts::Settings(settings)) => settings.changes[0].clone(),
        _ => panic!("settings"),
    };
    let when = change_of("apply", json!("at_midnight"));
    assert_eq!(only_no(&when), [OnlyNo::UnknownWord("apply")]);
    assert_eq!(
        first(&when).applies,
        Applies::Other("at_midnight".to_owned())
    );
    let from = change_of("new_source", json!("somebody"));
    assert_eq!(only_no(&from), [OnlyNo::UnknownWord("source")]);
    assert_eq!(
        first(&from).new_source,
        Source::Other("somebody".to_owned())
    );
}

#[test]
fn a_value_that_nobody_can_compare_leaves_only_the_no() {
    let hidden = |digit: &str| json!({"kind": "redacted", "digest": format!("sha256:{}", digit.repeat(64)), "redacted": true});
    let compared = |old: Value, new: Value| {
        let mut plan = plan(json!({}));
        plan["changes"][0]["old"] = old;
        plan["changes"][0]["new"] = new;
        let card = signed(&settings_card(&plan));
        let Some(Facts::Settings(settings)) = card.facts() else {
            panic!("settings")
        };
        (settings.changes[0].compared, card.only_no().to_vec())
    };
    assert_eq!(
        compared(hidden("a"), hidden("b")),
        (Compared::Changed, Vec::new())
    );
    assert_eq!(
        compared(hidden("a"), hidden("a")),
        (Compared::Same, Vec::new())
    );
    let unknown = (Compared::NotKnown, vec![OnlyNo::HiddenValue]);
    assert_eq!(compared(json!(1), json!({"redacted": true})), unknown);
    assert_eq!(
        compared(json!({"deep": [{"redacted": true}]}), json!(1)),
        unknown
    );
    let mut almost = hidden("a");
    almost["digest"] = "sha256:short".into();
    assert_eq!(compared(almost, hidden("b")), unknown);
    // A number that an ordinary reader would round is shown in its own digits.
    let (long, longer): (Value, Value) = (
        json!(9_007_199_254_740_993_u64),
        json!(9_007_199_254_740_992_u64),
    );
    assert_eq!(compared(long, longer), (Compared::Changed, Vec::new()));
}

#[test]
fn a_part_of_a_plan_that_cannot_be_read_leaves_only_the_no() {
    let unreadable = |part| vec![OnlyNo::Unreadable(part)];
    let file = |file: &str| {
        json!([{
            "module_id": "lamp", "operation": "adopt", "scope": "project", "scope_id": "p", "folder": "/f", "file": file,
        }])
    };
    let module = json!({
        "module_id": "lamp", "transition": "at_midnight", "whole_generation": true, "waits_for_next_start": false,
        "waits_for_daemon_restart": false, "deferred_live_fields": [], "explanation": "x",
    });
    let apply = |more: Value| {
        let mut apply =
            json!({"operation": "change", "rollback_to": null, "modules": [], "review": null});
        apply
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!({"apply": apply})
    };
    for (more, part) in [
        (apply(json!({"modules": [module]})), "apply"),
        (apply(json!({"rollback_to": "6"})), "apply"),
        (apply(json!({"rollback_programs": []})), "apply"),
        (
            apply(json!({"review": {"supervisor_reconcile": false}})),
            "apply",
        ),
        (
            json!({"affected_projects": ["p", "p"]}),
            "affected_projects",
        ),
        (json!({"affected_projects": null}), "affected_projects"),
        (json!({"files": []}), "files"),
        (json!({"files": file("../a")}), "files"),
        (json!({"files": file("/a")}), "files"),
        (json!({"files": file("c:\\a")}), "files"),
        (json!({"files": file("a\\..\\b")}), "files"),
        (
            json!({"safety_level": {"old": "open", "new": "custom"}}),
            "safety_level",
        ),
        (
            json!({"policy_changes": [{"kind": "decree", "old": null, "new": null}]}),
            "policy_changes",
        ),
        (
            json!({"policy_changes": [{"kind": "declaration", "module_id": "lamp", "old": null, "new": null}]}),
            "policy_changes",
        ),
        (
            json!({"launch_manifests": [{"module_id": "lamp", "programs": []}]}),
            "launch_manifests",
        ),
        (
            json!({"replaces_unreadable_settings": {"module_id": "lamp"}}),
            "replaces_unreadable_settings",
        ),
    ] {
        assert_eq!(
            only_no(&settings_card(&plan(more.clone()))),
            unreadable(part),
            "{more}"
        );
    }
    let mut without = plan(json!({}));
    without.as_object_mut().unwrap().remove("apply");
    assert_eq!(only_no(&settings_card(&without)), unreadable("apply"));
    assert_eq!(
        only_no(&change_of("note", json!("x"))).first(),
        Some(&OnlyNo::Unreadable("changes"))
    );
    assert_eq!(
        only_no(&settings_card(&plan(json!({"base_revision": 7})))),
        unreadable("plan_digest")
    );
    assert_eq!(
        only_no(&put(&settings_card(&plan(json!({}))), "/round", json!(-1))),
        unreadable("round")
    );
}

#[test]
fn a_program_that_is_not_understood_leaves_only_the_no() {
    let start = |new: Value| {
        plan(json!({"launch_manifests": [{
            "module_id": "lamp", "programs": [{"input": "bin", "old": null, "new": new}],
        }]}))
    };
    let known = start(json!({"program": "/bin/lamp", "args": []}));
    assert_eq!(signed(&settings_card(&known)).only_no(), []);
    let more = start(json!({"program": "/bin/lamp", "args": [], "env": {"A": "b"}}));
    assert_eq!(
        only_no(&settings_card(&more)),
        [OnlyNo::UnknownWord("program")]
    );
}

#[test]
fn what_this_version_is_not_told_leaves_only_the_no() {
    for more in [
        json!({"other_sections": {"later": {"x": 1}}}),
        json!({"other_sections": {"not_shown": []}}),
        json!({"other_sections": null}),
        json!({"hooks": []}),
    ] {
        assert_eq!(
            only_no(&settings_card(&plan(more.clone()))),
            [OnlyNo::MoreThanShown],
            "{more}"
        );
    }
    assert_eq!(
        signed(&settings_card(&plan(json!({"other_sections": {}})))).only_no(),
        []
    );
}

#[test]
fn a_plan_that_does_nothing_leaves_only_the_no() {
    let nothing = plan(json!({"changes": [], "safety_level": {"old": null, "new": "open"}}));
    assert_eq!(
        only_no(&settings_card(&nothing)),
        [OnlyNo::Contradiction("configPlan")]
    );
}

/// Two members with the same name: this phone could show the one and the computer mean the other.
#[test]
fn a_member_that_is_there_twice_leaves_only_the_no() {
    let text = serde_json::to_string(&settings_card(&plan(json!({})))).unwrap();
    let twice = text.replace(r#""new":4"#, r#""new":4,"new":400"#);
    assert_ne!(text, twice);
    let raw: Box<serde_json::value::RawValue> = serde_json::from_str(&twice).unwrap();
    let place = Place {
        this_computer: ThisComputer::NotKnown,
        this_vault: None,
        own_names: Vec::new(),
        own_fonsos: Vec::new(),
    };
    let Reading::Here(card) = read(&raw, &place) else {
        panic!("settings")
    };
    assert_eq!(card.only_no(), [OnlyNo::Unreadable("configPlan")]);
    assert!(card.decline().is_some());
}
