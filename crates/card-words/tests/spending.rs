//! The Spending Tracker's own recorded filings, in all languages: `spending-words-v1` with the phrases of its earlier cards, and
//! `spending-words-v2` with those that say from where the extra money counts.

mod whole_cards;

use std::{fs, path::Path};

use card_words::{Reader, Text, read};
use sentences::{EnglishZone, Language, english};
use serde_json::{Value, json};

/// None of these texts depends on the clock or time zone.
fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    }
}

fn recorded(recording: &str) -> Vec<(String, Value)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(recording);
    let mut cards = Vec::new();
    for file in fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let mut filed: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(filed["method"], "consent.request");
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        cards.push((name, filed["params"].take()));
    }
    cards.sort_by(|(one, _), (other, _)| one.cmp(other));
    cards
}

/// The one phrase whose English has changed since the first recording: `limit_remaining` ended in "left after reservations" and ends in "left,
/// counting reservations" now. It means the same amount. No released Spending Tracker has filed the earlier sentence with its facts, so
/// only these recordings have it. Gives how many sentences got the English of today.
fn with_todays_limit_remaining(card: &mut Value) -> usize {
    let phrases = card["words"]["prompt"]["of"].as_array().unwrap();
    let count = (phrases.iter())
        .filter(|phrase| phrase["code"] == "limit_remaining")
        .count();
    let prompt = card["prompt"].as_str().unwrap();
    let before = " left after reservations.";
    assert_eq!(prompt.matches(before).count(), count);
    card["prompt"] = json!(prompt.replace(before, " left, counting reservations."));
    count
}

#[test]
fn the_spending_trackers_earlier_filings_say_exactly_what_their_facts_say() {
    let mut cards = recorded("spending-words-v1");
    let newer: usize = (cards.iter_mut())
        .map(|(_, card)| with_todays_limit_remaining(card))
        .sum();
    assert_eq!(newer, 13);
    let texts = whole_cards::prove("astrocyte", &cards, zone());
    assert_eq!((cards.len(), texts), (15, 253));
    whole_cards::pages("spending", "astrocyte", &cards, zone());
}

#[test]
fn the_spending_trackers_filings_say_exactly_what_their_facts_say() {
    let cards = recorded("spending-words-v2");
    let texts = whole_cards::prove("astrocyte", &cards, zone());
    assert_eq!((cards.len(), texts), (15, 261));
    whole_cards::pages("spending-v2", "astrocyte", &cards, zone());
}

/// $7 already count against a limit of $5. The extra begins at the $7, so a yes allows a total of up to $8 and not of up to $6.
#[test]
fn a_made_up_card_says_from_where_the_extra_counts() {
    let (_, mut card) = (recorded("spending-words-v1").into_iter())
        .find(|(name, _)| name == "run-over")
        .unwrap();
    let usd = |dollars: u64| json!({"currency": "USD", "nanos": dollars * 1_000_000_000});
    let phrase = |code: &str, values: Value| json!({"code": code, "values": values});
    let from_seven = json!({"extra": usd(1), "total": usd(7)});

    card["title"] = json!("Allow this run up to $1.00 above $7.00?");
    card["words"]["title"] = phrase("run_from_total", from_seven.clone());

    card["prompt"] = json!(
        "Your daily limit is $5.00. Today’s total is already $7.00, including reservations. The next step could cost $0.08."
    );
    let step_cost = card["words"]["prompt"]["of"][1].take();
    assert_eq!(step_cost["code"], "step_cost");
    card["words"]["prompt"]["of"] = json!([
        phrase(
            "limit_amount",
            json!({"limit": usd(5), "period": "day", "scope": "overall"})
        ),
        phrase("already_counted", json!({"period": "day", "total": usd(7)})),
        step_cost,
    ]);

    card["facts"][0] = json!({"label": "Approval ceiling today", "value": "$8.00"});
    card["words"]["facts"][0] = json!({
        "label": phrase("approval_ceiling", json!({"period": "day"})),
        "value": phrase("amount", json!({"amount": usd(8)})),
    });

    card["options"][0]["label"] = json!("Allow up to $1.00 above $7.00");
    card["words"]["options"]["allow_run"]["label"] = phrase("allow_from_total", from_seven);

    card["no_answer"] = json!("The request stays blocked without approval.");
    card["words"]["no_answer"] = json!({"code": "blocked_request"});

    let cards = [("made-up-run-from-total".to_owned(), card)];
    whole_cards::prove("astrocyte", &cards, zone());
    whole_cards::pages("spending-made-up", "astrocyte", &cards, zone());
}

/// The one phrase that is no longer sent and appears on none of the recorded cards. A card that has it still reads as before.
#[test]
fn a_made_up_older_card_still_says_that_the_media_request_stays_blocked() {
    let (_, mut card) = recorded("spending-words-v1").swap_remove(0);
    card["words"]["no_answer"] = json!({"code": "blocked_media", "module": "astrocyte"});
    let said = Language::ALL.map(|language| {
        let reader = Reader {
            language,
            names: &(),
        };
        let words = read(&card, "astrocyte", &reader)?;
        let Some(Text::Ours(paragraphs)) = words.no_answer() else {
            panic!("{language:?}");
        };
        Some(english(&paragraphs[0].lines[0], zone()))
    });
    let texts: Vec<_> = said.iter().flatten().map(String::as_str).collect();
    assert_eq!(
        texts,
        [
            "Onay verilmezse medya isteği engellenmiş olarak kalır.",
            "Sin aprobación, la solicitud de contenido multimedia seguirá bloqueada.",
            "Ohne Genehmigung bleibt die Medienanfrage gesperrt.",
            "Sans approbation, la demande de médias reste bloquée.",
            "没有获得批准，这个媒体请求就会一直被阻止。",
        ]
    );
}
