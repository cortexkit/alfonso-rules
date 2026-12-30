use approval_words::{App, CheckTitle, Headline, SignWords, glance, page, sign};
use phone_approval::{
    Action, Age, Allow, Approval, Came, Event, Names, Now, Opening, ReadId, Reading, SecondKey,
    Sign, Signer, Signing, SigningHere, TransferAttempt, Yes,
};
use phone_signed::{Choice, Facts, Pairing, PublicKey, Reach};
use phone_signed_fakes::{
    computer::{Phone, canonical, decode, encode, sha256},
    sample,
};
use sentences::{Language, text};
use serde_json::{Value, json, value::to_raw_value};
use service_answers::Json;

mod recordings;

const VAULT: &str = "fed-computer:9a1b770246dc582398a10d395abc782d";
const DEVICE: &str = "631968a1641a33ad3b7d67095a32da5e";
const PAYLOAD: &str = "vaultRecoveryTransfer";
const NICKNAME: &str = "Local nickname that should not appear";

fn get(file: &str, name: &str) -> Value {
    sample(&format!("vault-recovery-transfer-served-v1/{file}.json"))["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["case"] == name)
        .unwrap()["reply"]["result"]
        .clone()
}

fn app(language: Language) -> App<'static> {
    App {
        language,
        computer: &|_| Some(NICKNAME.into()),
        ..super::APP
    }
}

fn names() -> Names {
    Names {
        computer: NICKNAME.into(),
        computers: phone_signed::Place {
            this_vault: Some(VAULT.into()),
            own_names: vec![phone_signed::OwnName {
                machine_id: "290d6c6d47130e08ad8c4de6889cbd56".into(),
                name: NICKNAME.into(),
            }],
            ..Default::default()
        },
        ..Default::default()
    }
}

fn raw(card: &Value) -> Json {
    to_raw_value(card).unwrap().into()
}

fn moment(steady: i64) -> Now {
    Now {
        steady,
        real: 1_900_000_000_000 + steady,
    }
}

fn opening(card: &Value, cached: bool) -> Opening {
    Opening {
        id: card["elicitationId"].as_str().unwrap().into(),
        computer: "giving route".into(),
        card: cached.then(|| Came {
            computer: "giving route".into(),
            card: raw(card),
            age: age(0),
        }),
        names: names(),
        own_device: Some(DEVICE.into()),
    }
}

fn age(asked: i64) -> Age {
    Age {
        asked,
        clock_ahead: None,
    }
}

fn opened(card: &Value) -> Approval {
    let mut approval = Approval::new(moment(0));
    approval.handle(Event::Open(opening(card, true)), moment(0));
    approval
}

fn get_id(actions: Vec<Action>) -> ReadId {
    let [Action::Read(number, _)] = actions.as_slice() else {
        panic!("expected one get: {actions:?}");
    };
    *number
}

fn read(number: ReadId, card: &Value, asked: i64) -> Event {
    Event::Read(
        number,
        Reading::Answered(serde_json::to_vec(card).unwrap(), age(asked)),
    )
}

fn phone() -> Phone {
    Phone::new(17)
}

fn signing(approval: &mut Approval, here: SigningHere) -> Vec<Action> {
    approval.handle(
        Event::Signing(Signing {
            about: approval.signs_for().unwrap(),
            here,
            clock: None,
            second: SecondKey::Not,
        }),
        moment(1),
    )
}

fn read_for_signer(card: &Value) -> (Approval, ReadId) {
    let mut approval = Approval::with_transfer_attempts(moment(0), Ok(vec![])).unwrap();
    let first = get_id(approval.handle(Event::Open(opening(card, false)), moment(0)));
    approval.handle(read(first, card, 0), moment(0));
    let second = get_id(signing(
        &mut approval,
        SigningHere::Ready(Box::new(Signer {
            key: PublicKey::new(&phone().public()).unwrap(),
            pairing: Pairing::new(DEVICE),
            session: None,
        })),
    ));
    (approval, second)
}

fn eligible(card: &Value) -> Approval {
    let (mut approval, second) = read_for_signer(card);
    approval.handle(read(second, card, 1), moment(1));
    approval
}

fn live_prompt(card: &Value) -> (Approval, Sign) {
    let mut approval = eligible(card);
    let prompt = prompt_for(&mut approval);
    (approval, prompt)
}

