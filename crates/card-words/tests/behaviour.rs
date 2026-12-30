//! The served recording and damaged versions of a fully translated card.

#![recursion_limit = "256"]

use card_words::{
    OfOption, Reader, Text, Unreadable, Why, Words, explain, read, system_question, system_reason,
};
use cause_words::{Names, PhraseProblem};
use sentences::{EnglishZone, Language, Of, Piece, english, text};
use serde_json::{Value, json};

fn reader(language: Language) -> Reader<'static> {
    Reader {
        language,
        names: &(),
    }
}

fn good() -> Value {
    json!({
        "kind": "consent", "title": "Choose calendars", "prompt": "Look at the report.",
        "noAnswer": "Continue.", "newerText": "not in this version",
        "facts": [{"label":"Daily limit","value":"$10.00"}, {"label":"Calendars","value":"2 calendars"}],
        "options": [{"id":"a/b~c","label":"Allow once","detail":"Continue.","local_label":"Not now"}],
        "inputs": [{"id":"password","label":"Sudo password"}],
        "target": {"label":"Calendar"},
        "cardPicks": {"sections": [{"key":"calendars","label":"Calendars","itemNoun":"calendars",
            "options":[{"id":"work","label":"Work","name":"Cedar","detail":"cedar@example.com"}]}]},
        "preview":{"label":"Dry run","text":"Some text."}, "transientPreview":{"label":"Dry run"},
        "signIn":{"label":"Allow once"}, "warnings":["This report may send more mail."],
        "comparison":{"against":"Version 1","note":"Continue.","rows":[{"label":"Interval","before":"Daily","after":"Hourly","change":"changed"}]},
        "capabilities":{"rows":[{"label":"Daily limit","value":"$10.00"}]},
        "explanation":{"label":"About the report","text":"A stranger's words."},
        "changes":{"label":"About the report","text":"A stranger's words."},
        "dryRunText":{"summary":"Dry run","would":["Send one email to cedar@example.com"],"problems":[]},
        "words": {
            "title":{"code":"choose_calendars"},
            "prompt":{"join":"paragraphs","of":[{"join":"lines","of":[{"code":"card_ignored_optional"},{"written":"keep  two spaces"}]},{"code":"card_optional"}]},
            "no_answer":{"code":"card_optional"},
            "facts":[{"label":{"code":"daily_limit"},"value":{"code":"amount","values":{"amount":{"currency":"USD","nanos":10000000000_u64}}}},
                     {"label":{"code":"calendar_heading"},"value":{"code":"card_count","values":{"count":2}}}],
            "options":{"a/b~c":{"label":{"code":"allow_once"},"detail":{"code":"card_optional"},"local_label":{"code":"not_now"}}},
            "inputs":{"password":{"label":{"code":"sudo_password"}}},
            "target":{"label":"as_written"},
            "picks":{"calendars":{"label":{"code":"calendar_heading"},"item_noun":{"code":"calendar_noun"},"rows":{"work":{"label":"as_written","name":"as_written","detail":"as_written"}}}},
            "preview":{"label":{"code":"dry_run"}}, "transient_preview":{"label":{"code":"dry_run"}},
            "sign_in":{"label":{"code":"allow_once"}}, "preview_notes":[{"code":"may_send_more_mail"}],
            "warnings":[{"code":"may_send_more_mail"}],
            "comparison":{"against":{"code":"version","values":{"number":1}}, "note":{"code":"card_optional"}, "rows":[{"label":{"code":"interval"},"before":{"code":"daily"},"after":{"code":"hourly"}}]},
            "capabilities":{"rows":[{"label":{"code":"daily_limit"},"value":{"code":"amount","values":{"amount":{"currency":"USD","nanos":10000000000_u64}}}}]},
            "explanation":{"label":{"code":"about_report"}}, "changes":{"label":{"code":"about_report"}},
            "dry_run_text":{"summary":{"code":"dry_run"},"would":[{"code":"send_one_email","values":{"recipient":"cedar@example.com"}}],"problems":[]}
        }
    })
}

fn french(card: &Value) -> Option<Words> {
    read(card, "example", &reader(Language::French))
}

fn refused(card: &Value, path: &str, reason: Why) {
    assert_eq!(french(card), None);
    assert_eq!(
        explain(card, "example", &reader(Language::French)),
        Err(Unreadable {
            path: path.to_owned(),
            reason
        })
    );
}

