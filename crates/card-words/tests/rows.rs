//! Rows on the page of the permissions. The invented ones take phrases of another kind; the recorded ones have their keeper's own.

use std::{collections::BTreeSet, fs, path::Path};

use card_words::{Reader, Text, Unreadable, Where, Why, Words, explain_row, on_computer, read_row};
use cause_words::PhraseProblem;
use sentences::{EnglishZone, Language, english};
use serde_json::{Value, json};

const KEEPER: &str = "prefrontal";

const fn reader(language: Language) -> Reader<'static> {
    Reader {
        language,
        names: &(),
    }
}

fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 1_798_365_600_000,
    }
}

/// A row as it comes, with members that are for the app alone.
fn good() -> Value {
    json!({
        "id": "g1", "module": KEEPER, "holder": {"kind": "agent", "agent_id": "agent-a"},
        "subject_label": "github-token",
        "scope": "chats", "scope_label": "Messages in shared rooms don’t leave this computer.",
        "removal_note": "Mara isn’t receiving messages.",
        "granted_at_ms": 1000, "methods": ["read", "write"], "fleet": null,
        "words": {
            "subject_label": "as_written",
            "scope_label": {"code": "rooms_stuck"},
            "removal_note": {"code": "fonso_gets_no_messages", "values": {"fonso": {"id": "head-a", "name": "Mara"}}},
        },
    })
}

fn german(row: &Value) -> Option<Words> {
    read_row(row, KEEPER, &Where::Here, &reader(Language::German))
}

fn said(text: Option<&Text>) -> String {
    let Some(Text::Ours(paragraphs)) = text else {
        panic!("a text of ours, not {text:?}")
    };
    let lines = paragraphs.iter().flat_map(|one| &one.lines);
    lines.map(|line| english(line, zone())).collect()
}

fn refused(row: &Value, path: &str, reason: Why) {
    assert_eq!(german(row), None);
    assert_eq!(
        explain_row(row, KEEPER, &Where::Here, &reader(Language::German)),
        Err(Unreadable {
            path: path.to_owned(),
            reason
        })
    );
}

#[test]
fn a_row_is_read_as_a_whole_and_a_name_stays_as_it_is() {
    let words = german(&good()).unwrap();
    assert_eq!(words.language, Language::German);
    assert_eq!(words.subject(), Some(&Text::AsWritten));
    assert!(said(words.scope()).contains("Computer"));
    assert!(said(words.removal_note()).contains("Mara"));
    assert_eq!(words.forbids(), None);
}

#[test]
fn its_words_say_in_english_what_came() {
    let words = explain_row(&good(), KEEPER, &Where::Here, &reader(Language::English)).unwrap();
    assert_eq!(words.first_difference(zone()), None);
    let mut other = good();
    other["scope_label"] = json!("Messages in shared rooms stay on this computer.");
    let words = explain_row(&other, KEEPER, &Where::Here, &reader(Language::English)).unwrap();
    assert_eq!(words.first_difference(zone()).unwrap().path, "scope_label");
}

/// The English that came speaks to somebody who sits at that computer.
#[test]
fn a_phone_says_which_computer_it_is_also_in_english() {
    let english = reader(Language::English);
    assert_eq!(read_row(&good(), KEEPER, &Where::Here, &english), None);
    let studio = on_computer("Studio", Some("c-studio"), Language::English);
    let words = read_row(&good(), KEEPER, &studio, &english).unwrap();
    assert_eq!(
        said(words.scope()),
        "Messages in shared rooms don’t leave Studio."
    );
}

#[test]
fn the_sentence_of_a_dont_allow_counts_like_the_others() {
    let mut row = good();
    row["line"] = json!("Mara isn’t receiving messages.");
    refused(&row, "line", Why::MissingText);
    row["words"]["line"] = row["words"]["removal_note"].clone();
    assert!(said(german(&row).unwrap().forbids()).contains("Mara"));
}

#[test]
fn the_text_of_a_problem_counts_too_and_its_reason_is_for_the_app() {
    let mut row = good();
    row["problem"] = json!({"reason": "not_installed", "text": "Mara isn’t receiving messages."});
    refused(&row, "problem", Why::MissingText);
    row["words"]["problem"] = row["words"]["removal_note"].clone();
    assert!(said(german(&row).unwrap().problem()).contains("Mara"));
    let words = explain_row(&row, KEEPER, &Where::Here, &reader(Language::English)).unwrap();
    assert_eq!(words.first_difference(zone()), None);
}

/// A service that is newer than this version may say more. An app of this version doesn't show that, so the rest stays in its language.
#[test]
fn a_text_that_this_version_does_not_know_is_left_out() {
    let mut row = good();
    row["methods"] = json!("Only reading.");
    row["words"]["methods"] = json!({"code": "from_next_year"});
    assert_eq!(german(&row).unwrap(), german(&good()).unwrap());
}

