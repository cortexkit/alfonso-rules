//! Notices: what they say in every language, on the computer that sent them and on a phone, and what leaves them in English.

mod whole_cards;

use std::{collections::BTreeSet, fmt::Write as _};

use card_words::{
    Reader, Text, Unreadable, Where, Why, Words, explain_notice, on_computer, read_notice,
};
use cause_words::PhraseProblem;
use sentences::{EnglishZone, Language, Piece, english};
use serde_json::{Value, json};

const OWNER: &str = "prefrontal";

fn reader(language: Language) -> Reader<'static> {
    Reader {
        language,
        names: &(),
    }
}

/// The minute in which the notices were recorded.
fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 1_798_365_600_000,
    }
}

/// The rows of the list and the contents of the alerts, by their case.
fn recorded() -> Vec<(String, Value)> {
    let of = |text: &str, member: &str| -> Vec<(String, Value)> {
        let cases: Vec<Value> = serde_json::from_str(text).unwrap();
        cases
            .into_iter()
            .map(|mut one| (one["case"].as_str().unwrap().to_owned(), one[member].take()))
            .collect()
    };
    let mut all = of(include_str!("../fixtures/notice-words-v1/app.json"), "row");
    let alerts = of(
        include_str!("../fixtures/notice-words-v1/push.json"),
        "plaintext",
    );
    all.extend(
        alerts
            .into_iter()
            .map(|(name, notice)| (format!("alert-{name}"), notice)),
    );
    let rooms = of(
        include_str!("../fixtures/notice-words-v1/rooms.json"),
        "notice",
    );
    all.extend(
        rooms
            .into_iter()
            .map(|(name, notice)| (format!("room-{name}"), notice)),
    );
    all
}

/// Invented notices for the phrases that no recording has. Their English is only a dash, because it proves nothing.
fn invented() -> Vec<(String, Value)> {
    let cases: Vec<Value> = serde_json::from_str(include_str!("filings/notices.json")).unwrap();
    cases
        .into_iter()
        .map(|mut one| {
            let words = one["words"].take();
            let body = words.get("body").map(|_| "–");
            let notice = json!({"title": "–", "body": body, "words": words});
            (one["case"].as_str().unwrap().to_owned(), notice)
        })
        .collect()
}

#[test]
fn the_english_of_every_recorded_notice_is_what_its_words_say() {
    let mut texts = 0;
    for (name, notice) in recorded() {
        let words = explain_notice(&notice, OWNER, &Where::Here, &reader(Language::English));
        if notice.get("words").is_none() {
            assert_eq!(words.unwrap_err().reason, Why::MissingWords, "{name}");
            continue;
        }
        let words = words.unwrap_or_else(|why| panic!("{name}: {why}"));
        for (path, text) in words.all() {
            let filed = words.filed(path).unwrap();
            let Text::Ours(_) = text else { continue };
            texts += 1;
            assert_eq!(said(text, filed), filed, "{name}/{path}");
        }
        // The crate's own comparison agrees.
        assert_eq!(words.first_difference(zone()), None, "{name}");
    }
    assert_eq!(texts, 140);
}

/// A text as it's drawn, with an empty line between two paragraphs.
fn said(text: &Text, filed: &str) -> String {
    match text {
        Text::AsWritten => filed.to_owned(),
        Text::Ours(paragraphs) => paragraphs
            .iter()
            .map(|paragraph| {
                let lines: Vec<_> = paragraph
                    .lines
                    .iter()
                    .map(|line| english(line, zone()))
                    .collect();
                lines.join("\n")
            })
            .collect::<Vec<_>>()
            .join("\n\n"),
    }
}

/// Title and body, with a bar before somebody's own words.
fn show(words: &Words) -> String {
    let mut out = format!("{}\n", said(words.title(), words.filed("title").unwrap()));
    match words.body() {
        None => {}
        Some(Text::AsWritten) => {
            writeln!(out, "    | {}", words.filed("body").unwrap()).unwrap();
        }
        Some(Text::Ours(paragraphs)) => {
            for paragraph in paragraphs {
                let mark = if paragraph.is_written() { "| " } else { "" };
                for line in &paragraph.lines {
                    writeln!(out, "    {mark}{}", english(line, zone())).unwrap();
                }
            }
        }
    }
    out
}

