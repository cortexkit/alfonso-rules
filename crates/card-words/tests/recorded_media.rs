//! Spending Tracker filings. The prompt and Output are projections of the request, not copies of its English summary.

mod whole_cards;

use card_words::{Reader, explain, read};
use sentences::{EnglishZone, Language};
use serde_json::{Value, json};

fn sample(name: &str) -> Value {
    let path = format!("fixtures/spending-media-words-v1/{name}.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

// Some producers supply a size or format that the older English summary omits. Compare those
// directly with the request. Three Spending Tracker examples have no separate producer file.
fn output_facts(name: &str, media: &Value) -> Value {
    match name {
        "music" => json!({"count":2}),
        "allowances" => json!({"count":1,"duration_ms":2000}),
        "limit" => json!({"count":1,"duration_ms":4000}),
        _ => {
            let request = sample(&format!("producer/{name}"));
            let from = &request["params"]["media"];
            for field in ["provider", "model", "kind", "output"] {
                assert_eq!(from[field], media[field], "{name} {field}");
            }
            from["output_facts"].clone()
        }
    }
}

fn check_projection(name: &str, card: &Value) {
    let media = &card["scope"]["media"];
    let output = output_facts(name, media);
    let words = &card["words"];
    let (question, unit) = match media["kind"].as_str().unwrap() {
        "image" => ("make_images", "images"),
        "video" => ("make_videos", "videos"),
        "music" => ("make_music", "music_pieces"),
        "speech" => ("make_speech", "speech_clips"),
        "transcription" => ("make_transcript", "transcripts"),
        _ => panic!("{name}"),
    };
    let phrase =
        |code: &str, values: Value| json!({"module":"astrocyte","code":code,"values":values});
    let mut parts = Vec::new();
    if let Some(count) = output.get("count") {
        parts.push(phrase(unit, json!({"count":count})));
    }
    if let Some(chars) = output.get("characters") {
        parts.push(phrase("spoken_characters", json!({"count":chars})));
    }
    if let Some(duration) = output.get("duration_ms") {
        let ms = duration.as_u64().unwrap().div_ceil(1000) * 1000;
        parts.push(phrase("media_length", json!({"duration":ms})));
    }
    if let Some(width) = output.get("width") {
        parts.push(phrase(
            "media_size",
            json!({"width":width,"height":output["height"]}),
        ));
    }
    if let Some(format) = output.get("format") {
        parts.push(json!({"written":format}));
    }
    assert_eq!(
        words["facts"][0]["value"],
        json!({"join":"commas","of":parts}),
        "{name}"
    );
    for i in [1, 2] {
        assert_eq!(words["facts"][i]["value"], "as_written");
    }
    let prompt = words["prompt"]["of"].as_array().unwrap();
    assert_eq!(prompt.len(), 4);
    assert_eq!(prompt[0]["code"], question);
    if matches!(unit, "images" | "videos" | "music_pieces") {
        assert_eq!(prompt[0]["values"]["count"], output["count"]);
    }
    let money = |n: &Value| json!({"currency":media["currency"],"nanos":n});
    let cost = money(&media["est_cost_nanos"]);
    let max = media
        .get("max_cost_nanos")
        .filter(|n| **n != media["est_cost_nanos"]);
    let expected = match max {
        None => phrase("request_cost", json!({"amount":cost})),
        Some(n) => phrase(
            "media_reservation",
            json!({"estimate":cost,"reserve":money(n)}),
        ),
    };
    assert_eq!(prompt[1], expected);
    assert_eq!(prompt[2], words["facts"][4]["value"]);
    assert_eq!(prompt[3]["code"], "ask_once");
}

#[test]
fn the_filed_output_and_the_translated_card_describe_the_same_request() {
    let zone = EnglishZone::without_clock();
    let english = Reader {
        language: Language::English,
        names: &(),
    };
    let mut cards = Vec::new();
    for name in [
        "image",
        "video",
        "speech",
        "transcription",
        "music",
        "allowances",
        "limit",
        "image-legacy",
    ] {
        let card = sample(&format!("{name}.card"));
        let media = &card["scope"]["media"];
        assert_eq!(media["output"], card["facts"][0]["value"]);
        assert_eq!(media["provider"], card["facts"][1]["value"]);
        assert_eq!(media["model"], card["facts"][2]["value"]);
        if name == "image-legacy" {
            assert!(card.get("words").is_none());
            for language in Language::ALL {
                assert!(
                    read(
                        &card,
                        "astrocyte",
                        &Reader {
                            language,
                            names: &()
                        }
                    )
                    .is_none()
                );
            }
            continue;
        }
        check_projection(name, &card);
        let words = explain(&card, "astrocyte", &english).unwrap_or_else(|e| panic!("{name}: {e}"));
        for difference in words.differences(zone) {
            assert!(
                matches!(difference.path, "prompt" | "facts/0/value"),
                "{name}: {difference:?}"
            );
        }
        assert!(read(&card, "astrocyte", &english).is_none());
        cards.push((name.to_owned(), card));
    }
    assert_eq!(cards.len(), 7);
    whole_cards::pages("recorded-media", "astrocyte", &cards, zone);
}
