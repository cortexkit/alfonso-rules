//! What the vault asks for, on the cards of a Fonso: the facts, the switches, how long, and both ways of the answer.

use phone_signed::{
    ApprovalKey, CantSign, Choice, Facts, Lasts, Named, NoAnswer, NothingOn, OnlyNo, Pairing, Part,
    PublicKey, Reach, SecretUse, SignedCard, SignsAs, TimeState, Vault, VaultCall, VaultFirst,
};
use serde_json::{Value, json};

use crate::{
    recorded::small,
    support::{
        MINUTE, Phone, at, bare, by, card_of_statement, decode, install_card, item, parts,
        recorded_keys, sample, signed, statement, use_card, without_features,
    },
};

/// When the samples' requests are answered. The request of a Fonso ends ten minutes later.
pub const ISSUED: i64 = 1_700_000_000_000;
const ONE: &str = "01HF7YAT000000000000000001";
const TWO: &str = "01HF7YAT000000000000000002";
const THREE: &str = "01HF7YAT000000000000000003";

#[test]
fn a_program_exposes_exactly_one_run_and_only_with_a_complete_statement() {
    let rows = sample("secret-program-input-v1/statements.json");
    let cases = rows.as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for row in cases {
        let statement = &row["statement"];
        let raw = use_card(&[
            json!({"request_id":statement["request_id"],"statement_b64url":row["b64url"]}),
        ]);
        let card = signed(&raw);
        let Some(Facts::SecretUse(data)) = card.facts() else {
            panic!("missing request")
        };
        let phone_signed::Wants::Program {
            path,
            file,
            argument_lines,
            folder,
            name,
            program,
            ..
        } = &data.requests[0].says.as_ref().unwrap().wants
        else {
            panic!("wrong request kind")
        };
        assert_eq!(name, "restic-repo");
        assert_eq!(
            program,
            if row["case"] == "home-windows" {
                "restic.exe"
            } else {
                "restic"
            }
        );
        assert_eq!(json!(path), statement["run"]["path"]);
        assert_eq!(json!(file), statement["run"]["file"]);
        assert_eq!(json!(argument_lines), row["argumentLines"]);
        assert_eq!(json!(folder), statement["workdir"]);
        assert_eq!(data.requests[0].only_no, None);
        assert_eq!(
            card.choices().map(|one| one.lasts).collect::<Vec<_>>(),
            [Some(Lasts::Once)],
            "{:?}",
            card.only_no()
        );
        assert!(card.decline().is_some());
    }
    let refused = sample("secret-program-input-v1/refusals.json");
    let bad = refused.as_array().unwrap();
    assert_eq!(bad.len(), 27);
    for row in bad {
        let raw = use_card(
            row["filing"]["params"]["secret_use"]["items"]
                .as_array()
                .unwrap(),
        );
        let card = signed(&raw);
        assert!(card.choices().next().is_none(), "{}", row["case"]);
        let Some(Facts::SecretUse(data)) = card.facts() else {
            panic!("missing refusal")
        };
        assert!(data.requests[0].says.is_none(), "{}", row["case"]);
    }
}

#[test]
fn the_recorded_unfamiliar_requester_never_offers_a_password() {
    let rows = sample("secret-program-input-v1/refusals.json");
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["case"] == "other-kind-of-asker")
        .unwrap();
    let raw = use_card(
        row["filing"]["params"]["secret_use"]["items"]
            .as_array()
            .unwrap(),
    );
    let card = signed(&raw);
    assert!(card.choices().next().is_none());
    assert!(
        card.prepare("once", by(&Phone::new(7).key()), at(ISSUED))
            .is_err()
    );
    assert!(card.decline().is_some());
}

#[test]
fn a_program_can_only_be_approved_for_a_recognized_requester_role() {
    let mut body = sample("secret-program-input-v1/statements.json")[0]["statement"].clone();
    for role in ["head", "worker", "future_role"] {
        body["scope"]["kind"] = json!(role);
        let card = signed(&use_card(&[item(&statement(&body))]));
        assert_eq!(
            card.choices().next().is_some(),
            role != "future_role",
            "{role}: {:?}",
            card.only_no()
        );
        if role == "future_role" {
            // The statement reader rejects an unfamiliar program scope before it can name a requester.
            assert_eq!(card.only_no(), [OnlyNo::Unreadable("statement_b64url")]);
            let Some(Facts::SecretUse(data)) = card.facts() else {
                panic!("missing refusal")
            };
            assert!(data.requests[0].says.is_none());
            assert!(
                card.prepare("once", by(&Phone::new(7).key()), at(ISSUED))
                    .is_err()
            );
        }
        assert!(card.decline().is_some());
    }
}

