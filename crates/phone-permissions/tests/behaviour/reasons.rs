//! A computer that refuses, or that couldn't read something, says why (`causes`). The page has that beside what it's about, unread, and
//! does nothing else because of it.

use std::sync::Arc;

use crate::{
    recorded::{page, revoked},
    support::*,
};

fn sample(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/causes-cingulate-v1")
        .join(name);
    serde_json::from_slice(&std::fs::read(path).expect("a sample")).expect("JSON")
}

/// A recorded refusal: its code, and its reason.
fn refusal(name: &str) -> (String, Why) {
    let sample = sample(name);
    let detail = sample["detail"].to_string();
    let why = Why::of_detail(detail.as_bytes()).expect("a reason");
    assert_eq!(why.json(), sample["detail"]["causes"].to_string());
    (sample["code"].as_str().expect("a code").to_owned(), why)
}

fn causes(code: &str) -> Value {
    json!([{"code": code, "group": "disk"}])
}

fn why(code: &str) -> Why {
    Why::of_value(&causes(code)).expect("a reason")
}

fn without_causes(of: &Value) -> Value {
    match of {
        Value::Object(members) => (members.iter())
            .filter(|(name, _)| *name != "causes")
            .map(|(name, value)| (name.clone(), without_causes(value)))
            .collect(),
        Value::Array(all) => all.iter().map(without_causes).collect(),
        other => other.clone(),
    }
}

fn note(all: &Permissions) -> Note {
    let notes = all.page().notes;
    assert_eq!(notes.len(), 1, "{notes:?}");
    notes[0].clone()
}

fn why_of(note: &Note) -> Option<&Why> {
    match note {
        Note::Silent { why, .. }
        | Note::NotAllowed { why, .. }
        | Note::ModuleOff { why, .. }
        | Note::ModuleUnread { why, .. } => why.as_ref(),
        other => panic!("there's no reason for {other:?}"),
    }
}

/// The person presses on the row that is known by this id, and says yes.
fn sent(all: &mut Permissions, module: &str, id: &str) -> CallId {
    let list = unchanged("v");
    let asks = all.press_id(&key(0), module, id);
    let _ = all.heard(asks[0].id, Came::Answer(&list), NOW);
    let asked = question(all);
    all.confirm(asked.id, &asked.choices[0]).remove(0).id
}

/// One computer with these rows in this module, that says nothing about a change of its list.
fn held(module_id: &str, ids: &[&str]) -> Permissions {
    let rows: Vec<Value> = (ids.iter())
        .map(|id| with(row(id), json!({"module": module_id})))
        .collect();
    let mut all = paired(1);
    hears(&mut all, 0, &answer("v", &[module(module_id, &rows)]), NOW);
    all
}

fn state_of(all: &Permissions, id: &str) -> PlaceState {
    let rows = all_rows(all);
    let subject = format!("key {id}");
    let row = rows.iter().find(|row| row.subject.as_str() == subject);
    row.expect("the row").places[0].state.clone()
}

// The list of a computer

#[test]
fn a_refused_list_has_its_reason_until_the_next_reading_ends() {
    let (damaged, unknown) = (
        refusal("database_damaged.json"),
        refusal("modules_unknown.json"),
    );
    let not_allowed = (
        "permissions_operator_required".to_owned(),
        why("not_allowed"),
    );
    for (code, reason) in [&damaged, &unknown, &not_allowed] {
        let is_refused = |all: &mut Permissions, why: Option<&Why>| {
            let ask = all.ask(&key(0)).unwrap();
            let _ = all.heard(ask.id, Came::Refused(code, why), NOW);
        };
        let mut plain = one_with(&[row("a")]);
        is_refused(&mut plain, None);
        assert_eq!(why_of(&note(&plain)), None);

        let next: [&dyn Fn(&mut Permissions); 4] = [
            &|all| is_silent(all, 0),
            &|all| _ = hears(all, 0, b"not JSON", NOW),
            &|all| is_refused(all, None),
            &|all| _ = hears(all, 0, &unchanged("v1"), NOW),
        ];
        for (index, next) in next.into_iter().enumerate() {
            let mut all = one_with(&[row("a")]);
            is_refused(&mut all, Some(reason));
            assert_eq!(why_of(&note(&all)), Some(reason));
            assert_eq!(all_rows(&all), all_rows(&plain));
            next(&mut all);
            match index {
                3 => assert!(all.page().notes.is_empty()),
                _ => assert_eq!(why_of(&note(&all)), None, "{index}"),
            }
        }
        // Another refusal has another reason.
        let mut all = one_with(&[row("a")]);
        is_refused(&mut all, Some(reason));
        is_refused(&mut all, Some(&why("something_else")));
        assert_eq!(why_of(&note(&all)), Some(&why("something_else")));
    }
}

