//! Every sentence as a person reads it: `tests/pages` has a file for each part of CortexKit and each language.
//!
//! After a change of words, run this test with `UPDATE=1` and read what changed in the files.

use std::{collections::BTreeSet, fmt::Write as _, fs, path::Path};

use cause_words::{
    Asked, Group, PhraseProblem, Reader, Told, Where, command_title, known_name, link_title,
    phrase, system_question,
};
use cortexkit_causes::{CauseList, PhraseDefinition, Text, ThingOf, ValueSpec, ValueType};
use sentences::{Language, Of, Piece, Sentence, TimeForm};
use serde_json::{Map, Value, json};

use crate::{chat_bots, history, questions, told_when};

/// Connected Devices trims the name to fit the English prompt. Other languages must keep
/// that same name, including any ellipsis, within the system's 200-character limit.
#[test]
fn a_hub_question_fits_with_the_whole_name_sent_by_the_computer() {
    let mut over = Vec::new();
    for (choice, limit) in [("rejoin", 118), ("leave", 86)] {
        for target in ["山".repeat(limit), format!("{}…", "a".repeat(limit - 1))] {
            let input =
                json!({"code":"choose_computer_hub", "values":{"choice":choice,"target":target}});
            let Text::Phrase(source) = Text::from_json(&input).unwrap() else {
                unreachable!()
            };
            for language in Language::ALL {
                let reader = Reader {
                    language,
                    names: &(),
                };
                let line =
                    shown(&phrase(&source, "callosum", Some(&Where::Here), &reader).unwrap());
                assert!(line.contains(&target), "{language:?}: {line}");
                let length = line.chars().count();
                if length > 200 {
                    over.push((choice, language, length));
                }
            }
        }
    }
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn an_unknown_device_is_never_described_as_this_computer() {
    for kind in [
        "phone",
        "paired_computer",
        "this_computer",
        "paired computer",
        "tablet",
    ] {
        let input = json!({"code": "ask_approver_device", "values": {
            "device": {"text":"Juniper"}, "kind": kind, "fingerprint":"A1B2-C3D4"
        }});
        let Text::Phrase(source) = Text::from_json(&input).unwrap() else {
            unreachable!()
        };
        let known = matches!(kind, "phone" | "paired_computer" | "this_computer");
        for language in Language::ALL {
            let reader = Reader {
                language,
                names: &(),
            };
            for render in [cause_words::system_reason, system_question] {
                let answer = render(&source, "subc", &reader);
                assert_eq!(answer.is_some(), known, "{language:?}: {kind}");
                if let Some(answer) = answer {
                    let text = shown(&answer);
                    assert!(
                        text.contains("Juniper") && text.contains("A1B2-C3D4"),
                        "{text}"
                    );
                }
            }
        }
    }
}

#[test]
fn next_try_keeps_the_time_for_the_device_and_disappears_when_due() {
    let at = 1_700_000_999_000;
    for language in Language::ALL {
        let line = |next| cause_words::next_try(language, next, at - 1);
        assert!(line(None).is_none());
        assert!(line(Some(at - 1)).is_none());
        assert!(line(Some(at - 2)).is_none());
        let next = line(Some(at)).unwrap();
        assert_eq!(next.language, language);
        assert!(
            matches!(next.pieces.as_slice(), [Piece::Words(_), Piece::Time { at: time, form: TimeForm::Moment }, ..] if *time == at)
        );
    }
}

#[test]
fn a_new_model_wait_reason_never_asks_for_a_paid_choice() {
    let asked = Asked {
        module: "prefrontal",
        changes: false,
        same_again: false,
        on: Where::Here,
    };
    for language in Language::ALL {
        // An older computer only sends the stored code, which decides nothing and is never shown.
        let older = json!({"code":"task_waits_for_model", "group":"wait", "values":{"reason":"paid_choice"}});
        let line = |reason: &str| {
            let entry = json!({"code":"task_waits_for_model", "group":"wait", "values":{"reason":"a_stored_code","waits_for":reason}});
            let told = told_when(language, &entry, &asked);
            assert!(told.is_known);
            assert_eq!(told.says.language, language);
            let text = shown(&told.says);
            assert!(!text.contains(reason));
            text
        };
        let other = line("a_future_reason");
        assert_eq!(other, line("another_future_reason"));
        assert_eq!(other, shown(&told_when(language, &older, &asked).says));
        let lines = [
            line("paid_choice"),
            line("concurrency_full"),
            line("routing_outage"),
            other,
        ];
        assert_eq!(
            lines.iter().collect::<BTreeSet<_>>().len(),
            4,
            "{language:?}"
        );
        if language == Language::English {
            assert_eq!(lines[3], "Waits for a model.");
        }
    }
}

#[test]
fn all_sentences_read_as_they_did() {
    let mut changed = Vec::new();
    for language in Language::ALL {
        for (module, page) in [
            ("general", general(language)),
            ("account", module("account", language)),
            ("aft", module("aft", language)),
            ("astrocyte", module("astrocyte", language)),
            ("basal", module("basal", language)),
            ("broca", module("broca", language)),
            ("callosum", module("callosum", language)),
            ("cerebellum", module("cerebellum", language)),
            ("cingulate", module("cingulate", language)),
            ("cingulate-grant", module("cingulate-grant", language)),
            ("ck", module("ck", language)),
            ("claustrum", module("claustrum", language)),
            ("colliculus", module("colliculus", language)),
            ("cortexkit-doctor", module("cortexkit-doctor", language)),
            ("cortexkit-restore", module("cortexkit-restore", language)),
            ("cortexkit-store", module("cortexkit-store", language)),
            ("cortexkit-tls", module("cortexkit-tls", language)),
            ("engram", module("engram", language)),
            ("entorhinal", module("entorhinal", language)),
            ("fusiform", module("fusiform", language)),
            ("insula", module("insula", language)),
            ("llm-runner", module("llm-runner", language)),
            ("magic-context", module("magic-context", language)),
            ("motor", module("motor", language)),
            ("occipital", module("occipital", language)),
            ("plexus", module("plexus", language)),
            ("prefrontal", module("prefrontal", language)),
            ("striatum", module("striatum", language)),
            ("subc", module("subc", language)),
            ("synapse", module("synapse", language)),
            ("thalamus-harness", module("thalamus-harness", language)),
            ("wernicke", module("wernicke", language)),
            ("example", module("example", language)),
        ] {
            let name = format!("{module}.{}.txt", language.tag());
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/pages")
                .join(&name);
            if std::env::var_os("UPDATE").is_some() {
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, &page).unwrap();
            }
            if fs::read_to_string(&path).is_ok_and(|before| before == page) {
                continue;
            }
            changed.push(name);
        }
    }
    assert!(
        changed.is_empty(),
        "run this test with UPDATE=1 and read what changed in {changed:?}"
    );
}