#[test]
fn one_program_run_matches_the_recorded_envelope_on_the_paired_phone() {
    let routes = sample("secret-program-input-v1/routes.json");
    let route = &routes["paired-phone"];
    let raw = &route["get"]["reply"]["result"];
    // Both clients see the card, but only one declares that it can show how the program receives the password.
    assert_eq!(raw, &route["getOld"]["reply"]["result"]);
    assert_eq!(
        route["allowOld"]["reply"]["error"]["code"],
        "elicitation_invalid_choice"
    );
    let params = &route["answer"]["params"];
    let expected = decode(&params["envelope_b64url"]);
    let body: Value = serde_json::from_slice(&expected).unwrap();
    let key = ApprovalKey::new(body["device_fingerprint"].as_str().unwrap()).unwrap();
    let now = at(body["issued_at_ms"].as_i64().unwrap());
    let card = signed(raw);
    assert_eq!(card.only_no(), []);
    assert_eq!(card.on().len(), 1);
    let prepared = card.prepare("once", bare(&key), now).unwrap();
    assert_eq!(prepared.bytes(), expected);
    for longer in ["hour", "day", "session", "permanent"] {
        assert!(card.prepare(longer, bare(&key), now).is_err());
    }
    assert!(
        card.prepare("once", bare(&key), at(raw["expiresAtMs"].as_i64().unwrap()))
            .is_err()
    );
    let other = phone_signed::Place {
        this_vault: Some(format!("fed-computer:{}", "2".repeat(32))),
        ..Default::default()
    };
    let phone_signed::Reading::Here(wrong) =
        phone_signed::read(&serde_json::value::to_raw_value(raw).unwrap(), &other)
    else {
        panic!("card should still be readable")
    };
    assert!(wrong.choices().next().is_none());
    assert!(wrong.prepare("once", bare(&key), now).is_err());

    let mut mixed = raw.clone();
    let items = mixed["secretUse"]["items"].as_array_mut().unwrap();
    items.push(json!({"request_id":"unreadable-other-item"}));
    let mixed = signed(&mixed);
    for card in [&mixed, &mixed.switched(card.on())] {
        assert!(card.choices().next().is_none());
        assert!(card.prepare("once", bare(&key), now).is_err());
        assert!(card.decline().is_some());
    }
}

pub fn cases(path: &str, list: &str) -> Vec<Value> {
    sample(&format!("vault-statements-v1.1/{path}"))[list]
        .as_array()
        .unwrap()
        .clone()
}

/// What this statement of the owner says.
fn says(name: &str) -> Value {
    let case = (cases("statements.json", "cases").into_iter()).find(|case| case["name"] == name);
    parts(&case.unwrap()["statement_b64url"])
}

/// The same with other values in some places.
fn with(says: &Value, changes: &[(&str, Value)]) -> Value {
    let mut says = says.clone();
    for (name, value) in changes {
        says[*name] = value.clone();
    }
    says
}

fn card(all: &[Value]) -> SignedCard {
    let items: Vec<Value> = all.iter().map(|says| item(&statement(says))).collect();
    signed(&use_card(&items))
}

fn asked(card: &SignedCard) -> &SecretUse {
    match card.facts() {
        Some(Facts::SecretUse(asked)) => asked,
        other => panic!("not a Fonso's requests: {other:?}"),
    }
}

fn lengths(card: &SignedCard) -> Vec<Lasts> {
    card.choices().map(|choice| choice.lasts.unwrap()).collect()
}

fn why(card: &SignedCard) -> Vec<Option<OnlyNo>> {
    asked(card).requests.iter().map(|one| one.only_no).collect()
}

#[test]
fn every_envelope_is_that_of_the_owner_and_goes_its_way() {
    let mut compared = 0;
    for case in cases("envelopes.json", "cases") {
        let name = case["name"].as_str().unwrap();
        let items: Vec<Value> = case["items"].as_array().unwrap().clone();
        let first = parts(&items[0]["statement_b64url"]);
        let version = first["v"].as_str().unwrap();
        let is_install = version.starts_with("ck-secret-flow");
        let is_access = version.starts_with("ck-vault-access");
        let whole = signed(&if is_install {
            install_card(&first["flow"], &items)
        } else if is_access {
            card_of_statement(&items[0]["statement_b64url"])
        } else {
            use_card(&items)
        });
        assert_eq!(whole.only_no(), [], "{name}");
        let allowed: Vec<String> = match case["allowed"].as_array() {
            Some(allowed) => (allowed.iter())
                .map(|at| {
                    items[usize::try_from(at.as_u64().unwrap()).unwrap()]["request_id"]
                        .as_str()
                        .unwrap()
                        .to_owned()
                })
                .collect(),
            None => vec![first["request_id"].as_str().unwrap().to_owned()],
        };
        let card = whole.switched(&allowed);
        let phone = Phone::new(7);
        let recorded = case["device"]["approval_key"]
            .as_str()
            .map(|key| ApprovalKey::new(key).unwrap());
        let choice = if is_install || is_access {
            "allow"
        } else {
            case["duration"].as_str().unwrap()
        };
        // The recorded approval key belongs to nobody. So the bytes are compared with it, and the way with another one.
        let own = phone.key();
        let made =
            (card.prepare(choice, by(recorded.as_ref().unwrap_or(&own)), at(ISSUED))).unwrap();
        assert_eq!(made.bytes(), decode(&case["envelope_b64url"]), "{name}");

        let made = card.prepare(choice, by(&own), at(ISSUED)).unwrap();
        let signature = phone.sign(made.bytes());
        let is_fleet = first["mode"] == "fleet";
        assert_eq!(made.is_for_the_vault(), !is_fleet || is_install, "{name}");
        assert_eq!(
            card.vault_first().is_some(),
            made.is_for_the_vault(),
            "{name}"
        );
        if made.is_for_the_vault() {
            assert_eq!(
                made.answer(&signature, &phone.public()),
                Err(NoAnswer::OtherWay)
            );
            let both = made
                .for_the_vault(&signature, &phone.public(), &["one", "two"])
                .unwrap();
            let params: Value = serde_json::from_str(&both.params).unwrap();
            let answer: Value = serde_json::from_str(&both.answer).unwrap();
            assert_eq!(decode(&params["envelope_b64url"]), made.bytes(), "{name}");
            assert_eq!(both.requests, allowed, "{name}");
            assert_eq!(both.all_or_nothing, is_install || is_access, "{name}");
            assert_eq!(
                both.vault.as_deref(),
                first["member_id"].as_str().or(first["computer"].as_str())
            );
            assert_eq!(
                card.vault_first(),
                Some(VaultFirst {
                    vault: both.vault.clone()
                })
            );
            assert_eq!(Some(both.ends_at_ms), card.ends_at_ms());
            let mut expected = json!({
                "elicitationId": "el_1", "choiceId": "allow", "clientFeatures": ["one", "two"],
            });
            if is_access {
                assert_eq!(both.call, VaultCall::AccessApprove);
                assert!(params.get("card_ref").is_none());
            } else {
                assert_eq!(both.call, VaultCall::SecretApprove);
                assert_eq!(params["card_ref"], "el_1");
                if !is_fleet {
                    expected["envelope_b64url"] = params["envelope_b64url"].clone();
                }
            }
            assert_eq!(answer, expected, "{name}");
        } else {
            assert_eq!(
                made.for_the_vault(&signature, &phone.public(), &[]),
                Err(NoAnswer::OtherWay)
            );
            let answer = made.answer(&signature, &phone.public()).unwrap();
            let mut names: Vec<&String> = answer.keys().collect();
            names.sort_unstable();
            assert_eq!(
                names,
                [
                    "choiceId",
                    "elicitationId",
                    "envelope_b64url",
                    "signature_b64url"
                ]
            );
        }
        compared += 1;
    }
    assert_eq!(compared, 32);
}

