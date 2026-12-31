use std::{borrow::Cow, fs, path::Path};

use cause_words::{Asked, Causes, Reader, Step, Where, command_title, on_computer, tell};
use sentences::{Language, Of, Piece, text};
use serde_json::{Value, json};

use crate::{told, told_when};

const ENGLISH: Language = Language::English;

#[test]
fn the_programs_effort_refusal_needs_all_four_facts_and_never_promises_a_retry() {
    let entry = json!({"code":"effort_unavailable", "group":"settings", "module":"thalamus-harness", "started":"unknown",
        "values":{"program":{"id":"opencode2"}, "effort":"xhigh", "model":{"id":"claude-opus-5-6","name":"Opus 5.6"}, "provider":{"id":"anthropic-platform"}}});
    let asked = Asked {
        module: "thalamus-harness",
        changes: true,
        same_again: true,
        on: Where::Here,
    };
    for language in Language::ALL {
        let line = told_when(language, &entry, &asked);
        assert!(line.is_known);
        assert!(!line.can_try_again);
        assert_eq!(line.step, Some(Step::ChooseModel));
        let words = text(&line.says);
        for value in ["OpenCode 2", "xhigh", "Opus 5.6", "Anthropic Platform"] {
            assert!(words.contains(value), "{words}");
        }
        for field in ["program", "effort", "model", "provider"] {
            let mut short = entry.clone();
            short["values"].as_object_mut().unwrap().remove(field);
            let generic = told_when(language, &short, &asked);
            assert!(!generic.is_known);
            assert!(!text(&generic.says).contains("xhigh"));
        }
    }
}

fn says(entry: Value) -> String {
    text(&told(ENGLISH, &entry).says)
}

#[test]
fn only_the_manual_removal_task_opens_the_list_of_computers() {
    for language in Language::ALL {
        for code in [
            "pair_phone",
            "remove_lost_unavailable",
            "remove_lost_computer",
        ] {
            let entry = json!({"module":"ck", "code":code, "group":"sign_in"});
            let line = told(language, &entry);
            assert!(line.is_known);
            assert_eq!(
                line.step == Some(Step::OpenComputers),
                code == "remove_lost_computer"
            );
            assert!(!line.can_try_again);
        }
    }
}

/// Only a page that this crate knows is ever opened, and without one there's no button.
#[test]
fn the_page_of_a_provider_comes_from_this_crate_alone() {
    let credit = |provider: Value| {
        let entry = json!({"code": "provider_credit_used_up", "group": "limit", "module": "colliculus",
            "values": {"provider": provider, "page": "https://example.com", "url": "https://example.com"}});
        let told = told(ENGLISH, &entry);
        (told.step, told.page)
    };
    let named = |id: &str| credit(json!({"id": id, "name": "https://example.com"}));
    assert_eq!(
        named("elevenlabs"),
        (
            Some(Step::OpenProvider),
            Some("https://elevenlabs.io/app/subscription")
        )
    );
    for unknown in ["a-provider-of-tomorrow", "ElevenLabs", "elevenlabs\t", ""] {
        assert_eq!(named(unknown), (None, None), "{unknown:?}");
    }
    let signed_out = told(
        ENGLISH,
        &json!({"code": "sign_in_ended", "group": "sign_in", "values": {"provider": {"id": "openai"}}}),
    );
    assert_eq!(
        (signed_out.step, signed_out.page),
        (Some(Step::SignInAgain), None)
    );
}

#[test]
fn a_known_code_has_its_own_sentence_and_step() {
    let entry = json!({"code": "sign_in_ended", "group": "sign_in", "values": {"provider": {"id": "claude"}}});
    let told = told(ENGLISH, &entry);
    assert!(told.is_known);
    assert_eq!(
        (told.module.as_str(), told.code.as_str()),
        ("insula", "sign_in_ended")
    );
    assert_eq!(text(&told.says), "The sign-in for Claude has ended.");
    assert_eq!(text(&told.help.unwrap()), "Sign in again.");
    assert_eq!(told.step, Some(Step::SignInAgain));
    let provider = Piece::Name {
        text: "Claude".to_owned(),
        of: Of::Provider,
        id: Some("claude".to_owned()),
    };
    assert!(told.says.pieces.contains(&provider));
}