#[test]
fn a_row_with_a_gap_stays_english() {
    let changed = |change: fn(&mut Value)| {
        let mut row = good();
        change(&mut row);
        row
    };
    refused(
        &changed(|row| drop(row.as_object_mut().unwrap().remove("words"))),
        "",
        Why::MissingWords,
    );
    refused(
        &changed(|row| drop(row["words"].as_object_mut().unwrap().remove("scope_label"))),
        "scope_label",
        Why::MissingText,
    );
    refused(
        &changed(|row| drop(row.as_object_mut().unwrap().remove("removal_note"))),
        "removal_note",
        Why::ExtraText,
    );
    refused(
        &changed(|row| row["words"]["scope_label"]["code"] = json!("from_next_year")),
        "scope_label",
        Why::Phrase(PhraseProblem::Unknown),
    );
}

/// Every translated row must reproduce the recorded English, including lists of programs and checkouts.
/// Rows without phrases keep the text that came with them.
#[test]
fn the_recorded_rows_say_exactly_what_their_words_say() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/permission-rows");
    let (mut read, mut without_words) = (0, Vec::new());
    for file in fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let keeper = path.file_stem().unwrap().to_str().unwrap().to_owned();
        let list: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        // A recording is the list, or the whole reply with it.
        let list = list.get("result").unwrap_or(&list);
        for row in list["grants"].as_array().unwrap() {
            let id = &row["id"];
            if row.get("words").is_none() {
                for language in Language::ALL {
                    let why = explain_row(row, &keeper, &Where::Here, &reader(language));
                    assert_eq!(why.unwrap_err().reason, Why::MissingWords, "{keeper} {id}");
                    let words = read_row(row, &keeper, &Where::Here, &reader(language));
                    assert_eq!(words, None, "{keeper} {id}");
                }
                without_words.push(id.as_str().unwrap().to_owned());
                continue;
            }
            let words = explain_row(row, &keeper, &Where::Here, &reader(Language::English));
            let words = words.unwrap_or_else(|wrong| panic!("{keeper} {id}: {wrong:?}"));
            assert_eq!(words.first_difference(zone()), None, "{keeper} {id}");
            for language in Language::ALL {
                let has = read_row(row, &keeper, &Where::Here, &reader(language)).is_some();
                assert_eq!(has, language != Language::English, "{keeper} {id}");
            }
            read += 1;
        }
    }
    assert_eq!(read, 116);
    // A name that was cut, a bot whose name nobody knows, and too many repositories.
    assert_eq!(
        without_words,
        ["plxr_sample_57", "plx_sample_77", "plx_sample_78"]
    );
}

/// The rows of Service Connections about its tools: for whom each one counts, whether it allows, one tool or all, and which destination.
/// The approved sentences are written out here, so this test also fails when the words and the recording are changed in the same way.
#[test]
fn the_recorded_rows_name_the_destination_of_a_tool_call() {
    let recording = include_str!("../fixtures/permission-rows/plexus.json");
    let recording: Value = serde_json::from_str(recording).unwrap();
    let rows = recording["result"]["grants"].as_array().unwrap();
    let mut approved = Vec::new();
    for (ending, may, may_not) in [
        ("", "Cedar may", "Cedar may not"),
        ("_any", "Any Fonso may", "No Fonso may"),
        (
            "_no_fonso",
            "Tool calls without a Fonso may",
            "Tool calls without a Fonso may not",
        ),
    ] {
        for (code, what) in [
            ("may_use_tool", "use “Write note” in Files without asking"),
            ("may_use_all", "use all tools in Files without asking"),
            ("may_not_use_tool", "use “Write note” in Files"),
            ("may_not_use_all", "use any tool in Files"),
        ] {
            let who = if code.starts_with("may_not") {
                may_not
            } else {
                may
            };
            approved.push((format!("row_{code}{ending}"), None, format!("{who} {what}")));
            for (place, destination) in [
                ("exact", "example.com"),
                ("subdomains", "example.com or one of its subdomains"),
                ("everyone_at", "anyone at example.com"),
            ] {
                approved.push((
                    format!("row_{code}_for{ending}"),
                    Some(place),
                    format!("{who} {what} when the destination is {destination}"),
                ));
            }
        }
    }
    for language in Language::ALL {
        let mut different = BTreeSet::new();
        for (code, place, sentence) in &approved {
            let row = rows.iter().find(|row| {
                let phrase = &row["words"]["scope_label"];
                phrase["code"] == json!(code) && phrase["values"]["place"].as_str() == *place
            });
            let row = row.unwrap_or_else(|| panic!("no row with {code} {place:?}"));
            let words = explain_row(row, "plexus", &Where::Here, &reader(language)).unwrap();
            let scope = said(words.scope());
            if language == Language::English {
                assert_eq!(&scope, sentence, "{code} {place:?}");
                assert_eq!(row["scope_label"], json!(sentence), "{code} {place:?}");
                if code.contains("_use_all") {
                    assert_eq!(said(words.subject()), "Files: All tools", "{code}");
                }
            }
            assert_eq!(
                scope.contains("example.com"),
                place.is_some(),
                "{language:?} {code}: {scope}"
            );
            assert!(different.insert(scope), "{language:?} {code} {place:?}");
        }
        assert_eq!(different.len(), 48, "{language:?}");
    }
}