/// A whole call, as the vault's contract prints it, with the vault's own signature.
#[test]
fn the_vaults_call_is_that_of_its_contract() {
    let mut card = sample("secret-use-approval-v1/single-phone-get.json")["result"].clone();
    card["elicitationId"] = "card-1".into();
    let card = signed(&card);
    let phone = Phone::new(7);
    let made = card.prepare("hour", by(&phone.key()), at(ISSUED)).unwrap();
    let mut expected = sample("vault-wire-contract-v1/approve.request.json");
    let signature = decode(&expected["signature_b64url"]);
    let both = made
        .for_the_vault(&signature, &phone.public(), &["secret-use-approval"])
        .unwrap();
    expected["signature_b64url"] = small(&expected["signature_b64url"]);
    assert_eq!(
        serde_json::from_str::<Value>(&both.params).unwrap(),
        expected
    );
}

#[test]
fn a_card_from_another_computer_is_answered_as_recorded() {
    let recorded = sample("secret-use-approval-v2/phone-allow.json");
    let card = signed(&recorded["reply"]["result"]["elicitation"]);
    let phone = Phone::new(7);
    let made = card.prepare("hour", by(&phone.key()), at(ISSUED)).unwrap();
    let signature = phone.sign(made.bytes());
    let both = made
        .for_the_vault(&signature, &phone.public(), &["secret-use-approval"])
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&both.answer).unwrap(),
        recorded["params"]
    );
    // The yes goes to the vault of one computer, and the card is on another one.
    let computer = |digit: &str| format!("fed-computer:{}", digit.repeat(32));
    assert_eq!(both.vault, Some(computer("2")));
    let says = asked(&card).requests[0].says.as_ref().unwrap();
    assert_eq!(
        (&says.vault.id, &says.asked_from),
        (&computer("2"), &Some(computer("1")))
    );
}

#[test]
fn cards_of_a_new_computer_are_answered_as_recorded() {
    let keys = recorded_keys();
    for name in [
        "v4",
        "local-v2",
        "local-v2-ssh",
        "v4-flat-host",
        "v4-flat-prefix",
        "v4-flat-login",
    ] {
        let file = |what: &str| {
            sample(&format!(
                "secret-use-fleet-statements-v1/{name}-{what}.json"
            ))
        };
        let card = signed(&file("get")["reply"]["result"]);
        assert_eq!(card.only_no(), [], "{name}");
        assert_eq!(card.vault_first(), None, "{name}");
        let params = &file("answer")["params"];
        let envelope = parts(&params["envelope_b64url"]);
        let key = &keys[envelope["device_fingerprint"].as_str().unwrap()];
        // It needs nothing but the approval key.
        let made = card
            .prepare(
                envelope["duration"].as_str().unwrap(),
                bare(key.fingerprint()),
                at(ISSUED),
            )
            .unwrap();
        let mut expected = without_features(params);
        let answer = made.answer(&decode(&params["signature_b64url"]), key);
        expected["signature_b64url"] = small(&params["signature_b64url"]);
        assert_eq!(answer.unwrap(), expected, "{name}");
        // The computer names itself on such a card.
        let vault = &asked(&card).requests[0].says.as_ref().unwrap().vault;
        assert_eq!(vault.name.as_deref(), Some("Study computer"), "{name}");
    }
    let no = sample("secret-use-fleet-statements-v1/paired-phone-v4-decline.json");
    let card = signed(&sample("secret-use-fleet-statements-v1/v4-get.json")["reply"]["result"]);
    let params = &no.pointer("/answer/params").unwrap_or(&no["params"]);
    assert_eq!(card.decline().unwrap(), without_features(params));
}