#[test]
fn a_sentence_can_bring_a_command_along() {
    let command = |language, module: &str, code: &str| {
        let entry = json!({"code": code, "group": "settings", "module": module, "values": {
            "file": "model.json", "program": {"id": "pi"},
        }});
        told(language, &entry).command.map(Cow::into_owned)
    };
    for language in Language::ALL {
        assert_eq!(
            command(language, "example", "wrong_setting").as_deref(),
            Some("ck doctor")
        );
        assert_eq!(command(language, "insula", "vault_locked"), None);
        assert_eq!(command(language, "insula", "nobody_knows_it"), None);
    }
}

/// "Choose the computer that should watch, and run the command on that computer itself" can't stand above "In a terminal on studio".
#[test]
fn a_command_for_a_computer_that_the_person_chooses_names_none() {
    let title = |code: &str| {
        let entry = json!({"code": code, "group": "other", "module": "plexus"});
        let asked = Asked {
            module: "plexus",
            changes: false,
            same_again: false,
            on: on_computer("studio", Some("c1"), ENGLISH),
        };
        let told = told_when(ENGLISH, &entry, &asked);
        assert!(told.command.is_some());
        text(&command_title(ENGLISH, &told.command_on))
    };
    assert_eq!(title("not_watching"), "In a terminal on the computer:");
    assert_eq!(title("bot_permissions_waiting"), "In a terminal on studio:");
}

/// The one that puts an identity back needs the name under which the vault keeps it.
fn put_back(language: Language, name: Value, on: Where) -> cause_words::Told {
    let entry =
        json!({"code": "identity_put_aside", "group": "settings", "values": {"name": name}});
    let asked = Asked {
        module: "callosum",
        changes: false,
        same_again: false,
        on,
    };
    told_when(language, &entry, &asked)
}

#[test]
fn a_command_can_end_in_a_value_of_its_cause() {
    let longest = "n".repeat(128);
    for language in Language::ALL {
        for name in ["identity.before-3", "identity", "_a-B.9", "3", &longest] {
            for on in [
                Where::Here,
                on_computer("Studio", Some("c1"), language),
                on_computer("", None, language),
            ] {
                let told = put_back(language, json!(name), on.clone());
                assert!(told.is_known && told.says.language == language);
                let whole =
                    format!("ck auth module-secret put-back --module callosum --name {name}");
                assert_eq!(told.command.as_deref(), Some(whole.as_str()));
                assert_eq!(told.command_on, on);
                // The second command stands in the sentence and is the same in every language, too.
                let help = text(&told.help.unwrap());
                assert!(help.ends_with("ck module restart callosum"), "{help}");
            }
        }
    }
}

/// A person copies the command into a terminal. So a value that could do something else there leads to the general sentence, with no command.
#[test]
fn a_value_that_is_no_plain_word_never_gets_into_a_command() {
    let too_long = "n".repeat(129);
    for language in Language::ALL {
        for name in [
            "",
            "-",
            "--force",
            ".",
            "..",
            ".hidden",
            too_long.as_str(),
            "two words",
            " identity",
            "identity ",
            "identity\n",
            "identity;ls",
            "identity|ls",
            "identity&ls",
            "$(ls)",
            "`ls`",
            "$HOME",
            "a/b",
            "a\\b",
            "~",
            "a*",
            "'a'",
            "\"a\"",
            "a#b",
            "a=b",
            "a>b",
            "é",
            "identity\u{202e}",
        ] {
            let told = put_back(language, json!(name), Where::Here);
            assert!(!told.is_known, "{name:?}");
            assert_eq!(told.command, None, "{name:?}");
            assert!(name.len() < 3 || !text(&told.says).contains(name));
        }
        for other in [json!(3), json!(null), json!({"id": "identity"})] {
            let entry = json!({"code": "identity_put_aside", "group": "settings", "module": "callosum", "values": {"name": other}});
            let causes = Causes::from_object(&json!({"causes": [entry]}));
            let Some(causes) = causes else { continue };
            let asked = Asked {
                module: "callosum",
                changes: false,
                same_again: false,
                on: Where::Here,
            };
            let reader = Reader {
                language,
                names: &(),
            };
            for told in tell(&causes, &asked, &reader) {
                assert!(!told.is_known && told.command.is_none(), "{other}");
            }
        }
        let nameless =
            json!({"code": "identity_put_aside", "group": "settings", "module": "callosum"});
        let told = told(language, &nameless);
        assert!(!told.is_known && told.command.is_none());
    }
}