fn prompt_for(approval: &mut Approval) -> Sign {
    let version = approval.page().unwrap().version;
    let actions = approval.handle(
        Event::Allow(Allow {
            version,
            length: "allow".into(),
            things: vec![],
        }),
        moment(701),
    );
    let [Action::Sign(prompt)] = actions.as_slice() else {
        panic!("expected a strong-key prompt: {actions:?}")
    };
    prompt.as_ref().clone()
}

#[test]
fn recovery_transfer_signing_renders_eligible_page_and_real_prompt_without_a_fallback() {
    let english = app(Language::English);
    let mut card = get("local-wins", "get-pending-with-both-full-fingerprints");
    card["prompt"] = json!("UNTRUSTED prompt");
    card["servedAtMs"] = json!(1_700_000_000_000i64);
    let (mut approval, prompt) = live_prompt(&card);
    assert_eq!(
        text(&sign(&prompt.words, &english).unwrap().line),
        "From · Café Oak (9a1b770246dc582398a10d395abc782d) · To · Café Oak (cc397b399340c1ac6b296d735abc782d)"
    );
    approval.handle(
        Event::Signed(prompt.id, phone_approval::SignEnd::Cancelled, 702),
        Now {
            steady: 702,
            real: 0,
        },
    );
    let shown = page(&approval.reading().unwrap(), &english);
    let signed = shown.signed.as_ref().unwrap();
    assert_eq!(text(signed.yes.as_ref().unwrap()), "Give recovery key");
    assert!(signed.reach.is_none());
    assert!(!format!("{shown:?}").contains("UNTRUSTED"));

    for role in ["sender", "receiver"] {
        let mut card = get("phone-wins", "phone-get");
        let bad = with_one_unrenderable_name(&mut card, role);
        let (mut approval, prompt) = live_prompt(&card);
        assert!(sign(&prompt.words, &english).is_none());
        let end = phone_approval::SignEnd::NotPossible(phone_approval::NoCheck::Other);
        assert!(
            approval
                .handle(Event::Signed(prompt.id, end, 702), moment(702))
                .is_empty()
        );
        let shown = page(&approval.reading().unwrap(), &english);
        let signed = shown.signed.as_ref().unwrap();
        assert!(signed.yes.is_none() && signed.transfer.is_none());
        assert_eq!(shown.options.len(), 1);
        assert!(shown.head.asked_on.is_none());
        let rendered = format!("{shown:?}");
        for forbidden in [
            bad.as_str(),
            "Hidden gap",
            "Café Oak",
            "Lake Desk",
            "5abc782d",
            "747a14d6",
            NICKNAME,
        ] {
            assert!(!rendered.contains(forbidden));
        }
    }
}

fn fields(approval: &Approval) -> SignWords {
    let page = approval.page().unwrap();
    SignWords {
        facts: page.signed.unwrap().facts,
        who: page.who,
        place: page.place,
        vault: None,
        choice: Choice {
            id: "allow".into(),
            reach: Reach::OnlyVault {
                vault: VAULT.into(),
            },
            lasts: None,
            workers: None,
            reaches_far: false,
            grant_id: None,
        },
    }
}