#[test]
fn covers_the_served_shape_and_keeps_paths_in_filing_names() {
    let card = good();
    let words = french(&card).unwrap();
    assert_eq!(words.language, Language::French);
    assert_eq!(words.target(), Some(&Text::AsWritten));
    assert_eq!(
        words.option("a/b~c", OfOption::LocalLabel),
        words.get("options/a~1b~0c/local_label")
    );
    assert!(words.fact(1).is_some());
    assert!(words.input("password").is_some());
    assert!(words.no_answer().is_some());
    assert_eq!(
        words.get("picks/calendars/rows/work/name"),
        Some(&Text::AsWritten)
    );
    assert!(words.get("comparison/rows/0/change").is_none());
    assert!(words.get("explanation/text").is_none());
    assert!(words.get("newerText").is_none());
    let Text::Ours(paragraphs) = words.prompt().unwrap() else {
        panic!("expected our text")
    };
    assert_eq!(paragraphs.len(), 2);
    assert_eq!(paragraphs[0].lines.len(), 2);
    assert_eq!(
        paragraphs[0].lines[1].pieces,
        [Piece::Quote {
            text: "keep  two spaces".into(),
            from: None
        }]
    );
    assert!(read(&card, "example", &reader(Language::English)).is_none());
    let proof = explain(&card, "example", &reader(Language::English)).unwrap();
    assert_eq!(proof.filed("title"), Some("Choose calendars"));
    assert_eq!(proof.filed("preview_notes/0"), None);
}

#[test]
fn missing_words() {
    let mut card = good();
    card.as_object_mut().unwrap().remove("words");
    refused(&card, "", Why::MissingWords);
}

#[test]
fn missing_text() {
    let mut card = good();
    card["words"].as_object_mut().unwrap().remove("no_answer");
    refused(&card, "no_answer", Why::MissingText);
}

#[test]
fn extra_text_for_a_field_not_on_the_card() {
    let mut card = good();
    card.as_object_mut().unwrap().remove("noAnswer");
    refused(&card, "no_answer", Why::ExtraText);
}

#[test]
fn unknown_words_even_if_the_card_has_the_member() {
    let mut card = good();
    card["words"]["newerText"] = json!("as_written");
    refused(&card, "newerText", Why::ExtraText);
}

#[test]
fn unknown_phrase() {
    let mut card = good();
    card["words"]["title"]["code"] = json!("from_next_year");
    refused(&card, "title", Why::Phrase(PhraseProblem::Unknown));
}

#[test]
fn a_cause_is_not_a_phrase() {
    let mut card = good();
    card["words"]["title"]["code"] = json!("backup_away");
    refused(&card, "title", Why::Phrase(PhraseProblem::Unknown));
}

#[test]
fn missing_translation() {
    let mut card = good();
    card["words"]["title"]["code"] = json!("card_untranslated");
    refused(&card, "title", Why::Phrase(PhraseProblem::Untranslated));
}

#[test]
fn missing_required_value() {
    let mut card = good();
    card["words"]["facts"][1]["value"]
        .as_object_mut()
        .unwrap()
        .remove("values");
    refused(
        &card,
        "facts/1/value",
        Why::Phrase(PhraseProblem::Value("count".into())),
    );
}

#[test]
fn value_of_the_wrong_kind() {
    let mut card = good();
    card["words"]["facts"][1]["value"]["values"]["count"] = json!("two");
    refused(
        &card,
        "facts/1/value",
        Why::Phrase(PhraseProblem::Value("count".into())),
    );
}

#[test]
fn unknown_choice() {
    let mut card = good();
    card["words"]["options"]["a/b~c"]["label"] = json!({"code":"always_allow_recipient","values":{"recipient":"cedar@example.com","where":"all"}});
    refused(
        &card,
        "options/a~1b~0c/label",
        Why::Phrase(PhraseProblem::Value("where".into())),
    );
}

#[test]
fn optional_but_not_shown() {
    let mut card = good();
    card["words"]["prompt"]["of"][0]["of"][0]["values"] = json!({"folder":"orchard"});
    refused(
        &card,
        "prompt/of/0/of/0",
        Why::Phrase(PhraseProblem::Unused("folder".into())),
    );
}

