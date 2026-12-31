use phone_approval::{
    Action, Age, Allow, Answered, Approval, By, Call, Came, Ending, Event, GlanceAsker, GlanceLine,
    Kind, Listed, Names, NoYes, NotHere, Now, Opening, Place, Reading, State, Tap, glance,
};
use serde_json::{Value, json, value::to_raw_value};
use service_answers::Json;

const VAULT: &str = "fed-computer:9a1b770246dc582398a10d395abc782d";
pub(super) const DEVICE: &str = "631968a1641a33ad3b7d67095a32da5e";
const PAYLOAD: &str = "vaultRecoveryTransfer";
pub(super) const PHONE: &str = include_str!(
    "../../../phone-signed/fixtures/vault-recovery-transfer-served-v1/phone-wins.json"
);
pub(super) const LOCAL: &str = include_str!(
    "../../../phone-signed/fixtures/vault-recovery-transfer-served-v1/local-wins.json"
);
pub(super) const ENDS: &str = include_str!(
    "../../../phone-signed/fixtures/vault-recovery-transfer-served-v1/no-release.json"
);
const WITHOUT_TIME: &str = include_str!(
    "../../../phone-signed/fixtures/vault-recovery-transfer-served-v1/hidden-no-served-time.json"
);
const UNLISTED: &str = include_str!(
    "../../../phone-signed/fixtures/vault-recovery-transfer-served-v1/hidden-unlisted-phone.json"
);
const SIMULATOR: &str = include_str!(
    "../../../phone-signed/fixtures/vault-recovery-transfer-served-v1/hidden-simulator.json"
);

pub(super) fn case(recorded: &str, name: &str) -> Value {
    serde_json::from_str::<Value>(recorded).unwrap()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["case"] == name)
        .unwrap()
        .clone()
}

fn raw(card: &Value) -> Json {
    to_raw_value(card).unwrap().into()
}

pub(super) fn time(steady: i64) -> Now {
    Now {
        steady,
        real: 1_900_000_000_000 + steady,
    }
}

fn names() -> Names {
    let mut names = crate::support::names();
    names.computer = "Not the signed computer nickname".into();
    names.computers.this_vault = Some(VAULT.into());
    names
}

pub(super) fn came(card: &Value, asked: i64) -> Came {
    Came {
        computer: "giving route".into(),
        card: raw(card),
        age: Age {
            asked,
            clock_ahead: None,
        },
    }
}

pub(super) fn opening(card: &Value, own_device: Option<&str>, cached: bool) -> Opening {
    Opening {
        id: card["elicitationId"].as_str().unwrap().into(),
        computer: "giving route".into(),
        card: cached.then(|| came(card, 0)),
        own_device: own_device.map(str::to_owned),
        names: names(),
    }
}

fn assert_no_tap(approval: &mut Approval) {
    let page = approval.page().unwrap();
    assert!(page.options.is_empty());
    assert!(
        page.signed
            .as_ref()
            .is_some_and(|signed| signed.yes.is_none() && signed.lengths.is_empty())
    );
    assert!(approval.signs_for().is_none());
    for event in [
        Event::Allow(Allow {
            version: page.version,
            length: "allow".into(),
            things: vec![],
        }),
        Event::Tap(Tap {
            version: page.version,
            choices: page.choices,
            option: "decline".into(),
        }),
    ] {
        let actions = approval.handle(event, time(2_000));
        assert!(actions.iter().all(|act| !matches!(
            act,
            Action::Sign(_) | Action::SignByTap(_) | Action::Answer { .. }
        )));
    }
}

fn assert_protected(approval: &Approval, place: &str) {
    let reading = approval.reading().unwrap();
    assert!(reading.served().is_none());
    let page = reading.page();
    let what = page.what.as_deref().unwrap();
    assert_eq!(what.kind, Kind::RecoveryTransfer);
    assert_eq!(what.kind.own_page(), None);
    assert_eq!(page.place, Place::On(place.into()));
    assert_eq!(page.end, phone_approval::End::Never);
    assert!(page.filed_by.is_none());
    assert_eq!(page.silence, phone_approval::Silence::NotSaid);
    assert!(page.options.is_empty());
    assert!(
        what.title.is_none()
            && what.prompt.is_none()
            && what.target.is_none()
            && what.facts.is_empty()
            && what.media.is_none()
    );
    assert!(!format!("{page:?}").contains(&names().computer));
}