#[test]
fn recovery_transfer_reader_renders_only_inventory_words_on_page_prompt_and_row() {
    let mut served = get("phone-wins", "phone-get");
    served["title"] = json!("UNTRUSTED title");
    served["prompt"] = json!("UNTRUSTED prompt");
    served["options"][0]["label"] = json!("UNTRUSTED button");
    served["facts"][0]["value"] = json!("UNTRUSTED facts");
    served["words"]["prompt"]["values"]["sender"] = json!("UNTRUSTED word value");
    served["words"]["facts"][1]["value"]["values"]["id"] = json!("UNTRUSTED display id");
    let approval = opened(&served);
    let english = app(Language::English);
    let row = glance(&phone_approval::glance(&raw(&served), &names()), &english);
    assert!(row.card.is_none() && row.asked_on.is_none());
    assert_eq!(text(&row.above), "Approval needed");
    let Headline::App(line) = row.line else {
        panic!("the list must not draw card prose")
    };
    assert_eq!(
        text(&line),
        "Give the recovery key of Café Oak to Lake Desk 🦆?"
    );
    let shown = page(&approval.reading().unwrap(), &english);
    assert!(shown.card.is_none() && shown.options.is_empty());
    let signed = shown.signed.as_ref().unwrap();
    assert!(signed.yes.is_none() && signed.reach.is_none());
    assert_eq!(signed.no_yes.len(), 1);
    assert_eq!(
        text(&signed.no_yes[0]),
        "Setting up approvals from this phone for Café Oak…"
    );
    assert_eq!(text(&signed.question.title), text(&line));
    let description = signed.transfer.as_ref().unwrap();
    assert_eq!(
        text(&description.title),
        "Recovery key for another computer"
    );
    let rows = description
        .rows
        .each_ref()
        .map(|one| (text(&one.title), text(one.line.as_ref().unwrap())));
    assert_eq!(rows[0], ("From".into(), "Café Oak (…5abc782d)".into()));
    assert_eq!(rows[1], ("To".into(), "Lake Desk 🦆 (…747a14d6)".into()));
    assert_eq!(rows[2], ("What it opens".into(), "Any cloud backup or copy of a vault that this key protects, including keys in it that are kept on one computer only.".into()));
    assert_eq!(
        rows[3],
        (
            "Later".into(),
            "Removing Lake Desk 🦆 doesn’t take the key back".into()
        )
    );
    let prompt = sign(&fields(&approval), &english).unwrap();
    assert_eq!(prompt.title, CheckTitle::App(line));
    assert_eq!(
        text(&prompt.line),
        "From · Café Oak (…5abc782d) · To · Lake Desk 🦆 (…747a14d6)"
    );
    for surface in [format!("{shown:?}"), format!("{prompt:?}")] {
        assert!(!surface.contains("UNTRUSTED") && !surface.contains(NICKNAME));
    }

    let collision = get("local-wins", "get-pending-with-both-full-fingerprints");
    let approval = opened(&collision);
    let shown = page(&approval.reading().unwrap(), &english);
    let prompt = sign(&fields(&approval), &english).unwrap();
    let rows = shown.signed.unwrap().transfer.unwrap().rows;
    let sender = "Café Oak (9a1b770246dc582398a10d395abc782d)";
    let receiver = "Café Oak (cc397b399340c1ac6b296d735abc782d)";
    assert_eq!(text(rows[0].line.as_ref().unwrap()), sender);
    assert_eq!(text(rows[1].line.as_ref().unwrap()), receiver);
    assert!(
        text(&prompt.line)
            .split_once(sender)
            .is_some_and(|(_, rest)| rest.contains(receiver))
    );
}

fn with_one_unrenderable_name(card: &mut Value, role: &str) -> String {
    let bad = "Hidden  gap";
    let mut statement: Value =
        serde_json::from_slice(&decode(&card[PAYLOAD]["statement_b64url"])).unwrap();
    statement[role]["name"] = json!(bad);
    card[PAYLOAD]["statement_b64url"] = json!(encode(&canonical(&statement)));
    bad.into()
}