#[test]
fn aft_pages_keep_the_released_causes_phrases_and_commands() {
    let list = CauseList::parse(include_str!("../../words/aft/causes.json")).unwrap();
    assert_eq!(list.causes.len(), 70);
    assert_eq!(list.phrases.len(), 58);
    let commands = [
        ("bubblewrap_install_apt", "sudo apt install bubblewrap"),
        ("bubblewrap_install_dnf", "sudo dnf install bubblewrap"),
        (
            "bubblewrap_needs_ubuntu_setup",
            r#"sudo sh -c "apt install bubblewrap apparmor-profiles && cd /etc/apparmor.d && cp /usr/share/apparmor/extra-profiles/bwrap-userns-restrict . && apparmor_parser -r bwrap-userns-restrict""#,
        ),
        ("data_format_file_unreadable", "ck doctor --issue"),
        ("database_damaged", "ck doctor"),
        ("database_part_damaged", "ck doctor"),
        (
            "plugin_needs_update",
            "npx @cortexkit/aft@latest doctor --fix",
        ),
        (
            "saved_keys_need_memory_protection",
            "ck setup operator-prompt",
        ),
        ("settings_retired_keys", "ck doctor --fix"),
        ("tools_not_ready", "ck doctor"),
        (
            "windows_sandbox_needs_shell",
            "winget install --id Microsoft.PowerShell --source winget",
        ),
    ];
    for language in Language::ALL {
        for cause in &list.causes {
            let expected = commands
                .iter()
                .find_map(|(code, command)| (*code == cause.code).then_some(*command));
            for (label, values, on) in samples(&cause.values, language) {
                let entry =
                    json!({"code": cause.code, "group": cause.group.as_str(), "values": values});
                let asked = Asked {
                    module: "aft",
                    changes: false,
                    same_again: false,
                    on,
                };
                let told = told_when(language, &entry, &asked);
                assert!(told.is_known, "{}: {label}", cause.code);
                assert_eq!(told.says.language, language, "{}: {label}", cause.code);
                assert_eq!(told.command.as_deref(), expected, "{}: {label}", cause.code);
            }
        }
    }
}

