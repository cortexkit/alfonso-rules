//! The changes of settings in the computer's own words, which stand beside the plan and which nobody signs.

use phone_approval::{ChangeRow, Line, NoYes, Part, State};
use phone_approval_fakes::sample;
use phone_signed::Facts;
use serde_json::{Value, json};

use crate::signed_support::{decode, settings};
use crate::support::{Phone, SECOND, answer_of, with};

/// What Connected Devices files, and the card that Approvals would make of it. The frame of the card is made up.
fn filed() -> (Value, Value) {
    let filed = sample("config-field-texts/consent-request-field-texts.json");
    let fields = filed["plan"]["changeset"]["fields"].as_array().unwrap();
    let changes: Vec<Value> = (fields.iter())
        .map(|field| {
            let mut change = json!({
                "module_id": field["module_id"], "path": field["path"],
                "old": field["old"]["value"], "new": field["new"]["value"],
                "old_source": field["old_source"], "new_source": field["new_source"],
                "apply": field["apply"],
            });
            if field["project_id"].is_string() {
                change["project_id"] = field["project_id"].clone();
            }
            change
        })
        .collect();
    let card = with(settings(0), |card| {
        card["configPlan"]["changes"] = changes.into();
        card["fieldTexts"] = filed["field_texts"].clone();
        card["fieldDirections"] = filed["field_directions"].clone();
    });
    (filed, card)
}

/// Three changes of two modules, with words and directions.
fn small() -> Value {
    let rows = [("lamp", "/a"), ("lamp", "/b"), ("door", "/c")];
    let of = |more: fn(&str) -> Value| {
        let row = |(module, path): &(&str, &str)| {
            let mut row = more(path);
            row["module_id"] = json!(module);
            row["path"] = json!(path);
            row
        };
        rows.iter().map(row).collect::<Value>()
    };
    with(settings(0), |card| {
        card["configPlan"]["changes"] = of(|_| {
            json!({
                "old": 1, "new": 4, "old_source": "default", "new_source": "user", "apply": "live",
            })
        });
        card["configPlan"]["changes"][2]["project_id"] = json!("garden");
        card["fieldTexts"] = of(
            |path| json!({"module_name": "Example Tools", "title": format!("Setting {path}"), "from": "1", "to": "4"}),
        );
        card["fieldTexts"][2]["project_id"] = json!("garden");
        card["fieldDirections"] = of(|_| json!({"direction": "ordinary"}));
        card["fieldDirections"][2]["project_id"] = json!("garden");
    })
}

fn rows(phone: &Phone) -> Vec<ChangeRow> {
    phone.signed().changes.to_vec()
}

fn text(parts: &[Part]) -> String {
    let part = |part: &Part| match part {
        Part::Words(words) | Part::Lookalike(words) => words.clone(),
        Part::Code(code) => format!("[{code}]"),
    };
    parts.iter().map(part).collect()
}

/// The places of the changes in the plan, in the order of the page, with a `!` behind each that loosens a protection.
fn order(phone: &Phone) -> String {
    let row = |row: &ChangeRow| format!("{}{}", row.change, if row.loosens { "!" } else { "" });
    rows(phone).iter().map(row).collect::<Vec<_>>().join(" ")
}

fn has_words(phone: &Phone) -> bool {
    let all = rows(phone);
    let count = all.iter().filter(|row| row.words.is_some()).count();
    assert!(count == 0 || count == all.len(), "never a part of them");
    count > 0
}

#[test]
fn the_words_stand_in_place_of_path_and_value() {
    let (filed, card) = filed();
    let phone = Phone::signs(&card);
    assert!(phone.approval.unknown().is_empty());
    // What loosens a protection stands first. All of them are of one module, so nothing else moves.
    let expected = "13! 14! 17! 0 1 2 3 4 5 6 7 8 9 10 11 12 15 16 18";
    assert_eq!(order(&phone), expected);
    let signed = phone.signed();
    let Some(Facts::Settings(settings)) = signed.facts.as_deref() else {
        panic!("settings")
    };
    for row in signed.changes.iter() {
        let words = row.words.as_ref().expect("each has some");
        let said = &filed["field_texts"][row.change];
        let shown = [&words.module, &words.title, &words.from, &words.to].map(|line| text(line));
        let expected = ["module_name", "title", "from", "to"].map(|name| said[name].as_str());
        assert_eq!(shown.each_ref().map(|line| Some(line.as_str())), expected);
        // Path and raw values are still there, for "Details".
        let change = &settings.changes[row.change];
        assert_eq!(said["path"], json!(change.path));
        assert_eq!(
            said.get("project_id"),
            change.project_id.as_ref().map(|id| json!(id)).as_ref()
        );
    }
    assert!(signed.yes.is_some());
}

