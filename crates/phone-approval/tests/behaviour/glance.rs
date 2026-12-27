use phone_approval::{CardText, GlanceAsker, GlanceLine, MediaKind, glance};
use phone_approval_fakes::sample;
use serde_json::{Value, json};
use service_answers::{ApprovalState, Json};

use crate::support::{card, names, with};

fn raw(card: &Value) -> Json {
    serde_json::value::to_raw_value(card).unwrap().into()
}

#[test]
fn an_ordinary_glance_puts_the_question_first() {
    for (kind, title, prompt, expected, path) in [
        (
            "consent",
            "Open the gate?",
            "The driver is here.",
            "Open the gate?",
            "title",
        ),
        (
            "consent",
            "Open the gate?",
            "Allow the driver in?",
            "Allow the driver in?",
            "prompt",
        ),
        (
            "tool_permission",
            "Move the file",
            "There is a file.",
            "Move the file",
            "title",
        ),
    ] {
        let data = with(card(), |card| {
            card["kind"] = json!(kind);
            card["title"] = json!(title);
            card["prompt"] = json!(prompt);
            card["target"] = json!({"kind": "file", "label": "Map"});
        });
        let row = glance(&raw(&data), &names()).into_glance();
        assert_eq!(
            row.line,
            GlanceLine::Question(CardText {
                text: expected.into(),
                at: phone_approval::At::Card(path.into())
            })
        );
        assert_eq!(row.state, Some(ApprovalState::Pending));
        assert_eq!(row.expires_at_ms, data["expiresAtMs"].as_i64());
    }
}

#[test]
fn a_broken_signed_card_does_not_lend_its_outer_words() {
    for (kind, member) in [
        ("grant", "grant"),
        ("consent", "secretUse"),
        ("flow_install", "flowInstall"),
    ] {
        let data = with(card(), |card| {
            card["kind"] = json!(kind);
            card[member] = json!(null);
        });
        let row = glance(&raw(&data), &names()).into_glance();
        assert!(row.protected);
        assert_eq!(row.line, GlanceLine::Unreadable);
        assert_eq!(row.asker, GlanceAsker::ApprovalNeeded);
        assert_eq!((row.state, row.expires_at_ms), (None, None));
    }
}

#[test]
fn the_media_bell_facts_use_the_recorded_amounts_not_the_prompt() {
    let mut data =
        sample("consent-requester-astrocyte-media-v1.3/rule-ask-phone-get-reply.json")["result"]
            .clone();
    data["title"] = json!("No money will be spent");
    data["prompt"] = json!("This is free.");
    let row = glance(&raw(&data), &names()).into_glance();
    assert_eq!(
        row.line,
        GlanceLine::Media {
            kind: MediaKind::Video,
            output: CardText {
                text: "one 10-second video".into(),
                at: phone_approval::At::Card("facts/0/value".into())
            },
            estimate_nanos: 1_120_000_000,
            reservation_nanos: Some(1_680_000_000),
        }
    );
}

#[test]
fn a_signed_glance_takes_a_secret_title_from_the_statement() {
    use crate::signed_support::{all_names, request, uses};
    let data = with(uses(&[request(1)]), |data| {
        data["subject"] = json!({"agentId": "impostor", "label": "Impostor"});
        data["title"] = json!("A different operation");
        data["expiresAtMs"] = json!(9_999_999_999_999_i64);
    });
    let row = glance(&raw(&data), &all_names()).into_glance();
    assert!(matches!(row.line, GlanceLine::Secret(_)));
    assert!(!format!("{row:?}").contains("impostor"));
    assert_ne!(row.expires_at_ms, data["expiresAtMs"].as_i64());
    assert_eq!(row.state, None);
}

#[test]
fn local_settings_have_a_heading_but_no_unproven_count() {
    use crate::signed_support::{all_names, settings};
    let data = with(settings(1), |data| {
        data["subject"] = json!({"agentId": "someone_else"});
        data["expiresAtMs"] = json!(9_999_999_999_999_i64);
    });
    let row = glance(&raw(&data), &all_names()).into_glance();
    assert_eq!(
        (row.line, row.asker),
        (GlanceLine::Settings, GlanceAsker::Computer)
    );
    assert_eq!((row.state, row.expires_at_ms), (None, None));
}

/// A manual measurement of glance work, with inputs loaded before timing. No test depends on wall time.
#[test]
#[ignore = "manual release-mode measurement"]
fn glance_cost_for_two_hundred_cards() {
    use crate::signed_support::{access, all_names, request, settings, uses};
    use std::{hint::black_box, time::Instant};

    let names = all_names();
    let cases = [
        raw(&card()),
        raw(&uses(&[request(1), request(2)])),
        raw(&settings(1)),
        raw(&access()),
    ];
    let cards: Vec<_> = cases.iter().cycle().take(200).collect();
    let passes = 200;
    let start = Instant::now();
    for _ in 0..passes {
        for card in &cards {
            black_box(glance(black_box(card), black_box(&names)));
        }
    }
    let batch = start.elapsed().as_secs_f64() * 1_000.0 / f64::from(passes);
    println!(
        "{batch:.3} ms per 200 cards, {:.2} µs per card",
        batch * 5.0
    );
}