fn module(module: &str, language: Language) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("words")
        .join(module)
        .join("causes.json");
    let list = CauseList::parse(fs::read_to_string(path).unwrap()).unwrap();
    if module == "ck" {
        assert_eq!(list.causes.len(), 381);
        assert!(
            list.causes
                .iter()
                .any(|cause| cause.code == "network_clock_wrong")
        );
    }
    let backup_and_restore = module == "engram";
    if backup_and_restore {
        let retired: Vec<_> = list
            .causes
            .iter()
            .filter(|cause| cause.retired)
            .map(|cause| cause.code.as_str())
            .collect();
        assert_eq!(
            retired,
            [
                "archive_ticket_unknown",
                "backup_retired_list_unavailable",
                "capture_halted",
                "job_cancelled",
                "restore_database_check_problem",
                "restore_origin_unknown",
                "restore_prepared_expectation_missing",
            ]
        );
        assert_eq!(
            list.causes.iter().filter(|cause| !cause.retired).count(),
            95
        );
    }
    let browser_and_computer_use = module == "cerebellum";
    if browser_and_computer_use {
        // Its versions before 0.5.0 still send these, on the card for a whole reply to an email.
        let retired = list.phrases.iter().filter(|phrase| phrase.retired);
        assert_eq!(
            retired.map(|one| one.code.as_str()).collect::<Vec<_>>(),
            [
                "ask_to_send_this_reply",
                "dont_reply",
                "email_already_answered",
                "email_looks_automatic",
                "email_not_checked",
                "email_sender_not_proven",
                "mail_adds_it_below",
                "note",
                "original_email",
                "reply",
                "reply_to_this_email",
            ]
        );
    }
    let connected_devices = module == "callosum";
    if connected_devices {
        // Its versions before 0.1.19 still ask this one.
        let retired = list.phrases.iter().filter(|phrase| phrase.retired);
        assert_eq!(
            retired.map(|one| one.code.as_str()).collect::<Vec<_>>(),
            ["pair_introduced_computer"]
        );
    }
    let mut page = String::new();
    // Keep checking existing translations even after retirement. The older list-unavailable code never had one.
    for cause in list.causes.iter().filter(|cause| {
        !cause.retired || (backup_and_restore && cause.code != "backup_retired_list_unavailable")
    }) {
        let _ = writeln!(page, "{}", cause.code);
        let mut before = BTreeSet::new();
        let mut samples = if backup_and_restore {
            backup_samples(&cause.values, language)
        } else {
            samples(&cause.values, language)
        };
        if module == "aft" && cause.code == "settings_invalid_jsonc" {
            samples.push(("without path or line".to_owned(), Map::new(), Where::Here));
        }
        if module == "prefrontal" && cause.code == "task_waits_for_model" {
            for reason in ["paid_choice", "concurrency_full", "routing_outage"] {
                let mut values = Map::new();
                values.insert("reason".into(), json!(reason));
                values.insert("waits_for".into(), json!(reason));
                samples.push((reason.to_owned(), values, Where::Here));
            }
        }
        // Some of its reasons are about the computer that adds and others about the new one, so each is read beside every kind of computer.
        if connected_devices && cause.code == "computer_add_unfinished" {
            for (reason, form) in forms(&cause.values[0]) {
                let values = Map::from_iter([("reason".to_owned(), form)]);
                for (place, on) in [
                    (
                        "on studio",
                        cause_words::on_computer("studio", Some("c1"), language),
                    ),
                    (
                        "on one without a name",
                        cause_words::on_computer("", None, language),
                    ),
                ] {
                    samples.push((format!("reason {reason}, {place}"), values.clone(), on));
                }
            }
        }
        let ck_updated = module == "ck"
            && matches!(
                cause.code.as_str(),
                "core_update_incomplete"
                    | "folder_has_unknown_files"
                    | "module_setting_invalid"
                    | "module_setting_unknown"
                    | "no_room"
                    | "proxy_setting_invalid"
                    | "service_port_in_use"
                    | "unknown_module"
                    | "update_cleanup_blocked"
                    | "update_closed_low_space"
                    | "update_interrupted"
                    | "update_module_unhealthy"
                    | "update_running"
                    | "update_undo_interrupted"
                    | "update_undo_running"
                    | "update_undo_unconfirmed"
            );
        if ck_updated {
            samples.extend(without_optional_values(&cause.values, &samples[0].1));
        }
        let drains = module == "ck" && cause.code.starts_with("drain_");
        if drains {
            samples = drain_samples(&cause.code, samples, language);
        }
        for (label, mut values, on) in samples {
            if ck_updated {
                ck_values(&cause.code, &mut values, language);
            }
            // Its command ends in this name.
            if module == "callosum" && cause.code == "identity_put_aside" {
                values.insert("name".to_owned(), json!("identity.before-3"));
            }
            let entry =
                json!({"code": cause.code, "group": cause.group.as_str(), "values": values});
            let asked = Asked {
                module,
                changes: false,
                same_again: false,
                on,
            };
            let told = told_when(language, &entry, &asked);
            assert!(told.is_known, "{module}/{} with {entry}", cause.code);
            if backup_and_restore
                || ck_updated
                || drains
                || (module == "llm-runner" && cause.code == "spending_unsettled")
            {
                assert_eq!(
                    told.says.language, language,
                    "{module}/{}: {label}",
                    cause.code
                );
            }
            write(&mut page, &label, &told, language, &mut before);
        }
        page.push('\n');
    }
    if !list.phrases.is_empty() {
        page.push_str("Phrases\n\n");
    }
    let phrases = list.phrases.iter();
    let keeps_retired = browser_and_computer_use || connected_devices;
    for definition in phrases.filter(|phrase| !phrase.retired || keeps_retired) {
        let _ = writeln!(page, "{} ({})", definition.code, definition.r#as.as_str());
        let mut before = BTreeSet::new();
        let questions = (module == "callosum")
            .then(|| questions::samples(definition, language))
            .flatten();
        let is_question = questions.is_some();
        let permissions = (module == "cingulate")
            .then(|| history::samples(&definition.code, language))
            .flatten();
        let is_permission = permissions.is_some();
        let of_chat_bots = (module == "wernicke").then(|| chat_bots::samples(definition));
        // Every one of these samples is a whole question, as its service sends it, so each has to be read.
        let is_whole = is_question || is_permission || of_chat_bots.is_some();
        let mut samples = match questions.or(permissions).or(of_chat_bots) {
            Some(all) if is_question => {
                let named = cause_words::on_computer("Laptop", Some("c2"), language);
                let unnamed = cause_words::on_computer("", None, language);
                all.into_iter()
                    .flat_map(|(label, values)| {
                        [
                            (label.clone(), values.clone(), Where::Here),
                            (format!("{label}, on Laptop"), values.clone(), named.clone()),
                            (
                                format!("{label}, on one without a name"),
                                values,
                                unnamed.clone(),
                            ),
                        ]
                    })
                    .collect()
            }
            Some(all) => (all.into_iter())
                .map(|(label, values)| (label, values, Where::Here))
                .collect(),
            None => samples(&definition.values, language),
        };
        // The question of the CortexKit service: whoever asks can be a program whose path nobody knows.
        if module == "subc"
            && let Some((_, full, on)) = samples.first().cloned()
            && full.contains_key("who")
        {
            let mut pathless = full;
            pathless.insert("who".to_owned(), json!("program"));
            pathless.remove("program");
            samples.push(("who program without its path".to_owned(), pathless, on));
        }
        if module == "subc"
            && matches!(
                definition.code.as_str(),
                "ask_approver_key" | "ask_approver_device"
            )
        {
            // Earlier services sent the type in English. New ones send a choice that each language names.
            let kinds = if definition.code == "ask_approver_key" {
                ["phone", "paired computer", "this computer"]
            } else {
                ["phone", "paired_computer", "this_computer"]
            };
            samples = kinds
                .into_iter()
                .map(|kind| {
                    let values = Map::from_iter([
                        ("device".into(), json!({"text": "Juniper"})),
                        ("kind".into(), json!(kind)),
                        ("fingerprint".into(), json!("A1B2-C3D4")),
                    ]);
                    (format!("kind {kind}"), values, Where::Here)
                })
                .collect();
        }
        if module == "plexus" {
            samples.extend(rows(definition));
        }
        if module == "astrocyte" {
            samples.extend(monthly_scopes(definition));
        }
        for (label, mut values, on) in samples {
            if definition.r#as.as_str() == "system_reason" && !matches!(on, Where::Here) {
                continue;
            }
            if module == "cingulate" && !is_permission {
                for (name, value) in &mut values {
                    if let Some(better) = history::value(&definition.code, name) {
                        *value = better;
                    }
                }
            }
            for value in values.values_mut() {
                if let Some(object) = value.as_object_mut()
                    && let Some(id) = object.get("id").cloned()
                {
                    // These two send our own English names of parts, so their phrases are read with the names in each language.
                    let known = matches!(module, "cingulate" | "subc")
                        .then(|| match id.as_str() {
                            Some("c1") => Some("studio".to_owned()),
                            Some(id) => known_name(Of::Module, id, Language::English),
                            None => None,
                        })
                        .flatten();
                    object
                        .entry("name")
                        .or_insert(known.map_or(id, Value::from));
                }
            }
            // Nobody asks to change a level to the same one.
            if module == "subc" && values.get("from").is_some_and(|from| *from == values["to"]) {
                values.insert("from".to_owned(), json!("careful"));
            }
            // The path is only there with a program.
            if module == "subc" && values.get("who").is_some_and(|who| who != "program") {
                values.remove("program");
            }
            // A card of Approvals has the name of whoever asks only when it says that there is one.
            if module == "cingulate" && values.get("who").is_some_and(|who| who != "named") {
                values.remove("asker");
            }
            // The word of a choice says which of these values a refusal has.
            if module == "cingulate-grant" {
                for (choice, words) in [
                    ("holder", ["project", "fonso"]),
                    ("site", ["host", "domain"]),
                    ("to", ["address", "domain"]),
                ] {
                    let Some(chosen) = values.get(choice).cloned() else {
                        continue;
                    };
                    for word in words {
                        if chosen != word {
                            values.remove(word);
                        } else if word == "fonso" {
                            values.insert(word.to_owned(), json!({"id": "f1", "name": "Juniper"}));
                        } else {
                            values.insert(word.to_owned(), json!(format!("a {word}")));
                        }
                    }
                }
            }
            // Only a sign-in in the browser has a profile, and nobody sends one with another kind.
            if definition.code == "sign_in_with" && values["how"] != "oauth" {
                values.remove("profile");
            }
            let source = json!({"code": definition.code, "values": values});
            let Text::Phrase(source) = Text::from_json(&source).unwrap() else {
                unreachable!()
            };
            let reader = Reader {
                language,
                names: &(),
            };
            let line = match phrase(&source, module, Some(&on), &reader) {
                Ok(sentence) if definition.r#as.as_str() == "system_reason" => {
                    let alone = system_question(&source, module, &reader)
                        .unwrap_or_else(|| panic!("{} has no other form", definition.code));
                    format!("{}\n        alone: {}", shown(&sentence), shown(&alone))
                }
                Ok(sentence) => shown(&sentence),
                Err(PhraseProblem::Untranslated) => "(not translated)".to_owned(),
                // An optional value can belong to only some of the forms, and nobody sends it with the others.
                Err(PhraseProblem::Unused(name))
                    if !is_whole
                        && definition
                            .values
                            .iter()
                            .any(|value| value.name == name && value.optional) =>
                {
                    continue;
                }
                Err(PhraseProblem::Value(name)) if label.ends_with(SOMEBODY_ELSES) => {
                    assert_eq!(name, "parts");
                    "(stays English)".to_owned()
                }
                Err(error) => panic!("{}: {error:?}", definition.code),
            };
            if before.insert(line.clone()) {
                let _ = writeln!(page, "    {label}: {line}");
            }
        }
        page.push('\n');
    }
    // The empty line separates entries; it doesn't belong after the last one.
    if page.ends_with("\n\n") {
        page.pop();
    }
    page
}