#[test]
fn value_with_an_invisible_letter() {
    let mut card = good();
    card["words"]["dry_run_text"]["would"][0]["values"]["recipient"] =
        json!("ce\u{200b}dar@example.com");
    refused(
        &card,
        "dry_run_text/would/0",
        Why::Phrase(PhraseProblem::Changed("recipient".into())),
    );
}

#[test]
fn a_quote_would_change_its_own_marks() {
    let mut card = good();
    card["words"]["prompt"] = json!({"code":"card_quote","values":{"quote":{"text":"«Bonjour»"}}});
    refused(
        &card,
        "prompt",
        Why::Phrase(PhraseProblem::Changed("quote".into())),
    );
}

#[test]
fn a_thing_must_have_a_filed_name() {
    let mut card = good();
    card["words"]["prompt"] =
        json!({"code":"which_calendars_to_read","values":{"agent":{"id":"a1"}}});
    refused(&card, "prompt", Why::BadText);
}

#[test]
fn too_many_names() {
    let mut card = good();
    card["words"]["facts"][1]["value"] =
        json!({"code":"card_names","values":{"names":{"names":vec!["Cedar";21],"total":21}}});
    refused(&card, "facts/1/value", Why::BadText);
}

#[test]
fn unknown_join() {
    let mut card = good();
    card["words"]["prompt"]["join"] = json!("dashes");
    refused(&card, "prompt", Why::BadText);
}

#[test]
fn third_join_level() {
    let mut card = good();
    card["words"]["prompt"]["of"][0]["of"][1] = json!({"join":"lines","of":[{"written":"A"}]});
    refused(&card, "prompt/of/0/of/1", Why::BadText);
}

#[test]
fn too_many_join_parts() {
    let mut card = good();
    card["words"]["prompt"]["of"] = json!(vec![json!({"written":"A"}); 33]);
    refused(&card, "prompt", Why::BadText);
}

#[test]
fn empty_join() {
    let mut card = good();
    card["words"]["prompt"]["of"] = json!([]);
    refused(&card, "prompt", Why::BadText);
}

#[test]
fn duplicate_option_id() {
    let mut card = good();
    let option = card["options"][0].clone();
    card["options"].as_array_mut().unwrap().push(option);
    refused(&card, "options/a~1b~0c", Why::DuplicateId);
}

#[test]
fn duplicate_input_id() {
    let mut card = good();
    let input = card["inputs"][0].clone();
    card["inputs"].as_array_mut().unwrap().push(input);
    refused(&card, "inputs/password", Why::DuplicateId);
}

#[test]
fn duplicate_section_key() {
    let mut card = good();
    let section = card["cardPicks"]["sections"][0].clone();
    card["cardPicks"]["sections"]
        .as_array_mut()
        .unwrap()
        .push(section);
    refused(&card, "picks/calendars", Why::DuplicateId);
}

#[test]
fn duplicate_pick_row_id() {
    let mut card = good();
    let rows = card["cardPicks"]["sections"][0]["options"]
        .as_array_mut()
        .unwrap();
    rows.push(rows[0].clone());
    refused(&card, "picks/calendars/rows/work", Why::DuplicateId);
}

#[test]
fn options_hidden_by_the_server_leave_no_words_behind() {
    let mut card = good();
    card["options"] = json!([]);
    refused(&card, "options/a~1b~0c", Why::ExtraText);
}

#[test]
fn item_noun_is_ignored_with_or_without_words() {
    let mut card = good();
    let full = french(&card).unwrap();
    assert!(full.get("picks/calendars/item_noun").is_none());
    card["words"]["picks"]["calendars"]
        .as_object_mut()
        .unwrap()
        .remove("item_noun");
    assert_eq!(french(&card), Some(full));
}

#[test]
fn a_card_with_too_much_nesting_is_refused_before_reading_words() {
    let mut card = good();
    card["irrelevant"] = (0..20).fold(Value::Null, |v, _| json!([v]));
    refused(&card, "", Why::TooLarge);
}

#[test]
fn a_card_with_ten_thousand_rows_is_refused_before_reading_words() {
    let mut card = good();
    card["options"] = json!(vec![json!({"id":"a","label":"A"}); 10_000]);
    refused(&card, "", Why::TooLarge);
}

