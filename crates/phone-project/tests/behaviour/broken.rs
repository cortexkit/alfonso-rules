//! Answers that no computer should send. Whatever comes, nothing breaks, and no change goes out that wasn't asked about.

use crate::support::*;

fn odd(random: &mut Random) -> Value {
    random
        .one_of(&[
            json!(null),
            json!(7),
            json!(-1.5),
            json!(""),
            json!("set"),
            json!("unset"),
            json!("chosen"),
            json!(true),
            json!([]),
            json!({}),
            json!([{"domain": MAPS}]),
            json!(i64::MIN),
            json!(u64::MAX),
            json!(MAPS),
        ])
        .clone()
}

/// Breaks one member somewhere in the value.
fn spoil(random: &mut Random, value: &mut Value) {
    let inner = match value {
        Value::Object(members) if !members.is_empty() => {
            let names: Vec<String> = members.keys().cloned().collect();
            let name = random.one_of(&names).clone();
            if random.once_in(6) {
                members.remove(&name);
                return;
            }
            members.get_mut(&name)
        }
        Value::Array(all) if !all.is_empty() => {
            let index = random.below(all.len());
            all.get_mut(index)
        }
        _ => None,
    };
    match inner {
        Some(inner) if (inner.is_object() || inner.is_array()) && !random.once_in(3) => {
            spoil(random, inner);
        }
        Some(inner) => *inner = odd(random),
        None => {}
    }
}

#[test]
fn whatever_comes_a_change_is_what_was_chosen_or_nothing() {
    let mut calls = 0;
    let mut unexpected = 0;
    cases(0..3_000, |random| {
        let mut computer = Computer::new(true);
        computer.becomes(stand(Some(MAPS), random.once_in(2).then_some(ALL_PACK)));
        let mut page = Project::new(PROJECT, "studio");
        page.set_offers(ALL);
        let mut asks = page.read().asks;
        let mut wish = None;
        for _ in 0..60 {
            let shown = page.page();
            if asks.is_empty() {
                let choices = [shown.kinds, shown.packs].into_iter().flatten().flatten();
                let wishes: Vec<Wish> = choices.map(|one| one.subject.wish()).collect();
                let todo = match shown.step {
                    Some(Step::Ask(question)) => {
                        assert_eq!(Some(question.subject.wish()), wish);
                        page.confirm(question.id)
                    }
                    _ if wishes.is_empty() => page.read(),
                    _ => {
                        let next = random.one_of(&wishes).clone();
                        let todo = page.choose(&next);
                        wish = Some(next);
                        todo
                    }
                };
                asks.extend(todo.asks);
                continue;
            }
            let ask = asks.swap_remove(random.below(asks.len()));
            let mut reply = computer.reads(ask.operation, &ask.params);
            if let Ok(answer) = &mut reply
                && random.once_in(4)
            {
                spoil(random, answer);
            }
            let mut todo = hears(&mut page, ask.id, &reply);
            if let Some(call) = todo.call.take() {
                calls += 1;
                let change = match wish.clone().expect("somebody has chosen") {
                    Wish::Kind(kind) => Change::Kind(kind),
                    Wish::Pack(pack) => Change::Pack(pack),
                    Wish::DefaultPack => Change::DefaultPack,
                };
                assert_eq!(call.change, change);
                let mut answer = odd(random);
                if random.once_in(2) {
                    answer =
                        json!({"project_id": PROJECT, "domain": odd(random), "noop": odd(random)});
                }
                let end = page.ended(call.id, End::Answer(answer.to_string().as_bytes()));
                unexpected += u32::from(end.unexpected.is_some());
                todo.asks.extend(end.asks);
            }
            unexpected += u32::from(todo.unexpected.is_some());
            asks.extend(todo.asks);
        }
    });
    assert!(calls > 1_000 && unexpected > 1_000, "{calls} {unexpected}");
}

#[test]
fn what_is_no_json_at_all_is_no_answer() {
    let deep = "[".repeat(100_000);
    for body in ["", "{", "null", "[]", "\u{0}", "{\"result\": 7}", &deep] {
        let mut page = Project::new(PROJECT, "studio");
        for ask in page.read().asks {
            let todo = page.heard(ask.id, Came::Answer(body.as_bytes()));
            assert!(todo.unexpected.is_some(), "{} {body:.20}", ask.operation);
        }
    }
}

/// Of a member that is there twice nobody knows which one counts.
#[test]
fn a_member_that_is_there_twice_says_nothing() {
    let mut page = Project::new(PROJECT, "studio");
    for ask in page.read().asks {
        let body: &[u8] = match ask.operation {
            "project.get_domain" => {
                br#"{"project_id": "pj-atlas", "domain": null, "domain": "@example/maps"}"#
            }
            "project.get_pack" => {
                br#"{"project_id": "pj-atlas", "state": "unset", "state": "set"}"#
            }
            _ => continue,
        };
        assert!(page.heard(ask.id, Came::Answer(body)).unexpected.is_some());
    }
}