fn general(language: Language) -> String {
    let mut page = String::new();
    let unsure = json!({"code": "from_next_year", "group": "other", "started": "unknown"});
    for group in Group::KNOWN {
        let _ = writeln!(page, "{}", group);
        let entry = json!({"code": "from_next_year", "group": group});
        for module in ["insula", "claustrum", "daemon", "newer-than-this"] {
            let asked = Asked {
                module,
                changes: false,
                same_again: false,
                on: Where::Here,
            };
            let told = told_when(language, &entry, &asked);
            assert!(!told.is_known && told.says.language == language);
            write(&mut page, module, &told, language, &mut BTreeSet::new());
        }
        page.push('\n');
    }
    let asked = Asked {
        module: "insula",
        changes: true,
        same_again: false,
        on: Where::Here,
    };
    let doubt = told_when(language, &unsure, &asked).doubt.unwrap();
    let same_again = Asked {
        same_again: true,
        ..asked
    };
    let safely = told_when(language, &unsure, &same_again).doubt.unwrap();
    let _ = writeln!(page, "doubt\n    {}\n    {}", shown(&doubt), shown(&safely));
    let _ = writeln!(page, "\ncommand_title");
    for on in [
        Where::Here,
        cause_words::on_computer("studio", Some("c1"), language),
        cause_words::on_computer("", None, language),
    ] {
        let _ = writeln!(page, "    {}", shown(&command_title(language, &on)));
    }
    let _ = writeln!(page, "\nlink_title\n    {}", shown(&link_title(language)));
    for reason in [
        "admin_left",
        "app_removed",
        "moved",
        "disconnected",
        "ended",
    ] {
        let line = cause_words::github_ended(language, "acme", Some(reason)).unwrap();
        let _ = writeln!(page, "\ngithub_{reason}\n    {}", shown(&line));
    }
    let unnamed = cause_words::device_to_pair_again("", language);
    let _ = writeln!(page, "\nunnamed_device\n    {unnamed}");
    page
}

