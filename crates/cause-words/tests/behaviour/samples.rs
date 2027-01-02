//! The samples of the contract, as its own repository has them.

use std::{fs, path::Path};

use cause_words::{Asked, Causes, Group, Reader, Step, Told, Where, tell};
use cortexkit_causes::CauseList;
use sentences::{Kind, Language, Of, text};
use serde_json::{Value, json};

use crate::refused::listed::wants;

fn sample(name: &str) -> Value {
    in_folder("causes-v1", name)
}

fn in_folder(folder: &str, name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(folder)
        .join(name);
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn told(causes: &Causes) -> Vec<Told> {
    let asked = Asked {
        module: "insula",
        changes: true,
        same_again: false,
        on: Where::Here,
    };
    tell(
        causes,
        &asked,
        &Reader {
            language: Language::English,
            names: &(),
        },
    )
}

#[test]
fn a_browser_permission_on_hold_does_not_confirm_a_revocation() {
    let reply = in_folder(
        "browser-permission-hold",
        "permissions.revoke.catching_up.json",
    );
    assert_eq!(reply["code"], "permissions_unavailable");
    let causes = Causes::from_detail(&reply["detail"]).unwrap();
    // A hold isn't a lost reply. Only the second case explicitly reports
    // uncertainty about whether the operation started.
    let mut uncertain = reply["detail"].clone();
    assert!(uncertain["causes"][0].get("started").is_none());
    uncertain["causes"][0]["started"] = Value::from("unknown");
    let uncertain = Causes::from_detail(&uncertain).unwrap();
    let asked = Asked {
        module: "cerebellum",
        changes: true,
        same_again: false,
        on: Where::Here,
    };
    let mut translations = std::collections::BTreeSet::new();
    for language in Language::ALL {
        let reader = Reader {
            language,
            names: &(),
        };
        let rows = tell(&causes, &asked, &reader);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.code, "shared_permissions_paused");
        assert!(row.is_known && !row.can_try_again, "{language:?}");
        assert!(row.doubt.is_none(), "{language:?}");
        let lost = tell(&uncertain, &asked, &reader);
        assert!(
            lost[0].doubt.is_some() && !lost[0].can_try_again,
            "{language:?}"
        );
        assert_eq!(lost[0].says, row.says);
        let reason = text(&row.says);
        let advice = text(row.help.as_ref().unwrap());
        assert!(!reason.is_empty() && !advice.is_empty());
        assert!(translations.insert(reason.clone()), "{language:?}");
        if language == Language::English {
            assert_eq!(
                reason,
                "This computer may have missed a change from your other computers. Until it knows, shared permissions don’t count here, and Fonsos ask again."
            );
            assert_eq!(
                advice,
                "If this lasts, the page “Computers” in Alfonso says why."
            );
        }
    }
}

#[test]
fn every_sample_has_a_sentence_for_each_of_its_entries() {
    // The codes in them are invented, so each gets the sentence of its group.
    let sign_in = "Usage Limits has a problem with a sign-in or a key.";
    let limit = "Usage Limits ran into a limit.";
    let elsewhere = "origin-vault has a problem with a sign-in or a key.";
    for (name, says) in [
        ("error-one-cause.json", vec![sign_in]),
        ("passed-on-error.json", vec![limit, elsewhere]),
        ("health-report.json", vec![sign_in, limit]),
        ("row.json", vec![sign_in]),
        ("unknown-code.json", vec![limit]),
        ("unknown-group.json", vec!["Usage Limits has a problem."]),
    ] {
        let sample = sample(name);
        let causes = Causes::from_object(sample.get("detail").unwrap_or(&sample)).unwrap();
        let told = told(&causes);
        let said: Vec<String> = told.iter().map(|told| text(&told.says)).collect();
        assert_eq!(said, says, "{name}");
        assert!(told.iter().all(|told| !told.is_known), "{name}");
    }
}

#[test]
fn what_cannot_be_read_is_left_out_as_the_contract_says() {
    let sample = sample("skipped-entries.json");
    let told = told(&Causes::from_detail(&sample["detail"]).unwrap());
    let codes: Vec<&str> = told.iter().map(|told| told.code.as_str()).collect();
    assert_eq!(Value::from(codes), sample["kept_codes"]);
    // Only the first one speaks of the whole.
    assert!(told[1].doubt.is_none() && !told[1].can_try_again);
    assert_eq!(told[2].group, Group::OTHER);
    for (name, detail) in sample["none_details"].as_object().unwrap() {
        assert!(Causes::from_detail(detail).is_none(), "{name}");
    }
}

#[test]
fn every_type_of_a_list_is_a_kind_of_filling() {
    let sample = sample("values.json");
    let list = CauseList::parse(sample["list"].to_string()).unwrap();
    let kinds = |code: &str| {
        let cause = list.causes.iter().find(|cause| cause.code == code).unwrap();
        wants(&cause.values)
            .into_iter()
            .map(|value| value.kind)
            .collect::<Vec<_>>()
    };
    let options = ["expired", "revoked"].map(str::to_owned).to_vec();
    let choices = ["see_calendar", "send_email", "read_contacts"].map(str::to_owned);
    assert_eq!(
        kinds("all_kinds"),
        [
            Kind::Choice(options),
            Kind::Choices(choices.to_vec()),
            Kind::Count,
            Kind::Duration,
            Kind::Money,
            Kind::Name,
            Kind::Names,
            Kind::Quote,
            Kind::Size,
            Kind::Thing(Of::Computer),
            Kind::Time,
            Kind::Place,
        ]
    );
    // A kind of thing that nobody knows here is shown like a name.
    assert_eq!(kinds("thing_unknown_of")[0], Kind::Thing(Of::Other));
}