/// The vault asks and waits for a whole day. The yes counts from its own moment and not from the card's.
#[test]
fn a_yes_hours_after_the_card_is_what_the_vault_has_recorded() {
    let recorded = sample("secret-card-day-v1/cases.json");
    let cases = recorded["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let name = &case["case"];
        let filed = &case["filing"];
        let asks = &filed["params"]["secret_use"]["items"];
        let mut card = use_card(asks.as_array().unwrap());
        card["createdAtMs"] = filed["at_ms"].clone();
        let card = signed(&card);
        assert_eq!(card.only_no(), [], "{name}");
        let ends = case["statement"]["request_expires_at_ms"].as_i64().unwrap();
        assert_eq!(card.ends_at_ms(), Some(ends), "{name}");
        let answer = &case["answer"];
        let envelope = &answer["envelope"];
        let key = PublicKey::new(&decode(&answer["approval_public_key_b64url"])).unwrap();
        let length = envelope["duration"].as_str().unwrap();
        let yes = answer["at_ms"].as_i64().unwrap();
        let made = card.prepare(length, bare(key.fingerprint()), at(yes));
        let made = made.unwrap_or_else(|why| panic!("{name}: {why:?}"));
        assert_eq!(
            made.bytes(),
            decode(&answer["envelope_b64url"]),
            "{name}: {envelope}"
        );
        let sent = made.answer(&decode(&answer["signature_b64url"]), &key);
        assert_eq!(
            sent.unwrap()["envelope_b64url"],
            answer["envelope_b64url"],
            "{name}"
        );
        let late = card.prepare(length, bare(key.fingerprint()), at(ends));
        assert!(
            matches!(late, Err(CantSign::Time(TimeState::RequestOver))),
            "{name}"
        );
    }
}

/// The vault's name belongs to the id beside it. Another id contradicts what is signed, and none only leaves the vault without a name.
#[test]
fn a_vault_without_an_id_beside_its_name_has_no_name() {
    let card = sample("secret-use-fleet-statements-v1/v4-get.json")["reply"]["result"].clone();
    let with = |id: Option<&str>| {
        let mut card = card.clone();
        let computer = card["secretUse"]["computer"].as_object_mut().unwrap();
        computer.remove("member_id");
        computer.extend(id.map(|id| ("member_id".to_owned(), id.into())));
        signed(&card)
    };
    let without = with(None);
    assert_eq!(without.only_no(), []);
    let says = asked(&without).requests[0].says.clone().unwrap();
    assert_eq!(says.vault.name, None);
    let other = with(Some("fed-computer:00000000000000000000000000000000"));
    assert_eq!(other.only_no(), [OnlyNo::Contradiction("computer")]);
}

#[test]
fn a_card_says_who_asks() {
    let who = |path: &str, at: &str| {
        let card = signed(sample(path).pointer(at).unwrap());
        let says = asked(&card).requests[0].says.clone().unwrap();
        (says.asks.fonso, says.asks.part, card.only_no().to_vec())
    };
    let nameless = Named {
        id: "agent-A".to_owned(),
        name: None,
        named_by: String::new(),
        needs_id: true,
    };
    let fleet = "secret-use-fleet-statements-v1";
    let result = "/reply/result";
    // Neither a worker nor the Fonso itself may supply a name for the signed id.
    for (name, part) in [
        ("v4", Part::Itself),
        ("local-v2-ssh", Part::Itself),
        ("vault-worker", Part::Worker),
    ] {
        let path = format!("{fleet}/{name}-get.json");
        assert_eq!(
            sample(&path)["reply"]["result"]["subject"]["label"],
            "Cedar"
        );
        assert_eq!(who(&path, result), (Some(nameless.clone()), part, vec![]));
    }
    // The card calls this Fonso by its id. That's no name.
    let older = "local-secret-cards-served-v1.3";
    assert_eq!(
        who(&format!("{older}/sudo-vault-get-pending.json"), "/result"),
        (Some(nameless), Part::Itself, vec![])
    );
    // On an older computer a program can ask, or a worker of nobody that the vault knows. The card itself says a name for
    // the worker's Fonso, but the vault hasn't signed one, so it isn't used.
    assert_eq!(
        who(&format!("{older}/ssh-vault-get-pending.json"), "/result"),
        (None, Part::Itself, vec![])
    );
    assert_eq!(
        who(
            &format!("{older}/sudo-vault-worker-get-pending.json"),
            "/result"
        ),
        (None, Part::Worker, vec![])
    );
    // A new computer always knows the Fonso that asks.
    for name in ["v4", "local-v2-sudo", "local-v2-ssh"] {
        let (fonso, _, only_no) = who(&format!("{fleet}/null-agent-{name}-get.json"), result);
        assert_eq!((fonso, only_no), (None, vec![OnlyNo::NoFonso]), "{name}");
    }
}