#[test]
fn a_cut_name_list_keeps_order_and_shows_how_many_more() {
    let mut card = good();
    card["words"]["facts"][1]["value"] =
        json!({"code":"card_names","values":{"names":{"names":["Apple","Pear"],"total":5}}});
    let words = explain(&card, "example", &reader(Language::English)).unwrap();
    assert_eq!(plain(words.fact(1).unwrap().1), "Apple, Pear and 3 more");
}

#[test]
fn an_unlisted_word_in_a_set_keeps_the_card_english() {
    let mut card = good();
    card["words"]["facts"][1]["value"] = json!({"code":"card_set","values":{"permissions":{"choices":["read_mail","mark_mail"],"total":2}}});
    refused(
        &card,
        "facts/1/value",
        Why::Phrase(PhraseProblem::Value("permissions".into())),
    );
}

#[test]
fn rtl_names_are_isolated_without_changing_their_letters() {
    let mut card = good();
    card["words"]["dry_run_text"]["would"][0]["values"]["recipient"] = json!("ليلى");
    let words = french(&card).unwrap();
    assert_eq!(
        plain(words.get("dry_run_text/would/0").unwrap()),
        "Envoyer un seul e-mail à \u{2068}ليلى\u{2069}"
    );
}

#[test]
fn the_app_can_name_a_thing_but_the_proof_uses_its_filed_name() {
    struct Local;
    impl Names for Local {
        fn name(&self, of: Of, id: &str) -> Option<String> {
            (of == Of::Fonso && id == "a1").then(|| "Maple".into())
        }
    }
    let mut card = good();
    card["words"]["prompt"] =
        json!({"code":"which_calendars_to_read","values":{"agent":{"id":"a1","name":"Cedar"}}});
    let reader = Reader {
        language: Language::French,
        names: &Local,
    };
    let from_app = read(&card, "example", &reader).unwrap();
    let for_proof = explain(&card, "example", &reader).unwrap();
    assert_eq!(
        plain(from_app.prompt().unwrap()),
        "Quels calendriers est-ce que Maple peut lire ?"
    );
    assert_eq!(
        plain(for_proof.prompt().unwrap()),
        "Quels calendriers est-ce que Cedar peut lire ?"
    );
}

#[test]
fn system_reason_reads_in_the_systems_language() {
    let reason = cause_words::Phrase::new("card_system");
    assert_eq!(
        text(&system_reason(&reason, "example", &reader(Language::German)).unwrap()),
        "eine Nachricht senden"
    );
    assert_eq!(
        text(&system_question(&reason, "example", &reader(Language::German)).unwrap()),
        "Eine Nachricht senden?"
    );
    let button = cause_words::Phrase::new("allow_once");
    assert!(system_reason(&button, "example", &reader(Language::German)).is_none());
    assert!(system_question(&button, "example", &reader(Language::German)).is_none());
}

#[test]
fn random_damage_never_returns_a_partly_translated_card() {
    let good = good();
    let expected = french(&good).unwrap();
    let mut seed = 43_u64;
    for turn in 0..4_096 {
        let mut card = good.clone();
        // A reproducible sequence, with damage both inside and outside the set of texts.
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let mutations = ((seed >> 32) % 4) + 1;
        for _ in 0..mutations {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let key = ["title", "target", "noAnswer", "unknown", "capabilities"]
                [(seed >> 40) as usize % 5];
            match (seed >> 32) % 10 {
                0 => {
                    card.as_object_mut().unwrap().remove(key);
                }
                1 => {
                    card["words"][key] = json!({"written":"new"});
                }
                2 => {
                    card[key] = json!(33);
                }
                3 => {
                    card["newer_thing"] = json!([null, "ليلى"]);
                }
                4 => {
                    card["words"]["dry_run_text"]["would"][0]["values"]["recipient"] =
                        json!("\u{202e}abc");
                }
                5 => {
                    card["words"]["dry_run_text"]["would"][0]["values"]["recipient"] =
                        json!("ab\u{200b}c");
                }
                6 => {
                    let first = card["options"][0].clone();
                    card["options"].as_array_mut().unwrap().push(first);
                }
                7 if turn % 100 == 0 => {
                    card["large"] = json!(vec![0; 10_000]);
                }
                8 => {
                    if let Some(value) = card.as_object_mut().unwrap().remove(key) {
                        card["renamed"] = value;
                    }
                }
                _ => {}
            }
        }
        if let Some(read) = french(&card) {
            assert_eq!(read, expected, "round {turn}");
        }
    }
}