#[test]
fn a_link_is_the_one_of_the_code_and_never_one_that_came() {
    let link = |language, code: &str| {
        let page = "https://example.com/free-drivers";
        let entry = json!({"code": code, "group": "update", "module": "synapse", "link": page, "values": {
            "needed": "580.65", "link": page,
        }});
        told(language, &entry).link
    };
    for language in Language::ALL {
        assert_eq!(
            link(language, "gpu_driver_old"),
            Some("https://www.nvidia.com/drivers")
        );
        assert_eq!(link(language, "no_usable_gpu"), None);
        assert_eq!(link(language, "nobody_knows_it"), None);
    }
}

#[test]
fn a_button_that_restarts_is_for_the_part_that_has_stopped_and_never_for_the_service_itself() {
    let stopped = |module: &str, code: &str, values: Value| {
        told(
            ENGLISH,
            &json!({"code": code, "group": "other", "module": module, "values": values}),
        )
    };
    let its = stopped("subc", "part_stopped", json!({"module": {"id": "insula"}}));
    assert_eq!(text(&its.says), "Usage Limits isn’t running.");
    assert_eq!(its.module, "subc");
    assert_eq!(
        (its.step, its.about.as_str()),
        (Some(Step::RestartModule), "insula")
    );
    // Most causes are about the part that sends them.
    let own = stopped("claustrum", "vault_stalled", json!({}));
    assert_eq!(
        (own.step, own.about.as_str()),
        (Some(Step::RestartModule), "claustrum")
    );

    // Restarting the service would stop every part.
    for service in ["subc", "daemon"] {
        let itself = stopped("subc", "part_stopped", json!({"module": {"id": service}}));
        assert_eq!(text(&itself.says), "CortexKit isn’t running.");
        assert!(itself.help.is_some() && itself.command.is_some());
        assert_eq!(itself.step, None);
    }
    // `ck` finds what is wrong with other parts. If it can't say with which one, there's nothing to restart.
    let of_a_part = stopped(
        "ck",
        "module_unhealthy",
        json!({"module": {"id": "insula"}}),
    );
    assert_eq!(
        (of_a_part.step, of_a_part.about.as_str()),
        (Some(Step::RestartModule), "insula")
    );
    let of_none = stopped("ck", "module_unhealthy", json!({}));
    assert_eq!(
        text(&of_none.says),
        "A part of CortexKit reports that it isn’t working."
    );
    assert_eq!(of_none.step, None);
    // Without the part, only the sentence of the group is true, and that one has no button.
    for nobody in [
        json!({}),
        json!({"module": {"name": "Usage Limits"}}),
        json!({"module": {"id": ""}}),
    ] {
        let told = stopped("subc", "part_stopped", nobody);
        assert!(!told.is_known);
        assert_eq!((told.step, told.about.as_str()), (None, "subc"));
    }
}

#[test]
fn an_unknown_code_has_the_sentence_of_its_group_and_no_button() {
    let entry = json!({"code": "sign_in_melted", "group": "sign_in", "module": "claustrum", "values": {"x": 1}});
    let told_here = told(ENGLISH, &entry);
    assert!(!told_here.is_known);
    assert_eq!(
        text(&told_here.says),
        "Credential Vault has a problem with a sign-in or a key."
    );
    assert_eq!((told_here.step, told_here.help), (None, None));

    // A group that nobody knows here is "other". A code of another module isn't this module's.
    let entry = json!({"code": "x", "group": "weather"});
    assert_eq!(says(entry), "Usage Limits has a problem.");
    let entry = json!({"code": "vault_locked", "group": "vault_locked", "module": "broca"});
    assert_eq!(
        says(entry),
        "Model Runner can’t read your saved keys until you unlock them."
    );
    let entry = json!({"code": "other", "group": "wait", "module": "@general"});
    assert_eq!(
        says(entry),
        "Usage Limits needs a moment. You don’t have to do anything."
    );
}

