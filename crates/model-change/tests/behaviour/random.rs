use crate::common::*;
use model_change::{ButtonId, Choosing, CostsAnswer, Does, Facts, ModelFrom, Turn};
use serde_json::json;

#[test]
fn random_event_orders_never_authorize_an_unseen_cost() {
    let mut coverage = [0; 5];
    for case in 1..=700 {
        let mut random = Random(case);
        let mut world = facts();
        let mut change = failed();
        if case % 3 == 0 {
            change.failed = None;
        }
        let (mut choice, first) = if case % 2 == 0 {
            let (choice, first) = Choosing::pick(world.clone());
            (choice, Some(first))
        } else {
            Choosing::waiting(change, world.clone())
        };
        let mut latest = first.map(read);
        let mut valid = None;
        let mut sends = 0;
        for event in 0..70 {
            let order = match (random.next(12), latest) {
                (0, _) => {
                    choice.slow();
                    None
                }
                (1, _) => {
                    world.turn = running(&format!("run_{case}_{event}"));
                    valid = None;
                    choice.facts(world.clone())
                }
                (2, _) => {
                    world.current.selection.variant = Some(format!("effort_{event}"));
                    valid = None;
                    choice.facts(world.clone())
                }
                (3, _) => {
                    world.turn = Turn::None;
                    valid = None;
                    choice.facts(world.clone())
                }
                (4..=6, Some(id)) => {
                    let basis = format!("  {case}/{event}λ  ");
                    let ask = random.next(4) != 0;
                    let has_basis = random.next(4) != 0;
                    let reply = response(
                        &world,
                        ask,
                        has_basis.then_some(basis.as_str()),
                        json!([]),
                        json!([]),
                    );
                    latest = None;
                    valid = has_basis.then_some((world.clone(), basis));
                    answer(&mut choice, id, &reply)
                }
                (7, Some(id)) if id > 1 => {
                    let reply = response(&world, false, Some("stale"), json!([]), json!([]));
                    let stale = answer(&mut choice, id - 1, &reply);
                    assert_eq!(stale, None, "case {case}, event {event}");
                    coverage[0] += 1;
                    stale
                }
                (8, Some(id)) => {
                    valid = None;
                    latest = None;
                    choice.costs(id, CostsAnswer::Lost)
                }
                _ => {
                    let ids = [
                        ButtonId::Now,
                        ButtonId::AfterTurn,
                        ButtonId::Change,
                        ButtonId::Keep,
                        ButtonId::TryAgain,
                        ButtonId::Cancel,
                        ButtonId::Close,
                    ];
                    choice.press(ids[random.next(ids.len())])
                }
            };
            match order {
                Some(Does::Read(id)) => {
                    latest = Some(id);
                    valid = None;
                }
                Some(Does::Send {
                    model_from,
                    model_basis,
                    ..
                }) => {
                    sends += 1;
                    assert!(sends <= 1, "case {case}, event {event}");
                    if model_from == Some(ModelFrom::NextStep) {
                        coverage[1] += 1;
                        assert_eq!(model_basis.as_deref(), Some(valid_basis(&valid, &world)));
                    } else {
                        coverage[2] += 1;
                        assert_eq!(model_basis, None);
                    }
                    valid = None;
                    assert!(choice.sheet(&HERE).is_none());
                }
                Some(Does::Close) => {
                    coverage[3] += 1;
                    valid = None;
                }
                None => (),
            }
            if let Some(sheet) = choice.sheet(&HERE) {
                assert!(sheet.buttons.iter().filter(|button| button.filled).count() <= 1);
                assert!(
                    sheet
                        .buttons
                        .iter()
                        .any(|button| matches!(button.id, ButtonId::Cancel | ButtonId::Close))
                );
                if sheet
                    .buttons
                    .iter()
                    .any(|button| button.id == ButtonId::Now)
                {
                    coverage[4] += 1;
                    valid_basis(&valid, &world);
                }
            }
        }
    }
    assert!(
        coverage.iter().all(|count| *count > 10),
        "exercise every invariant: {coverage:?}"
    );
}

fn valid_basis<'a>(valid: &'a Option<(Facts, String)>, world: &Facts) -> &'a str {
    let (read_for, basis) = valid.as_ref().expect("only a fresh read can authorize now");
    assert_ne!(world.turn, Turn::None);
    assert_eq!(read_for.turn, world.turn);
    assert_eq!(read_for.current.selection, world.current.selection);
    basis
}

struct Random(u64);

impl Random {
    fn next(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 32) as usize) % bound
    }
}
