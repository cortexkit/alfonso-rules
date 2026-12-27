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

/// Where the English that came isn't yet what its words say: the place, the text that came, and ours. Agent Coordination, the owner, writes
/// times and spans in forms of its own, and two lists of names differently. The recording is also older than some of the English that it has
/// taken over. A line goes as soon as the owner's recording has the text of its words.
const DIFFERENT: &[(&str, &str, &str)] = &[
    (
        "chat-module-gone-needed/body",
        "These Fonsos need it, and can’t use the tools that it checks until it’s back: Mara, Sable, Wren and 4 more Fonsos. Your other chats go on without it.",
        "These Fonsos need it, and can’t use the tools that it checks until it’s back: Mara, Sable, Wren and 4 more. Your other chats go on without it.",
    ),
    (
        "fonso-chat-refuses-messages/body",
        "All 2 waiting messages are kept. The next try comes when the program that runs the chat restarts, or when you change Mara’s setup.\n\nThe runner is shutting down.",
        "All 2 waiting messages are kept. They’re tried again when the program that runs the chat restarts, or when you change Mara’s setup.\n\nThe runner is shutting down.",
    ),
    (
        "fonso-turns-fail/body",
        "This began at 09:50. Its messages wait until a turn works again.\n\nThe provider did not answer.",
        "This began at 27 Dec, 09:50. Its messages wait until a turn works again.\n\nThe provider did not answer.",
    ),
    (
        "fonso-waits-for-answer/title",
        "Mara has waited a minute for your answer.",
        "Mara has waited 1 minute for your answer.",
    ),
    (
        "program-takes-no-messages/body",
        "Mara, Sable got none for 10 minutes. They wait and arrive once it works again.",
        "Mara and Sable got none for 10 minutes. They wait and arrive once it works again.",
    ),
    (
        "records-set-back/title",
        "CortexKit’s records were set back.",
        "CortexKit’s records are from an earlier time.",
    ),
    (
        "records-set-back/body",
        "What happened between 09:50 and 10:10 is missing: messages may be lost or arrive twice, finished work may look open, and questions that you answered are open again.\n\nMara, Sable, Wren and 4 more can’t answer, because they joined after that time. Retire them and hire them again.",
        "What happened between 27 Dec, 09:50 and 27 Dec, 10:10 is missing: messages may be lost or arrive twice, finished work may look open, and questions that you answered are open again.\n\nMara, Sable, Wren and 4 more can’t answer, because they joined after that time. Retire them and hire them again.",
    ),
    (
        "spend-limit-too-little-left/title",
        "The next step can cost more than your spend limit of $5.00 a day has left.",
        "Your spending limit of $5.00 a day may not be enough for the next step.",
    ),
    (
        "spend-limit-too-little-left/body",
        "It counts all paid work. $1.10 is left, and $3.90 is used or held for running work. It goes on by itself when other work has finished, when you raise the limit, or at 2026-12-27 10:10 UTC.",
        "It counts all paid work. $1.10 is left, and $3.90 is used or held for running work. It goes on by itself when other work has finished, when you raise the limit, or when the limit resets (27 Dec, 10:10).",
    ),
    (
        "spend-limit-used-up/title",
        "Your spend limit of $5.00 a month is used up.",
        "Your spending limit of $5.00 a month is used up.",
    ),
    (
        "spend-limit-used-up/body",
        "It counts what the Fonso Mara spends. $5.00 is used or held for running work. Paid work is refused until 2026-12-27 10:10 UTC, or until you raise the limit.",
        "It counts what the Fonso Mara spends. $5.00 is used or held for running work. Paid work is refused until you raise the limit or it resets (27 Dec, 10:10).",
    ),
    (
        "work-stuck/body",
        "It made no progress for a minute, and Mara didn’t fix it after two alerts. Ask Mara about it.",
        "It made no progress for 1 minute, and Mara didn’t fix it after two alerts. Ask Mara about it.",
    ),
    (
        "work-waits-for-any-room/body",
        "One task has waited since 09:50, because every model that this work may use is used up or busy. The next try is at 10:10, and the work goes on by itself.",
        "One task has waited since 27 Dec, 09:50, because every model that this work may use is used up or busy. The next try is at 27 Dec, 10:10, and the work goes on by itself.",
    ),
    (
        "work-waits-for-room/body",
        "2 tasks have waited since 09:50. The next try is at 10:10, and the work goes on by itself.",
        "2 tasks have waited since 27 Dec, 09:50. The next try is at 27 Dec, 10:10, and the work goes on by itself.",
    ),
    (
        "alert-with-words/title",
        "CortexKit’s records were set back.",
        "CortexKit’s records are from an earlier time.",
    ),
    (
        "alert-with-words/body",
        "What happened between 09:50 and 10:10 is missing: messages may be lost or arrive twice, finished work may look open, and questions that you answered are open again.\n\nMara, Sable, Wren and 4 more can’t answer, because they joined after that time. Retire them and hire them again.",
        "What happened between 27 Dec, 09:50 and 27 Dec, 10:10 is missing: messages may be lost or arrive twice, finished work may look open, and questions that you answered are open again.\n\nMara, Sable, Wren and 4 more can’t answer, because they joined after that time. Retire them and hire them again.",
    ),
];

/// A row that stays as it came: it gives a phrase a number that the phrase has no words for.
const STAYS_ENGLISH: &str = "import-finished";

#[test]
fn the_english_of_every_recorded_notice_is_what_its_words_say() {
    let mut different = Vec::new();
    let mut texts = 0;
    for (name, notice) in recorded() {
        let words = explain_notice(&notice, OWNER, &Where::Here, &reader(Language::English));
        if notice.get("words").is_none() {
            assert_eq!(words.unwrap_err().reason, Why::MissingWords, "{name}");
            continue;
        }
        if name == STAYS_ENGLISH {
            let why = Why::Phrase(PhraseProblem::Value("chats".to_owned()));
            assert_eq!(words.unwrap_err().reason, why);
            continue;
        }
        let words = words.unwrap_or_else(|why| panic!("{name}: {why}"));
        for (path, text) in words.all() {
            let filed = words.filed(path).unwrap();
            let Text::Ours(_) = text else { continue };
            texts += 1;
            let ours = said(text, filed);
            if ours != filed {
                different.push((format!("{name}/{path}"), filed.to_owned(), ours));
            }
        }
        // The crate's own comparison finds the same place.
        assert_eq!(
            words
                .first_difference(zone())
                .map(|one| format!("{name}/{}", one.path)),
            different
                .iter()
                .find(|(at, ..)| at.starts_with(&format!("{name}/")))
                .map(|(at, ..)| at.clone())
        );
    }
    let known: Vec<_> = DIFFERENT
        .iter()
        .map(|(at, filed, ours)| ((*at).to_owned(), (*filed).to_owned(), (*ours).to_owned()))
        .collect();
    assert_eq!(different, known);
    assert_eq!(texts, 56);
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
            if notice.get("words").is_none() || name == STAYS_ENGLISH {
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
        &changed(|one| one["words"]["button"] = json!({"code": "allow"})),
        "button",
        Why::ExtraText,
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