/// The cards as Approvals serves them: in the list, by a reading and in a notice, always with the same words.
#[test]
fn served_cards_are_read_as_recorded() {
    let project = |id: Option<&str>| id.map(str::to_owned);
    for (file, words, second) in [
        ("both-lists", true, project(None)),
        ("project-setting", true, project(Some("garden"))),
        ("directions-only", false, project(None)),
    ] {
        let sample = sample(&format!("config-plan-texts-v1/{file}.json"));
        let on_the_phone = &sample["operator_reads"].as_array().unwrap()[..3];
        assert!(on_the_phone.iter().all(|read| read["route"] == "phone"));
        let cards = [
            &on_the_phone[0]["reply"]["result"]["records"][0],
            &on_the_phone[1]["reply"]["result"],
            &on_the_phone[2]["item"]["card"],
        ];
        let mut phone = Phone::signs(cards[0]);
        let page = phone.page();
        assert_eq!(
            (order(&phone), has_words(&phone)),
            ("0! 1".to_owned(), words)
        );
        assert!(phone.approval.unknown().is_empty(), "{file}");
        let signed = phone.signed();
        assert!(signed.yes.is_some(), "{file}");
        let Some(Facts::Settings(settings)) = signed.facts.as_deref() else {
            panic!("settings")
        };
        assert_eq!(settings.changes[1].project_id, second, "{file}");
        if let Some(first) = &signed.changes[0].words {
            let shown = [&first.module, &first.title, &first.from, &first.to].map(|it| text(it));
            assert_eq!(shown, ["Example Tools", "Ask before sending", "On", "Off"]);
        }
        phone.reads(cards[1]);
        phone.hears(cards[2]);
        assert_eq!(phone.page(), page, "{file}");
    }
}

/// Who changed a setting, and what each button does: this crate shows neither yet. Until then such a card reads as one without them.
#[test]
fn who_changed_a_setting_changes_nothing_in_what_is_read() {
    let without = |card: &Value| {
        with(card.clone(), |card| {
            let card = card.as_object_mut().unwrap();
            card.remove("changedBy");
            card.remove("answerNote");
        })
    };
    let mut count = 0;
    for file in ["two-changes", "a-change-without-authors"] {
        let sample = sample(&format!("config-plan-authors-v1/{file}.json"));
        for read in sample["operator_reads"].as_array().unwrap() {
            let result = &read["reply"]["result"];
            let card = [&result["records"][0], result, &read["item"]["card"]]
                .into_iter()
                .find(|card| card["kind"] == "config_plan")
                .expect("each has one");
            assert!(card["changedBy"].is_array(), "{file}");
            let (as_filed, bare) = (Phone::signs(card), Phone::signs(&without(card)));
            assert_eq!(as_filed.page(), bare.page(), "{file}");
            assert!(as_filed.signed().yes.is_some(), "{file}");
            // The app's record names what this version leaves out.
            assert_eq!(as_filed.approval.unknown(), ["card.changedBy"], "{file}");
            count += 1;
        }
    }
    assert!(count >= 6, "{count}");

    // The open card takes both later, under its id. The words on the buttons are the app's own, so the person sees no change.
    let sample = sample("config-plan-authors-v1/added-in-place.json");
    let items = sample["watch"]["items"].as_array().unwrap();
    let [first, second] = [
        &items[items.len() - 2]["card"],
        &items[items.len() - 1]["card"],
    ];
    let mut phone = Phone::signs(first);
    let before = phone.page();
    assert!(before.options.iter().all(|offer| offer.label.0.is_empty()));
    phone.hears(second);
    assert_eq!(phone.page(), before);
}