fn plain(text: &Text) -> String {
    match text {
        Text::AsWritten => "[as written]".into(),
        Text::Ours(paragraphs) => paragraphs
            .iter()
            .map(|one| {
                one.lines
                    .iter()
                    .map(sentences::text)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect::<Vec<_>>()
            .join("\n\n"),
    }
}

fn recordings() -> impl Iterator<Item = (bool, Value)> {
    [
        (false, include_str!("../fixtures/card-words-v1/cards.json")),
        (
            true,
            include_str!("../fixtures/card-words-v1-0.98.0/cards.json"),
        ),
    ]
    .into_iter()
    .map(|(tagged, recording)| (tagged, serde_json::from_str(recording).unwrap()))
}

#[test]
fn served_recording_reads_whole_in_all_six_languages() {
    for (tagged, recording) in recordings() {
        served_recording_reads_whole(&recording, tagged);
    }
}

fn served_recording_reads_whole(recording: &Value, tagged: bool) {
    let recorded = |name| &recording[name]["reply"]["result"];
    for language in Language::ALL {
        let reader = reader(language);
        for label in [
            "spending-app",
            "spending-refiled-app",
            "plugin-app",
            "plugin-app-without-signing",
            "picks-app",
            "automation-app",
            "password-app",
        ] {
            let card = recorded(label);
            if tagged && label == "spending-refiled-app" {
                assert_refiled_stays_in_english(card, &reader);
                continue;
            }
            let words = explain(card, "example", &reader)
                .unwrap_or_else(|why| panic!("{label}, {language:?}: {why:?}"));
            assert!(!words.all().collect::<Vec<_>>().is_empty());
        }
        let requester = recorded("picks-requester-get");
        if tagged {
            assert_eq!(
                explain(requester, "example", &reader).unwrap_err().reason,
                Why::MissingWords
            );
        } else {
            assert!(
                !explain(requester, "example", &reader)
                    .unwrap()
                    .all()
                    .collect::<Vec<_>>()
                    .is_empty()
            );
        }
        for card in recorded("app-list")["records"].as_array().unwrap() {
            if tagged && card["elicitationId"] == recorded("spending-refiled-app")["elicitationId"]
            {
                assert_refiled_stays_in_english(card, &reader);
            } else {
                explain(card, "example", &reader).unwrap();
            }
        }
        let sandbox = explain(recorded("sandbox-app"), "example", &reader);
        if tagged {
            let words = sandbox.unwrap();
            assert!(matches!(words.command_note(), Some(Text::Ours(_))));
            assert!(words.option("run_once", OfOption::Label).is_some());
        } else {
            assert_eq!(sandbox.unwrap_err().reason, Why::MissingWords);
        }
        for label in [
            "refused-extra-fact",
            "refused-fixed-kind",
            "refused-missing-fact",
            "refused-unknown-join",
            "refused-unnamed-thing",
        ] {
            assert!(recording[label]["reply"]["error"].is_object(), "{label}");
            assert!(read(recorded(label), "example", &reader).is_none());
        }
        let initial = explain(recorded("spending-app"), "example", &reader).unwrap();
        let refiled = recorded("spending-refiled-app");
        if tagged {
            assert_eq!(initial.filed("title"), refiled["title"].as_str());
            continue;
        }
        let refiled = explain(refiled, "example", &reader).unwrap();
        let different: Vec<_> = initial
            .all()
            .zip(refiled.all())
            .filter_map(|((path, first), (second_path, second))| {
                assert_eq!(path, second_path);
                (first != second).then_some(path)
            })
            .collect();
        assert_eq!(initial.all().count(), refiled.all().count());
        assert_eq!(different, ["title"]);
    }
}

fn assert_refiled_stays_in_english(card: &Value, reader: &Reader<'_>) {
    assert_eq!(card["words"]["title"]["code"], "over_limit");
    let why = explain(card, "example", reader).unwrap_err();
    assert_eq!(why.path, "title");
    assert_eq!(why.reason, Why::Phrase(PhraseProblem::Unknown));
    assert_eq!(card["title"], "Go over the daily limit by $2.50?");
    assert!(read(card, "example", reader).is_none());
}

#[test]
fn the_local_label_from_a_served_card_has_only_its_own_scope() {
    for (_, cards) in recordings() {
        local_label_has_only_its_own_scope(&cards);
    }
}

fn local_label_has_only_its_own_scope(cards: &Value) {
    let signed = &cards["plugin-app"]["reply"]["result"];
    let local = &cards["plugin-app-without-signing"]["reply"]["result"];
    let signed = french(signed).unwrap();
    let local = french(local).unwrap();
    let label = |words: &Words| plain(words.option("always_exact", OfOption::Label).unwrap());
    assert_eq!(
        label(&signed),
        "Toujours autoriser les e-mails à anna@example.com"
    );
    assert_eq!(
        label(&local),
        "Toujours autoriser les e-mails à anna@example.com sur cet ordinateur"
    );
    assert!(local.option("send", OfOption::Label).is_none());
}

fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    }
}

