use std::{fs, path::PathBuf};

use approval_words::{App, LeftOut, Shown, page};
use phone_approval::{Draws, Event};
use phone_approval_fakes::phone::{Phone, sample_card};
use sentences::Language;
use serde_json::{Value, json};

use super::{APP, snapshot, text};

const GROUP: Draws = Draws {
    folder_choice: true,
    program_input: false,
};
const FILE: &str = "/home/ada/Work/orchard/plans/plan.md";
const PATTERN: &str = "/home/ada/Work/orchard/**";

fn invented() -> Value {
    sample_card("folder-choice-v1-invented/phone-get-reply.json", "")
}

fn ordinary() -> Value {
    let mut card = invented();
    card["options"]
        .as_array_mut()
        .unwrap()
        .retain_mut(|option| {
            if matches!(
                option["id"].as_str(),
                Some("allow_scope_1" | "allow_scope_3")
            ) {
                return false;
            }
            option.as_object_mut().unwrap().remove("folder");
            true
        });
    for id in ["allow_scope_1", "allow_scope_3"] {
        card["words"]["options"].as_object_mut().unwrap().remove(id);
    }
    card
}

fn show(phone: &Phone, language: Language) -> Shown {
    page(&phone.approval.reading().unwrap(), &App { language, ..APP })
}

fn left(card: &Value, language: Language) -> LeftOut {
    show(&Phone::with(card), language).left_out
}

#[test]
fn invented_folder_choice_pages_in_six_languages() {
    let card = invented();
    let mut phone = Phone::with_draws(&card, GROUP);
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    root.push("tests/pages/folder-choice-invented");
    let bless = std::env::var_os("BLESS_APPROVAL_PAGES").is_some();
    if bless {
        fs::create_dir_all(&root).unwrap();
    }
    for language in Language::ALL {
        let version = phone.page().version;
        let mut body = String::new();
        for id in ["allow_scope", "allow_scope_1", "allow_scope_3"] {
            assert_eq!(
                phone.does(Event::ChooseFolder {
                    version,
                    option: id.into()
                }),
                []
            );
            let shown = show(&phone, language);
            let group = shown.folder_choice.as_ref().unwrap();
            assert_eq!(group.option, id);
            assert_eq!(shown.left_out, LeftOut::default());
            assert_eq!(
                shown
                    .options
                    .iter()
                    .map(|one| one.in_folder_choice)
                    .collect::<Vec<_>>(),
                [false, true, true, true, false]
            );
            if language == Language::English {
                assert!(shown.card.is_none(), "the filed English still stands");
            } else {
                assert_eq!(shown.card.as_ref().unwrap().language, language);
            }
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(&format!(
                "=== {id} ===\n{}",
                snapshot::write_in(&phone.page(), &shown, Some(language))
            ));
        }
        let file = root.join(format!("{}.txt", language.tag()));
        if bless {
            fs::write(&file, &body).unwrap();
        }
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            body,
            "{}",
            file.display()
        );
    }
}

#[test]
fn the_folder_group_names_every_offered_folder_even_when_a_different_one_is_chosen() {
    let mut card = invented();
    card["paths"] = json!([
        "/home/ada/Work",
        "/home/ada/Work/orchard",
        "/home/ada/Work/orchard/plans",
        "/home/ada"
    ]);
    let mut phone = Phone::with_draws(&card, GROUP);
    phone.does(Event::ChooseFolder {
        version: phone.page().version,
        option: "allow_scope_1".into(),
    });
    let shown = show(&phone, Language::German);
    assert_eq!(
        shown.left_out.paths,
        ["/home/ada"],
        "the unoffered home part is not an answer"
    );
    assert_eq!(
        shown.left_out.pattern, None,
        "the suggested folder is not chosen but is still named"
    );
}

#[test]
fn opting_in_keeps_all_the_words_and_buttons_of_an_ordinary_card() {
    let card = ordinary();
    let old = Phone::with(&card);
    let new = Phone::with_draws(&card, GROUP);
    for language in Language::ALL {
        let before = show(&old, language);
        let after = show(&new, language);
        assert!(after.folder_choice.is_none());
        assert_eq!(after, before);
        if language == Language::English {
            assert!(after.card.is_none(), "ordinary English stays filed");
        }
        assert_eq!(
            snapshot::write(&old.page(), &before),
            snapshot::write(&new.page(), &after)
        );
    }
}