/// The same plan is filed once more with other words. The open card keeps its id, and the person looks at the new words.
#[test]
fn other_words_come_under_the_same_id() {
    let sample = sample("config-plan-texts-v1/changed-in-place.json");
    let items = &sample["open_page"]["items"];
    let (first, second) = (&items[0]["card"], &items[1]["card"]);
    assert_eq!(first["configPlan"], second["configPlan"]);
    let mut phone = Phone::signs(first);
    let before = phone.page();
    // The finger is asked for on the old words, so that ends.
    let sign = phone.allows_for_sure();
    let actions = phone.hears(second);
    assert!(matches!(actions[..], [phone_approval::Action::EndSign(_)]));
    assert_eq!(phone.gives(&sign), []);
    assert_eq!(phone.state(), State::Open { without: None });
    assert_eq!(phone.page().id, before.id);
    assert_eq!(phone.allows(), [], "nobody can have read the new ones");

    let mut phone = Phone::signs(first);
    phone.hears(second);
    assert_eq!(phone.page().line, Some(Line::Changed));
    assert_ne!(rows(&phone), before.signed.unwrap().changes.to_vec());
    assert!(phone.page().version > before.version);
    let page = phone.page();
    let list = sample["list_now"]["reply"]["result"]["records"].as_array();
    phone.lists(list.unwrap());
    assert_eq!(phone.page(), page);
    phone.waits(SECOND);
    let (number, params) = answer_of(&phone.allows_and_signs()).unwrap();
    let said = String::from_utf8(decode(&params["statement"])).unwrap();
    assert!(!said.contains("Example Tools"));
    phone.is_answered(number, crate::support::bytes(&sample["answer"]["reply"]));
    assert!(matches!(phone.state(), State::Settled(_)));
}

#[test]
fn words_that_do_not_fit_the_plan_row_by_row_are_all_dropped() {
    type Breaks = fn(&mut Value);
    let ways: [(&str, Breaks); 14] = [
        ("one is missing", |rows| {
            rows.as_array_mut().unwrap().pop();
        }),
        ("one is too many", |rows| {
            let last = rows[2].clone();
            rows.as_array_mut().unwrap().push(last);
        }),
        ("another order", |rows| {
            rows.as_array_mut().unwrap().swap(0, 1)
        }),
        ("another module", |rows| {
            rows[0]["module_id"] = json!("door")
        }),
        ("another path", |rows| rows[1]["path"] = json!("/a")),
        ("another project", |rows| {
            rows[2]["project_id"] = json!("house")
        }),
        ("no project", |rows| {
            rows[2].as_object_mut().unwrap().remove("project_id");
        }),
        ("a project too many", |rows| {
            rows[0]["project_id"] = json!("garden")
        }),
        ("no value", |rows| {
            rows[1].as_object_mut().unwrap().remove("to");
        }),
        ("a value that is no text", |rows| rows[1]["to"] = json!(4)),
        ("nothing to be seen", |rows| {
            rows[1]["title"] = json!(" \u{200b}")
        }),
        ("too long", |rows| rows[1]["from"] = json!("é".repeat(121))),
        ("no list", |rows| *rows = json!({"0": "x"})),
        ("null", |rows| *rows = Value::Null),
    ];
    for (name, breaks) in ways {
        let card = with(small(), |card| {
            breaks(&mut card["fieldTexts"]);
            card["fieldDirections"][1]["direction"] = json!("loosens");
        });
        let phone = Phone::signs(&card);
        assert!(!has_words(&phone), "{name}");
        // The directions are lists of their own, and a yes doesn't hang on any of this.
        assert_eq!(order(&phone), "1! 0 2", "{name}");
        assert_eq!(
            phone.approval.unknown(),
            ["fieldTexts beside the plan"],
            "{name}"
        );
        assert!(phone.signed().yes.is_some(), "{name}");
    }
    let longest = with(small(), |card| {
        card["fieldTexts"][1]["from"] = json!("é".repeat(120));
        // What a later version adds to a row says nothing against it.
        card["fieldTexts"][1]["note"] = json!("new");
        card["fieldTexts"][1]["project_id"] = Value::Null;
    });
    assert!(has_words(&Phone::signs(&longest)));
    let without = with(small(), |card| {
        card.as_object_mut().unwrap().remove("fieldTexts");
    });
    let phone = Phone::signs(&without);
    assert!(!has_words(&phone));
    assert!(phone.approval.unknown().is_empty(), "an older computer");
}

