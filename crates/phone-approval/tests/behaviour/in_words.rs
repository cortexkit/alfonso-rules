//! The changes of settings in the computer's own words, which stand beside the plan and which nobody signs.

use phone_approval::{
    Author, CardText, ChangeRow, ChangedBy, Event, Fonso, Line, NoDoes, NoYes, Part, State, Who,
    changed_settings,
};
use phone_approval_fakes::sample;
use phone_signed::Facts;
use serde_json::{Value, json};

use crate::signed_support::{decode, settings};
use crate::support::{Phone, SECOND, answer_of, names, own_fonso, with};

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

const CEDAR: &str = "agent_0123456789abcdef";
const MAPLE: &str = "agent_fedcba9876543210";

/// The card of a sample, as the list, a reading and a notice have it, on every route.
fn cards_of(sample: &Value) -> Vec<&Value> {
    let reads = sample["operator_reads"].as_array().unwrap().iter();
    reads
        .map(|read| {
            let result = &read["reply"]["result"];
            [&result["records"][0], result, &read["item"]["card"]]
                .into_iter()
                .find(|card| card["kind"] == "config_plan")
                .expect("each has one")
        })
        .collect()
}

fn changed_by(phone: &Phone) -> Vec<Option<ChangedBy>> {
    rows(phone).into_iter().map(|row| row.changed_by).collect()
}

#[test]
fn who_changed_a_setting_stands_at_that_setting() {
    let fonso = |id: &str, name: Option<&str>| Fonso {
        id: id.to_owned(),
        name: name.map(str::to_owned),
        needs_id: name.is_none(),
    };
    let mut count = 0;
    for (file, nobody) in [("two-changes", 0), ("a-change-without-authors", 1)] {
        for card in cards_of(&sample(&format!("config-plan-authors-v1/{file}.json"))) {
            let mut phone = Phone::signs(card);
            let expected = |cedar| {
                let mut all = vec![
                    Some(ChangedBy {
                        authors: vec![Author {
                            who: Who::Fonso(fonso(CEDAR, cedar)),
                            by_command: false,
                            wrote: None,
                        }],
                        others: false,
                    }),
                    Some(ChangedBy {
                        authors: vec![Author {
                            who: Who::Worker {
                                of: fonso(MAPLE, None),
                                title: None,
                            },
                            by_command: true,
                            wrote: Some(CardText {
                                text: "Raise the wait for the long build".to_owned(),
                                at: phone_approval::At::AsWritten,
                            }),
                        }],
                        others: true,
                    }),
                ];
                all.resize(2 + nobody, None);
                all
            };
            assert_eq!(changed_by(&phone), expected(None), "{file}");
            assert!(phone.approval.unknown().is_empty(), "{file}");
            assert!(phone.signed().yes.is_some(), "{file}");

            // The device learns a name while the card is open. Nothing about the request has changed.
            let mut names = names();
            names.computers.own_fonsos = vec![own_fonso(CEDAR, "Cedar")];
            phone.does(Event::Names(names));
            assert_eq!(changed_by(&phone), expected(Some("Cedar")), "{file}");
            assert_eq!(phone.page().line, None);
            count += 1;
        }
    }
    assert_eq!(count, 18);
}

/// A name must never stand at another setting than its own, so one row that doesn't fit takes all of them along.
#[test]
fn names_that_do_not_fit_the_plan_are_left_out() {
    let sample = sample("config-plan-authors-v1/two-changes.json");
    let card = cards_of(&sample)[1];
    let broken: [fn(&mut Value); 8] = [
        |rows| rows[1]["path"] = json!("/another"),
        |rows| rows[1]["project_id"] = json!("orchard"),
        |rows| rows[1] = rows[0].clone(),
        |rows| rows[0]["authors"][0]["by"] = json!("guess"),
        |rows| rows[0]["authors"][0]["agent_id"] = json!(" "),
        |rows| rows[0]["authors"] = json!([]),
        |rows| rows[1]["authors"][0]["description"] = json!("a".repeat(301)),
        |rows| *rows = json!({"authors": []}),
    ];
    for (at, breaks) in broken.into_iter().enumerate() {
        let card = with(card.clone(), |card| breaks(&mut card["changedBy"]));
        let phone = Phone::signs(&card);
        assert_eq!(changed_by(&phone), [None, None], "{at}");
        assert_eq!(phone.approval.unknown(), ["changedBy beside the plan"]);
        assert!(phone.signed().yes.is_some(), "{at}: nobody signs the names");
    }

    // A quick session has no Fonso, and somebody else can be all that is known.
    let card = with(card.clone(), |card| {
        card["changedBy"] = json!([
            {"module_id": "example-tools", "path": "/show_labels", "others": true},
            {"module_id": "example-tools", "path": "/wait", "project_id": "garden",
             "authors": [{"by": "command", "description": "Tidy\nup\u{202e}"}]},
        ]);
    });
    let [Some(first), Some(second)] = &changed_by(&Phone::signs(&card))[..] else {
        panic!("both are known")
    };
    assert!(first.authors.is_empty() && first.others);
    assert_eq!(second.authors[0].who, Who::QuickSession { project: None });
    let wrote = &second.authors[0].wrote.as_ref().unwrap().text;
    assert!(wrote.starts_with("Tidy up") && !wrote.contains('\u{202e}'));
}