/// The sentences of one sample, if they don't stand there already.
fn write(
    page: &mut String,
    label: &str,
    told: &Told,
    asked: Language,
    before: &mut BTreeSet<String>,
) {
    let mut lines = String::new();
    let _ = writeln!(lines, "{}", shown(&told.says));
    for (name, part) in [("short", &told.short), ("help", &told.help)] {
        if let Some(part) = part {
            let _ = writeln!(lines, "        {name}: {}", shown(part));
        }
    }
    if let Some(command) = &told.command {
        let _ = writeln!(lines, "        command: {command}");
    }
    if let Some(link) = told.link {
        let _ = writeln!(lines, "        link: {link}");
    }
    for quote in &told.quotes {
        let _ = writeln!(lines, "        quote: {} ({:?})", quote.text, quote.from);
    }
    if told.says.language != asked {
        let _ = writeln!(lines, "        in {:?}", told.says.language);
    }
    if before.insert(lines.clone()) {
        let _ = write!(page, "    {label}: {lines}");
    }
}

/// What the rows of Service Connections need beside the samples of single values: an address belongs to some places and not to others, and two
/// numbers in one sentence each choose a form.
fn rows(definition: &PhraseDefinition) -> Vec<(String, Map<String, Value>, Where)> {
    let named = |name: &str| definition.values.iter().find(|value| value.name == name);
    let full: Map<String, Value> = (definition.values.iter())
        .map(|value| (value.name.clone(), forms(value).remove(0).1))
        .collect();
    let mut rows = Vec::new();
    if let (Some(place), Some(address)) = (named("place"), named("address"))
        && address.optional
    {
        let mut without = full.clone();
        without.remove("address");
        if place.optional {
            without.remove("place");
            rows.push(("without a place".to_owned(), without, Where::Here));
        } else {
            for (word, chosen) in forms(place) {
                without.insert("place".to_owned(), chosen);
                let label = format!("place {word} without an address");
                rows.push((label, without.clone(), Where::Here));
            }
        }
    }
    if named("actions").is_some() && named("connections").is_some() {
        for actions in [1, 1_000_000] {
            for connections in [1, 1_000_000] {
                let mut both = full.clone();
                both.insert("actions".to_owned(), json!(actions));
                both.insert("connections".to_owned(), json!(connections));
                let label = format!("actions {actions}, connections {connections}");
                rows.push((label, both, Where::Here));
            }
        }
    }
    rows
}

