//! What the vault says about a recovery key during a restore and in the cloud backup.

use cause_words::{Asked, Causes, Reader, Told, Where, on_computer, tell};
use sentences::{Language, text};
use serde_json::{Value, json};

const KEY_ID: &str = "aec4dddd678f50f442f2948f835c09d8";

/// The one cause in `causes`, as a person reads it on the computer where it happened.
fn told(module: &str, causes: &Value, language: Language) -> Told {
    told_on(module, causes, language, Where::Here)
}

fn told_on(module: &str, causes: &Value, language: Language, on: Where) -> Told {
    let causes = Causes::from_object(&json!({"causes": causes})).unwrap();
    let asked = Asked {
        module,
        changes: false,
        same_again: false,
        on,
    };
    let reader = Reader {
        language,
        names: &(),
    };
    let mut all = tell(&causes, &asked, &reader);
    assert_eq!(all.len(), 1);
    all.remove(0)
}

/// What the vault's own tests have recorded of a step of a restore.
fn recorded(case: &str) -> Value {
    let cases = include_str!("../../fixtures/restore-key-earlier-v1/cases.json");
    let cases: Vec<Value> = serde_json::from_str(cases).unwrap();
    let case = cases.iter().find(|one| one["case"] == case).unwrap();
    serde_json::from_str(case["stdout"].as_str().unwrap()).unwrap()
}

#[test]
fn an_earlier_recovery_key_is_asked_for_with_its_id_and_without() {
    let refused = recorded("earlier_with_id")["causes"].take();
    let refused_without = recorded("earlier_without_id")["causes"].take();
    let left_out = recorded("nothing_after_skip")["todo"].take();
    // The vault leaves the value out here in the same way, but has recorded only the refusal without it.
    let mut left_out_without = left_out.clone();
    left_out_without[0]
        .as_object_mut()
        .unwrap()
        .remove("values")
        .unwrap();

    for (code, with, without) in [
        ("recovery_key_earlier", &refused, &refused_without),
        ("restore_earlier_recovery_key", &left_out, &left_out_without),
    ] {
        for language in Language::ALL {
            let [with, without] = [with, without].map(|causes| told("claustrum", causes, language));
            for told in [&with, &without] {
                assert_eq!(told.code, code);
                assert!(told.is_known, "{code} in {language:?}");
                assert_eq!(told.says.language, language);
            }
            assert_eq!(with.says, without.says);
            let [with, without] = [with, without].map(|told| text(&told.help.unwrap()));
            assert!(with.contains(KEY_ID), "{with}");
            assert!(!without.contains(KEY_ID) && with != without, "{without}");
        }
    }
    // The same step fails again until somebody has entered the other key.
    assert!(!told("claustrum", &refused, Language::English).can_try_again);
}

#[test]
fn the_vault_and_the_backup_warn_of_a_false_entry_with_the_same_words() {
    for language in Language::ALL {
        let [vault, backup] = [
            ("claustrum", "recovery_lock_wrong_entry"),
            ("engram", "recovery_lock_wrong"),
        ]
        .map(|(module, code)| {
            let told = told(
                module,
                &json!([{"code": code, "group": "settings"}]),
                language,
            );
            assert!(told.is_known, "{module} in {language:?}");
            assert_eq!(told.says.language, language);
            (text(&told.says), text(&told.help.unwrap()))
        });
        assert_eq!(vault, backup);
    }
}

#[test]
fn the_false_entry_warning_only_adds_reassurance_when_the_vault_knows() {
    let without = json!([{"code": "recovery_lock_wrong_entry", "group": "settings"}]);
    let with = json!([{
        "code": "recovery_lock_wrong_entry", "group": "settings", "values": {"own_words": "open"}
    }]);
    for language in Language::ALL {
        let warning = told("claustrum", &without, language);
        let prefix = text(&warning.says);
        let mut endings = Vec::new();
        for on in [
            Where::Here,
            on_computer("", None, language),
            on_computer("studio", Some("c1"), language),
        ] {
            let old = told_on("claustrum", &without, language, on.clone());
            assert!(old.is_known, "{language:?}");
            assert_eq!(text(&old.says), prefix);
            let new = told_on("claustrum", &with, language, on);
            assert!(new.is_known, "{language:?}");
            assert_eq!(new.says.language, language);
            assert_eq!(new.help, warning.help);
            let line = text(&new.says);
            let ending = line
                .strip_prefix(&prefix)
                .unwrap_or_else(|| panic!("{language:?}: {line}"));
            assert!(ending.contains("24"), "{language:?}: {line}");
            assert!(
                !endings.iter().any(|other| other == ending),
                "{language:?}: {line}"
            );
            endings.push(ending.to_owned());
        }
        assert!(endings[2].contains("studio"), "{language:?}: {endings:?}");
    }
}

#[test]
fn only_the_status_for_older_vaults_offers_the_acceptance_command() {
    for language in Language::ALL {
        let [status, mismatch] =
            ["recovery_lock_needs_person", "recovery_lock_mismatch"].map(|code| {
                let told = told(
                    "claustrum",
                    &json!([{"code": code, "group": "settings"}]),
                    language,
                );
                assert!(told.is_known, "{code} in {language:?}");
                assert_eq!(told.says.language, language);
                assert!(told.help.is_some(), "{code} in {language:?}");
                told
            });
        assert_eq!(
            status.command.as_deref(),
            Some("ck auth recovery-key cover")
        );
        assert_eq!(mismatch.command, None);
    }
}
