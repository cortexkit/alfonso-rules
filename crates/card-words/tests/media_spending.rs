//! The Spending Tracker's recorded requests about generated media. They came without words, so this test gives them the ones that their
//! facts call for.

mod whole_cards;

use sentences::EnglishZone;
use serde_json::{Value, json};

fn phrase(code: &str) -> Value {
    json!({"code": code})
}

fn usd(nanos: &Value) -> Value {
    json!({"currency": "USD", "nanos": nanos})
}

/// From the machine's own account of the request in `scope.media`, never from the English beside it.
fn words(card: &Value) -> Value {
    let media = &card["scope"]["media"];
    let estimate = usd(&media["est_cost_nanos"]);
    let output = &media["output"];
    // The most that it can cost is reserved. Where that's the estimate itself, one amount says it all.
    let reserve = media
        .get("max_cost_nanos")
        .filter(|most| **most != media["est_cost_nanos"])
        .map(usd);
    let reason = phrase(match media["reason"].as_str().unwrap() {
        "allowance" => "exceeds_allowance",
        "limit" => "exceeds_limit",
        "rule_ask" => "rule_asks",
        "default_ask" => "no_allowance",
        other => panic!("no words for {other}"),
    });
    let (cost, mut prompt) = match &reserve {
        Some(reserve) => {
            let values = json!({"estimate": estimate, "reserve": reserve});
            (
                json!({"code": "media_cost", "values": values}),
                vec![
                    json!({"code": "make_output", "values": {"output": output}}),
                    json!({"code": "media_reservation", "values": values}),
                ],
            )
        }
        None => (
            json!({"code": "amount", "values": {"amount": estimate}}),
            vec![json!({"code": "make_for", "values": {"output": output, "amount": estimate}})],
        ),
    };
    prompt.extend([reason.clone(), phrase("ask_once")]);
    let mut facts = vec![
        json!({"label": phrase("output"), "value": "as_written"}),
        json!({"label": phrase("provider"), "value": "as_written"}),
        json!({"label": phrase("model"), "value": "as_written"}),
        json!({"label": phrase("cost"), "value": cost}),
        json!({"label": phrase("need_approval"), "value": reason}),
    ];
    let balance = |one: &Value| {
        json!({"code": "media_balance", "values": {
            "limit": usd(&one["limit_nanos"]), "left": usd(&one["remaining_nanos"]),
        }})
    };
    for one in media["allowances"].as_array().unwrap() {
        let values = json!({"kind": one["covers"], "media_scope": one["scope"]});
        facts.push(
            json!({"label": {"code": "media_allowance", "values": values}, "value": balance(one)}),
        );
    }
    for one in media["limits"].as_array().unwrap() {
        let values = json!({"period": one["period"], "scope": one["scope"]});
        facts.push(
            json!({"label": {"code": "media_limit", "values": values}, "value": balance(one)}),
        );
    }
    json!({
        "title": phrase("media_title"),
        "prompt": {"join": "sentences", "of": prompt},
        "facts": facts,
        "options": {"allow_once": {"label": phrase("allow_once")}, "deny": {"label": phrase("deny")}},
        "target": {"label": phrase("tracker")},
    })
}

#[test]
fn a_card_about_media_says_exactly_what_its_facts_say() {
    let cards: Vec<_> = [
        (
            "allowance-exhausted",
            include_str!("../fixtures/media-spending-v1/allowance-exhausted.card.json"),
        ),
        (
            "default-ask",
            include_str!("../fixtures/media-spending-v1/default-ask.card.json"),
        ),
        (
            "ordinary-limit-only",
            include_str!("../fixtures/media-spending-v1/ordinary-limit-only.card.json"),
        ),
        (
            "rule-ask",
            include_str!("../fixtures/media-spending-v1/rule-ask.card.json"),
        ),
        (
            "scoped-limit",
            include_str!("../fixtures/media-spending-v1/scoped-limit.card.json"),
        ),
    ]
    .into_iter()
    .map(|(name, text)| {
        let mut card: Value = serde_json::from_str(text).unwrap();
        card["words"] = words(&card);
        (name.to_owned(), card)
    })
    .collect();
    // None of these texts depends on the clock or time zone.
    let zone = EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    };
    let texts = whole_cards::prove("astrocyte", &cards, zone);
    assert_eq!((cards.len(), texts), (5, 85));
    whole_cards::pages("media", "astrocyte", &cards, zone);
}