/// The computer never writes into a project. So there the "no" leaves the file as it is, and the page can't say that it undoes anything.
#[test]
fn the_no_for_a_projects_file_leaves_the_file() {
    let does = |card: &Value| {
        let phone = Phone::signs(card);
        let unknown = phone.approval.unknown().to_vec();
        (phone.signed().no_does, unknown)
    };
    let sample = sample("config-plan-authors-v1/added-in-place.json");
    let items = sample["watch"]["items"].as_array().unwrap();
    let [first, second] = [
        &items[items.len() - 2]["card"],
        &items[items.len() - 1]["card"],
    ];
    assert_eq!(does(first), (NoDoes::NotSaid, vec![]));
    assert_eq!(does(second), (NoDoes::LeavesTheFile, vec![]));

    // The open card takes both later, under its id. The buttons mean something else by then, so the person looks again.
    let mut phone = Phone::signs(first);
    let before = phone.page();
    phone.hears(second);
    assert_eq!(phone.page().id, before.id);
    assert_eq!(phone.page().line, Some(Line::Changed));
    assert_eq!(phone.allows(), [], "nobody can have read the new ones");

    // Nobody signs these words, so none of them comes onto a button: any other word is only a sign that the "no" does something else.
    let other: [fn(&mut Value); 4] = [
        |card| card["answerNote"] = json!("The file is deleted."),
        |card| card["answerNote"] = json!(7),
        |card| card["options"][0]["label"] = json!("Keep the approved ones"),
        |card| card["options"][1]["label"] = json!("Decline"),
    ];
    for changes in other {
        let card = with(second.clone(), changes);
        let note = "answerNote beside the plan".to_owned();
        assert_eq!(does(&card), (NoDoes::NotKnown, vec![note]));
        assert!(Phone::signs(&card).signed().yes.is_some());
    }
}

/// With a code beside the plan, the English next to it can say what it wants.
#[test]
fn a_code_says_what_the_no_does() {
    let does = |card: &Value| {
        let phone = Phone::signs(card);
        (phone.signed().no_does, phone.approval.unknown().to_vec())
    };
    let sample = sample("config-plan-authors-v1/project-decline-does.json");
    let mut cards = cards_of(&sample).into_iter();
    let coded = cards.find(|card| card.get("declineDoes").is_some());
    let project = coded.expect("the pending card").clone();
    assert_eq!(does(&project), (NoDoes::LeavesTheFile, vec![]));
    let other_words = with(project.clone(), |card| {
        card["answerNote"] = json!("Nothing in the file changes if you decline.");
        card["options"][1]["label"] = json!("Decline");
    });
    assert_eq!(does(&other_words), (NoDoes::LeavesTheFile, vec![]));
    let own = with(project.clone(), |card| {
        card["declineDoes"] = json!("restores_the_file")
    });
    assert_eq!(does(&own), (NoDoes::PutsBack, vec![]));
    for code in [json!("deletes_the_file"), json!(7)] {
        let newer = with(project.clone(), |card| card["declineDoes"] = code.clone());
        let note = "declineDoes beside the plan".to_owned();
        assert_eq!(does(&newer), (NoDoes::NotKnown, vec![note]));
        assert!(Phone::signs(&newer).signed().yes.is_some());
    }
}