/// The Spending Tracker's limits have a sentence for each owner of the limit in each period. The samples of single values have the other
/// owners only with the day, so these have them with the month.
fn monthly_scopes(definition: &PhraseDefinition) -> Vec<(String, Map<String, Value>, Where)> {
    let named = |name: &str| definition.values.iter().find(|value| value.name == name);
    let (Some(_), Some(scope)) = (named("period"), named("scope")) else {
        return Vec::new();
    };
    let mut full: Map<String, Value> = (definition.values.iter())
        .map(|value| (value.name.clone(), forms(value).remove(0).1))
        .collect();
    full.insert("period".to_owned(), json!("month"));
    let others = forms(scope).into_iter().skip(1);
    let samples = others.map(|(word, chosen)| {
        let mut values = full.clone();
        values.insert("scope".to_owned(), chosen);
        (format!("period month, scope {word}"), values, Where::Here)
    });
    samples.collect()
}

/// The label of a set of parts of CortexKit with one that somebody else made.
const SOMEBODY_ELSES: &str = "with a part of somebody else";

/// A report can leave out more than one optional detail, independently of the others.
fn without_optional_values(
    specs: &[ValueSpec],
    full: &Map<String, Value>,
) -> Vec<(String, Map<String, Value>, Where)> {
    let names: Vec<_> = specs
        .iter()
        .filter(|value| value.optional)
        .map(|value| value.name.as_str())
        .collect();
    (0_usize..1 << names.len())
        .filter(|mask| mask.count_ones() > 1)
        .map(|mask| {
            let mut values = full.clone();
            let mut omitted = Vec::new();
            for (i, &name) in names.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    values.remove(name);
                    omitted.push(name);
                }
            }
            (
                format!("without {}", omitted.join(" or ")),
                values,
                Where::Here,
            )
        })
        .collect()
}

/// The line about a part that finishes its work before it restarts is made of several causes: some of them supply
/// a value of another cause. So the sentences are read here with these pieces in their own language, and each piece with every kind and count.
fn drain_samples(
    code: &str,
    samples: Vec<(String, Map<String, Value>, Where)>,
    language: Language,
) -> Vec<(String, Map<String, Value>, Where)> {
    let piece = |code: &str, values: Value| {
        let entry = json!({"code": code, "group": "wait", "values": values});
        let asked = Asked {
            module: "ck",
            changes: false,
            same_again: false,
            on: Where::Here,
        };
        let told = told_when(language, &entry, &asked);
        assert!(told.is_known, "{entry}");
        shown(&told.says)
    };
    let time = |count: u32, unit: &str| piece("drain_time", json!({"count": count, "unit": unit}));
    let work =
        |kind: &str, count: u32| piece("drain_work_count", json!({"kind": kind, "count": count}));
    let choice = match code {
        "drain_time" => ("unit", ["second", "minute"].as_slice()),
        "drain_work_count" => (
            "kind",
            [
                "chat",
                "worker",
                "consultation",
                "side_question",
                "automation",
                "summary",
                "other",
            ]
            .as_slice(),
        ),
        "drain_wait_general" | "drain_wait_legacy" | "drain_wait_named" => {
            let several = [
                work("chat", 2),
                work("summary", 1),
                piece("drain_work_more", json!({"count": 3})),
            ]
            .join(", ");
            let filled = [
                ("one minute", work("chat", 1), time(1, "minute")),
                ("a worker", work("worker", 1), time(30, "second")),
                ("several", several, time(8, "minute")),
            ];
            return samples
                .iter()
                .flat_map(|(label, values, on)| {
                    filled.iter().map(move |(which, work, length)| {
                        let mut values = values.clone();
                        for (name, value) in &mut values {
                            match name.as_str() {
                                "work" => *value = json!(work),
                                "age" | "left" | "limit" => *value = json!(length),
                                _ => {}
                            }
                        }
                        (format!("{label}, {which}"), values, on.clone())
                    })
                })
                .collect();
        }
        _ => return samples,
    };
    let (name, words) = choice;
    words
        .iter()
        .flat_map(|word| {
            [1_u32, 2, 0, 5, 1_000_000].map(|count| {
                let values = Map::from_iter([
                    (name.to_owned(), json!(word)),
                    ("count".to_owned(), json!(count)),
                ]);
                (format!("{word} {count}"), values, Where::Here)
            })
        })
        .collect()
}