#[test]
fn a_computer_without_a_name_has_none() {
    let mut served =
        sample("secret-use-fleet-statements-v1/unmatched-member-get.json")["reply"]["result"]
            .clone();
    let vault = |card: &SignedCard| asked(card).requests[0].says.as_ref().unwrap().vault.clone();
    let id = format!("fed-computer:{}", "3".repeat(32));
    let card = signed(&served);
    assert_eq!(
        vault(&card),
        Vault {
            id: id.clone(),
            name: None
        }
    );
    assert_eq!(card.only_no(), []);
    let computer = &mut served["secretUse"]["computer"];
    computer["name_source"] = "paired".into();
    computer["name"] = "Attic\u{202e} computer".into();
    assert_eq!(vault(&signed(&served)), Vault { id, name: None });
}

/// None of this is signed, but it's drawn beside what is.
#[test]
fn a_card_about_somebody_else_leaves_only_the_no() {
    let served = sample("secret-use-fleet-statements-v1/v4-get.json")["reply"]["result"].clone();
    let reason = |change: &dyn Fn(&mut Value)| {
        let mut card = served.clone();
        change(&mut card);
        signed(&card).only_no().to_vec()
    };
    let subject = reason(&|card| {
        card["subject"] = json!({"agentId": "agent-B", "headAgentId": "agent-B", "label": "Lark"});
    });
    assert_eq!(subject, [OnlyNo::Contradiction("subject")]);
    // The worker and its Fonso. The statement names one of the two.
    let worker = reason(&|card| card["subject"]["agentId"] = "agent-B".into());
    assert_eq!(worker, []);
    let computer = reason(&|card| {
        card["secretUse"]["computer"]["member_id"] =
            format!("fed-computer:{}", "4".repeat(32)).into();
    });
    assert_eq!(computer, [OnlyNo::Contradiction("computer")]);
    // Another request, which can't be allowed itself, names somebody else. That harms nobody.
    let beside = reason(&|card| {
        let good = card["secretUse"]["items"][0].clone();
        let mut hidden = parts(&good["statement_b64url"]);
        hidden["request_id"] = TWO.into();
        hidden["agent_id"] = "agent-A\u{200b}".into();
        card["secretUse"]["items"] = json!([item(&statement(&hidden)), good]);
    });
    assert_eq!(beside, []);
    let options = reason(&|card| card["options"][0]["id"] = "allow_all".into());
    assert_eq!(options, [OnlyNo::Choices]);
    let check = reason(&|card| card["requirePresence"] = true.into());
    assert_eq!(check, [OnlyNo::NeedsMore]);
}

fn three() -> [Value; 3] {
    let key = says("use-v1-api-key");
    [
        key.clone(),
        with(
            &says("use-v1-login"),
            &[
                ("request_id", TWO.into()),
                ("request_expires_at_ms", (ISSUED + 5 * MINUTE).into()),
            ],
        ),
        with(
            &key,
            &[
                ("request_id", THREE.into()),
                ("durations", json!(["permanent"])),
            ],
        ),
    ]
}

#[test]
fn what_can_be_chosen_depends_on_the_switches() {
    let [key, login, lasting] = three();
    let short = with(&login, &[("durations", json!(["session", "once"]))]);
    let card = card(&[key, short, lasting]);
    assert_eq!(card.only_no(), []);
    // All of them are on at first, and these three share no length.
    assert_eq!(card.on(), [ONE, TWO, THREE]);
    assert_eq!(
        (card.nothing_on(), lengths(&card)),
        (Some(NothingOn::NoLengthInCommon), vec![])
    );
    assert_eq!(
        card.prepare("once", by(&Phone::new(7).key()), at(ISSUED))
            .unwrap_err(),
        CantSign::NotOffered
    );
    // The page has to know which vault it is about before anything can be chosen.
    assert!(card.vault_first().is_some());

    let one = card.switched(&[ONE]);
    assert_eq!(
        lengths(&one),
        [
            Lasts::Once,
            Lasts::HourFromNow,
            Lasts::Day,
            Lasts::UntilRevoked
        ]
    );
    assert_eq!(one.ends_at_ms(), Some(ISSUED + 10 * MINUTE));
    // In the order of the contract, and not in that of the statement or of the caller.
    let two = card.switched(&[TWO, ONE]);
    assert_eq!(
        (two.on(), lengths(&two)),
        (
            &[ONE.to_owned(), TWO.to_owned()][..],
            vec![Lasts::Once, Lasts::Day]
        )
    );
    assert_eq!(two.ends_at_ms(), Some(ISSUED + 5 * MINUTE));
    let lasting = card.switched(&[THREE, ONE, ONE]);
    assert_eq!(lengths(&lasting), [Lasts::UntilRevoked]);
    assert_eq!(lasting.nothing_on(), None);

    let none: [&str; 0] = [];
    assert_eq!(card.switched(&none).nothing_on(), Some(NothingOn::NoneOn));
    let other = card.switched(&[ONE, "01HF7YAT000000000000000009"]);
    assert_eq!(
        (other.nothing_on(), lengths(&other)),
        (Some(NothingOn::NotUsable), vec![])
    );
    // It can be switched back, and the facts are always those of the whole card.
    let back = other.switched(&[ONE, TWO]);
    assert_eq!(back.facts(), card.facts());
    assert_eq!(lengths(&back), lengths(&two));
}