/// The approved sentences of the rows about GitHub bots and about what a Fonso on another computer may never do.
#[test]
fn the_recorded_rows_of_bots_and_other_computers_say_what_was_approved() {
    let recording = include_str!("../fixtures/permission-rows/plexus.json");
    let recording: Value = serde_json::from_str(recording).unwrap();
    let rows = recording["result"]["grants"].as_array().unwrap();
    let bot = "speak-bot[bot]";
    for (path, code, sentence) in [
        (
            "subject_label",
            "row_bot_issues_heading",
            format!("Create issues as {bot}"),
        ),
        (
            "subject_label",
            "row_bot_pull_requests_heading",
            format!("Create pull requests as {bot}"),
        ),
        (
            "scope_label",
            "row_bot_speak",
            format!(
                "{bot} can comment, review, react, edit, close and reopen issues and pull requests. It has no repository at the moment."
            ),
        ),
        (
            "scope_label",
            "row_bot_issues",
            format!("{bot} can open new issues. It has no repository at the moment."),
        ),
        (
            "scope_label",
            "row_bot_pull_requests",
            format!("{bot} can open new pull requests. It has no repository at the moment."),
        ),
        (
            "scope_label",
            "row_bot_default",
            format!("Can read issues and comments, and add reactions, as {bot}"),
        ),
        (
            "scope_label",
            "row_paired_never_search_web",
            "May never search the web".to_owned(),
        ),
        (
            "scope_label",
            "row_paired_never_search_code",
            "May never search public code".to_owned(),
        ),
        (
            "scope_label",
            "row_paired_never_read",
            "May never read from Files".to_owned(),
        ),
        (
            "scope_label",
            "row_paired_never_change",
            "May never make changes in Files".to_owned(),
        ),
    ] {
        let row = rows.iter().find(|row| row["words"][path]["code"] == code);
        let row = row.unwrap_or_else(|| panic!("no row with {code}"));
        let english = reader(Language::English);
        let words = explain_row(row, "plexus", &Where::Here, &english).unwrap();
        assert_eq!(said(words.get(path)), sentence, "{code}");
        assert_eq!(row[path], json!(sentence), "{code}");
    }
}

/// An address and how far it reaches come together. With only one of them the sentence would allow or forbid more than the row does.
#[test]
fn a_row_with_half_of_its_destination_stays_english() {
    let is_said = |code: &str, values: Value| {
        let mut row = good();
        row["words"]["scope_label"] = json!({"module": "plexus", "code": code, "values": values});
        german(&row).is_some()
    };
    let cedar = json!({"id": "agent-cedar", "name": "Cedar"});
    let anna = "anna@example.com";
    for (code, who) in [
        ("row_may_do", true),
        ("row_may_not_do", true),
        ("row_may_do_any", false),
        ("row_may_not_do_any", false),
        ("row_may_do_no_fonso", false),
        ("row_may_not_do_no_fonso", false),
    ] {
        let said = |mut values: Value| {
            if who {
                values["who"] = cedar.clone();
            }
            is_said(code, values)
        };
        let what = "send mail to";
        assert!(said(json!({"what": "save a draft"})), "{code}");
        assert!(
            said(json!({"what": what, "place": "exact", "address": anna})),
            "{code}"
        );
        assert!(!said(json!({"what": what, "place": "exact"})), "{code}");
        assert!(!said(json!({"what": what, "address": anna})), "{code}");
    }
    for code in ["row_may_email", "row_may_not_email"] {
        let from = "me@example.com";
        assert!(is_said(
            code,
            json!({"who": cedar, "from": from, "place": "anyone"})
        ));
        assert!(!is_said(
            code,
            json!({"who": cedar, "from": from, "place": "anyone", "address": anna})
        ));
    }
}