#[test]
fn a_value_that_does_not_fit_makes_it_an_unknown_code_and_never_a_hole() {
    let cause = |module: &str, code: &str, values: Value| {
        told(
            ENGLISH,
            &json!({"code": code, "group": "limit", "module": module, "values": values}),
        )
        .is_known
    };
    assert!(cause(
        "insula",
        "no_limits",
        json!({"provider": {"id": "zai"}, "newer": [1]})
    ));
    for wrong in [
        json!({}),
        json!({"provider": null}),
        json!({"provider": "zai"}),
        json!({"provider": {"name": "Z.AI"}}),
        json!({"provider": {"id": ""}}),
        json!({"provider": {"id": "zai", "name": 5}}),
        json!([]),
    ] {
        assert!(!cause("insula", "no_limits", wrong.clone()), "{wrong}");
    }
    let good = json!({"amount": {"nanos": 1, "currency": "USD"}, "ends": 5});
    assert!(cause("example", "spent", good));
    for wrong in [
        json!({"amount": {"nanos": 1, "currency": "dollars"}, "ends": 5}),
        json!({"amount": {"nanos": -1, "currency": "USD"}, "ends": 5}),
        json!({"amount": {"nanos": 1.5, "currency": "USD"}, "ends": 5}),
        json!({"amount": {"nanos": 1, "currency": "USD"}, "ends": 9_007_199_254_740_992_u64}),
        json!({"amount": {"nanos": 1, "currency": "USD"}, "ends": "5"}),
    ] {
        assert!(!cause("example", "spent", wrong.clone()), "{wrong}");
    }
    for (wrong, fits) in [
        (json!({"names": ["a", "b"], "total": 2}), true),
        (json!({"names": ["a", "b"], "total": 1}), false),
        (json!({"names": ["a", 5], "total": 2}), false),
        (json!({"names": [], "total": 0}), false),
        (json!({"names": ["a"]}), false),
    ] {
        assert_eq!(
            cause("example", "files_changed", json!({"files": wrong.clone()})),
            fits,
            "{wrong}"
        );
    }
    let refused = |why: Value| json!({"model": {"id": "m"}, "provider": {"id": "zai"}, "said": {"text": "no"}, "why": why});
    assert!(cause("example", "refused", refused(json!("too_long"))));
    assert!(!cause("example", "refused", refused(json!("too_loud"))));
    // Optional means that it can be missing, not that it can be something else.
    assert!(!cause("example", "refused", refused(json!(null))));
}

#[test]
fn a_thing_has_the_best_name_that_somebody_knows() {
    let shown = |of: &str, values: Value| {
        let (code, others) = match of {
            "model" => (
                "refused",
                json!({"provider": {"id": "zai"}, "said": {"text": "no"}, "why": "other"}),
            ),
            "computer" => ("backup_away", json!({})),
            _ => (
                "two_keys_stored",
                json!({"provider": {"id": "x"}, "module": {"id": "x"}}),
            ),
        };
        let mut entry =
            json!({"code": code, "group": "other", "module": "example", "values": others});
        entry["values"][of] = values;
        let told = told(ENGLISH, &entry);
        assert!(told.is_known);
        let mut names = told
            .says
            .pieces
            .into_iter()
            .filter_map(|piece| match piece {
                Piece::Name { text, id, .. }
                    if id.as_deref() == entry["values"][of]["id"].as_str() =>
                {
                    Some(text)
                }
                _ => None,
            });
        names.next_back()
    };
    let some = |name: &str| Some(name.to_owned());
    // The app's own name wins, then this crate's, then the one that came, and then the id.
    assert_eq!(
        shown("computer", json!({"id": "c1", "name": "mac-1234"})),
        some("studio")
    );
    assert_eq!(
        shown("computer", json!({"id": "c2", "name": "mac-1234"})),
        some("mac-1234")
    );
    assert_eq!(shown("computer", json!({"id": "c2"})), None);
    assert_eq!(
        shown("provider", json!({"id": "zai", "name": "zai!"})),
        some("Z.AI")
    );
    assert_eq!(
        shown("provider", json!({"id": "newer", "name": "Newer"})),
        some("Newer")
    );
    assert_eq!(shown("provider", json!({"id": "newer"})), some("Newer"));
    assert_eq!(
        shown("provider", json!({"id": "kimi-for-coding"})),
        some("Kimi For Coding")
    );
    assert_eq!(
        shown("module", json!({"id": "claustrum"})),
        some("Credential Vault")
    );
    assert_eq!(shown("model", json!({"id": "opus-5"})), some("opus-5"));
}