fn ck_values(code: &str, values: &mut Map<String, Value>, language: Language) {
    for (name, value) in values {
        *value = match name.as_str() {
            "folder" => json!("~/CortexKit"),
            "free_bytes" if code == "no_room" => json!(2_000_000),
            "module" if code == "unknown_module" => json!({"text": "example-tools"}),
            "parts" => {
                let names: Vec<_> = ["insula", "cingulate"]
                    .into_iter()
                    .map(|id| known_name(Of::Module, id, language).unwrap())
                    .collect();
                json!({"names": names, "total": names.len()})
            }
            "port" => json!(8080),
            "program" => json!("nginx"),
            "setting" if code == "proxy_setting_invalid" => json!("network.proxy"),
            "setting" => json!("tools.timeout"),
            _ => continue,
        };
    }
}

/// Backup and Restore gives the space and dates it knows, even when it knows only one of them.
fn backup_samples(
    values: &[ValueSpec],
    language: Language,
) -> Vec<(String, Map<String, Value>, Where)> {
    let mut cases = vec![(Vec::new(), Map::new())];
    for spec in values {
        let forms = match spec.name.as_str() {
            "computer_name" => vec![(String::new(), json!("Laptop"))],
            "free" => vec![(String::new(), json!(2_000_000))],
            _ => forms(spec),
        };
        let options: Vec<_> = forms
            .into_iter()
            .map(|(label, value)| {
                let label = if label.is_empty() {
                    spec.name.clone()
                } else {
                    format!("{} {label}", spec.name)
                };
                (label, Some(value))
            })
            .chain(
                spec.optional
                    .then(|| (format!("without {}", spec.name), None)),
            )
            .collect();
        cases = cases
            .into_iter()
            .flat_map(|(labels, values)| {
                options.iter().map(move |(label, value)| {
                    let mut labels = labels.clone();
                    labels.push(label.clone());
                    let mut values = values.clone();
                    if let Some(value) = value {
                        values.insert(spec.name.clone(), value.clone());
                    }
                    (labels, values)
                })
            })
            .collect();
    }
    cases
        .into_iter()
        .flat_map(|(labels, values)| {
            [
                ("here", Where::Here),
                (
                    "on studio",
                    cause_words::on_computer("studio", Some("c1"), language),
                ),
                (
                    "on one without a name",
                    cause_words::on_computer("", None, language),
                ),
            ]
            .map(|(place, on)| {
                let label = if labels.is_empty() {
                    place.to_owned()
                } else {
                    format!("{place}, {}", labels.join(", "))
                };
                (label, values.clone(), on)
            })
        })
        .collect()
}

/// A first sample with everything in it, and then one for each other form that a value can have.
fn samples(values: &[ValueSpec], language: Language) -> Vec<(String, Map<String, Value>, Where)> {
    let full: Map<String, Value> = values
        .iter()
        .map(|value| (value.name.clone(), forms(value).remove(0).1))
        .collect();
    let mut samples = vec![("all".to_owned(), full.clone(), Where::Here)];
    let studio = || cause_words::on_computer("studio", Some("c1"), language);
    samples.push(("on studio".to_owned(), full.clone(), studio()));
    let unnamed = cause_words::on_computer("", None, language);
    samples.push(("on one without a name".to_owned(), full.clone(), unnamed));
    for value in values {
        for (label, form) in forms(value).into_iter().skip(1) {
            let mut other = full.clone();
            other.insert(value.name.clone(), form);
            samples.push((format!("{} {label}", value.name), other, Where::Here));
        }
        if value.optional {
            let mut without = full.clone();
            without.remove(&value.name);
            samples.push((format!("without {}", value.name), without, Where::Here));
        }
    }
    // What waits is for a part or for a computer, and never for both. Each is read beside the computer where it waits.
    if full.contains_key("to_computer") && full.contains_key("module") {
        samples.retain(|(_, values, _)| !values.contains_key("to_computer"));
        let attic = json!({"id": "c3", "name": "attic"});
        let nameless = json!({"id": "c2"});
        for (place, on) in [
            ("here", Where::Here),
            ("on studio", studio()),
            (
                "on one without a name",
                cause_words::on_computer("", None, language),
            ),
        ] {
            for (label, name, whose) in [
                ("for a part", "module", full["module"].clone()),
                ("for attic", "to_computer", attic.clone()),
                ("for one without a name", "to_computer", nameless.clone()),
            ] {
                let one = Map::from_iter([(name.to_owned(), whose)]);
                samples.push((format!("{place}, {label}"), one, on.clone()));
            }
            samples.push((format!("{place}, for nobody it names"), Map::new(), on));
        }
    }
    samples
}