/// The computer that hasn't caught up is the one where the row is, and a phone says its name.
#[test]
fn a_phone_says_which_computer_is_catching_up() {
    let mut row = good();
    row["problem"] = json!({"reason": "catching_up", "text": "Doesn't count yet: this computer is still catching up with your other computers. Until then, you're asked."});
    row["words"]["problem"] = json!({"module": "plexus", "code": "row_catching_up"});
    let studio = on_computer("Studio", Some("c-studio"), Language::English);
    let words = read_row(&row, KEEPER, &studio, &reader(Language::English)).unwrap();
    assert_eq!(
        said(words.problem()),
        "Doesn’t count yet: Studio is still catching up with your other computers. Until then, you’re asked."
    );
}

/// A row with this line of a refusal in it.
fn refusal(line: &Value, phrase: &Value) -> Value {
    let mut row = good();
    row["line"] = line.clone();
    row["words"]["line"] = phrase.clone();
    row
}

/// The recorded refusals for all computers: the English of each is the line that came, and each has its sentence in every language.
#[test]
fn every_recorded_refusal_has_its_sentence() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/deny-words-v1/samples.json");
    let samples: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let cases = samples["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 24);
    for case in cases {
        let row = refusal(&case["line"], &case["phrase"]);
        let words = explain_row(&row, KEEPER, &Where::Here, &reader(Language::English));
        let words = words.unwrap_or_else(|wrong| panic!("{}: {wrong:?}", case["case"]));
        assert_eq!(words.first_difference(zone()), None, "{}", case["case"]);
        for language in Language::ALL {
            let words = explain_row(&row, KEEPER, &Where::Here, &reader(language)).unwrap();
            assert!(!said(words.forbids()).is_empty(), "{}", case["case"]);
        }
    }
}

/// The word of a choice says which value comes with it. A sentence with a gap, or one that leaves out what came, would forbid something else.
#[test]
fn a_refusal_whose_words_dont_fit_each_other_stays_english() {
    let is_said = |values: Value| {
        let phrase =
            json!({"module": "cingulate-grant", "code": "may_not_email", "values": values});
        german(&refusal(&json!("Cedar may not."), &phrase)).is_some()
    };
    let cedar = json!({"id": "agent-cedar", "name": "Cedar"});
    let anna = "anna@example.com";
    assert!(is_said(
        json!({"holder": "fonso", "fonso": cedar, "to": "address", "address": anna})
    ));
    assert!(!is_said(
        json!({"holder": "fonso", "fonso": cedar, "to": "address"})
    ));
    assert!(!is_said(json!({"holder": "fonso", "to": "anyone"})));
    assert!(!is_said(
        json!({"holder": "every_fonso", "fonso": cedar, "to": "anyone"})
    ));
    assert!(!is_said(
        json!({"holder": "every_fonso", "to": "anyone", "address": anna})
    ));
}

/// Approvals writes two sentences of its own on the rows of other services: that a "Don't allow" stops a permission, and that this version
/// can revoke it on one computer only. The three services and their phrases were invented for the recording, so theirs stay as written.
#[test]
fn what_approvals_adds_to_a_row_says_exactly_what_its_words_say() {
    let recording = include_str!("../fixtures/permissions-last-read-v1.3/row-words.json");
    let recording: Value = serde_json::from_str(recording).unwrap();
    let mut said_by_approvals = Vec::new();
    for reply in ["live", "one_stopped"] {
        for service in recording[reply]["reply"]["modules"].as_array().unwrap() {
            let listed = service.get("grants");
            let rows = listed.unwrap_or_else(|| &service["last_read"]["grants"]);
            for row in rows.as_array().unwrap() {
                let mut row = row.clone();
                for words in row["words"].as_object_mut().unwrap().values_mut() {
                    if words.is_object() && words.get("module") != Some(&json!("cingulate")) {
                        *words = json!("as_written");
                    }
                }
                let keeper = service["module"].as_str().unwrap();
                let words = explain_row(&row, keeper, &Where::Here, &reader(Language::English));
                let words = words.unwrap_or_else(|wrong| panic!("{keeper}: {wrong:?}"));
                assert_eq!(words.first_difference(zone()), None, "{keeper}");
                let studio = on_computer("Studio", Some("c-studio"), Language::German);
                let words = read_row(&row, keeper, &studio, &reader(Language::German)).unwrap();
                for path in ["problem", "removal_note"] {
                    if words.get(path).is_some() {
                        said_by_approvals.push(said(words.get(path)));
                    }
                }
            }
        }
    }
    let stops = "Hat gerade keine Wirkung: Ein „Nicht erlauben“ verhindert das.";
    let only_there = "Das gilt vielleicht auch auf deinen anderen Computern. Die Version von CortexKit auf Studio kann es nur dort widerrufen.";
    assert_eq!(said_by_approvals, [stops, only_there, stops, only_there]);
}