#[test]
fn recorded_choices_keep_the_words_and_the_full_count() {
    let values = sample("values.json");
    let causes = Causes::from_object(&json!({"causes": [values["entries"]["every_value_type"]]}))
        .unwrap()
        .to_vec();
    assert_eq!(
        causes[0].values.get("choices"),
        Some(&cause_words::Value::Choices {
            choices: ["see_calendar", "send_email"].map(str::to_owned).to_vec(),
            total: 3,
        })
    );

    let list = CauseList::parse(sample("list.json").to_string()).unwrap();
    let permission = list
        .causes
        .iter()
        .find(|entry| entry.code == "permissions_missing")
        .unwrap();
    assert_eq!(
        wants(&permission.values)[0].kind,
        Kind::Choices(
            ["see_calendar", "send_email", "read_contacts"]
                .map(str::to_owned)
                .to_vec()
        )
    );
}

#[test]
fn recorded_lists_reject_malformed_choice_declarations() {
    let refused = sample("refused-lists.json");
    let cases = refused["cases"].as_array().unwrap();
    for (name, reason) in [
        ("choices_without_options", "missing_choice_options"),
        ("choices_empty_options", "missing_choice_options"),
        ("choices_bad_option", "invalid_choice_option"),
        ("choices_duplicate_option", "duplicate_choice_option"),
    ] {
        let case = cases.iter().find(|case| case["name"] == name).unwrap();
        let error = CauseList::parse(case["list"].to_string()).unwrap_err();
        assert_eq!(error.kind(), reason, "{name}");
    }
}

/// The first answers with causes that a part of CortexKit gives. Each has a sentence of its own in every language.
#[test]
fn what_usage_limits_answers_has_its_own_sentences() {
    let rows = in_folder("quota-wire-v7", "usage-get.json");
    let of_rows = (rows["result"].as_array().unwrap().iter()).filter_map(Causes::from_object);
    let mut answers: Vec<Causes> = of_rows.collect();
    for name in [
        "error-kind_needed.json",
        "error-reset_answer_missing.json",
        "error-reset_refused.json",
        "nothing-to-reset.json",
        "error-reset_not_on_plan.json",
    ] {
        let answer = in_folder("quota-wire-v7", name);
        let at = answer.get("detail").unwrap_or(&answer["result"]);
        answers.push(Causes::from_object(at).unwrap());
    }
    let says = [
        "OpenAI doesn’t accept this key.",
        "Claude has a problem at the moment.",
        "This account has several kinds of saved resets.",
        "No clear answer came from Anthropic.",
        "Anthropic refused to use the reset.",
        "This Claude account has no saved reset left.",
        "Anthropic doesn’t allow a saved reset with this account’s plan. Nothing was used.",
    ];
    let english: Vec<String> = answers.iter().map(|its| text(&told(its)[0].says)).collect();
    assert_eq!(english, says);
    // Only after one of them can the reset have been used all the same.
    let doubts = answers.iter().map(|its| told(its)[0].doubt.is_some());
    assert_eq!(
        doubts.collect::<Vec<_>>(),
        [false, false, false, true, false, false, false]
    );
    // Nothing was started at either of the two, and only at the first one another try can end differently.
    let again = |place: usize| told(&answers[place])[0].can_try_again;
    assert!(again(4) && !again(6));

    for causes in &answers {
        for language in Language::ALL {
            let asked = Asked {
                module: "insula",
                changes: true,
                same_again: false,
                on: Where::Here,
            };
            let reader = Reader {
                language,
                names: &(),
            };
            let [told] = &tell(causes, &asked, &reader)[..] else {
                panic!("one cause each")
            };
            assert!(told.is_known, "{}", told.code);
            assert_eq!(told.says.language, language, "{}", told.code);
        }
    }
}

/// Usage Limits isn't well for two reasons at once, and each has its own sentence. When it's well, nothing is said.
#[test]
fn the_health_of_usage_limits_names_every_reason() {
    let causes = Causes::from_object(&in_folder("quota-wire-v7", "health-vault-locked.json"));
    let told = told(&causes.unwrap());
    assert!(told.iter().all(|told| told.is_known));
    let codes: Vec<&str> = told.iter().map(|told| told.code.as_str()).collect();
    assert_eq!(codes, ["vault_locked", "resets_held_back"]);
    let steps: Vec<_> = told.iter().map(|told| told.step).collect();
    assert_eq!(steps, [Some(Step::UnlockVault), Some(Step::OpenSettings)]);
    assert!(Causes::from_object(&in_folder("quota-wire-v7", "health-ok.json")).is_none());
}