#[test]
fn every_notice_reads_whole_on_its_computer_and_on_a_phone() {
    let mut codes = BTreeSet::new();
    for language in Language::ALL {
        let reader = reader(language);
        let places = [
            ("on that computer", Where::Here),
            (
                "on a phone, from Studio",
                on_computer("Studio", Some("c-studio"), language),
            ),
            (
                "on a phone, from a computer without a name",
                on_computer("", None, language),
            ),
        ];
        let mut titles = String::new();
        let mut page = String::new();
        for (name, notice) in recorded().into_iter().chain(invented()) {
            if notice.get("words").is_none() {
                continue;
            }
            collect(&notice["words"], &mut codes);
            writeln!(page, "=== {name}").unwrap();
            let mut before = String::new();
            for (place, on) in &places {
                let words = explain_notice(&notice, OWNER, on, &reader)
                    .unwrap_or_else(|why| panic!("{name}, {language:?}: {why}"));
                assert_eq!(words.language, language);
                // The proof of what an app gets: the same words, and none only where the filed English says it all.
                let is_filed = language == Language::English && *on == Where::Here;
                assert_eq!(read_notice(&notice, OWNER, on, &reader).is_none(), is_filed);
                let shown = show(&words);
                if *on != Where::Here && *place != places[2].0 {
                    let title = shown.lines().next().unwrap();
                    if titles.lines().last() != Some(title) {
                        writeln!(titles, "{title}").unwrap();
                    }
                }
                if shown != before {
                    writeln!(page, "--- {place}\n{shown}").unwrap();
                }
                before = shown;
            }
        }
        let page = format!("Only the titles, on a phone, from Studio\n\n{titles}\n{page}");
        whole_cards::compare("notices", language, &page);
    }
    // Together with the cards and the rows of the permissions, every phrase of the owner stands beside what belongs to it.
    for filed in [
        include_str!("filings/coordination-cards.json"),
        include_str!("../fixtures/permission-rows/prefrontal.json"),
    ] {
        collect(&serde_json::from_str(filed).unwrap(), &mut codes);
    }
    let list: Value = serde_json::from_str(include_str!(
        "../../cause-words/words/prefrontal/causes.json"
    ))
    .unwrap();
    let listed: BTreeSet<_> = list["phrases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["code"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(codes, listed);
}

#[test]
fn an_unrecognized_wait_never_claims_the_chat_is_missing() {
    let (_, mut notice) = invented()
        .into_iter()
        .find(|(name, _)| name == "waiting-for-restored-chat")
        .unwrap();
    for language in Language::ALL {
        let reader = reader(language);
        let place = on_computer("Studio", Some("c-studio"), language);
        let mut bodies = BTreeSet::new();
        for reason in [
            "computer_replaced",
            "residence_pending",
            "replacement_summary_pending",
            "folder_not_approved",
            "restored_chat_pending",
            "restored_chat_missing",
        ] {
            notice["words"]["body"]["values"]["reason"] = json!(reason);
            let words = explain_notice(&notice, OWNER, &place, &reader).unwrap();
            let title = said(words.title(), "");
            assert!(title.contains("Juniper") && title.contains("Moss"));
            assert!(title.contains("Studio"), "{title}");
            let local = explain_notice(&notice, OWNER, &Where::Here, &reader).unwrap();
            let unnamed = on_computer("", None, language);
            let remote = explain_notice(&notice, OWNER, &unnamed, &reader).unwrap();
            let variants = [title, said(local.title(), ""), said(remote.title(), "")];
            assert_eq!(
                variants.iter().collect::<BTreeSet<_>>().len(),
                3,
                "{variants:?}"
            );
            let body = said(words.body().unwrap(), "");
            assert!(
                !body.is_empty() && bodies.insert(body),
                "{reason} in {language:?}"
            );
        }
        notice["words"]["body"]["values"]["reason"] = json!("future_reason");
        let error = explain_notice(&notice, OWNER, &place, &reader).unwrap_err();
        assert_eq!(
            error.reason,
            Why::Phrase(PhraseProblem::Value("reason".into()))
        );
        assert_eq!(read_notice(&notice, OWNER, &place, &reader), None);
    }
}

/// After an update was undone, a Fonso's chat is in one of five states. The person reads which one, and what happens to the messages. A name can
/// be any text, so no word of ours may depend on how it ends.
#[test]
fn each_state_of_a_fonso_s_newest_chat_has_its_own_words_for_every_name() {
    let cases: Vec<_> = recorded()
        .into_iter()
        .filter(|(name, _)| name.starts_with("fonso-newest-chat-"))
        .collect();
    let states: Vec<_> = cases
        .iter()
        .map(|(_, notice)| notice["words"]["title"]["values"]["state"].as_str())
        .map(Option::unwrap)
        .collect();
    assert_eq!(
        states,
        ["goes_on", "not_yet", "not_found", "not_known", "newer_gone"]
    );
    for language in Language::ALL {
        let mut titles = BTreeSet::new();
        let mut bodies = BTreeSet::new();
        for (case, notice) in &cases {
            let of = |name: &str| {
                let mut notice = notice.clone();
                for member in ["title", "body"] {
                    notice["words"][member]["values"]["fonso"]["name"] = json!(name);
                }
                let words = explain_notice(&notice, OWNER, &Where::Here, &reader(language))
                    .unwrap_or_else(|why| panic!("{case}, {language:?}, {name}: {why}"));
                assert_eq!(words.language, language);
                [said(words.title(), ""), said(words.body().unwrap(), "")]
            };
            let [title, body] = of("Mara");
            for text in [&title, &body] {
                assert!(text.contains("Mara"), "{case}, {language:?}: {text}");
                // Turkish puts an apostrophe between a name and its ending, but never behind the word "Fonso".
                assert!(!text.contains("Fonso’"), "{text}");
            }
            for name in ["Bakery 2", "İstanbul", "Ada", "Mehmet"] {
                let expected = [&title, &body].map(|text| text.replace("Mara", name));
                assert_eq!(of(name), expected, "{case}, {language:?}");
            }
            assert!(titles.insert(title), "{case}, {language:?}");
            assert!(bodies.insert(body), "{case}, {language:?}");
        }
    }
}

#[test]
fn a_newest_chat_without_a_name_or_in_an_unknown_state_stays_in_english() {
    let (_, notice) = recorded()
        .into_iter()
        .find(|(name, _)| name == "fonso-newest-chat-newer-gone")
        .unwrap();
    assert!(german(&notice).is_some());
    for member in ["title", "body"] {
        let changed = |change: fn(&mut Value)| {
            let mut notice = notice.clone();
            change(&mut notice["words"][member]["values"]);
            notice
        };
        let value = |name: &str| Why::Phrase(PhraseProblem::Value(name.into()));
        // The last state is also the one that the word files fall back to. Its words would be a wrong claim about any other state.
        refused(
            &changed(|values| values["state"] = json!("from_next_year")),
            member,
            value("state"),
        );
        refused(
            &changed(|values| drop(values.as_object_mut().unwrap().remove("state"))),
            member,
            value("state"),
        );
        refused(
            &changed(|values| drop(values["fonso"].as_object_mut().unwrap().remove("name"))),
            member,
            Why::BadText,
        );
        refused(
            &changed(|values| drop(values.as_object_mut().unwrap().remove("fonso"))),
            member,
            value("fonso"),
        );
        let empty = changed(|values| values["fonso"]["name"] = json!(""));
        assert_eq!(german(&empty), None, "{member}");
    }
}

fn collect(words: &Value, codes: &mut BTreeSet<String>) {
    match words {
        Value::Object(members) => {
            if let Some(code) = members.get("code").and_then(Value::as_str) {
                codes.insert(code.to_owned());
            }
            members.values().for_each(|one| collect(one, codes));
        }
        Value::Array(members) => members.iter().for_each(|one| collect(one, codes)),
        _ => {}
    }
}

fn good() -> Value {
    json!({
        "id": 4, "title": "Mara isn’t receiving messages.", "body": "…", "severity": "attention",
        "words": {
            "title": {"code": "fonso_gets_no_messages", "values": {"fonso": {"id": "head-a", "name": "Mara"}}},
            "body": {"join": "paragraphs", "of": [
                {"code": "fonso_gets_no_messages_more", "values": {"waiting": 2}},
                {"written": "The runner is shutting down."},
            ]},
        },
    })
}

fn german(notice: &Value) -> Option<Words> {
    read_notice(notice, OWNER, &Where::Here, &reader(Language::German))
}

fn refused(notice: &Value, path: &str, reason: Why) {
    assert_eq!(german(notice), None);
    assert_eq!(
        explain_notice(notice, OWNER, &Where::Here, &reader(Language::German)),
        Err(Unreadable {
            path: path.to_owned(),
            reason
        })
    );
}

#[test]
fn each_part_says_whether_it_is_ours_or_somebody_s_own() {
    let words = german(&good()).unwrap();
    let Some(Text::Ours(body)) = words.body() else {
        panic!("a body of ours")
    };
    let written: Vec<_> = body.iter().map(|one| one.is_written()).collect();
    assert_eq!(written, [false, true]);
    let mut question = good();
    question["words"]["body"] = json!("as_written");
    assert_eq!(german(&question).unwrap().body(), Some(&Text::AsWritten));
}

#[test]
fn a_notice_without_a_body_is_whole() {
    let mut notice = good();
    notice["body"] = Value::Null;
    refused(&notice, "body", Why::ExtraText);
    notice["words"].as_object_mut().unwrap().remove("body");
    assert_eq!(german(&notice).unwrap().body(), None);
}

/// A service that is newer than this version may say more. An app of this version doesn't show that, so the rest stays in its language.
#[test]
fn a_text_that_this_version_does_not_know_is_left_out() {
    let mut notice = good();
    notice["button"] = json!("Allow");
    notice["words"]["button"] = json!({"code": "from_next_year"});
    let words = german(&notice).unwrap();
    assert_eq!(words, german(&good()).unwrap());
    assert_eq!(words.get("button"), None);
}

#[test]
fn a_notice_that_is_over_says_how_it_ended() {
    let mut notice = good();
    assert_eq!(german(&notice).unwrap().resolution(), None);
    // An older service gives no words for it, and the app shows it as it came.
    notice["resolution"] = json!("Messages are flowing again.");
    assert_eq!(german(&notice).unwrap().resolution(), None);
    notice["words"]["resolution"] = json!({"code": "room_flows_again"});
    let words = german(&notice).unwrap();
    assert_eq!(
        said(words.resolution().unwrap(), ""),
        "Die Nachrichten kommen wieder an."
    );
    notice["words"]["resolution"] = json!({"code": "from_next_year"});
    refused(&notice, "resolution", Why::Phrase(PhraseProblem::Unknown));
}

#[test]
fn a_notice_with_a_gap_stays_as_it_came() {
    let changed = |change: fn(&mut Value)| {
        let mut notice = good();
        change(&mut notice);
        notice
    };
    let without = |member: &str| {
        let mut notice = good();
        notice.as_object_mut().unwrap().remove(member);
        notice
    };
    refused(&without("words"), "", Why::MissingWords);
    refused(&without("title"), "title", Why::Shape);
    refused(
        &changed(|one| drop(one["words"].as_object_mut().unwrap().remove("body"))),
        "body",
        Why::MissingText,
    );
    refused(
        &changed(|one| one["words"]["title"]["code"] = json!("from_next_year")),
        "title",
        Why::Phrase(PhraseProblem::Unknown),
    );
    refused(
        &changed(|one| one["words"]["body"]["join"] = json!("dashes")),
        "body",
        Why::BadText,
    );
    refused(
        &changed(|one| one["words"]["body"]["of"][0]["values"]["waiting"] = json!("two")),
        "body/of/0",
        Why::Phrase(PhraseProblem::Value("waiting".into())),
    );
    refused(
        &changed(|one| one["words"]["body"]["of"][0]["values"]["since"] = json!(5)),
        "body/of/0",
        Why::Phrase(PhraseProblem::Value("since".into())),
    );
    refused(
        &changed(|one| one["words"]["title"]["values"]["fonso"]["name"] = json!("Ma\u{200b}ra")),
        "title",
        Why::Phrase(PhraseProblem::Changed("fonso".into())),
    );
    // Only the app says which computer it is.
    refused(
        &changed(|one| {
            one["words"]["title"] =
                json!({"code": "rooms_stuck", "values": {"computer": "Studio"}});
        }),
        "title",
        Why::Phrase(PhraseProblem::Value("computer".into())),
    );
}

#[test]
fn only_a_computer_s_own_english_is_the_filed_one() {
    let english = |on: &Where| {
        let mut notice = good();
        notice["words"]["title"] = json!({"code": "rooms_stuck"});
        read_notice(&notice, OWNER, on, &reader(Language::English))
            .map(|words| said(words.title(), ""))
    };
    assert_eq!(english(&Where::Here), None);
    assert_eq!(
        english(&on_computer("Studio", None, Language::English)).as_deref(),
        Some("Messages in shared rooms don’t leave Studio.")
    );
    assert_eq!(
        english(&on_computer("", None, Language::English)).as_deref(),
        Some("Messages in shared rooms don’t leave one of your computers.")
    );
}

#[test]
fn a_phrase_about_its_own_computer_leaves_a_card_in_english() {
    let card =
        json!({"kind": "consent", "title": "…", "words": {"title": {"code": "rooms_stuck"}}});
    assert_eq!(
        card_words::read(&card, OWNER, &reader(Language::German)),
        None
    );
    assert_eq!(
        card_words::explain(&card, OWNER, &reader(Language::German))
            .unwrap_err()
            .reason,
        Why::Phrase(PhraseProblem::Value("computer".into()))
    );
}

#[test]
fn a_part_of_cortexkit_has_its_name_in_the_language_of_the_person() {
    let title = |id: &str, name: &str| {
        let mut notice = good();
        notice["words"]["title"] = json!({"code": "program_takes_no_messages", "values": {"module": {"id": id, "name": name}}});
        let words = german(&notice).unwrap();
        said(words.title(), "")
    };
    assert_eq!(
        title("thalamus-harness", "Third-Party Harnesses"),
        "Bei „Agentenprogramme von Drittanbietern“ kommen keine Nachrichten an"
    );
    // A stranger's part with an id of ours, and one with a name of ours.
    assert_eq!(
        title("thalamus-harness", "Key Guard"),
        "Bei „Key Guard“ kommen keine Nachrichten an"
    );
    assert_eq!(
        title("key-guard", "Third-Party Harnesses"),
        "Bei „Third-Party Harnesses“ kommen keine Nachrichten an"
    );
}

/// Somebody may copy the command into a terminal, so a folder's name must never become a part of it.
#[test]
fn a_folder_is_only_shown_and_the_command_stays_the_same_in_every_language() {
    const COMMAND: &str = "git worktree repair";
    let folders = [
        "/work/copies/garden-1",
        "/work/my garden; echo $(pwd) && ls",
    ];
    for language in Language::ALL {
        for code in ["project_folder_gone", "worker_folder_not_joined"] {
            let ours = folders.map(|folder| {
                let notice = json!({"title": "–", "body": "–", "words": {
                    "title": {"code": code},
                    "body": {"code": format!("{code}_more"), "values": {"folder": folder}},
                }});
                let words = explain_notice(&notice, OWNER, &Where::Here, &reader(language))
                    .unwrap_or_else(|why| panic!("{code}, {language:?}: {why}"));
                assert_eq!(words.language, language);
                assert!(!said(words.title(), "").contains(folder), "{language:?}");
                let Some(Text::Ours(body)) = words.body() else {
                    panic!("a body of ours")
                };
                let [paragraph] = &body[..] else {
                    panic!("one paragraph")
                };
                let [line] = &paragraph.lines[..] else {
                    panic!("one line")
                };
                // The folder has a piece of its own, which an app draws as a name. Turkish can begin with it.
                let (names, words): (Vec<_>, Vec<_>) = (line.pieces.iter().cloned())
                    .partition(|piece| matches!(piece, Piece::Name { .. }));
                let [Piece::Name { text, .. }] = &names[..] else {
                    panic!("{code}, {language:?}: {names:?}")
                };
                assert_eq!(text, folder);
                words
            });
            assert_eq!(ours[0], ours[1], "{code}, {language:?}");
            let words: Vec<_> = (ours[0].iter())
                .map(|piece| match piece {
                    Piece::Words(text) => text.as_str(),
                    other => panic!("{code}, {language:?}: {other:?}"),
                })
                .collect();
            let after = words.last().unwrap();
            let commands = words.concat().matches("git").count();
            if code == "worker_folder_not_joined" {
                let words = after.strip_suffix(COMMAND).unwrap_or_else(|| {
                    panic!("{language:?} has something behind the command: {after}")
                });
                assert!(words.ends_with([' ', '：']), "{language:?}: {words}");
                assert_eq!(commands, 1, "{language:?}");
            } else {
                assert_eq!(commands, 0, "{language:?}");
            }
        }
    }
}

#[test]
fn a_notice_that_is_too_large_is_refused_before_its_words_are_read() {
    let mut deep = good();
    deep["newer"] = (0..20).fold(Value::Null, |inside, _| json!([inside]));
    refused(&deep, "", Why::TooLarge);
    let mut long = good();
    long["body"] = json!("a".repeat(1_100_000));
    refused(&long, "", Why::TooLarge);
    let mut wide = good();
    wide["words"]["body"]["of"] = json!(vec![json!({"written": "a"}); 10_000]);
    refused(&wide, "", Why::TooLarge);
}

#[test]
fn what_is_no_notice_ends_nothing() {
    for hostile in [
        Value::Null,
        json!(4),
        json!("title"),
        json!([]),
        json!({}),
        json!({"words": null, "title": "a"}),
        json!({"words": [], "title": "a"}),
        json!({"words": {"title": null}, "title": "a"}),
        json!({"words": {"title": {"join": "lines", "of": []}}, "title": "a"}),
        json!({"words": {"title": {"code": "a".repeat(5_000)}}, "title": "a"}),
        json!({"words": {"title": {"code": "rooms_stuck", "module": "../prefrontal"}}, "title": "a"}),
        json!({"words": {"title": {"code": "rooms_stuck"}}, "title": 4}),
    ] {
        assert_eq!(german(&hostile), None, "{hostile}");
    }
}

#[test]
fn random_damage_never_gives_a_half_translated_notice() {
    let good = good();
    let whole = german(&good).unwrap();
    let mut seed = 97_u64;
    let mut read = 0;
    for turn in 0..4_096 {
        let text = good.to_string();
        let mut bytes = text.into_bytes();
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let at = (seed >> 33) as usize % bytes.len();
        bytes[at] = b"\"{}[]:,0a_ "[(seed >> 24) as usize % 11];
        let Ok(damaged) = serde_json::from_slice::<Value>(&bytes) else {
            continue;
        };
        let Some(words) = german(&damaged) else {
            continue;
        };
        read += 1;
        // A letter of a name or of somebody's own words can differ. What is ours can't.
        let ours = |words: &Words| -> Vec<String> {
            words
                .all()
                .flat_map(|(_, text)| match text {
                    Text::AsWritten => Vec::new(),
                    Text::Ours(paragraphs) => paragraphs.clone(),
                })
                .flat_map(|paragraph| paragraph.lines)
                .flat_map(|line| line.pieces)
                .filter_map(|piece| match piece {
                    Piece::Words(text) => Some(text),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(ours(&words).len(), ours(&whole).len(), "turn {turn}");
    }
    assert!(read > 100);
}