#[test]
fn only_what_is_on_is_signed_in_the_order_of_the_card() {
    let [key, login, _] = three();
    let third = with(&key, &[("request_id", THREE.into())]);
    let card = card(&[key, login, third]).switched(&[THREE, TWO]);
    let phone = Phone::new(7);
    let made = card
        .prepare("session", by(&phone.key()), at(ISSUED))
        .unwrap();
    let envelope: Value = serde_json::from_slice(made.bytes()).unwrap();
    let ids: Vec<&Value> = (envelope["items"].as_array().unwrap().iter())
        .map(|item| &item["request_id"])
        .collect();
    assert_eq!(ids, [TWO, THREE]);
    let ids = vec![TWO.to_owned(), THREE.to_owned()];
    let signature = phone.sign(made.bytes());
    let both = made
        .for_the_vault(&signature, &phone.public(), &[])
        .unwrap();
    assert_eq!((both.requests, both.all_or_nothing), (ids, false));
}

#[test]
fn a_choice_says_how_far_it_reaches() {
    let choices = |all: &[Value]| -> Vec<Choice> { card(all).choices().cloned().collect() };
    let far: Vec<bool> = choices(&[says("use-v1-api-key")])
        .iter()
        .map(|one| one.reaches_far)
        .collect();
    assert_eq!(far, [false, false, false, true]);
    let everybody = says("use-v1-fonso-and-workers");
    let lasting = with(&says("use-v1-api-key"), &[("request_id", TWO.into())]);
    let reach = Reach::OnlyVault {
        vault: format!("fed-computer:{}", "2".repeat(32)),
    };
    for all in [vec![everybody.clone()], vec![lasting, everybody]] {
        let expected = Choice {
            id: "permanent".to_owned(),
            lasts: Some(Lasts::UntilRevoked),
            workers: Some(true),
            reach: reach.clone(),
            reaches_far: true,
            grant_id: None,
        };
        assert_eq!(choices(&all), [expected]);
    }
}

/// The good ones stay usable, and the bad one stays on the page, in its place and with its reason.
#[test]
fn one_bad_request_leaves_the_others_usable() {
    let [key, login, _] = three();
    let newer = with(
        &key,
        &[
            ("v", "ck-secret-use-statement/v9".into()),
            ("request_id", THREE.into()),
        ],
    );
    let hidden = with(
        &key,
        &[
            ("request_id", THREE.into()),
            ("agent_id", "agent-A\u{200b}".into()),
        ],
    );
    let mixed = with(
        &key,
        &[
            ("request_id", THREE.into()),
            ("secret", login["secret"].clone()),
        ],
    );
    let workers = with(
        &key,
        &[
            ("request_id", THREE.into()),
            ("coverage", "agent_and_workers".into()),
        ],
    );
    let good = [item(&statement(&key)), item(&statement(&login))];
    let bad: Vec<(Value, OnlyNo)> = vec![
        (item(&statement(&newer)), OnlyNo::NewerVersion),
        (
            json!({"request_id": THREE, "statement_b64url": "e30"}),
            OnlyNo::Unreadable("statement_b64url"),
        ),
        (
            json!({"request_id": THREE}),
            OnlyNo::Unreadable("statement_b64url"),
        ),
        (json!(7), OnlyNo::Unreadable("statement_b64url")),
        (item(&statement(&hidden)), OnlyNo::HiddenCharacters),
        (item(&statement(&mixed)), OnlyNo::Contradiction("secret")),
        (
            item(&statement(&workers)),
            OnlyNo::Contradiction("durations"),
        ),
        (
            json!({"request_id": THREE, "statement_b64url": good[0]["statement_b64url"]}),
            OnlyNo::Contradiction("request_id"),
        ),
    ];
    for (bad, reason) in bad {
        for place in 0..3 {
            let mut items = good.to_vec();
            items.insert(place, bad.clone());
            let card = signed(&use_card(&items));
            assert_eq!(card.only_no(), [], "{reason:?}");
            let mut expected = vec![None, None];
            expected.insert(place, Some(reason));
            assert_eq!(why(&card), expected);
            assert_eq!(card.on(), [ONE, TWO]);
            assert_eq!(lengths(&card).len(), 4);
            // It can't be switched on, and nothing of it is signed.
            assert_eq!(
                card.switched(&[ONE, THREE]).nothing_on(),
                Some(NothingOn::NotUsable)
            );
            let made = card
                .prepare("once", by(&Phone::new(7).key()), at(ISSUED))
                .unwrap();
            let envelope = String::from_utf8(made.bytes().to_vec()).unwrap();
            assert!(!envelope.contains(THREE), "{envelope}");
        }
        // Alone, its reason is that of the card.
        let alone = signed(&use_card(&[bad]));
        assert_eq!((alone.only_no(), alone.nothing_on()), (&[reason][..], None));
        assert!(alone.decline().is_some());
    }
}