#[test]
fn recovery_transfer_outcomes_survive_description_failure_without_leaking_names() {
    let languages = [
        (Language::English, "Approval recorded"),
        (Language::German, "Genehmigung erfasst"),
        (Language::Spanish, "Aprobación registrada"),
        (Language::French, "Approbation enregistrée"),
        (Language::Turkish, "Onay kaydedildi"),
        (Language::SimplifiedChinese, "批准已记录"),
    ];
    let english = app(Language::English);
    let now = Now {
        steady: 0,
        real: 1_900_000_000_000,
    };
    let age = Age {
        asked: 0,
        clock_ahead: None,
    };
    for role in ["sender", "receiver"] {
        let mut win = get("phone-wins", "phone-winner-read");
        let bad = with_one_unrenderable_name(&mut win, role);
        let marker = TransferAttempt::new(
            "giving route".into(),
            win["elicitationId"].as_str().unwrap().into(),
            sha256(&decode(&win[PAYLOAD]["statement_b64url"])),
            win[PAYLOAD]["envelope_sha256"].as_str().unwrap().into(),
            DEVICE,
        )
        .unwrap();
        let mut approval = Approval::with_transfer_attempts(now, Ok(vec![marker.clone()])).unwrap();
        let actions = approval.handle(
            Event::Open(Opening {
                id: marker.id().into(),
                computer: marker.computer().into(),
                card: Some(Came {
                    computer: marker.computer().into(),
                    card: raw(&win),
                    age,
                }),
                names: names(),
                own_device: Some(DEVICE.into()),
            }),
            now,
        );
        let [Action::Read(get, _)] = actions.as_slice() else {
            panic!("expected one get")
        };
        let uncertain = page(&approval.reading().unwrap(), &english);
        assert_eq!(
            text(&uncertain.state.as_ref().unwrap().title),
            "It isn’t known whether this was allowed. Look on the computer."
        );
        assert_eq!(
            approval.transfer_attempts().collect::<Vec<_>>(),
            vec![&marker]
        );
        assert!(approval.take_settled_transfer_attempts().is_empty());

        assert!(
            approval
                .handle(
                    Event::Read(
                        *get,
                        Reading::Answered(serde_json::to_vec(&win).unwrap(), age)
                    ),
                    now
                )
                .is_empty()
        );
        assert_eq!(approval.take_settled_transfer_attempts(), vec![marker]);
        assert_eq!(approval.transfer_attempts().count(), 0);

        for (language, expected) in languages {
            let shown = page(&approval.reading().unwrap(), &app(language));
            let state = shown.state.as_ref().unwrap();
            assert_eq!(state.title.language, language);
            assert_eq!(text(&state.title), expected);
            assert!(state.line.is_none());
            for output in [format!("{shown:?}"), format!("{uncertain:?}")] {
                for forbidden in [
                    bad.as_str(),
                    "Hidden gap",
                    "Café Oak",
                    "Lake Desk",
                    "5abc782d",
                    "747a14d6",
                    NICKNAME,
                ] {
                    assert!(!output.contains(forbidden), "leaked {forbidden}");
                }
            }
            assert!(shown.options.is_empty() && shown.head.asked_on.is_none());
            assert!(shown.signed.as_ref().unwrap().transfer.is_none());
        }
    }
}

#[test]
fn recovery_transfer_reader_does_not_leak_either_name_or_id_when_one_phrase_fails() {
    let french = app(Language::French);
    for role in ["sender", "receiver"] {
        for (case, ended) in [("phone-get", false), ("phone-winner-read", true)] {
            let mut card = get("phone-wins", case);
            let bad = with_one_unrenderable_name(&mut card, role);
            let approval = opened(&card);
            let reading = approval.reading().unwrap();
            let words = fields(&approval);
            let Some(Facts::RecoveryTransfer(facts)) = words.facts.as_deref() else {
                panic!("not a transfer")
            };
            let signed_names = facts
                .names
                .as_ref()
                .expect("the decoder accepts this unrenderable name");
            assert_eq!(
                if role == "sender" {
                    &signed_names.sender
                } else {
                    &signed_names.receiver
                },
                &bad
            );
            assert!(sign(&words, &french).is_none());
            let shown = page(&reading, &french);
            let signed = shown.signed.as_ref().unwrap();
            assert!(signed.transfer.is_none() && signed.yes.is_none());
            assert_eq!(signed.question.title.language, Language::French);
            assert_eq!(
                text(&signed.question.title),
                "Cette demande est illisible ici. Elle ne peut donc pas être autorisée."
            );
            assert!(shown.head.asked_on.is_none());
            assert_eq!(shown.state.is_some(), ended);
            if let Some(state) = &shown.state {
                assert_eq!(text(&state.title), "Autorisé");
                assert!(state.line.is_none());
            }
            let row = glance(&phone_approval::glance(&raw(&card), &names()), &french);
            assert!(row.asked_on.is_none());
            let Headline::App(ref title) = row.line else {
                panic!("unreadable list row")
            };
            assert_eq!(title.language, Language::French);
            assert_eq!(
                text(title),
                "Cette version d’Alfonso ne peut pas lire cette demande."
            );
            for output in [format!("{shown:?}"), format!("{row:?}")] {
                for forbidden in [
                    bad.as_str(),
                    "Hidden gap",
                    "Café Oak",
                    "Lake Desk",
                    "5abc782d",
                    "747a14d6",
                    NICKNAME,
                ] {
                    assert!(!output.contains(forbidden), "leaked {forbidden}");
                }
                assert!(!output.contains("English"));
            }
            if !ended {
                // A host must not display an otherwise eligible typed button if its description failed.
                let mut typed = reading.page().clone();
                typed.signed.as_mut().unwrap().yes = Some(Yes {
                    choice: words.choice,
                    things: vec![],
                    is_armed: false,
                });
                assert!(super::page(&typed, &french).signed.unwrap().yes.is_none());
            }
        }
    }
}