#[test]
fn a_refusal_that_comes_too_late_changes_no_reason() {
    let mut all = one_with(&[row("a")]);
    let (first, second) = (all.ask(&key(0)).unwrap(), all.ask(&key(0)).unwrap());
    let (old, new) = (why("old"), why("new"));
    let _ = all.heard(second.id, Came::Refused("store_error", Some(&new)), NOW);
    let _ = all.heard(first.id, Came::Refused("store_error", Some(&old)), NOW);
    assert_eq!(why_of(&note(&all)), Some(&new));
}

#[test]
fn a_module_that_could_not_be_read_keeps_its_reason_until_it_can() {
    let recorded = sample("module-list-unread.json");
    let reply = &recorded["reply"]["result"];
    // The page itself is the one from before there were reasons.
    assert_eq!(page(reply), page(&without_causes(reply)));

    let causes = &reply["modules"][0]["causes"];
    // Written with spaces, as another computer may do it.
    let spaced = serde_json::to_string_pretty(reply).unwrap();
    let mut all = paired(1);
    hears(&mut all, 0, spaced.as_bytes(), NOW);
    let before = note(&all);
    let Note::ModuleUnread {
        module: its, why, ..
    } = &before
    else {
        panic!("{before:?}");
    };
    let kept = why.clone().expect("the reason");
    assert_eq!(*its.id, *"example-module");
    assert!(spaced.contains(kept.json()), "exactly as it came");
    assert_eq!(serde_json::from_str::<Value>(kept.json()).unwrap(), *causes);

    // After a start of the app the computer says only that nothing has changed.
    let mut later = paired(1);
    assert!(later.restore(&key(0), &all.to_keep(&key(0)).unwrap()));
    let ask = later.ask(&key(0)).unwrap();
    let version = reply["version"].as_str().unwrap();
    assert!(ask.params.contains(version), "{}", ask.params);
    let _ = later.heard(ask.id, Came::Answer(&unchanged(version)), NOW);
    assert_eq!(note(&later), before);

    // Without the reason the note is another one, and the list has to be written again.
    let silent = without_causes(reply).to_string();
    let taken = hears(&mut later, 0, silent.as_bytes(), NOW);
    assert!(taken.list_changed);
    assert_eq!(why_of(&note(&later)), None);

    // It can be read again. A reason beside that would be one for nothing.
    let mut read = reply.clone();
    read["modules"][0] = json!({
        "module": "example-module", "status": "ok", "grants": [], "causes": causes,
    });
    hears(&mut all, 0, read.to_string().as_bytes(), NOW);
    assert!(all.page().notes.is_empty());
    let kept = String::from_utf8(all.to_keep(&key(0)).unwrap()).unwrap();
    assert!(!kept.contains("permissions_unreadable"), "{kept}");
}

#[test]
fn a_module_that_is_off_has_its_reason_beside_its_last_rows() {
    let off = |causes: Value| {
        let entry = json!({
            "module": "vault", "status": "unreachable", "causes": causes,
            "last_read": {"read_at_ms": 5, "grants": [row("a")]},
        });
        let mut all = one_with(&[row("a")]);
        hears(&mut all, 0, &answer("v2", &[entry]), NOW);
        all
    };
    let (with, without) = (off(causes("module_off")), off(Value::Null));
    assert!(matches!(
        note(&with),
        Note::ModuleOff {
            read_at: Some(5),
            ..
        }
    ));
    assert_eq!(why_of(&note(&with)), Some(&why("module_off")));
    assert_eq!(why_of(&note(&without)), None);
    assert_eq!(all_rows(&with), all_rows(&without));
    // A list that doesn't name the module at all says nothing about why.
    let mut all = with;
    hears(&mut all, 0, &answer("v3", &[]), NOW);
    assert!(matches!(note(&all), Note::ModuleUnread { why: None, .. }));
}