#[test]
fn recovery_transfer_reader_replays_phone_get_watch_and_list_without_enabling_actions() {
    let get = case(PHONE, "phone-get");
    let card = &get["reply"]["result"];
    let mut approval = Approval::new(time(0));
    let actions = approval.handle(Event::Open(opening(card, Some(DEVICE), false)), time(0));
    let [Action::Read(number, call)] = actions.as_slice() else {
        panic!("expected one get: {actions:?}")
    };
    assert_eq!(call.operation, get["request"]["method"].as_str().unwrap());
    assert_eq!(call.computer, "giving route");
    let mut params: Value = serde_json::from_str(&call.params).unwrap();
    let features = params
        .as_object_mut()
        .unwrap()
        .remove("clientFeatures")
        .unwrap();
    let mut recorded_params = get["request"]["params"].clone();
    recorded_params
        .as_object_mut()
        .unwrap()
        .remove("clientFeatures");
    assert_eq!(params, recorded_params);
    assert_eq!(features, json!(phone_approval::CLIENT_FEATURES));
    assert_eq!(
        phone_approval::CLIENT_FEATURES,
        [
            "option-group",
            "sandbox-escape-approval",
            "sandbox-escape-always",
            "sandbox-escape-always-label",
            "served-time",
            "transient-preview",
            "transient-preview-once",
            "option-presence",
            "option-grant",
            "grant-card",
            "grant-card-groups",
            "grant-card-secrets",
            "grant-card-alternatives",
            "secret-rule-port",
            "grant-card-batch",
            "grant-card-batch-64",
            "config-plan",
            "config-plan-files",
            "secret-use-approval",
            "secret-use-envelope",
            "secret-hour",
            "grant-hour",
            "secret-sign-in",
            "flow-install-grants",
            "flow-install-entry-statements",
            "flow-install-fleet-statements",
            "vault-access-approval",
            "vault-recovery-passkey",
        ]
    );
    let age = Age {
        asked: 0,
        clock_ahead: None,
    };
    assert!(
        approval
            .handle(
                Event::Read(
                    *number,
                    Reading::Answered(serde_json::to_vec(&get["reply"]).unwrap(), age)
                ),
                time(1)
            )
            .is_empty()
    );
    let watch = case(PHONE, "phone-watch-new-card");
    approval.handle(Event::Came(came(&watch["item"]["card"], 10)), time(10));
    let list = case(PHONE, "phone-list");
    let cards = list["reply"]["result"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(raw)
        .collect::<Vec<_>>();
    assert_eq!(cards.len(), 1);
    let reading = glance(&cards[0], &names());
    let row = reading.glance();
    assert!(matches!(row.line, GlanceLine::RecoveryTransfer(_)));
    assert_eq!(row.place, Place::On("Café Oak".into()));
    assert!(row.protected && reading.served().is_none());
    assert_eq!(
        (row.state.as_ref(), row.expires_at_ms, &row.asker),
        (None, None, &GlanceAsker::ApprovalNeeded)
    );
    approval.handle(
        Event::Listed(Listed {
            computer: "giving route".into(),
            cards,
            age: Age { asked: 20, ..age },
        }),
        time(20),
    );
    assert_protected(&approval, "Café Oak");
    assert_eq!(
        approval.page().unwrap().signed.unwrap().no_yes,
        Some(NoYes::NotHere(NotHere::Preparing))
    );
    assert_no_tap(&mut approval);
    let watch_end = case(PHONE, "phone-watch-answer");
    approval.handle(
        Event::Came(came(&watch_end["item"]["card"], 2_000)),
        time(2_000),
    );
    assert!(matches!(approval.page().unwrap().state, State::Settled(_)));
    assert_no_tap(&mut approval);
}

#[test]
fn recovery_transfer_reader_replays_later_pending_and_hidden_gets_as_input_only() {
    for (recorded, name) in [(PHONE, "phone-get-later")].into_iter().chain(
        [
            "before-issue",
            "at-expiry",
            "decline-is-not-signed",
            "wrong-request-id",
            "wrong-digest",
            "wrong-fingerprint-length",
            "unknown-version",
            "unknown-member",
            "missing-decision",
            "repeated-decision",
            "trailing-newline",
        ]
        .into_iter()
        .map(|name| (ENDS, name)),
    ) {
        let name = if name == "phone-get-later" {
            name.into()
        } else {
            format!("still-open-after-{name}")
        };
        let reply = case(recorded, &name)["reply"].take();
        let mut approval = Approval::new(time(0));
        let actions = approval.handle(Event::Open(opening(&reply["result"], None, false)), time(0));
        let [Action::Read(number, _)] = actions.as_slice() else {
            panic!("expected a get for {name}")
        };
        let age = Age {
            asked: 0,
            clock_ahead: None,
        };
        approval.handle(
            Event::Read(
                *number,
                Reading::Answered(serde_json::to_vec(&reply).unwrap(), age),
            ),
            time(1),
        );
        assert_protected(&approval, "Café Oak");
        assert_no_tap(&mut approval);
    }
    let card = case(PHONE, "phone-get")["reply"]["result"].take();
    for recorded in [WITHOUT_TIME, UNLISTED, SIMULATOR] {
        let mut approval = Approval::new(time(0));
        let actions = approval.handle(Event::Open(opening(&card, None, false)), time(0));
        let [Action::Read(number, _)] = actions.as_slice() else {
            panic!("expected a get")
        };
        let age = Age {
            asked: 0,
            clock_ahead: None,
        };
        if recorded != SIMULATOR {
            let list = case(recorded, "hidden-from-list");
            let cards = list["reply"]["result"]["records"]
                .as_array()
                .unwrap()
                .iter()
                .map(raw)
                .collect::<Vec<_>>();
            assert!(cards.is_empty());
            approval.handle(
                Event::Listed(Listed {
                    computer: "giving route".into(),
                    cards,
                    age,
                }),
                time(0),
            );
        }
        let reply = case(recorded, "hidden-from-get")["reply"].take();
        let actions = approval.handle(
            Event::Read(
                *number,
                Reading::Answered(serde_json::to_vec(&reply).unwrap(), age),
            ),
            time(1),
        );
        assert!(
            actions
                .iter()
                .all(|act| !matches!(act, Action::Sign(_) | Action::Answer { .. }))
        );
        let page = approval.page().unwrap();
        assert!(page.signed.is_none() && page.options.is_empty());
    }
}

#[test]
fn recovery_transfer_reader_reserves_mixed_markers_before_media_or_passkey_file() {
    let media = phone_approval_fakes::sample(
        "consent-requester-astrocyte-media-v1.3/rule-ask-phone-get-reply.json",
    )["result"]
        .take();
    let ordinary = crate::support::card();
    let mut passkey = ordinary.clone();
    passkey["kind"] = json!("vault_recovery_passkey");
    let grant = crate::signed_support::recorded("grant-card-alternatives-v1/cases.json")["served"]
        ["get"]["reply"]["result"]
        .take();
    assert!(matches!(
        glance(&raw(&grant), &crate::signed_support::all_names())
            .glance()
            .line,
        GlanceLine::Permission { .. }
    ));
    assert!(matches!(
        glance(&raw(&media), &names()).glance().line,
        GlanceLine::Media { .. }
    ));
    assert!(matches!(
        glance(&raw(&passkey), &names()).glance().line,
        GlanceLine::RecoveryFile
    ));
    for mut card in [ordinary.clone(), media, passkey, grant] {
        card[PAYLOAD] = Value::Null;
        assert_unreadable_row(&card);
        let mut approval = Approval::new(time(0));
        approval.handle(Event::Open(opening(&card, None, true)), time(0));
        assert_protected(&approval, "");
        assert_eq!(
            approval.page().unwrap().signed.unwrap().no_yes,
            Some(NoYes::NotHere(NotHere::Preparing))
        );
        assert_no_tap(&mut approval);
    }
    for card in [
        {
            let mut card = ordinary.clone();
            card["kind"] = json!("vault_recovery_transfer");
            card
        },
        {
            let mut card = ordinary.clone();
            card["kind"] = json!("vault_recovery_transfer");
            card[PAYLOAD] = Value::Null;
            card
        },
        {
            let mut card = ordinary;
            card["target"] = json!({"kind":"vault_recovery_transfer"});
            card
        },
    ] {
        assert_unreadable_row(&card);
        let mut approval = Approval::new(time(0));
        approval.handle(Event::Open(opening(&card, None, true)), time(0));
        assert_protected(&approval, "");
        assert_no_tap(&mut approval);
    }
}

fn assert_unreadable_row(card: &Value) {
    let reading = glance(&raw(card), &names());
    let row = reading.glance();
    assert!(row.protected && reading.served().is_none());
    assert_eq!(
        (row.state.as_ref(), row.expires_at_ms, &row.asker),
        (None, None, &GlanceAsker::ApprovalNeeded)
    );
    assert_eq!(row.line, GlanceLine::Unreadable);
    assert_eq!(row.place, Place::On(String::new()));
}

#[test]
fn recovery_transfer_reader_checks_state_before_preparing_and_does_not_name_another_sender() {
    let pending = case(PHONE, "phone-get")["reply"]["result"].take();
    for state in [None, Some(json!("unknown")), Some(Value::Null)] {
        let mut card = pending.clone();
        card.as_object_mut().unwrap().remove("state");
        if let Some(state) = state {
            card["state"] = state;
        }
        assert_unreadable_row(&card);
        let mut approval = Approval::new(time(0));
        approval.handle(Event::Open(opening(&card, None, true)), time(0));
        assert_protected(&approval, "");
        let page = approval.page().unwrap();
        assert_eq!(page.state, State::Unreadable);
        assert_eq!(page.signed.unwrap().no_yes, None);
        assert!(!format!("{:?}", approval.page()).contains("Café Oak"));
        assert_no_tap(&mut approval);
    }
    let mut open = opening(&pending, None, true);
    open.names.computers.this_vault = Some("fed-computer:cc397b399340c1ac6b296d73747a14d6".into());
    let row = glance(&raw(&pending), &open.names).into_glance();
    assert_eq!(row.line, GlanceLine::Unreadable);
    let mut approval = Approval::new(time(0));
    approval.handle(Event::Open(open), time(0));
    assert_protected(&approval, "");
    assert_no_tap(&mut approval);
}

#[test]
fn recovery_transfer_reader_ends_without_attempts_stay_neutral_and_have_no_outcome() {
    let allowed = case(PHONE, "phone-winner-read")["reply"]["result"].take();
    let mut contradiction = allowed.clone();
    contradiction["answeredSurface"] = json!("operator_app");
    let mut missing_marker = allowed.clone();
    missing_marker.as_object_mut().unwrap().remove("target");
    let mut undecodable = allowed.clone();
    undecodable[PAYLOAD]["statement_b64url"] = json!("broken!");
    let mut wrong_kind = allowed.clone();
    wrong_kind[PAYLOAD]["statement_b64url"] =
        crate::signed_support::access()["vaultAccess"]["statement_b64url"].clone();
    assert!(wrong_kind[PAYLOAD]["statement_b64url"].is_string());
    for (card, own, how, by, name) in [
        (
            allowed.clone(),
            Some(DEVICE),
            Ending::Allowed(None),
            By::Somebody,
            "Café Oak",
        ),
        (
            allowed.clone(),
            None,
            Ending::Allowed(None),
            By::Somebody,
            "Café Oak",
        ),
        (
            allowed.clone(),
            Some("not hex"),
            Ending::Allowed(None),
            By::Somebody,
            "Café Oak",
        ),
        (
            allowed,
            Some("abababababababababababababababab"),
            Ending::Allowed(None),
            By::AnotherDevice,
            "Café Oak",
        ),
        (
            case(LOCAL, "phone-winner-read")["reply"]["result"].take(),
            None,
            Ending::Allowed(None),
            By::AnotherDevice,
            "Café Oak",
        ),
        (
            case(ENDS, "phone-read-after-decline")["reply"]["result"].take(),
            Some(DEVICE),
            Ending::Declined(None),
            By::Somebody,
            "Café Oak",
        ),
        (
            case(ENDS, "phone-get-withdrawn")["reply"]["result"].take(),
            None,
            Ending::Withdrawn,
            By::Nobody,
            "Café Oak",
        ),
        (
            case(ENDS, "phone-get-expired")["reply"]["result"].take(),
            None,
            Ending::Expired,
            By::Nobody,
            "Café Oak",
        ),
        (
            contradiction,
            None,
            Ending::Unclear(None),
            By::Somebody,
            "Café Oak",
        ),
        (
            missing_marker,
            None,
            Ending::Unclear(None),
            By::Somebody,
            "",
        ),
        (
            undecodable,
            Some(DEVICE),
            Ending::Allowed(None),
            By::Somebody,
            "",
        ),
        (
            wrong_kind,
            Some(DEVICE),
            Ending::Allowed(None),
            By::Somebody,
            "",
        ),
    ] {
        let mut approval = Approval::new(time(0));
        approval.handle(Event::Open(opening(&card, own, true)), time(0));
        let State::Settled(ended) = approval.page().unwrap().state else {
            panic!("expected a settled page")
        };
        assert_eq!(
            (ended.how, ended.by, ended.outcome, ended.replaced_by),
            (how, by, None, None)
        );
        assert_protected(&approval, name);
        assert_no_tap(&mut approval);
    }
}

#[test]
fn recovery_transfer_reader_debug_hides_raw_input_even_in_nested_events_and_open_pages() {
    let recorded = case(PHONE, "phone-allow-wins");
    let params = &recorded["request"]["params"];
    let call = Call {
        computer: "giving route".into(),
        service: "cingulate",
        operation: "consent.answer",
        params: params.to_string(),
    };
    let mut card = case(PHONE, "phone-get")["reply"]["result"].take();
    let statement = card[PAYLOAD]["statement_b64url"]
        .as_str()
        .unwrap()
        .to_owned();
    let signature = params["signature_b64url"].as_str().unwrap();
    let envelope = params["envelope_b64url"].as_str().unwrap();
    let unmarked = crate::support::card();
    for data in [&mut card, &mut unmarked.clone()] {
        data["not_for_display"] = json!([statement, signature, envelope]);
        let age = Age {
            asked: 0,
            clock_ahead: None,
        };
        let listed = Listed {
            computer: "giving route".into(),
            cards: vec![raw(data)],
            age,
        };
        let open = opening(data, None, true);
        let bytes = serde_json::to_vec(data).unwrap();
        let mut approval = Approval::new(time(0));
        approval.handle(Event::Open(open.clone()), time(0));
        approval.handle(Event::Listed(listed.clone()), time(0));
        for debug in [
            format!("{:?}", Reading::Answered(bytes.clone(), age)),
            format!("{:?}", Answered::Answered(bytes.clone(), age)),
            format!("{:?}", Answered::NotKnown(Some(came(data, 0)))),
            format!("{:?}", listed),
            format!("{:?}", open),
            format!("{:?}", Event::Came(came(data, 0))),
            format!("{:?}", Event::Open(open)),
            format!("{:?}", approval),
            format!("{:?}", approval.reading().unwrap()),
            format!("{:?}", glance(&raw(data), &names())),
            format!("{call:?}"),
        ] {
            assert!(
                ![statement.as_str(), signature, envelope]
                    .iter()
                    .any(|token| debug.contains(token))
            );
            assert!(!debug.contains(&format!("{bytes:?}")));
        }
        assert!(
            format!("{listed:?}").contains(&format!("card_bytes: [{}]", raw(data).get().len()))
        );
        assert!(
            format!("{:?}", Reading::Answered(bytes.clone(), age))
                .contains(&format!("reply_bytes: {}", bytes.len()))
        );
    }
    let call = Call {
        params: "even plain decline parameters are secret".into(),
        ..call
    };
    assert!(!format!("{call:?}").contains(&call.params));
}