#[test]
fn the_proof_equates_only_straight_and_curly_english_marks() {
    let mut card = json!({"kind":"consent","title":"It says \"Don't send\".","words":{"title":{"code":"card_quote","values":{"quote":{"text":"Don’t send"}}}}});
    let proof = |card: &Value| explain(card, "example", &reader(Language::English)).unwrap();
    assert!(proof(&card).first_difference(zone()).is_none());
    card["title"] = json!("It says \"Don't sent\".");
    let words = proof(&card);
    let diff = words.first_difference(zone()).unwrap();
    assert_eq!(diff.path, "title");
    assert_eq!(diff.index, 18);
    assert_eq!(diff.filed, "It says \"Don't sent\".");
    assert_eq!(diff.rendered, "It says “Don’t send”.");
}

#[test]
fn a_filed_moment_may_name_its_zone() {
    // 14 November 2023, 22:13 UTC
    let at = 1_699_999_980_000_i64;
    let card = |title: &str| json!({"kind":"consent","title":title,"words":{"title":{"code":"card_time","values":{"at":at}}}});
    let proof = |title: &str, minutes: i32| {
        let zone = EnglishZone {
            offset: chrono::FixedOffset::east_opt(minutes * 60).unwrap(),
            now: 1_800_000_000_000,
        };
        let words = explain(&card(title), "example", &reader(Language::English)).unwrap();
        words
            .first_difference(zone)
            .map(|diff| (diff.index, diff.rendered))
    };
    assert_eq!(proof("14 Nov 2023, 22:13", 0), None);
    assert_eq!(proof("14 Nov 2023, 22:13 UTC", 0), None);
    let ours = |text: &str| text.to_owned();
    assert_eq!(
        proof("14 Nov 2023, 22:13 CET", 0),
        Some((18, ours("14 Nov 2023, 22:13")))
    );
    assert_eq!(
        proof("14 Nov 2023, 22:14 UTC", 0),
        Some((17, ours("14 Nov 2023, 22:13")))
    );
    // In another zone it isn't the same moment.
    assert_eq!(
        proof("14 Nov 2023, 23:13 UTC", 60),
        Some((18, ours("14 Nov 2023, 23:13")))
    );
}

#[test]
fn pages_of_a_whole_card() {
    use std::{fmt::Write as _, fs, path::Path};
    for language in Language::ALL {
        let words = explain(&good(), "example", &reader(language)).unwrap();
        let mut page = String::new();
        for (path, text) in words.all() {
            writeln!(page, "{path}").unwrap();
            match text {
                Text::AsWritten => {
                    writeln!(page, "    [as written] {}", words.filed(path).unwrap()).unwrap()
                }
                Text::Ours(paragraphs) => {
                    for (at, paragraph) in paragraphs.iter().enumerate() {
                        if at != 0 {
                            page.push('\n');
                        }
                        for line in &paragraph.lines {
                            writeln!(page, "    {}", english(line, zone())).unwrap();
                        }
                    }
                }
            }
            page.push('\n');
        }
        page.pop();
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("card.{}.txt", language.tag()));
        if std::env::var_os("UPDATE").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &page).unwrap();
        }
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            page,
            "{}",
            path.display()
        );
    }
}