#[test]
fn only_what_loosens_a_protection_is_marked_and_stands_first_with_its_module() {
    let directed = |words: [Value; 3]| {
        with(small(), |card| {
            card.as_object_mut().unwrap().remove("fieldTexts");
            for (place, word) in words.into_iter().enumerate() {
                card["fieldDirections"][place]["direction"] = word;
            }
        })
    };
    let ordinary = || json!("ordinary");
    for (words, expected) in [
        ([ordinary(), ordinary(), json!("loosens")], "2! 0 1"),
        ([ordinary(), json!("loosens"), json!("loosens")], "1! 0 2!"),
        ([ordinary(), json!("loosens"), json!("unknown")], "1! 0 2"),
        // A word of a later version, and one that only looks like it.
        ([json!("tightens"), json!("Loosens"), json!("")], "0 1 2"),
        // One that can't be read: then nobody knows which is which.
        ([json!("loosens"), json!(1), ordinary()], "0 1 2"),
    ] {
        let phone = Phone::signs(&directed(words));
        assert_eq!(order(&phone), expected);
        assert!(phone.signed().yes.is_some());
    }
    let other_row = with(small(), |card| {
        card["fieldDirections"][0] =
            json!({"module_id": "lamp", "path": "/z", "direction": "loosens"});
    });
    let phone = Phone::signs(&other_row);
    assert_eq!(order(&phone), "0 1 2");
    assert_eq!(
        phone.approval.unknown(),
        ["fieldDirections beside the plan"]
    );
    assert!(has_words(&phone));
}

#[test]
fn a_character_that_nobody_can_see_is_a_code() {
    let card = with(small(), |card| {
        card["fieldTexts"][0]["title"] = json!("Off\u{202e}no\nnow");
        card["fieldTexts"][0]["to"] = json!(" **On** ");
    });
    let phone = Phone::signs(&card);
    let first = rows(&phone)[0].words.clone().expect("it's there");
    assert_eq!(text(&first.title), "Off[\\u202e]no now");
    assert_eq!(text(&first.to), "**On**");
    assert!(phone.signed().yes.is_some(), "the words decide nothing");
}

/// The bytes that are signed are the same with the words, without them and with wrong ones.
#[test]
fn nothing_of_the_words_is_signed() {
    let statement = |card: &Value| {
        let mut phone = Phone::signs(card);
        let (_, params) = answer_of(&phone.allows_and_signs()).expect("it goes out");
        String::from_utf8(decode(&params["statement"])).unwrap()
    };
    let expected = statement(&small());
    assert!(!expected.contains("Example Tools"));
    let bare = with(small(), |card| {
        let members = card.as_object_mut().unwrap();
        members.remove("fieldTexts");
        members.remove("fieldDirections");
    });
    let wrong = with(small(), |card| card["fieldTexts"] = json!([]));
    assert_eq!(
        [statement(&bare), statement(&wrong)],
        [expected.clone(), expected]
    );
}

/// The person has read these words, so other ones are something else to read, although the plan is the same.
#[test]
fn other_words_have_to_be_read_again() {
    let mut phone = Phone::signs(&small());
    phone.hears(&small());
    assert_eq!(phone.page().line, None);
    phone.hears(&with(small(), |card| {
        card["fieldTexts"][0]["to"] = json!("5");
    }));
    assert_eq!(phone.page().line, Some(Line::Changed));
    assert_eq!(phone.allows(), []);
    phone.waits(SECOND);
    assert!(phone.signed().yes.is_some());
}

#[test]
fn an_unknown_member_is_harmless_beside_the_plan_and_not_in_it() {
    let beside = with(small(), |card| card["fieldColors"] = json!(["red"]));
    let phone = Phone::signs(&beside);
    assert_eq!(phone.approval.unknown(), ["card.fieldColors"]);
    assert!(phone.signed().yes.is_some());

    // The words themselves stand inside, where only what is signed may be.
    for name in ["fieldColors", "field_texts", "fieldTexts"] {
        let inside = with(small(), |card| {
            card["configPlan"][name] = card["fieldTexts"].clone();
        });
        let phone = Phone::with(&inside);
        let signed = phone.signed();
        assert_eq!(
            (signed.yes, signed.no_yes),
            (None, Some(NoYes::OnlyNo)),
            "{name}"
        );
        assert_eq!(phone.state(), State::Open { without: None });
    }
}