#[test]
fn the_translated_question_and_home_folder_row_name_one_file_together() {
    let mut card = ordinary();
    // The filed English doesn't name the file. The question actually drawn from the phrase does.
    card["prompt"] = json!("Change a file?");
    let shown = show(&Phone::with(&card), Language::French);
    let card_text = shown.card.as_ref().unwrap();
    assert_eq!(card_text.language, Language::French);
    assert!(matches!(
        card_text.get("prompt"),
        Some(approval_words::CardWording::Ours(_))
    ));
    assert_eq!(shown.left_out.paths, Vec::<String>::new());

    card["words"]["prompt"]["values"]["path"] = json!("another.md");
    card["prompt"] = json!("Juniper wants to change plan.md");
    assert_eq!(
        left(&card, Language::French).paths,
        [FILE],
        "hidden English is not evidence that the file is named"
    );
    card["words"]["prompt"]["values"]["path"] = json!("plan.md");
    card.as_object_mut().unwrap().remove("home");
    assert_eq!(
        left(&card, Language::French).paths,
        [FILE],
        "tilde without a home is not an alias"
    );
}

#[test]
fn several_files_can_be_named_on_separate_lines_of_a_fact() {
    let mut card = ordinary();
    let other = "/home/ada/Work/orchard/plans/tomorrow.md";
    card["paths"] = json!([FILE, other]);
    card["facts"][0]["value"] = json!(format!("{FILE}\n{other}"));
    assert!(left(&card, Language::German).paths.is_empty());
    card["facts"][0]["value"] = json!(other);
    assert_eq!(left(&card, Language::German).paths, [FILE]);
}

#[test]
fn a_command_is_drawn_only_when_it_is_not_named_whole() {
    let mut card = ordinary();
    let command = "make verify && make report";
    card["operation"] = json!("run");
    card["paths"] = json!([]);
    card["command"] = json!(command);
    card["facts"][0]["value"] = json!(command);
    assert_eq!(left(&card, Language::Turkish).command, None);
    card["facts"][0]["value"] = json!("make verify");
    assert_eq!(
        left(&card, Language::Turkish).command.as_deref(),
        Some(command)
    );
}

#[test]
fn a_shortened_lasting_button_needs_the_filed_pattern_but_an_allow_once_card_does_not() {
    let mut card = ordinary();
    card["options"][1]["label"] = json!("Always allow changes to everything in ~/…/orchard");
    card["words"]["options"]["allow_scope"]["label"]["values"]["folder"] = json!("~/…/orchard");
    assert_eq!(
        left(&card, Language::French).pattern.as_deref(),
        Some(PATTERN)
    );
    card["options"].as_array_mut().unwrap().remove(1);
    card["words"]["options"]
        .as_object_mut()
        .unwrap()
        .remove("allow_scope");
    assert_eq!(left(&card, Language::French).pattern, None);
}

#[test]
fn a_rendered_everything_row_names_a_wildcard_but_plain_english_does_not() {
    let mut card = ordinary();
    card["facts"][0] = json!({"label": "Covers", "value": "Everything"});
    card["words"]["facts"][0] = json!({
        "label": {"code": "covers", "module": "cingulate"},
        "value": {"code": "everything", "module": "cingulate"}
    });
    for pattern in ["*", "**"] {
        card["pattern"] = json!(pattern);
        let shown = show(&Phone::with(&card), Language::French);
        let sentence = shown.card.as_ref().unwrap().get("facts/0/value").unwrap();
        let approval_words::CardWording::Ours(paragraphs) = sentence else {
            panic!("expected a phrase")
        };
        assert_eq!(text(&paragraphs[0].lines[0]), "Tout");
        assert_eq!(shown.left_out.pattern, None);

        let mut filed = card.clone();
        filed["words"]["facts"][0]["value"] = json!("as_written");
        assert_eq!(
            left(&filed, Language::French).pattern.as_deref(),
            Some(pattern)
        );
    }
}

#[test]
fn the_english_wildcard_page_draws_the_phrase_not_contradictory_filed_english() {
    let mut card = ordinary();
    card["pattern"] = json!("**");
    card["facts"][0] = json!({"label": "Covers", "value": "Only this file"});
    card["words"]["facts"][0] = json!({
        "label": {"code": "covers", "module": "cingulate"},
        "value": {"code": "everything", "module": "cingulate"}
    });
    let phone = Phone::with(&card);
    let shown = show(&phone, Language::English);
    let page = snapshot::write(&phone.page(), &shown);
    assert!(page.contains("Covers: Everything\n"));
    assert!(!page.contains("Only this file"));
    assert_eq!(shown.left_out.pattern, None);

    card["words"]["facts"][0]["value"] = json!("as_written");
    let phone = Phone::with(&card);
    let shown = show(&phone, Language::English);
    assert!(snapshot::write(&phone.page(), &shown).contains("Covers: Only this file\n"));
    assert_eq!(shown.left_out.pattern.as_deref(), Some("**"));
}