/// An app that draws such a card on a page of its own reads the same rows, with its own names, and never a second way.
#[test]
fn a_page_of_its_own_gets_the_rows_of_the_card() {
    let mut place = names().computers;
    place.own_fonsos = vec![own_fonso(CEDAR, "Cedar")];
    let raw = |card: &Value| serde_json::value::to_raw_value(card).unwrap();
    let mut count = 0;
    for file in [
        "authors-v1/two-changes",
        "authors-v1/a-change-without-authors",
        "authors-v1/project-decline-does",
        "filed-v1/own-file",
        "filed-v1/service-settings",
        "filed-v1/project-file",
        "filed-v1/project-file-with-decline-does",
    ] {
        for card in cards_of(&sample(&format!("config-plan-{file}.json"))) {
            let mut phone = Phone::signs(card);
            let mut own = names();
            own.computers = place.clone();
            phone.does(Event::Names(own));
            let shown = phone.signed();

            let read = changed_settings(&raw(card), &place).expect("it's such a card");
            assert_eq!(read.rows, shown.changes.to_vec(), "{file}");
            assert_eq!(read.no_does, shown.no_does, "{file}");
            assert_eq!(
                Some(&Facts::Settings(read.plan)),
                shown.facts.as_deref(),
                "{file}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 63);

    // A row that doesn't fit the plan takes every name along, here as well.
    let card = with(small(), |card| {
        card["changedBy"] = json!([{"module_id": "lamp", "path": "/z", "others": true}]);
    });
    let read = changed_settings(&raw(&card), &place).unwrap();
    assert_eq!(read.rows.len(), 3);
    assert!(
        read.rows
            .iter()
            .all(|row| row.changed_by.is_none() && row.words.is_some())
    );

    let another = with(card, |card| card["kind"] = json!("grant"));
    assert_eq!(changed_settings(&raw(&another), &place), None);
}

/// Cards that a real service filed, as two versions of Approvals serve them. The yes is the answer that was recorded, but for the computer, the phone
/// and the moment that are the test's own.
#[test]
fn the_cards_that_a_real_service_files_are_shown_whole_and_answered_as_recorded() {
    for (file, title, to, no_does) in [
        ("own-file", "Lines", "200", NoDoes::NotSaid),
        (
            "own-file-with-decline-does",
            "Lines",
            "200",
            NoDoes::PutsBack,
        ),
        ("program-before-write", "Lines", "200", NoDoes::NotSaid),
        (
            "service-settings-with-decline-does",
            "Ask before restarting or stopping modules",
            "On",
            NoDoes::PutsBack,
        ),
        (
            "service-settings",
            "Ask before restarting or stopping modules",
            "On",
            NoDoes::NotSaid,
        ),
        ("project-file", "Lines", "200", NoDoes::LeavesTheFile),
        (
            "project-file-with-decline-does",
            "Lines",
            "200",
            NoDoes::LeavesTheFile,
        ),
    ] {
        let sample = sample(&format!("config-plan-filed-v1/{file}.json"));
        let cards = cards_of(&sample);
        assert_eq!(cards.len(), 9, "{file}");
        for card in &cards {
            let mut phone = Phone::signs(card);
            assert!(phone.approval.unknown().is_empty(), "{file}");
            let shown = phone.signed();
            assert_eq!(shown.no_does, no_does, "{file}");
            let [row] = &rows(&phone)[..] else {
                panic!("{file} has one change");
            };
            let words = row.words.as_ref().expect("the filing has words for it");
            assert_eq!(text(&words.title), title, "{file}");
            assert_eq!(text(&words.to), to, "{file}");
            // A program asking before it writes has no previous edit to attribute.
            assert_eq!(
                row.changed_by.is_some(),
                file != "program-before-write",
                "{file}"
            );

            let (_, params) = answer_of(&phone.allows_and_signs()).expect("the yes");
            let recorded = &sample["answers"][0]["answer"]["params"];
            for member in ["choiceId", "elicitationId", "expectedRound"] {
                assert_eq!(params[member], recorded[member], "{file} {member}");
            }
            let said = |params: &Value| -> Value {
                serde_json::from_slice(&decode(&params["statement"])).unwrap()
            };
            let (ours, theirs) = (said(&params), said(recorded));
            let names = |value: &Value| -> Vec<String> {
                value.as_object().unwrap().keys().cloned().collect()
            };
            assert_eq!(names(&ours), names(&theirs), "{file}");
            for member in [
                "base_revision",
                "decision",
                "elicitation_id",
                "plan_digest",
                "round",
                "v",
            ] {
                assert_eq!(ours[member], theirs[member], "{file} {member}");
            }
        }
    }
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