#[test]
fn requests_that_contradict_each_other_leave_only_the_no() {
    let key = with(&says("use-v1-api-key"), &[("request_id", TWO.into())]);
    let first = says("use-v1-api-key");
    let computer = |digit: &str| Value::from(format!("fed-computer:{}", digit.repeat(32)));
    let forwarded = with(
        &says("use-v2-asked-from-another-computer"),
        &[("request_id", TWO.into())],
    );
    for (second, reason) in [
        (with(&key, &[("member_id", computer("5"))]), "member_id"),
        (forwarded, "asking_member_id"),
        (with(&key, &[("agent_id", "agent-B".into())]), "asker"),
        (with(&key, &[("agent_id", Value::Null)]), "asker"),
        (
            with(&says("use-v4-api-key"), &[("request_id", TWO.into())]),
            "mode",
        ),
        (says("local-v1-sudo"), "statement_b64url"),
        (first.clone(), "request_id"),
    ] {
        let card = card(&[first.clone(), second]);
        assert_eq!(card.only_no(), [OnlyNo::Contradiction(reason)]);
        // Each one can be read, and the page shows both.
        assert_eq!(why(&card), [None, None]);
        assert!(
            card.choices().next().is_none() && card.switched(&[ONE]).choices().next().is_none()
        );
    }
    // The vault names each request by its id. If a bad one has the same, nobody could tell which one it has granted.
    let twice = [
        item(&statement(&first)),
        json!({"request_id": ONE, "statement_b64url": "e30"}),
    ];
    assert_eq!(
        signed(&use_card(&twice)).only_no(),
        [OnlyNo::Contradiction("request_id")]
    );
}

/// An automation has a card of its own, and so has a program that wants into the vault.
#[test]
fn somebody_elses_request_leaves_only_the_no() {
    let key = item(&statement(&says("use-v1-api-key")));
    for other in ["flow-v1-api-key", "flow-connect-v2", "vault-access-grant"] {
        let other = item(&statement(&says(other)));
        for items in [vec![key.clone(), other.clone()], vec![other]] {
            let card = signed(&use_card(&items));
            assert_eq!(card.only_no(), [OnlyNo::Contradiction("statement_b64url")]);
        }
    }
}

#[test]
fn no_refused_statement_or_card_of_the_owner_can_be_allowed() {
    for case in cases("refusals.json", "statements") {
        let encoded = &case["statement_b64url"];
        if case["name"] == "a-fleet-statement-for-an-hour" {
            // Fleet requests can now offer an hour from the signature.
            let card = signed(&card_of_statement(encoded));
            assert_eq!(card.only_no(), []);
            assert_eq!(lengths(&card), [Lasts::Once, Lasts::HourFromNow]);
            continue;
        }
        // Beside a good one, so that only this statement can be the reason.
        let good = item(&statement(&with(
            &says("use-v1-api-key"),
            &[("request_id", TWO.into())],
        )));
        let bad = json!({"request_id": ONE, "statement_b64url": encoded});
        let card = signed(&use_card(&[good, bad]));
        let expected = if case["error"] == "unknown_version" {
            OnlyNo::NewerVersion
        } else {
            OnlyNo::Unreadable("statement_b64url")
        };
        assert_eq!(why(&card), [None, Some(expected)], "{}", case["name"]);
        assert_eq!(card.on(), [TWO], "{}", case["name"]);
        let alone = signed(&card_of_statement(encoded));
        assert!(
            !alone.only_no().is_empty() && alone.decline().is_some(),
            "{}",
            case["name"]
        );
    }
    for case in cases("refusals.json", "cards") {
        let items = case["items"].as_array().unwrap();
        // This one is good for us but for the one request, see above.
        if case["error"] == "unknown_version" {
            continue;
        }
        assert!(
            !signed(&use_card(items)).only_no().is_empty(),
            "{}",
            case["name"]
        );
        let flow = items
            .first()
            .map(|item| parts(&item["statement_b64url"])["flow"].clone());
        let install = signed(&install_card(&flow.unwrap_or_default(), items));
        assert!(!install.only_no().is_empty(), "{}", case["name"]);
    }
}

#[test]
fn there_are_sixteen_requests_at_most_and_all_are_shown() {
    let key = says("use-v1-api-key");
    let many = |count: usize| -> Vec<Value> {
        (0..count)
            .map(|number| {
                with(
                    &key,
                    &[(
                        "request_id",
                        format!("01HF7YAT0000000000000001{number:02}").into(),
                    )],
                )
            })
            .collect()
    };
    let most = card(&many(16));
    assert_eq!(
        (most.only_no(), asked(&most).requests.len(), most.on().len()),
        (&[][..], 16, 16)
    );
    assert!(
        most.prepare("permanent", by(&Phone::new(7).key()), at(ISSUED))
            .is_ok()
    );
    for count in [0, 17] {
        let card = card(&many(count));
        assert_eq!(
            (card.only_no(), card.facts()),
            (&[OnlyNo::Unreadable("secretUse")][..], None)
        );
    }
}

/// The two fingerprints sound alike. The statement decides, and never the caller.
#[test]
fn the_older_statements_need_the_pairing() {
    let key = Phone::new(7).key();
    let older = card(&[says("use-v1-api-key")]);
    assert_eq!(
        older.prepare("once", bare(&key), at(ISSUED)).unwrap_err(),
        CantSign::NoPairing
    );
    let pairing = Pairing::new(&"ab".repeat(16)).unwrap();
    let named = |card: &SignedCard| {
        let by = SignsAs {
            pairing: Some(&pairing),
            ..bare(&key)
        };
        let made = card.prepare("once", by, at(ISSUED)).unwrap();
        let envelope: Value = serde_json::from_slice(made.bytes()).unwrap();
        envelope["device_fingerprint"].as_str().unwrap().to_owned()
    };
    assert_eq!(named(&older), pairing.as_str());
    assert_eq!(named(&card(&[says("use-v4-api-key")])), key.as_str());
}

