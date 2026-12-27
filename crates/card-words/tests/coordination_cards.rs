//! What Agent Coordination asks on cards: modules in chats, hiring, retiring and what a persona installs. The filings are invented.

mod whole_cards;

use sentences::EnglishZone;
use serde_json::Value;

#[test]
fn the_cards_of_agent_coordination_read_whole_in_every_language() {
    let filed: Value =
        serde_json::from_str(include_str!("filings/coordination-cards.json")).unwrap();
    let cards: Vec<_> = filed
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["case"].as_str().unwrap().to_owned(),
                one["card"].clone(),
            )
        })
        .collect();
    // None of these texts depends on the clock or time zone.
    let zone = EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    };
    whole_cards::pages("coordination-cards", "prefrontal", &cards, zone);
}