#[test]
fn a_part_of_cortexkit_has_its_name_in_the_language_of_the_sentence() {
    let entry = json!({"code": "vault_locked", "group": "vault_locked"});
    let german = told(Language::German, &entry);
    assert_eq!(
        text(&german.says),
        "„Zugangsdaten-Tresor“ ist gesperrt, deshalb fehlen Limits oder sind veraltet."
    );
    assert_eq!(german.says.language, Language::German);
    let entry = json!({"code": "x", "group": "limit"});
    assert_eq!(
        text(&told(Language::Turkish, &entry).says),
        "Kullanım Sınırları bir sınıra takıldı."
    );
}

#[test]
fn a_sentence_that_is_translated_only_in_part_is_english_as_a_whole() {
    let entry = json!({"code": "only_in_part", "group": "other", "module": "example"});
    let told = told(Language::German, &entry);
    assert!(told.is_known);
    for sentence in [Some(told.says), told.help].into_iter().flatten() {
        assert_eq!(sentence.language, ENGLISH);
    }
}

#[test]
fn a_sentence_says_on_which_computer_it_is() {
    let entry = json!({"code": "program_not_running", "group": "wait", "values": {"program": {"id": "claude-code"}}});
    let help = |language, on| {
        let asked = Asked {
            module: "insula",
            changes: false,
            same_again: false,
            on,
        };
        text(&told_when(language, &entry, &asked).help.unwrap())
    };
    assert_eq!(
        help(ENGLISH, Where::default()),
        "Start Claude Code on this computer."
    );
    let studio = || on_computer("studio", Some("c1"), ENGLISH);
    assert_eq!(help(ENGLISH, studio()), "Start Claude Code on studio.");
    assert_eq!(
        help(Language::Turkish, studio()),
        "studio bilgisayarında Claude Code programını başlatın."
    );
    let nameless = on_computer("\u{200b}", None, ENGLISH);
    assert_eq!(
        help(ENGLISH, nameless),
        "Start Claude Code on that computer."
    );
}

#[test]
fn words_of_the_provider_that_no_sentence_has_stand_by_themselves() {
    let mut entry = json!({"code": "reset_refused", "group": "provider", "values": {"provider": {"id": "zai"}}});
    assert_eq!(told(ENGLISH, &entry).quotes, []);
    entry["values"]["said"] = json!({"text": "“Come back\nlater”", "from": "Z.AI"});
    let told_here = told(ENGLISH, &entry);
    assert_eq!(text(&told_here.says), "Z.AI refused to use the reset.");
    let [quote] = told_here.quotes.as_slice() else {
        panic!("one quote")
    };
    assert_eq!(
        (quote.text.as_str(), quote.from.as_deref()),
        ("“Come back later”", Some("Z.AI"))
    );

    let entry = json!({"code": "refused", "group": "provider", "module": "example", "values": {
        "model": {"id": "m"}, "provider": {"id": "zai"}, "said": {"text": "no"},
    }});
    assert_eq!(told(ENGLISH, &entry).quotes, []);
}