/// What a vault wouldn't take: a time before the request, or at its end.
#[test]
fn a_yes_names_a_time_that_the_vault_takes() {
    let key = Phone::new(7).key();
    let [first, login, _] = three();
    let hour = 60 * MINUTE;
    let access = card_of_statement(&statement(&says("vault-access-grant")));
    let install = |name: &str| card_of_statement(&statement(&says(name)));
    let asks = |all: &[Value]| {
        let items: Vec<Value> = all.iter().map(|one| item(&statement(one))).collect();
        use_card(&items)
    };
    let made = |mut card: Value, at: Value| {
        card["createdAtMs"] = at;
        card
    };
    let at_once = |card: Value| made(card, ISSUED.into());
    let end = ISSUED + 10 * MINUTE;
    let one = || asks(std::slice::from_ref(&first));
    let for_a_day = with(
        &says("use-v4-api-key"),
        &[("request_expires_at_ms", (ISSUED + 24 * hour).into())],
    );
    // The card, the yes, the first moment that is taken for the request's beginning, and the end.
    for (card, choice, from, until) in [
        (at_once(one()), "once", ISSUED, end),
        (
            at_once(asks(&[says("use-v4-api-key")])),
            "once",
            ISSUED,
            end,
        ),
        (at_once(asks(&[says("local-v1-sudo")])), "once", ISSUED, end),
        (at_once(install("flow-v1-api-key")), "allow", ISSUED, end),
        (at_once(access), "allow", ISSUED, ISSUED + hour),
        // A request can wait for a whole day.
        (
            at_once(asks(std::slice::from_ref(&for_a_day))),
            "once",
            ISSUED,
            ISSUED + 24 * hour,
        ),
        // Without a word of the card, or with one that can't be right, it can be as old as a day.
        (install("flow-connect-v2"), "allow", end - 24 * hour, end),
        (one(), "once", end - 24 * hour, end),
        (made(one(), "soon".into()), "once", end - 24 * hour, end),
        (made(one(), 0.into()), "once", end - 24 * hour, end),
        // Two of different age end with the older one.
        (
            at_once(asks(&[first.clone(), login])),
            "once",
            ISSUED,
            ISSUED + 5 * MINUTE,
        ),
    ] {
        let card = signed(&card);
        let state = |ms: i64| card.timing(choice, at(ms)).unwrap().state;
        let issued = |ms: i64| {
            let made = card.prepare(choice, by(&key), at(ms))?;
            let envelope: Value = serde_json::from_slice(made.bytes()).unwrap();
            Ok(envelope["issued_at_ms"].as_i64().unwrap())
        };
        assert_eq!((state(from), issued(from)), (TimeState::Open, Ok(from)));
        assert_eq!(issued(from + 1), Ok(from + 1));
        // A phone that is a little behind signs with the first moment.
        assert_eq!(
            (state(from - 1), issued(from - 1)),
            (TimeState::Open, Ok(from))
        );
        let behind = from - 5 * MINUTE;
        assert_eq!((state(behind), issued(behind)), (TimeState::Open, Ok(from)));
        let wrong = TimeState::CheckClock;
        assert_eq!(
            (state(behind - 1), issued(behind - 1)),
            (wrong, Err(CantSign::Time(wrong)))
        );
        assert_eq!(issued(until - 1), Ok(until - 1));
        let over = TimeState::RequestOver;
        assert_eq!(
            (state(until), issued(until)),
            (over, Err(CantSign::Time(over)))
        );
        assert_eq!(card.ends_at_ms(), Some(until));
    }
}

/// A name of the card that the vault wouldn't take is left out. It's only for the vault's own list.
#[test]
fn a_strange_card_id_doesnt_stop_the_vaults_call() {
    let phone = Phone::new(7);
    for (id, fits) in [
        ("e".repeat(64), true),
        ("e".repeat(65), false),
        ("é".to_owned(), false),
    ] {
        let mut card = use_card(&[item(&statement(&says("use-v1-api-key")))]);
        card["elicitationId"] = id.as_str().into();
        let made = signed(&card)
            .prepare("once", by(&phone.key()), at(ISSUED))
            .unwrap();
        let signature = phone.sign(made.bytes());
        let both = made
            .for_the_vault(&signature, &phone.public(), &[])
            .unwrap();
        let params: Value = serde_json::from_str(&both.params).unwrap();
        assert_eq!(params.get("card_ref").is_some(), fits);
        let answer: Value = serde_json::from_str(&both.answer).unwrap();
        assert_eq!(answer["elicitationId"], id.as_str());
        // Neither text holds up in a log.
        let shown = format!("{both:?}");
        assert!(
            !shown.contains(params["signature_b64url"].as_str().unwrap()),
            "{shown}"
        );
        assert!(
            !shown.contains(params["envelope_b64url"].as_str().unwrap()),
            "{shown}"
        );
    }
}
