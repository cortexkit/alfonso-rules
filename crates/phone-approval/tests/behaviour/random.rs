//! A vault can decide while the page is closed or the card's service still says pending.

use phone_approval::{
    Action, Answered, AtVault, By, Ending, Event, Handed, Page, State, Tap, VaultStage,
};
use serde_json::{Value, json};

use crate::signed_support::{handed_of, request, request_id, uses};
use crate::support::{OTHER, Phone, Random, SECOND, answer_of, answered, ended};

/// A separate ledger of the requests accepted by a vault, together with the page's view of the card.
#[test]
fn a_random_page_does_not_send_twice_to_a_vault() {
    for seed in 0..96 {
        let card = uses(&[request(1), request(2)]);
        let expected = play(seed, &card);
        for words in [
            json!({"title": "as_written", "prompt": "as_written"}),
            json!({"options": {"option-on-another-card": {"label": "as_written"}}}),
            json!({"title": 17}),
        ] {
            let mut with_words = card.clone();
            with_words["words"] = words;
            assert_eq!(play(seed, &with_words), expected, "seed {seed}");
        }
    }
}

fn play(seed: u64, card: &Value) -> (Vec<Page>, Vec<Action>) {
    let mut random = Random::new(seed);
    let mut phone = Phone::signs(card);
    let mut ledger: Option<Vec<String>> = None;
    let mut last_card = card.clone();
    let mut sends = 0;
    let mut heard = false;
    let mut pages = Vec::new();
    let mut sent = Vec::new();
    for _ in 0..30 {
        match random.below(7) {
            0 if is_waiting(&last_card) && phone.signed().yes.is_some() => {
                phone.waits(SECOND);
                let actions = phone.allows_and_signs();
                let yes = handed_of(&actions).expect("a signed tap goes to the vault");
                assert_eq!(sends, 0, "seed {seed}: the vault already holds this yes");
                assert_eq!(yes.requests, [request_id(1), request_id(2)]);
                sends += 1;
                phone.does(Event::Handed(yes.number, Handed::Kept));
                phone.vault_says(VaultStage::Asking);
                sent.extend(actions);
            }
            1 if sends != 0 && ledger.is_none() => {
                phone.vault_says(VaultStage::Unsure);
            }
            2 if sends != 0 && ledger.is_none() => {
                ledger = Some(vec![request_id(1), request_id(2)]);
                phone.vault_says(VaultStage::Telling);
            }
            3 if ledger.is_some() && !heard => {
                heard = true;
                phone.vault_says(VaultStage::Allowed {
                    left_out: vec![],
                    heard: true,
                });
            }
            4 if is_waiting(&last_card) => {
                last_card = if random.one_in(2) {
                    ended(card, "withdrawn")
                } else {
                    answered(card, "decline", Some(OTHER))
                };
                phone.hears(&last_card);
            }
            5 => {
                phone.does(Event::Close);
                phone.opens(
                    Some(&last_card),
                    last_card["elicitationId"].as_str().unwrap(),
                );
                phone.reads(&last_card);
                if phone.approval.signs_for().is_some() {
                    phone.is_ready();
                }
            }
            _ => {
                phone.hears(&last_card);
            }
        }
        let page = phone.page();
        pages.push(page.clone());
        if sends != 0 {
            assert!(
                page.signed
                    .as_ref()
                    .and_then(|signed| signed.yes.as_ref())
                    .is_none(),
                "seed {seed}: a second yes was offered"
            );
        }
        match (ledger.is_some(), heard, page.state) {
            (true, false, State::AtTheVault(AtVault::Telling)) => {}
            (true, true, State::Settled(settled)) => {
                assert_eq!(
                    (settled.how, settled.by),
                    (Ending::Allowed(None), By::ThisPhone)
                );
            }
            (false, _, State::Settled(settled)) => {
                assert!(!matches!(settled.how, Ending::Allowed(_)), "seed {seed}");
            }
            (false, _, _) => {}
            (_, _, state) => {
                panic!("seed {seed}: the page lost the vault’s decision: {state:?}")
            }
        }
    }
    (pages, sent)
}

fn is_waiting(card: &Value) -> bool {
    card["state"] == "pending"
}

#[test]
fn random_folder_choices_only_answer_for_the_folder_shown_at_the_tap() {
    use crate::folders::{DRAWS, choose, invented};

    let initial = invented();
    let mut sends = 0;
    let mut changed_before_delivery = 0;
    for seed in 0..96 {
        let mut random = Random::new(seed);
        let mut on_computer = initial.clone();
        let mut phone = Phone::with_draws(&on_computer, DRAWS);
        let mut waiting_tap = None;
        for _ in 0..64 {
            match random.below(6) {
                0 => {
                    let id = random.of(&["allow_scope_1", "allow_scope", "allow_scope_3"]);
                    assert_eq!(choose(&mut phone, id), []);
                }
                1 => {
                    on_computer = initial.clone();
                    if random.one_in(2) {
                        on_computer["options"][1]["folder"] = json!("/home/ada/Work/orchard/next");
                    }
                    phone.hears(&on_computer);
                }
                2 => {
                    let page = phone.page();
                    if let Some(group) = page.folder_choice {
                        waiting_tap = Some((
                            Tap {
                                version: page.version,
                                choices: page.choices,
                                option: group.chosen.id,
                            },
                            group.chosen.folder,
                        ));
                    }
                }
                3 | 4 => {
                    let Some((tap, seen)) = waiting_tap.take() else {
                        continue;
                    };
                    let actions = phone.does(Event::Tap(tap.clone()));
                    let filed = on_computer["options"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|option| option["id"] == tap.option)
                        .unwrap();
                    if filed["folder"] != seen {
                        changed_before_delivery += 1;
                        assert_eq!(actions, [], "seed {seed}: a folder changed under the tap");
                    }
                    if let Some((number, answer)) = answer_of(&actions) {
                        assert_eq!(answer["choiceId"], tap.option, "seed {seed}");
                        assert_eq!(filed["folder"], seen, "seed {seed}");
                        sends += 1;
                        phone.does(Event::Answered(number, Answered::NotSent));
                    }
                }
                _ => {
                    phone.does(Event::Close);
                    phone.opens(
                        Some(&on_computer),
                        on_computer["elicitationId"].as_str().unwrap(),
                    );
                    phone.reads(&on_computer);
                }
            }
            phone.waits(SECOND);
        }
    }
    assert!(sends > 100 && changed_before_delivery > 0);
}