/// A part that says no doesn't know what the one before it has done already. So only the first cause speaks of the whole.
#[test]
fn a_later_cause_neither_offers_another_try_nor_doubts() {
    let entry = |started: &str| json!({"code": "x", "group": "connection", "started": started});
    for (first, later) in [("no", "unknown"), ("unknown", "no"), ("yes", "no")] {
        let causes = json!({"causes": [entry(first), entry(later)]});
        let causes = Causes::from_object(&causes).unwrap();
        let asked = Asked {
            module: "insula",
            changes: true,
            same_again: false,
            on: Where::Here,
        };
        let reader = Reader {
            language: ENGLISH,
            names: &(),
        };
        let told = tell(&causes, &asked, &reader);
        assert_eq!(told[0].can_try_again, first == "no");
        assert_eq!(told[0].doubt.is_some(), first == "unknown");
        assert!(!told[1].can_try_again && told[1].doubt.is_none(), "{later}");
    }
}

#[test]
fn only_what_cannot_harm_is_offered_again() {
    let ask = |code: &str, started: Option<&str>, changes, same_again| {
        let provider = json!({"provider": {"id": "claude"}});
        let mut entry = json!({"code": code, "group": "connection", "values": provider});
        if let Some(started) = started {
            entry["started"] = json!(started);
        }
        let asked = Asked {
            module: "insula",
            changes,
            same_again,
            on: Where::Here,
        };
        let told = told_when(ENGLISH, &entry, &asked);
        (told.can_try_again, told.doubt.map(|doubt| text(&doubt)))
    };
    let doubt = || Some("It may have gone through. Look before you try again.".to_owned());
    for (started, changes, again, says) in [
        (Some("no"), true, true, None),
        (Some("no"), false, true, None),
        (None, false, true, None),
        (None, true, false, None),
        (Some("yes"), true, false, None),
        (Some("yes"), false, false, None),
        (Some("unknown"), true, false, doubt()),
        // The program knows that something may have happened, whatever the app thinks that it has asked.
        (Some("unknown"), false, false, doubt()),
        // A word that nobody knows here isn't a "no".
        (Some("perhaps"), true, false, doubt()),
    ] {
        assert_eq!(
            ask("x", started, changes, false),
            (again, says),
            "{started:?} {changes}"
        );
    }

    // The part knows this very request again, so the person can press once more without a look at what became of it.
    let safely = "It may have worked. You can safely try again: it can’t happen twice.".to_owned();
    for started in ["unknown", "perhaps"] {
        let told = ask("x", Some(started), true, true);
        assert_eq!(told, (true, Some(safely.clone())), "{started}");
    }
    // What has happened isn't offered again, also when it would do nothing.
    assert_eq!(ask("x", Some("yes"), true, true), (false, None));
    // Nothing was started, and the same request would end in the same way.
    let not_on_plan = ask("reset_not_on_plan", Some("no"), true, true);
    assert_eq!(not_on_plan, (false, None));
}

/// A cause without "Try again" must not ask for it in its words either.
#[test]
fn where_no_other_try_helps_no_sentence_asks_for_one() {
    let mut lists = 0;
    for folder in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("words")).unwrap() {
        let folder = folder.unwrap().path();
        let Ok(codes) = fs::read_to_string(folder.join("no_retry.json")) else {
            continue;
        };
        lists += 1;
        let codes: Vec<String> = serde_json::from_str(&codes).unwrap();
        let english = fs::read_to_string(folder.join("en.ftl")).unwrap();
        for code in codes {
            let begins = format!("{code} = ");
            let mut lines = english
                .lines()
                .skip_while(|line| !line.starts_with(&begins));
            let mut its = lines.next().unwrap().to_owned();
            // Everything that belongs to a sentence stands deeper than its id.
            lines
                .take_while(|line| line.starts_with(' '))
                .for_each(|line| its.push_str(line));
            // The space keeps "entry again" out.
            assert!(
                !its.to_lowercase().contains(" try again"),
                "{folder:?} {its}"
            );
        }
    }
    assert!(lists > 1);
}