#[test]
fn a_right_to_left_file_name_and_its_folder_are_kept_exact() {
    let mut card = ordinary();
    let file = "/home/ada/Work/orchard/plans/خطة.md";
    card["paths"] = json!([file]);
    card["prompt"] = json!("Change a file?");
    card["words"]["prompt"]["values"]["path"] = json!("خطة.md");
    let shown = show(&Phone::with(&card), Language::French);
    let question = shown.card.as_ref().unwrap().get("prompt").unwrap();
    let approval_words::CardWording::Ours(paragraphs) = question else {
        panic!("expected a phrase")
    };
    assert!(text(&paragraphs[0].lines[0]).contains("\u{2068}خطة.md\u{2069}"));
    assert!(shown.left_out.paths.is_empty());
    card["facts"][0]["value"] = json!("~/Work/orchard/another");
    assert_eq!(left(&card, Language::French).paths, [file]);
}

#[test]
fn a_windows_folder_and_file_match_without_rewriting_the_separators() {
    let mut card = ordinary();
    let file = r"C:\Work\garden\plan.md";
    card.as_object_mut().unwrap().remove("home");
    card["paths"] = json!([file]);
    card["pattern"] = json!(r"C:\Work\garden\**");
    card["facts"][0]["value"] = json!(r"C:\Work\garden");
    assert_eq!(left(&card, Language::German), LeftOut::default());
    card["facts"][0]["value"] = json!("C:/Work/garden");
    let missing = left(&card, Language::German);
    assert_eq!(missing.paths, [file]);
    assert_eq!(missing.pattern.as_deref(), Some(r"C:\Work\garden\**"));
}

#[test]
fn nothing_of_a_recorded_folder_card_is_left_unsaid() {
    let at = |case: &str| {
        sample_card(
            "folder-choice-v1/cards.json",
            &format!("/{case}/get/reply/result"),
        )
    };
    for language in Language::ALL {
        for case in ["phone-with", "rtl-folder", "windows-drive", "windows-share"] {
            let card = at(case);
            let mut phone = Phone::with_draws(&card, GROUP);
            for option in card["options"].as_array().unwrap() {
                let Some(_) = option["folder"].as_str() else {
                    continue;
                };
                phone.does(Event::ChooseFolder {
                    version: phone.page().version,
                    option: option["id"].as_str().unwrap().into(),
                });
                let shown = show(&phone, language);
                assert_eq!(shown.folder_choice.unwrap().option, option["id"], "{case}");
                assert_eq!(shown.left_out, LeftOut::default(), "{case} {language:?}");
            }
        }
        assert_eq!(left(&at("phone-without"), language), LeftOut::default());
    }
}

#[test]
fn what_a_card_leaves_out_has_a_heading_that_fits_what_the_card_says() {
    let mut card = ordinary();
    card["facts"] = json!([]);
    card["words"]["facts"] = json!([]);
    let heading = |card: &Value, language| {
        let left = left(card, language);
        assert_eq!(left.paths, [FILE]);
        text(&left.heading.expect("a heading above it"))
    };
    // The question has the short name of the file, so the whole path is nothing further.
    let headings = Language::ALL.map(|language| heading(&card, language));
    assert_eq!(
        headings,
        Language::ALL.map(|language| match language {
            Language::English => "This request covers",
            Language::German => "Diese Anfrage umfasst",
            Language::Spanish => "Esta solicitud incluye",
            Language::French => "Cette demande porte sur",
            Language::Turkish => "Bu istek şunları kapsıyor",
            Language::SimplifiedChinese => "这个请求涉及",
        })
    );
    // And here nothing has its name.
    card.as_object_mut().unwrap().remove("words");
    card["title"] = json!("A change");
    card["prompt"] = json!("Change something?");
    for option in card["options"].as_array_mut().unwrap() {
        option.as_object_mut().unwrap().remove("detail");
    }
    for language in Language::ALL {
        let expected = match language {
            Language::English => "This request also covers",
            Language::German => "Diese Anfrage umfasst auch",
            Language::Spanish => "Esta solicitud también incluye",
            Language::French => "Cette demande porte aussi sur",
            Language::Turkish => "Bu istek şunları da kapsıyor",
            Language::SimplifiedChinese => "这个请求还涉及",
        };
        assert_eq!(heading(&card, language), expected);
    }
}