/// What isn't a list of reasons, or is longer than one can be, costs only itself.
#[test]
fn a_reason_that_cannot_be_read_costs_nothing_else() {
    let too_large = json!([{"code": "a".repeat(Why::MOST)}]).to_string();
    for bad in [
        "7",
        "[]",
        "{}",
        "null",
        r#""disk_full""#,
        r#"["disk_full"]"#,
        r#"[{"code":"disk_full"},7]"#,
        r#"[{"code":"a"}],"causes":[{"code":"b"}]"#,
        &too_large,
    ] {
        let mut all = held("vault", &["a"]);
        let list = format!(
            r#"{{"version":"v","modules":[{{"module":"other","status":"unreachable","causes":{bad}}},{}]}}"#,
            module("vault", &[row("a")])
        );
        assert_eq!(hears(&mut all, 0, list.as_bytes(), NOW).unexpected, None);
        assert_eq!(why_of(&note(&all)), None);
        assert_eq!(state_of(&all, "a"), PlaceState::Allowed);

        let call = sent(&mut all, "vault", "a");
        let body = format!(r#"{{"outcome":"refused","code":"store_error","causes":{bad}}}"#);
        assert_eq!(
            all.ended(call, End::Answer(body.as_bytes())).unexpected,
            None
        );
        let refused = NotRevoked::Refused {
            code: Some("store_error".into()),
        };
        assert_eq!(state_of(&all, "a"), PlaceState::NotRevoked(refused, None));
    }
}

// The disk

/// The recorded list, as it stands on the disk.
fn kept() -> (Permissions, Value) {
    let mut all = paired(1);
    let reply = sample("module-list-unread.json")["reply"]["result"].to_string();
    hears(&mut all, 0, reply.as_bytes(), NOW);
    let kept = serde_json::from_slice(&all.to_keep(&key(0)).unwrap()).unwrap();
    (all, kept)
}

fn started(kept: &Value) -> Permissions {
    let mut all = paired(1);
    assert!(all.restore(&key(0), kept.to_string().as_bytes()));
    all
}

fn names_a_version(all: &mut Permissions) -> bool {
    all.ask(&key(0)).unwrap().params.contains("since_version")
}

#[test]
fn a_damaged_reason_on_the_disk_costs_only_itself() {
    let (_, kept) = kept();
    let too_large = json!([{"code": "a".repeat(Why::MOST)}]).to_string();
    for bad in [
        json!(null),
        json!(7),
        json!({"code": "a"}),
        json!([{"code": "a"}]),
        json!("not JSON"),
        json!("[]"),
        json!("[7]"),
        json!(too_large),
    ] {
        let mut damaged = kept.clone();
        damaged["modules"][0]["why"] = bad;
        let mut later = started(&damaged);
        let list = unchanged("c6cdb2e69ad592d9f403c55b6790ba81bc238d5aaced52292e047ca901ea5c4f");
        assert_eq!(hears(&mut later, 0, &list, NOW).unexpected, None);
        assert!(matches!(note(&later), Note::ModuleUnread { why: None, .. }));
    }
}

#[test]
fn a_file_of_an_older_app_is_read_and_the_reason_is_asked_for() {
    let old = |all: &Permissions| {
        let kept = serde_json::from_slice(&all.to_keep(&key(0)).unwrap()).unwrap();
        without(kept, "has_reasons")
    };
    let (all, _) = kept();
    let mut file = old(&all);
    file["modules"][0].as_object_mut().unwrap().remove("why");
    let mut later = started(&file);
    assert_eq!(later.page().notes.len(), 2);
    assert!(!names_a_version(&mut later), "unchanged says no reason");
    // With all modules read there was no reason that the file could be missing.
    let all = one_with(&[row("a")]);
    assert!(names_a_version(&mut started(&old(&all))));
}

/// The rows with one aren't written either.
#[test]
fn a_reason_with_a_mail_address_is_not_written() {
    for name in [
        "bo@post.test",
        r"bo\u0040post.test",
        // The cache keeps the original text, even when a parsed map would show only the last value.
        r#"bo\u0040post.test","account":"other"#,
    ] {
        let list = format!(
            r#"{{"version":"v","modules":[{{"module":"other","status":"unreachable","causes":[{{"code":"a","values":{{"account":"{name}"}}}}]}},{}]}}"#,
            module("vault", &[row("a")])
        );
        let mut all = paired(1);
        hears(&mut all, 0, list.as_bytes(), NOW);
        assert!(why_of(&note(&all)).unwrap().json().contains(name));
        let kept = String::from_utf8(all.to_keep(&key(0)).unwrap()).unwrap();
        assert!(!kept.contains("post.test"), "{kept}");
        let mut later = started(&serde_json::from_str(&kept).unwrap());
        assert_eq!(subjects(&later), ["key a"]);
        assert!(!names_a_version(&mut later));
    }
}

/// A file over the limit wouldn't be read at the next start, so the reasons go before the rows do.
#[test]
fn reasons_never_make_a_file_too_long_to_be_read() {
    const LONGEST: usize = 16 * 1024 * 1024;
    // Quotation marks are what grows most on the way to the disk.
    let long = json!([{"code": "\"".repeat(Why::MOST / 2 - 10)}]);
    let mut modules: Vec<Value> = (0..190)
        .map(
            |index| json!({"module": format!("m{index}"), "status": "unreachable", "causes": long}),
        )
        .collect();
    // Short rows, too: what the phone writes of each is several times as long.
    for name in ["s", "t", "u", "v"] {
        let rows: Vec<Value> = (0..9_000)
            .map(|index| {
                json!({"id": index.to_string(), "module": name, "holder": {"kind": "agent", "agent_id": "ada"},
                    "scope": "s", "subject_label": "k", "scope_label": ""})
            })
            .collect();
        modules.push(module(name, &rows));
    }
    let body = answer("v", &modules);
    let mut all = paired(1);
    assert_eq!(hears(&mut all, 0, &body, NOW).unexpected, None);
    assert!(why_of(&all.page().notes[0]).is_some());
    let kept = all.to_keep(&key(0)).unwrap();
    assert!(kept.len() <= LONGEST, "{}", kept.len());
    assert!(!String::from_utf8_lossy(&kept).contains(r#""why""#));
    let grown = 190 * serde_json::to_string(&long.to_string()).unwrap().len();
    assert!(kept.len() + grown > LONGEST, "the reasons had no room");
    let mut later = paired(1);
    assert!(later.restore(&key(0), &kept));
    assert_eq!(later.page().holders[0].count, 36_000);
    assert!(!names_a_version(&mut later));
}

// Revokes

/// The name of a recorded case, and what becomes of the row with this reason.
type Case<'a> = (&'a str, &'a dyn Fn(Option<Why>) -> PlaceState);

#[test]
fn each_recorded_removal_says_what_became_of_it_and_why() {
    let store_error = || NotRevoked::Refused {
        code: Some("store_error".into()),
    };
    let pending = |message: Option<&str>, why| PlaceState::Pending {
        since: None,
        message: message.and_then(|message| TheirWords::of(message, 200)),
        why,
    };
    let expected: [Case<'_>; 6] = [
        ("refused", &|why| PlaceState::NotRevoked(store_error(), why)),
        ("refused_and_stored", &|why| pending(None, why)),
        // With this code the page says that Approvals has sent nothing, also when the module itself has refused.
        ("catching_up", &|why| {
            PlaceState::NotRevoked(NotRevoked::Unavailable, why)
        }),
        ("catching_up_and_stored", &|why| pending(None, why)),
        ("save_unconfirmed", &|why| {
            pending(Some("An email is already with Apple Mail."), why)
        }),
        ("revoked", &|why| PlaceState::Revoked {
            stopping: false,
            why,
        }),
    ];
    let cases = sample("module-removals.json");
    let cases = cases.as_array().expect("cases");
    let names: Vec<_> = cases.iter().map(|case| &case["case"]).collect();
    assert_eq!(names, expected.map(|(name, _)| name));
    for (case, (name, state)) in cases.iter().zip(expected) {
        let (request, reply) = (&case["request"]["params"], &case["reply"]["result"]);
        let plain = without_causes(reply);
        assert_eq!(revoked(request, reply), revoked(request, &plain), "{name}");

        let module = request["module"].as_str().unwrap();
        let ended = |reply: &Value| {
            let mut all = held(module, &["grt-1"]);
            let call = sent(&mut all, module, "grt-1");
            let ended = all.ended(call, End::Answer(reply.to_string().as_bytes()));
            (all, ended)
        };
        let ((all, follows), (other, follows_too)) = (ended(reply), ended(&plain));
        let why = Why::of_value(&reply["causes"]);
        assert!(why.is_some(), "{name}");
        assert_eq!(state_of(&all, "grt-1"), state(why.clone()), "{name}");
        assert_eq!(state_of(&other, "grt-1"), state(None), "{name}");
        assert_eq!(follows, follows_too, "{name}");
        assert_eq!(only(&all).offer, only(&other).offer, "{name}");
        assert_eq!(all.page().said, other.page().said, "no sentence, no line");

        // The other page that orders a revoke hears the same.
        let became = revoke_became(module, "grt-1", End::Answer(reply.to_string().as_bytes()));
        let its = match became {
            Became::Over { why, .. } | Became::Pending { why, .. } | Became::NotRevoked(_, why) => {
                why
            }
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(its, why, "{name}");
    }
}

/// One answer about three permissions, of which one couldn't be ended because the disk is full.
#[test]
fn a_reason_belongs_to_its_own_target_and_goes_with_the_next_try() {
    let recorded = sample("one-of-several-not-saved.json");
    let reply = &recorded["reply"]["result"];
    let body = reply.to_string();
    let why = Why::of_value(&reply["results"][1]["causes"]).expect("a reason");
    let module = "example-module";
    let ids = ["grt-1", "grt-2", "grt-3"];
    let mut all = held(module, &ids);
    let calls = ids.map(|id| sent(&mut all, module, id));
    for call in calls {
        let ended = all.ended(call, End::Answer(body.as_bytes()));
        assert_eq!(ended.unexpected, None);
    }
    let done = PlaceState::Revoked {
        stopping: false,
        why: None,
    };
    let not_done = |why| PlaceState::NotRevoked(NotRevoked::Unavailable, why);
    assert_eq!(
        ids.map(|id| state_of(&all, id)),
        [done.clone(), not_done(Some(why)), done]
    );

    // The person tries it again. The old reason is gone at once, and doesn't come back with an end that has none.
    let list = answer(
        "v",
        &[self::module(
            module,
            &[with(row("grt-2"), json!({"module": module}))],
        )],
    );
    let asks = all.press_id(&key(0), module, "grt-2");
    assert_eq!(state_of(&all, "grt-2"), PlaceState::Allowed);
    let _ = all.heard(asks[0].id, Came::Answer(&list), NOW);
    let asked = question(&all);
    let call = all.confirm(asked.id, &asked.choices[0]).remove(0);
    let _ = all.ended(call.id, End::Refused("permissions_unavailable", None));
    assert_eq!(state_of(&all, "grt-2"), not_done(None));
}

#[test]
fn a_refused_call_has_its_reason_in_each_form() {
    let causes = causes("disk_full");
    let reason = why("disk_full");
    let envelope = json!({"error": {"code": "store_error", "detail": {"causes": causes}}});
    let envelope = envelope.to_string();
    for (code, end) in [
        ("store_error", End::Refused("store_error", Some(&reason))),
        ("store_error", End::Answer(envelope.as_bytes())),
    ] {
        let mut all = held("vault", &["a"]);
        let call = sent(&mut all, "vault", "a");
        let _ = all.ended(call, end);
        let refused = NotRevoked::Refused {
            code: Some(code.into()),
        };
        let expected = PlaceState::NotRevoked(refused, Some(reason.clone()));
        assert_eq!(state_of(&all, "a"), expected, "{end:?}");
    }
    // Here the page says the reason itself: the check of the person.
    let declined = "operator_confirmation_declined";
    let answer = json!({"outcome": "refused", "code": declined, "causes": causes}).to_string();
    let envelope = json!({"error": {"code": declined, "detail": {"causes": causes}}}).to_string();
    for end in [
        End::Refused(declined, Some(&reason)),
        End::Answer(answer.as_bytes()),
        End::Answer(envelope.as_bytes()),
    ] {
        let mut all = held("vault", &["a"]);
        let call = sent(&mut all, "vault", "a");
        let _ = all.ended(call, end);
        let expected = PlaceState::NotRevoked(NotRevoked::NotVerified, None);
        assert_eq!(state_of(&all, "a"), expected, "{end:?}");
    }
}

#[test]
fn a_sentence_after_a_revoke_has_the_reason_and_the_module() {
    let reply = json!({"outcome": "stopping", "message": "One run is ending.", "causes": causes("run_ends")});
    let mut all = held("vault", &["a"]);
    let call = sent(&mut all, "vault", "a");
    let _ = all.ended(call, End::Answer(reply.to_string().as_bytes()));
    let said = all.page().said;
    let [said] = &said[..] else {
        panic!("{said:?}");
    };
    assert_eq!(
        (&*said.module.id, &*said.computer.name),
        ("vault", "studio")
    );
    assert_eq!(said.why, Some(why("run_ends")));
}

/// The code alone says that a signature is needed. The reason waits until the page has something to say about it.
#[test]
fn a_refusal_that_needs_a_signature_leads_there_with_a_reason_too() {
    let refused = with(row("a"), json!({"effect": "deny"}));
    let reason = why("lift_required");
    let mut all = one_with(std::slice::from_ref(&refused));
    let asks = all.press(&only(&all).key);
    let _ = all.heard(asks[0].id, Came::Answer(&unchanged("v1")), NOW);
    let asked = question(&all);
    let call = all.confirm(asked.id, &asked.choices[0]).remove(0);
    let ended = all.ended(call.id, End::Refused("lift_required", Some(&reason)));
    assert_eq!(all.asking(), Some(&Asking::Reading));
    assert_eq!(states(&only(&all)), [PlaceState::Allowed]);
    let list = vault("v2", &[refused]);
    let _ = all.heard(ended.ask.unwrap().id, Came::Answer(&list), NOW);
    let code = NotRevoked::Refused {
        code: Some("lift_required".into()),
    };
    assert_eq!(
        states(&only(&all)),
        [PlaceState::NotRevoked(code, Some(reason))]
    );
}

// Before a change

#[test]
fn a_refused_preparation_says_why_nothing_can_be_signed() {
    let away = refusal("modules_unknown.json");
    assert_eq!(away.0, "permissions_unavailable");
    let not_allowed = ("permissions_operator_required".to_owned(), why("no"));
    for (index, (code, reason)) in [
        refusal("permission_too_large.json"),
        refusal("too_many_permissions.json"),
        away,
        not_allowed,
    ]
    .iter()
    .enumerate()
    {
        let mut all = one_with(&[waits("a", '1')]);
        let asks = all.press_confirm(&only(&all).key, &key(0));
        let _ = all.heard(asks[0].id, Came::Answer(&unchanged("v1")), NOW);
        let prepare = all.to_prepare().expect("something to prepare");
        let prepared = all.prepared(prepare.id, Came::Refused(code, Some(reason)));
        assert_eq!(prepared, Prepared::default());
        let (computer, why) = match (index, all.asking().unwrap()) {
            (0 | 1, Asking::CantSign { computer, why })
            | (2, Asking::NoAnswer { computer, why })
            | (3, Asking::NotAllowed { computer, why }) => (computer, why),
            (_, other) => panic!("{code}: {other:?}"),
        };
        assert_eq!((&*computer.name, why.as_ref()), ("studio", Some(reason)));
        // A new try begins without it.
        let asks = all.again();
        assert_eq!(all.asking(), Some(&Asking::Reading));
        let _ = all.heard(asks[0].id, Came::NoAnswer, NOW);
        assert!(matches!(
            all.asking(),
            Some(Asking::NoAnswer { why: None, .. })
        ));
    }
}

#[test]
fn a_question_that_cannot_be_asked_has_the_reason_of_the_list() {
    let press = |came: Came<'_>| {
        let mut all = one_with(&[row("a")]);
        let asks = all.press_id(&key(0), "vault", "a");
        let _ = all.heard(asks[0].id, came, NOW);
        all.asking().cloned().expect("an end")
    };
    let reason = why("some_reason");
    assert!(matches!(
        press(Came::Refused("store_error", Some(&reason))),
        Asking::NoAnswer { why: Some(why), .. } if why == reason
    ));
    assert!(matches!(
        press(Came::Refused("permissions_operator_required", Some(&reason))),
        Asking::NotAllowed { why: Some(why), .. } if why == reason
    ));
    let off = json!({"module": "vault", "status": "unreachable", "causes": causes("some_reason")});
    assert!(matches!(
        press(Came::Answer(&answer("v2", &[off]))),
        Asking::CantRead { why: Some(why), .. } if why == reason
    ));
}

// Everything at once

fn plain_state(state: &mut PlaceState) {
    match state {
        PlaceState::Revoked { why, .. }
        | PlaceState::Pending { why, .. }
        | PlaceState::NotRevoked(_, why) => *why = None,
        _ => {}
    }
}

/// Everything that the page shows, and the same without the reasons.
fn shown(all: &Permissions) -> (String, String) {
    let page = all.page();
    let holders: Vec<HolderPage> = (page.holders.iter())
        .map(|holder| all.holder(&holder.key, NOW))
        .collect();
    let whole = format!("{page:?}\n{holders:?}\n{:?}", all.asking());

    let plain_notes = |notes: &Arc<[Note]>| -> Arc<[Note]> {
        let mut notes: Vec<Note> = notes.to_vec();
        for note in &mut notes {
            let _ = match note {
                Note::Silent { why, .. }
                | Note::NotAllowed { why, .. }
                | Note::ModuleOff { why, .. }
                | Note::ModuleUnread { why, .. } => why.take(),
                _ => None,
            };
        }
        notes.into()
    };
    let plain_said = |said: &mut Vec<Said>| said.iter_mut().for_each(|said| said.why = None);
    let (mut page, mut holders) = (page, holders);
    page.notes = plain_notes(&page.notes);
    plain_said(&mut page.said);
    for holder in &mut holders {
        holder.notes = plain_notes(&holder.notes);
        plain_said(&mut holder.said);
        for place in holder.rows.iter_mut().flat_map(|row| &mut row.places) {
            plain_state(&mut place.state);
        }
    }
    let mut asking = all.asking().cloned();
    if let Some(
        Asking::CantSign { why, .. }
        | Asking::NoAnswer { why, .. }
        | Asking::NotAllowed { why, .. }
        | Asking::CantRead { why, .. },
    ) = &mut asking
    {
        *why = None;
    }
    (whole, format!("{page:?}\n{holders:?}\n{asking:?}"))
}

/// Two phones hear the same, and only one of them hears the reasons. They ask for the same, send the same and show the same.
#[test]
fn a_reason_never_changes_what_the_page_does() {
    let mut differed = 0;
    cases(300, |random| {
        let reason = why("some_reason");
        let mut phones = [paired(2), paired(2)];
        let mut asks: Vec<(usize, AskId)> = Vec::new();
        let mut calls: Vec<CallId> = Vec::new();
        for step in 0..40 {
            let choice = random.below(12);
            let (computer, id) = (random.below(2), *random.one_of(&["a", "b", "c"]));
            let code = *random.one_of(&[
                "permissions_operator_required",
                "permissions_unavailable",
                "operator_confirmation_declined",
                "row_changed",
                "lift_required",
                "store_error",
            ]);
            let (one, another) = (random.below(8), random.below(5));
            let mut news: Vec<(Vec<Ask>, Vec<Call>)> = Vec::new();
            for (index, all) in phones.iter_mut().enumerate() {
                let why = (index == 0).then_some(&reason);
                let causes = (index == 0).then(|| causes("some_reason"));
                let about = |body: Value| match &causes {
                    Some(causes) => with(body, json!({"causes": causes})),
                    None => body,
                };
                let mut next = (Vec::new(), Vec::new());
                match choice {
                    0..=4 if !asks.is_empty() => {
                        let (_, ask) = asks[step % asks.len()];
                        let rows = [
                            row("a"),
                            with(row("b"), json!({"effect": "deny"})),
                            waits("c", '1'),
                        ];
                        let rows = &rows[..one.min(3)];
                        let version = format!("v{another}");
                        let entry = match another {
                            0 => about(json!({"module": "vault", "status": "unreachable"})),
                            1 => about(json!({"module": "vault", "status": "unreachable",
                                "last_read": {"read_at_ms": 1, "grants": rows}})),
                            _ => module("vault", rows),
                        };
                        let body = answer(&version, &[entry]);
                        let unchanged = unchanged(&version);
                        let came = match one {
                            5 => Came::NoAnswer,
                            6 => Came::Refused(code, why),
                            7 => Came::Answer(&unchanged),
                            _ => Came::Answer(&body),
                        };
                        let _ = all.heard(ask, came, NOW + step as Millis);
                    }
                    5 => next.0.extend(all.press_id(&key(computer), "vault", id)),
                    6 => {
                        let rows = all_rows(all);
                        if let Some(row) = rows.get(one) {
                            next.0 = match another {
                                0 => all.press_confirm(&row.key, &key(computer)),
                                _ => all.press(&row.key),
                            };
                        }
                    }
                    7 => {
                        if let Some(Asking::Ask(asked)) = all.asking().cloned() {
                            next.1 = all.confirm(asked.id, &asked.choices[0]);
                        }
                    }
                    8 | 9 if !calls.is_empty() => {
                        let call = calls[step % calls.len()];
                        let outcome = ["revoked", "pending", "refused", "stopping", "tomorrow"];
                        let body = about(json!({
                            "outcome": outcome[another], "code": code, "message": "Something ends.",
                        }));
                        let body = body.to_string();
                        let end = match one {
                            0 => End::NotSent,
                            1 => End::NotKnown,
                            2 | 3 => End::Refused(code, why),
                            _ => End::Answer(body.as_bytes()),
                        };
                        next.0.extend(all.ended(call, end).ask);
                    }
                    10 => {
                        // The app is started anew.
                        let kept = [0, 1].map(|one| all.to_keep(&key(one)));
                        *all = paired(2);
                        for (one, kept) in kept.into_iter().enumerate() {
                            if let Some(kept) = kept {
                                assert!(all.restore(&key(one), &kept));
                            }
                        }
                    }
                    11 if one == 0 => all.close(),
                    _ => next.0.extend(all.ask(&key(computer))),
                }
                if let Some(prepare) = all.to_prepare() {
                    let _ = all.prepared(prepare.id, Came::Refused(code, why));
                }
                news.push(next);
            }
            if choice == 10 {
                asks.clear();
                calls.clear();
            }
            assert_eq!(news[0], news[1], "step {step}: {choice}");
            let (new_asks, new_calls) = news.remove(0);
            asks.extend(new_asks.into_iter().map(|ask| (step, ask.id)));
            calls.extend(new_calls.into_iter().map(|call| call.id));
            let [(with, plain), (without, same)] = phones.each_ref().map(shown);
            assert_eq!(without, same, "nobody has told it a reason");
            assert_eq!(plain, without, "step {step}: {choice}");
            differed += u32::from(with != without);
        }
    });
    assert!(differed > 1_000, "{differed}");
}