#[test]
fn an_entry_that_cannot_be_read_is_left_out_and_the_others_count() {
    let read = Causes::from_object(&json!({"causes": [
        {"code": "Bad Code", "group": "other"},
        {"group": "other"},
        {"code": "without_group"},
        "text",
        {"code": "good", "group": "other"},
        {"code": "vault_silent", "group": "wait"},
    ]}))
    .unwrap();
    let asked = Asked {
        module: "insula",
        changes: false,
        same_again: false,
        on: Where::Here,
    };
    let told = tell(
        &read,
        &asked,
        &Reader {
            language: ENGLISH,
            names: &(),
        },
    );
    let codes: Vec<&str> = told.iter().map(|told| told.code.as_str()).collect();
    assert_eq!(codes, ["good", "vault_silent"]);
}

#[test]
fn where_a_provider_does_something_its_company_does_it() {
    let provider = |id: &str| json!({"provider": {"id": id}});
    let says = |code: &str, id: &str| {
        text(
            &told(
                ENGLISH,
                &json!({"code": code, "group": "other", "values": provider(id)}),
            )
            .says,
        )
    };
    for (id, name, company) in [
        ("claude", "Claude", "Anthropic"),
        ("anthropic", "Claude", "Anthropic"),
        ("codex", "Codex", "OpenAI"),
        ("openai-codex", "Codex", "OpenAI"),
        ("openai", "OpenAI", "OpenAI"),
        ("zai", "Z.AI", "Z.AI"),
        ("newer-one", "Newer One", "Newer One"),
    ] {
        assert_eq!(
            says("sign_in_ended", id),
            format!("The sign-in for {name} has ended.")
        );
        assert_eq!(
            says("reset_refused", id),
            format!("{company} refused to use the reset.")
        );
    }

    // The app's own name goes before both.
    struct Mine;
    impl cause_words::Names for Mine {
        fn name(&self, _: Of, id: &str) -> Option<String> {
            (id == "claude").then(|| "My Claude".to_owned())
        }
    }
    let detail = json!({"causes": [{"code": "reset_refused", "group": "other", "values": provider("claude")}]});
    let asked = Asked {
        module: "insula",
        changes: false,
        same_again: false,
        on: Where::Here,
    };
    let reader = Reader {
        language: ENGLISH,
        names: &Mine,
    };
    let told = tell(&Causes::from_detail(&detail).unwrap(), &asked, &reader);
    assert_eq!(text(&told[0].says), "My Claude refused to use the reset.");
}

#[test]
fn a_button_that_opens_a_page_can_say_whose_page_it_is() {
    let table = include_str!("../../words/names.json");
    let table: Value = serde_json::from_str(table).expect("the table of names");
    let pages = table["page"].as_object().expect("the pages");
    assert!(!pages.is_empty());
    for provider in pages.keys() {
        assert!(
            cause_words::provider_company(provider).is_some(),
            "{provider}"
        );
    }
    assert_eq!(cause_words::provider_company("claude"), Some("Anthropic"));
}

/// The names under which Third-Party Harnesses sends its programs. It sends no name beside them.
#[test]
fn a_program_that_comes_with_its_id_alone_has_its_name() {
    for (id, name) in [
        ("antigravity", "Antigravity"),
        ("claude-code", "Claude Code"),
        ("codex", "Codex"),
        ("opencode", "OpenCode"),
        ("opencode2", "OpenCode 2"),
        ("pi", "Pi"),
    ] {
        let name = Some(name.to_owned());
        assert_eq!(cause_words::known_name(Of::Program, id, ENGLISH), name);
    }
}
#[test]
fn a_github_account_with_no_known_reason_gets_no_advice() {
    use cause_words::github_ended;
    for language in sentences::Language::ALL {
        let unknown = github_ended(language, "acme", None).unwrap();
        assert_eq!(
            github_ended(language, "acme", Some("future_reason")).unwrap(),
            unknown
        );
        assert!(github_ended(language, "   ", None).is_none());
        for reason in ["admin_left", "app_removed", "moved", "disconnected"] {
            let line = github_ended(language, "acme", Some(reason)).unwrap();
            assert_ne!(line, unknown);
            assert!(sentences::text(&line).contains("acme"));
        }
    }
}