fn forms(value: &ValueSpec) -> Vec<(String, Value)> {
    let one = |value| vec![(String::new(), value)];
    match value.value_type {
        ValueType::Thing => {
            let (known, unknown) = match value.of.as_ref().map(ThingOf::as_str).unwrap() {
                "fonso" => ("f1", "f2"),
                "computer" => ("c1", "c2"),
                "project" => ("p1", "p2"),
                "provider" => ("zai", "newer-than-this"),
                "program" => ("claude-code", "newer-than-this"),
                "module" => ("claustrum", "newer-than-this"),
                "plugin" => return one(json!({"id": "bike-rides", "name": "Bike Rides"})),
                // Nobody names a recovery key, so its id is shown.
                "recovery_key" => return one(json!({"id": "aec4dddd678f50f442f2948f835c09d8"})),
                _ => return one(json!({"id": "opus-5", "name": "Claude Opus 5"})),
            };
            vec![
                (String::new(), json!({"id": known})),
                ("without a name".to_owned(), json!({"id": unknown})),
            ]
        }
        ValueType::Name if value.name == "code" => one(json!("4F7K-92QD")),
        ValueType::Name if value.name == "effort" => one(json!("xhigh")),
        ValueType::Name => one(json!("model.json")),
        ValueType::Names => [
            (vec!["a.txt", "b.txt", "c.txt"], 3),
            (vec!["a.txt"], 1),
            (vec!["a.txt", "b.txt"], 2),
            (vec!["a.txt", "b.txt"], 3),
            (vec!["a.txt", "b.txt"], 7),
            (vec!["a.txt", "b.txt"], 1_000_002),
        ]
        .into_iter()
        .map(|(names, total)| {
            (
                format!("{} of {total}", names.len()),
                json!({"names": names, "total": total}),
            )
        })
        .collect(),
        ValueType::Quote if value.name == "program" => one(json!({"text": "~/bin/alfonso-helper"})),
        ValueType::Quote => one(json!({"text": "Not today.", "from": "the server"})),
        ValueType::Choice => value
            .options
            .iter()
            .flatten()
            .map(|option| (option.clone(), json!(option)))
            .collect(),
        ValueType::Choices if value.name == "parts" => [
            ("three", vec!["claustrum", "insula", "engram"], 3),
            ("one", vec!["insula"], 1),
            ("two", vec!["insula", "engram"], 2),
            ("three of five", vec!["claustrum", "insula", "engram"], 5),
            (SOMEBODY_ELSES, vec!["insula", "bike-rides"], 2),
        ]
        .map(|(label, parts, total)| (label.to_owned(), json!({"choices": parts, "total": total})))
        .to_vec(),
        ValueType::Choices => {
            let words = value.options.as_deref().unwrap();
            // One value has at most 20 words.
            let parts = words.chunks(20).map(|part| {
                let label = if part.len() == words.len() {
                    "all".to_owned()
                } else {
                    format!("from {}", part[0])
                };
                (label, json!({"choices": part, "total": part.len()}))
            });
            let cut = json!({"choices": &words[..1], "total": 2});
            parts.chain([("cut".to_owned(), cut)]).collect()
        }
        ValueType::Count => [2_u32, 0, 1, 5, 1_000_000]
            .map(|count| (count.to_string(), json!(count)))
            .to_vec(),
        ValueType::Size => one(json!(5_000_000)),
        ValueType::Money => one(json!({"nanos": 20_000_000_000_u64, "currency": "USD"})),
        ValueType::Time => one(json!(1_800_000_000_000_u64)),
        ValueType::Duration => one(json!(90_000)),
        _ => panic!("a type without a sample"),
    }
}

/// As an app could show it. The samples have only one size, one amount and one moment, so nothing has to be computed.
fn shown(sentence: &Sentence) -> String {
    let mut out = String::new();
    for piece in &sentence.pieces {
        match piece {
            Piece::Words(text) | Piece::Name { text, .. } | Piece::Quote { text, .. } => {
                out.push_str(text);
            }
            Piece::Count(count) => out.push_str(&count.to_string()),
            Piece::Size(2_000_000) => out.push_str("2 MB"),
            Piece::Size(_) => out.push_str("5 MB"),
            Piece::Money { .. } => out.push_str("20 USD"),
            Piece::Time { form, .. } => out.push_str(match form {
                TimeForm::Moment => "09:00",
                TimeForm::Day => "15/01/2027",
                TimeForm::Clock => "09:00",
                TimeForm::Left => "2:30",
            }),
            Piece::Duration(_) => out.push_str("1:30"),
            Piece::Countdown { .. } => unreachable!("a cause has no steady-clock countdown"),
        }
    }
    out
}
