//! Spending Tracker media cards: one strict reading for the page and the list, and only the card's own decline when it fails.

use phone_approval::{
    Action, By, CardText, Checked, End, Ending, Glance, GlanceAsker, GlanceLine, MediaKind,
    MediaReason, OnlyDecline, Page, Silence, State, Without, glance,
};
use phone_approval_fakes::sample;
use serde_json::{Map, Value, json};
use service_answers::Json;

use crate::support::{
    Phone, SECOND, START, answer_of, bytes, check_of, id, json_of, names, sample_card, with,
};

const SET: &str = "consent-requester-astrocyte-media-v1.3";
const SAMPLES: [&str; 5] = [
    "default-ask",
    "rule-ask",
    "allowance-exhausted",
    "ordinary-limit-only",
    "scoped-limit",
];

fn recorded(name: &str) -> Value {
    sample_card(&format!("{SET}/{name}-phone-get-reply.json"), "")
}

fn raw(card: &Value) -> Json {
    json_of(card)
}

fn opened(card: &Value) -> Phone {
    // The recordings are from 1970 plus a few seconds; put the phone's clock there so their deadline lies ahead.
    let mut phone = Phone::new();
    phone.now.real = 20_000;
    phone.opens(Some(card), id(card));
    phone.reads(card);
    phone.waits(SECOND);
    phone
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Expect {
    Fits,
    OnlyDeny,
    Nothing,
    Ordinary(GlanceLine),
}

fn served_label(card: &Value, id: &str) -> String {
    card["options"]
        .as_array()
        .expect("options")
        .iter()
        .find(|option| option["id"] == id)
        .map(|option| option["label"].as_str().expect("label").to_owned())
        .expect("option is served")
}

/// Runs a card through both the list and the page and checks that they say the same thing, and what a tap may send.
fn check(card: &Value, expect: Expect) -> Page {
    let label = format!("case: {}", brief(card));
    let row: Glance = glance(&raw(card), &names()).into_glance();
    let phone = opened(card);
    let page = phone.page();
    let open = matches!(&page.state, State::Open { .. });

    match &expect {
        Expect::Fits => {
            let what = page.what.as_ref().expect("card is on the page");
            let media = what.media.as_ref().expect("typed media facts on the page");
            assert_eq!(page.only_decline, None, "{label}");
            assert!(what.title.is_none(), "served title stays off: {label}");
            assert!(what.prompt.is_none(), "served prompt stays off: {label}");
            assert!(what.facts.is_empty(), "served facts stay off: {label}");
            assert!(row.protected, "{label}");
            assert!(
                matches!(
                    &row.line,
                    GlanceLine::Media {
                        kind,
                        output,
                        estimate_nanos,
                        reservation_nanos,
                    } if *kind == media.kind
                        && *output == media.output
                        && *estimate_nanos == media.estimate_nanos
                        && *reservation_nanos == media.maximum_nanos
                ),
                "{label}: list {:?} and page {:?} disagree",
                row.line,
                media
            );
            assert_eq!(
                row.asker,
                GlanceAsker::Person {
                    person: page.who.clone().expect("who asks"),
                },
                "{label}"
            );
            if open {
                assert_eq!(page.options.len(), 2, "{label}");
                assert!(
                    page.options
                        .iter()
                        .all(|offer| offer.label.text.is_empty() && offer.signs.is_none()),
                    "{label}"
                );
                let ids: Vec<&str> = page.options.iter().map(|offer| offer.id.as_str()).collect();
                let served: Vec<&str> = card["options"]
                    .as_array()
                    .expect("options")
                    .iter()
                    .map(|option| option["id"].as_str().expect("id"))
                    .collect();
                assert_eq!(ids, served, "{label}");
            }
        }
        Expect::OnlyDeny | Expect::Nothing => {
            let what = page.what.as_ref().expect("card is on the page");
            assert!(what.media.is_none(), "{label}");
            assert_eq!(row.line, GlanceLine::Unreadable, "{label}");
            assert!(row.protected, "{label}");
            assert_eq!(
                what.prompt.as_ref().map(|text| text.text.as_str()),
                card["prompt"].as_str(),
                "served words stay on a card that can't be read: {label}"
            );
            if open {
                assert_eq!(page.only_decline, Some(OnlyDecline::NotReadable), "{label}");
                assert_eq!(
                    page.state,
                    State::Open {
                        without: if expect == Expect::Nothing {
                            Some(Without::Elsewhere)
                        } else {
                            None
                        },
                    },
                    "{label}"
                );
            }

            let mut phone = opened(card);
            let allow_actions = phone.taps("allow_once");
            assert_eq!(
                allow_actions,
                [],
                "{label}: allow_once must never be tappable"
            );

            if expect == Expect::Nothing {
                if open {
                    assert!(page.options.is_empty(), "{label}");
                }
                let deny_actions = phone.taps("deny");
                assert_eq!(deny_actions, [], "{label}: nothing may be sent here");
            } else if open {
                assert_eq!(page.options.len(), 1, "{label}");
                let offer = &page.options[0];
                assert_eq!(offer.id, "deny", "{label}");
                assert!(
                    !offer.allows && offer.is_ready && !offer.needs_check,
                    "{label}"
                );
                assert!(offer.signs.is_none() && offer.pale.is_none(), "{label}");
                assert_eq!(
                    offer.label,
                    CardText {
                        text: served_label(card, "deny"),
                        at: phone_approval::At::Card("options/deny/label".into())
                    },
                    "{label}"
                );

                let deny_actions = phone.taps("deny");
                let (_, params) =
                    answer_of(&deny_actions).expect("its own deny goes out on the first tap");
                assert_eq!(params["choiceId"], "deny", "{label}");
                let object = params.as_object().expect("params object");
                assert_eq!(
                    object.len(),
                    3,
                    "only ids and features go with a deny: {params}"
                );
                assert!(
                    object.contains_key("elicitationId") && object.contains_key("clientFeatures")
                );
            }
        }
        Expect::Ordinary(line) => {
            let what = page.what.as_ref().expect("card is on the page");
            assert!(what.media.is_none(), "{label}");
            assert_eq!(row.line, *line, "{label}");
            assert_eq!(page.only_decline, None, "{label}");
            if open {
                assert_eq!(page.options.len(), 2, "{label}");
                assert!(page.options.iter().any(|offer| offer.allows));
                for offer in &page.options {
                    assert_eq!(
                        offer.label.text,
                        served_label(card, &offer.id),
                        "an ordinary card keeps its served option labels: {label}"
                    );
                }
            }
        }
    }
    page
}

fn brief(card: &Value) -> String {
    format!(
        "{} spend_kind={} reason={} options={}",
        card["kind"],
        card["scope"]["spend_kind"],
        card["scope"]["media"]["reason"],
        card["options"]
    )
}

fn scope_mut(card: &mut Value) -> &mut Map<String, Value> {
    card["scope"].as_object_mut().expect("scope object")
}

fn media_mut(card: &mut Value) -> &mut Map<String, Value> {
    card["scope"]["media"]
        .as_object_mut()
        .expect("media object")
}

fn limit_entry(scope: &str, id: Option<&str>) -> Value {
    let mut limit = json!({
        "scope": scope,
        "period": "day",
        "limit_nanos": 2_000_000_000u64,
        "remaining_nanos": 320_000_000u64,
        "spent_nanos": 1_680_000_000u64,
    });
    if let Some(id) = id {
        limit["id"] = json!(id);
    }
    limit
}

fn allowance_entry() -> Value {
    json!({
        "scope": "overall",
        "covers": "video",
        "period": "day",
        "limit_nanos": 5_000_000_000u64,
        "remaining_nanos": 3_880_000_000u64,
        "rule_id": "everyone-video",
    })
}

/// Every fit test also checks the card unchanged as a control, so a broken fixture can't make a case pass for nothing.
fn expect_unfit(base: Value, changed: Value, expect: Expect) {
    assert!(
        media_fits(&base),
        "the unchanged recorded card must fit: {}",
        brief(&base)
    );
    assert!(!media_fits(&changed), "changed card must not fit");
    check(&base, Expect::Fits);
    check(&changed, expect);
}

fn media_fits(card: &Value) -> bool {
    let page = opened(card).page();
    let line_is_media = matches!(
        glance(&raw(card), &names()).glance().line,
        GlanceLine::Media { .. }
    );
    let page_has_media = page.what.as_ref().is_some_and(|what| what.media.is_some());
    assert_eq!(
        line_is_media,
        page_has_media,
        "list and page disagree on whether media facts fit: {}",
        brief(card)
    );
    page_has_media
}

// ---- Typed facts and the words built from them ----

#[test]
fn recorded_media_cards_read_the_same_facts_on_page_and_list() {
    for name in SAMPLES {
        let card = recorded(name);
        let page = check(&card, Expect::Fits);
        let media = page
            .what
            .as_ref()
            .and_then(|what| what.media.as_ref())
            .expect("media facts")
            .clone();

        assert_eq!(media.agent_id, "example-agent");
        assert_eq!(media.project_id.as_deref(), Some("example-project"));
        assert_eq!(media.kind, MediaKind::Video);
        assert_eq!(
            media.output,
            CardText {
                text: "one 10-second video".to_owned(),
                at: phone_approval::At::Card("facts/0/value".into())
            }
        );
        assert_eq!(
            media.provider,
            CardText {
                text: "example-provider".to_owned(),
                at: phone_approval::At::AsWritten
            }
        );
        assert_eq!(
            media.model,
            CardText {
                text: "example-model".to_owned(),
                at: phone_approval::At::AsWritten
            }
        );
        assert_eq!(media.estimate_nanos, 1_120_000_000);
        assert_eq!(
            media.allowances.len(),
            if name == "allowance-exhausted" { 2 } else { 0 }
        );
        assert_eq!(
            media.limits.len(),
            if matches!(
                name,
                "allowance-exhausted" | "ordinary-limit-only" | "scoped-limit"
            ) {
                1
            } else {
                0
            }
        );

        let fonso = phone_approval::Who::Fonso(phone_approval::Fonso {
            id: "example-agent".to_owned(),
            name: None,
            needs_id: true,
        });
        assert_eq!(page.who, Some(fonso));
        assert_eq!(
            page.what
                .as_ref()
                .and_then(|what| what.target.as_ref())
                .map(|target| target.label.text.as_str()),
            Some("Spending Tracker"),
            "target is still named on a media card"
        );

        match name {
            "default-ask" => {
                assert_eq!(media.reason, MediaReason::DefaultAsk);
                assert_eq!(media.maximum_nanos, Some(1_680_000_000));
                assert_eq!(media.reservation_nanos(), 1_680_000_000);
                assert!(media.rule.is_none());
                assert_eq!(page.silence, Silence::NotSaid);
                assert_eq!(page.end, End::At(5_000_000 + (86_410_000 - 20_000)));
            }
            "rule-ask" => {
                assert_eq!(media.reason, MediaReason::RuleAsk);
                let rule = media.rule.as_ref().expect("deciding rule");
                assert_eq!(rule.rule_id, "ask-videos");
                assert_eq!(rule.scope, "project");
                assert_eq!(rule.id.as_deref(), Some("example-project"));
                assert_eq!(rule.covers, "video");
                assert_eq!(rule.mode, "ask");
                assert_eq!(rule.period, None);
                assert_eq!(rule.limit_nanos, None);
                assert_eq!(rule.left_nanos(), None);
            }
            "allowance-exhausted" => {
                assert_eq!(media.reason, MediaReason::Allowance);
                assert_eq!(media.workspace_id.as_deref(), Some("example-workspace"));
                assert_eq!(media.maximum_nanos, Some(1_680_000_000));
                let rule = media.rule.as_ref().expect("deciding allowance");
                assert_eq!(rule.rule_id, "agent-videos");
                assert_eq!(rule.mode, "limit");
                assert_eq!(rule.period.as_deref(), Some("once"));
                assert_eq!(rule.limit_nanos, Some(2_000_000_000));
                assert_eq!(rule.spent_nanos, Some(1_880_000_000));
                assert_eq!(rule.remaining_nanos, None, "not filed on the deciding rule");
                assert_eq!(rule.left_nanos(), Some(120_000_000));

                let ids: Vec<&str> = media
                    .allowances
                    .iter()
                    .map(|one| one.rule_id.as_str())
                    .collect();
                assert_eq!(ids, ["agent-videos", "project-media"]);
                let left: Vec<Option<u64>> = media
                    .allowances
                    .iter()
                    .map(|one| one.left_nanos())
                    .collect();
                assert_eq!(left, [Some(120_000_000), Some(1_120_000_000)]);
                assert!(media.allowances.iter().all(|one| one.mode == "limit"));

                assert_eq!(media.limits.len(), 1);
                let limit = &media.limits[0];
                assert_eq!(limit.scope, "overall");
                assert_eq!(limit.id, None);
                assert_eq!(limit.period, "day");
                assert_eq!(limit.limit_nanos, 2_000_000_000);
                assert_eq!(limit.spent_nanos, Some(1_880_000_000));
                assert_eq!(limit.remaining_nanos, 120_000_000);
                assert_eq!(limit.resets_at_ms, Some(1_767_398_400_000));
                assert_eq!(limit.left_nanos(), 120_000_000);
                assert_eq!(limit.extensions, None);
            }
            "ordinary-limit-only" => {
                assert_eq!(media.reason, MediaReason::Limit);
                assert_eq!(media.maximum_nanos, None);
                assert_eq!(media.reservation_nanos(), media.estimate_nanos);
                assert_eq!(media.workspace_id, None);
                assert!(media.rule.is_none());
                assert_eq!(media.limits[0].limit_nanos, 1_000_000_000);
            }
            "scoped-limit" => {
                assert_eq!(media.reason, MediaReason::Limit);
                assert_eq!(media.maximum_nanos, Some(1_120_000_000));
                assert_eq!(
                    media.reservation_nanos(),
                    media.estimate_nanos,
                    "a maximum equal to the estimate sets nothing more aside"
                );
                assert_eq!(media.workspace_id.as_deref(), Some("example-workspace"));
                assert_eq!(media.limits[0].scope, "project");
                assert_eq!(media.limits[0].id.as_deref(), Some("example-project"));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn the_pages_words_never_come_from_the_requester_on_a_media_card() {
    let base = recorded("default-ask");
    let mut changed = base.clone();
    changed["title"] = json!("Nothing costs money");
    changed["prompt"] = json!("Free forever, click to claim");
    changed["facts"] = json!([{"label": "Cost", "value": "$0.00"}]);
    changed["options"][0]["label"] = json!("Just look at it");
    changed["options"][1]["label"] = json!("Something else");
    let page = check(&changed, Expect::Fits);
    assert_eq!(
        page.options
            .iter()
            .map(|offer| offer.label.text.as_str())
            .collect::<Vec<_>>(),
        ["", ""]
    );

    // A `noAnswer` still says what happens without an answer, as on any consent card.
    let mut with_no_answer = base.clone();
    with_no_answer["noAnswer"] = json!("The request stays unmade.");
    let page = check(&with_no_answer, Expect::Fits);
    assert_eq!(
        page.silence,
        Silence::Words(CardText {
            text: "The request stays unmade.".to_owned(),
            at: phone_approval::At::Card("no_answer".into())
        })
    );
}

#[test]
fn taps_on_readable_media_cards_go_through_the_served_checks_and_only_once() {
    // The two samples recorded in this folder, replayed all the way through their recorded answer.
    for name in ["allowance-exhausted", "rule-ask"] {
        let card = recorded(name);
        check(&card, Expect::Fits);
        let recorded_request = sample(&format!("{SET}/{name}-phone-answer-request.json"));
        let mut phone = opened(&card);
        let mut actions = phone.taps("allow_once");
        if let Some(check_id) = check_of(&actions) {
            let check = actions
                .iter()
                .find_map(|action| match action {
                    Action::Check(check) => Some(check),
                    _ => None,
                })
                .expect("check action");
            assert_eq!(
                check.question,
                CardText {
                    text: String::new(),
                    at: phone_approval::At::AsWritten
                },
                "check words are the app's"
            );
            assert_eq!(
                check.option,
                CardText {
                    text: String::new(),
                    at: phone_approval::At::AsWritten
                }
            );
            assert_eq!(
                check.who,
                phone_approval::Who::Fonso(phone_approval::Fonso {
                    id: "example-agent".to_owned(),
                    name: None,
                    needs_id: true,
                })
            );
            assert!(answer_of(&actions).is_none(), "no answer before the check");
            actions = phone.is_checked(check_id, Checked::Verified);
        }
        let (number, params) = answer_of(&actions).expect("answer goes out");
        assert_eq!(params["choiceId"], "allow_once");
        let mut expected = recorded_request["params"].clone();
        expected["clientFeatures"] = json!(phone_approval::CLIENT_FEATURES);
        assert_eq!(params, expected, "{name}");
        phone.is_answered(
            number,
            bytes(&sample(&format!("{SET}/{name}-phone-answer-reply.json"))),
        );
        match phone.state() {
            State::Settled(settled) => assert_eq!(settled.how, Ending::Allowed(None), "{name}"),
            state => panic!("{name} settles: {state:?}"),
        }
    }

    // Samples without a recorded answer file here: presence follows the card's own `requirePresence` flag.
    for name in ["default-ask", "ordinary-limit-only", "scoped-limit"] {
        let card = recorded(name);
        let mut phone = opened(&card);
        let actions = phone.taps("allow_once");
        let presence = card["requirePresence"].as_bool().unwrap_or(false);
        if presence {
            let check_id = check_of(&actions).expect("owner check first");
            assert!(answer_of(&actions).is_none());
            let actions = phone.is_checked(check_id, Checked::Verified);
            let (_, params) = answer_of(&actions).expect("verified answer");
            assert_eq!(params["userPresence"], "verified");
        } else {
            let (_, params) = answer_of(&actions).expect("one tap answers");
            assert!(params.get("userPresence").is_none());
        }
        assert_eq!(
            phone.taps("allow_once"),
            [],
            "a second tap after sending does nothing"
        );
    }
}

/// Another price mostly comes as another card. If a computer ever ends the same one with another price, that isn't what somebody has
/// allowed on this phone.
#[test]
fn a_yes_for_another_price_is_not_ours() {
    let answered = |is_other: bool| {
        let mut phone = opened(&recorded("rule-ask"));
        let mut actions = phone.taps("allow_once");
        if let Some(check) = check_of(&actions) {
            actions = phone.is_checked(check, Checked::Verified);
        }
        let (number, _) = answer_of(&actions).expect("answer goes out");
        let mut reply = sample(&format!("{SET}/rule-ask-phone-answer-reply.json"));
        if is_other {
            let media = media_mut(&mut reply["result"]["elicitation"]);
            media.insert("max_cost_nanos".to_owned(), json!(1_680_000_001u64));
        }
        phone.is_answered(number, bytes(&reply));
        match phone.state() {
            State::Settled(settled) => settled.by,
            state => panic!("it settles: {state:?}"),
        }
    };
    assert_eq!(answered(false), By::ThisPhone);
    assert_eq!(answered(true), By::Somebody);
}

// ---- The marker: strict only for what is marked as media ----

#[test]
fn another_spelling_of_the_marker_still_marks_but_never_fits() {
    // `spendKind` instead of `spend_kind`: marked by the loose key check, fails exact `spend_kind`.
    let camel = with(recorded("default-ask"), |card| {
        let value = scope_mut(card).remove("spend_kind").unwrap();
        scope_mut(card).insert("spendKind".to_owned(), value);
    });
    check(&camel, Expect::OnlyDeny);

    // Value `"Media"` or `"MEDIA"`: marked, fails the exact `"media"` scope word.
    for value in ["Media", "MEDIA"] {
        let card = with(recorded("default-ask"), |card| {
            scope_mut(card).insert("spend_kind".to_owned(), json!(value));
        });
        check(&card, Expect::OnlyDeny);
    }

    // Separators and case in the key all fold to `spendkind`.
    for key in ["spend-kind", "SPEND_KIND", "s_pend_k_i_n_d", "spend.kind"] {
        let card = with(recorded("default-ask"), |card| {
            let value = scope_mut(card).remove("spend_kind").unwrap();
            scope_mut(card).insert(key.to_owned(), value);
        });
        check(&card, Expect::OnlyDeny);
    }

    // Two spellings of the key, one of them `"media"`: marked, and an unknown key fails.
    let two = with(recorded("default-ask"), |card| {
        scope_mut(card).insert("spendKind".to_owned(), json!("limit"));
    });
    check(&two, Expect::OnlyDeny);

    // Another kind or target is still marked, and still only gets its own `deny`.
    let other_kind = with(recorded("default-ask"), |card| {
        card["kind"] = json!("tool_permission")
    });
    check(&other_kind, Expect::OnlyDeny);
    let other_target = with(recorded("default-ask"), |card| {
        card["target"]["kind"] = json!("app")
    });
    check(&other_target, Expect::OnlyDeny);
    let target_without_label = with(recorded("default-ask"), |card| {
        card["target"]["label"] = Value::Null
    });
    check(&target_without_label, Expect::OnlyDeny);
}

#[test]
fn unmarked_spending_cards_are_ordinary_on_page_and_in_the_list() {
    // An older recorded Spending Tracker card has no `spend_kind`.
    let older = sample_card(
        "consent-requester-astrocyte-v1/alfonso-limit-paired-get-reply.json",
        "",
    );
    assert!(older["scope"]["spend_kind"].is_null());
    let expected_prompt = older["prompt"].as_str().unwrap().to_owned();
    check(&older, Expect::Ordinary(GlanceLine::Spending));

    // The recorded ordinary daily limit has `spend_kind: "limit"`.
    let limit = recorded("alfonso-limit");
    assert_eq!(limit["scope"]["spend_kind"], "limit");
    check(&limit, Expect::Ordinary(GlanceLine::Spending));

    // A media card whose marker is removed altogether, and one with `spend_kind: "limit"`.
    let unmarked = with(recorded("default-ask"), |card| {
        scope_mut(card).remove("spend_kind");
    });
    check(&unmarked, Expect::Ordinary(GlanceLine::Spending));
    let as_limit = with(recorded("default-ask"), |card| {
        scope_mut(card).insert("spend_kind".to_owned(), json!("limit"));
    });
    check(&as_limit, Expect::Ordinary(GlanceLine::Spending));

    // A new spending kind word is an ordinary request whose list line is the card's own question.
    for word in ["credits", "subscription", "video"] {
        let card = with(older.clone(), |card| {
            scope_mut(card).insert("spend_kind".to_owned(), json!(word));
        });
        check(
            &card,
            Expect::Ordinary(GlanceLine::Question(CardText {
                text: expected_prompt.clone(),
                at: phone_approval::At::Card("prompt".into()),
            })),
        );
    }

    // Another requester's card with a media scope is an ordinary card too.
    let other_requester = with(recorded("default-ask"), |card| {
        card["requesterLabel"] = json!("reserved:other");
    });
    check(
        &other_requester,
        Expect::Ordinary(GlanceLine::Question(CardText {
            text: recorded("default-ask")["prompt"]
                .as_str()
                .unwrap()
                .to_owned(),
            at: phone_approval::At::Card("prompt".into()),
        })),
    );
}

// ---- Unknown members and what a limit keeps ----

#[test]
fn unknown_members_make_a_marked_media_card_unreadable() {
    for name in SAMPLES {
        let base = recorded(name);
        // `scope` is closed.
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| {
                scope_mut(card).insert("limit".to_owned(), json!("alfonso"))
            }),
            Expect::OnlyDeny,
        );
        // `media` is closed.
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| {
                media_mut(card).insert("note".to_owned(), json!("extra"))
            }),
            Expect::OnlyDeny,
        );
        // Another spelling of a known key doesn't hide behind it, nor stand alone.
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| {
                media_mut(card).insert("estCostNanos".to_owned(), json!(1));
            }),
            Expect::OnlyDeny,
        );
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| {
                scope_mut(card).insert("agentId".to_owned(), json!("example-agent"));
            }),
            Expect::OnlyDeny,
        );
        // Limits and allowances aren't objects -> can't be read.
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| {
                media_mut(card).insert("limits".to_owned(), json!({"scope": "overall"}))
            }),
            Expect::OnlyDeny,
        );
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| {
                media_mut(card).insert("allowances".to_owned(), json!("none"))
            }),
            Expect::OnlyDeny,
        );
    }

    // A rule with an unknown member.
    expect_unfit(
        recorded("rule-ask"),
        with(recorded("rule-ask"), |card| {
            media_mut(card)["rule"]["note"] = json!(1)
        }),
        Expect::OnlyDeny,
    );

    // An allowance with an unknown member, or a camelCase alias, also on a later allowance.
    let base = recorded("allowance-exhausted");
    for extra in [json!({"note": 1}), json!({"limitNanos": 1})] {
        let changed = with(base.clone(), |card| {
            let extra_obj = extra.as_object().unwrap();
            for (key, value) in extra_obj {
                card["scope"]["media"]["allowances"][1][key] = value.clone();
            }
        });
        expect_unfit(base.clone(), changed, Expect::OnlyDeny);
    }

    // Unknown members on `target` or an option label/object's extra fields are not read as media fields: iPhone's option
    // decoder ignores unknown members, and `unknown` notes them. But `target` with another kind never fits (tested above).
}

#[test]
fn limit_extensions_are_kept_and_aliases_of_limit_keys_refused() {
    let base = recorded("allowance-exhausted");
    let first = with(base.clone(), |card| {
        media_mut(card).insert(
            "limits".to_owned(),
            json!([{
                "scope": "overall", "period": "day", "limit_nanos": 2_000_000_000u64,
                "remaining_nanos": 120_000_000u64, "spent_nanos": 1_880_000_000u64,
                "window": {"tz": "UTC", "a": 1}
            }]),
        );
    });
    let page = check(&first, Expect::Fits);
    let media = page.what.as_ref().unwrap().media.as_ref().unwrap();
    let extensions = media.limits[0].extensions.clone().expect("extensions kept");
    assert_eq!(extensions, "{\"window\":{\"a\":1,\"tz\":\"UTC\"}}");

    // Key order in an extra member doesn't change the canonical JSON, a value change does.
    let reordered = with(first.clone(), |card| {
        card["scope"]["media"]["limits"][0]["window"] = json!({"a": 1, "tz": "UTC"});
    });
    let reordered_page = check(&reordered, Expect::Fits);
    assert_eq!(
        reordered_page.what.as_ref().unwrap().media,
        page.what.as_ref().unwrap().media
    );

    let other = with(first.clone(), |card| {
        card["scope"]["media"]["limits"][0]["window"]["a"] = json!(2);
    });
    let other_page = check(&other, Expect::Fits);
    assert_ne!(
        other_page.what.as_ref().unwrap().media,
        page.what.as_ref().unwrap().media
    );

    for alias in [
        "limitNanos",
        "remainingNanos",
        "spentNanos",
        "resetsAtMs",
        "limit-nanos",
        "Id",
    ] {
        let changed = with(first.clone(), |card| {
            card["scope"]["media"]["limits"][0][alias] = json!(1);
        });
        expect_unfit(base.clone(), changed, Expect::OnlyDeny);
    }

    // Also a positive control that this entry fits when written with `spent_nanos`.
    let mut proper = limit_entry("overall", None);
    proper["limit_nanos"] = json!(2_000_000_000u64);
    proper["remaining_nanos"] = json!(320_000_000u64);
    proper["spent_nanos"] = json!(1_680_000_000u64);
    let control = with(recorded("ordinary-limit-only"), |card| {
        media_mut(card).insert("limits".to_owned(), json!([proper]));
    });
    check(&control, Expect::Fits);
    let mut entry = limit_entry("overall", None);
    {
        let object = entry.as_object_mut().unwrap();
        let spent = object.remove("spent_nanos").unwrap();
        object.insert("spentNanos".to_owned(), spent);
    }
    let spent_alias_card = with(control, |card| {
        media_mut(card).insert("limits".to_owned(), json!([entry]));
    });
    check(&spent_alias_card, Expect::OnlyDeny);
}

// ---- Amounts, `null` and the maximum ----

#[test]
fn amounts_must_be_whole_non_negative_numbers() {
    let bad_amounts = [
        json!(1.5),
        json!(-1),
        json!(true),
        json!(false),
        json!("1120000000"),
        Value::Null,
        json!(1e18),
    ];
    for bad in &bad_amounts {
        // `est_cost_nanos` has no cross-field sum, so only its own number form can reject it.
        expect_unfit(
            recorded("default-ask"),
            with(recorded("default-ask"), |card| {
                media_mut(card).insert("est_cost_nanos".to_owned(), bad.clone())
            }),
            Expect::OnlyDeny,
        );
        // A limit's `limit_nanos` without `spent_nanos` has no balance check.
        let mut entry = limit_entry("overall", None);
        entry.as_object_mut().unwrap().remove("spent_nanos");
        entry["limit_nanos"] = bad.clone();
        let changed_limit = with(recorded("ordinary-limit-only"), |card| {
            media_mut(card).insert("limits".to_owned(), json!([entry.clone()]));
        });
        check(&changed_limit, Expect::OnlyDeny);
        // An allowance's `limit_nanos` on the second, non-deciding allowance (which files no `spent_nanos`).
        let changed_allowance = with(recorded("allowance-exhausted"), |card| {
            card["scope"]["media"]["allowances"][1]["limit_nanos"] = bad.clone();
        });
        check(&changed_allowance, Expect::OnlyDeny);
    }
    // A fractional maximum above the estimate would be readable as whole or rejected by the estimate sum, never both.
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("max_cost_nanos".to_owned(), json!(1_120_000_000.5));
        }),
        Expect::OnlyDeny,
    );

    // `resets_at_ms` when present must also be whole nanoseconds-style non-negative integer milliseconds.
    for bad in [json!(1.5), json!(true), Value::Null, json!(-5)] {
        let mut entry = limit_entry("overall", None);
        entry["resets_at_ms"] = bad;
        check(
            &with(recorded("ordinary-limit-only"), |card| {
                media_mut(card).insert("limits".to_owned(), json!([entry.clone()]));
            }),
            Expect::OnlyDeny,
        );
    }

    // A number past `u64` (written as raw JSON digits) is not an amount either.
    let text = recorded("default-ask").to_string().replace(
        "\"est_cost_nanos\":1120000000",
        "\"est_cost_nanos\":18446744073709551616",
    );
    assert!(
        text.contains("18446744073709551616"),
        "raw digits present: {text}"
    );
    let over_u64: Value = serde_json::from_str(&text).unwrap();
    expect_unfit(recorded("default-ask"), over_u64, Expect::OnlyDeny);
}

#[test]
fn optional_members_present_as_null_are_unreadable() {
    let base = recorded("default-ask");
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            media_mut(card).insert("max_cost_nanos".to_owned(), Value::Null)
        }),
        Expect::OnlyDeny,
    );
    for key in ["rule", "rule_id"] {
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| {
                media_mut(card).insert(key.to_owned(), Value::Null)
            }),
            Expect::OnlyDeny,
        );
    }
    for key in ["project_id", "workspace_id", "request_id"] {
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| {
                scope_mut(card).insert(key.to_owned(), Value::Null)
            }),
            Expect::OnlyDeny,
        );
    }

    // `spent_nanos: null` in an allowance on a `rule_ask` card (which fits with that allowance present and whole).
    let allowance = allowance_entry();
    let allowance_control = with(recorded("rule-ask"), |card| {
        media_mut(card).insert("allowances".to_owned(), json!([allowance.clone()]));
    });
    check(&allowance_control, Expect::Fits);
    let allowance_null = with(allowance_control, |card| {
        card["scope"]["media"]["allowances"][0]["spent_nanos"] = Value::Null;
    });
    check(&allowance_null, Expect::OnlyDeny);

    let limit_control = with(recorded("ordinary-limit-only"), |card| {
        media_mut(card).insert("limits".to_owned(), json!([limit_entry("overall", None)]));
    });
    check(&limit_control, Expect::Fits);
    let limit_null = with(limit_control, |card| {
        card["scope"]["media"]["limits"][0]["spent_nanos"] = Value::Null;
    });
    check(&limit_null, Expect::OnlyDeny);

    // `id: null` on an `overall` limit is present, not absent.
    let mut null_id = limit_entry("overall", None);
    null_id["id"] = Value::Null;
    expect_unfit(
        recorded("ordinary-limit-only"),
        with(recorded("ordinary-limit-only"), |card| {
            media_mut(card).insert("limits".to_owned(), json!([null_id.clone()]))
        }),
        Expect::OnlyDeny,
    );

    // An ask rule with `period: null` has a member the ask rule never carries.
    expect_unfit(
        recorded("rule-ask"),
        with(recorded("rule-ask"), |card| {
            media_mut(card)["rule"]["period"] = Value::Null
        }),
        Expect::OnlyDeny,
    );
}

#[test]
fn a_maximum_below_the_estimate_is_unreadable_and_equal_or_absent_is_fine() {
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("max_cost_nanos".to_owned(), json!(1_120_000_000u64 - 1));
        }),
        Expect::OnlyDeny,
    );
    for maximum in [Value::Null, json!(1)] {
        expect_unfit(
            recorded("default-ask"),
            with(recorded("default-ask"), |card| {
                media_mut(card).insert("max_cost_nanos".to_owned(), maximum.clone())
            }),
            Expect::OnlyDeny,
        );
    }

    let equal = with(recorded("default-ask"), |card| {
        media_mut(card).insert("max_cost_nanos".to_owned(), json!(1_120_000_000u64));
    });
    let page = check(&equal, Expect::Fits);
    let media = page.what.as_ref().unwrap().media.as_ref().unwrap();
    assert_eq!(media.maximum_nanos, Some(1_120_000_000));
    assert_eq!(media.reservation_nanos(), media.estimate_nanos);

    let absent = with(recorded("default-ask"), |card| {
        media_mut(card).remove("max_cost_nanos");
    });
    let page = check(&absent, Expect::Fits);
    let media = page.what.as_ref().unwrap().media.as_ref().unwrap();
    assert_eq!(media.maximum_nanos, None);
    assert_eq!(media.reservation_nanos(), 1_120_000_000);
}

// ---- Reasons and their fields ----

#[test]
fn a_reason_whose_fields_disagree_is_unreadable() {
    // Unknown reason word.
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("reason".to_owned(), json!("budget"))
        }),
        Expect::OnlyDeny,
    );

    // `default_ask` refuses a rule, a rule id or allowances, but allows limits.
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            let rule =
                sample(&format!("{SET}/rule-ask-phone-get-reply.json"))["result"]["scope"]["media"]
                    ["rule"]
                    .clone();
            media_mut(card).insert("rule".to_owned(), rule);
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("rule_id".to_owned(), json!("ask-videos"))
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("allowances".to_owned(), json!([allowance_entry()]))
        }),
        Expect::OnlyDeny,
    );
    let default_with_limits = with(recorded("default-ask"), |card| {
        media_mut(card).insert("limits".to_owned(), json!([limit_entry("overall", None)]));
    });
    check(&default_with_limits, Expect::Fits);

    // `limit` requires limits and no allowances, rule or rule_id.
    expect_unfit(
        recorded("ordinary-limit-only"),
        with(recorded("ordinary-limit-only"), |card| {
            media_mut(card).insert("limits".to_owned(), json!([]))
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("ordinary-limit-only"),
        with(recorded("ordinary-limit-only"), |card| {
            media_mut(card).insert("allowances".to_owned(), json!([allowance_entry()]))
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("ordinary-limit-only"),
        with(recorded("ordinary-limit-only"), |card| {
            media_mut(card).insert("rule".to_owned(), limit_rule())
        }),
        Expect::OnlyDeny,
    );

    // `rule_ask` requires an `ask` rule and a `rule_id`, and allows allowances and limits beside them.
    expect_unfit(
        recorded("rule-ask"),
        with(recorded("rule-ask"), |card| media_mut(card).remove("rule")),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("rule-ask"),
        with(recorded("rule-ask"), |card| {
            media_mut(card).remove("rule_id")
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("rule-ask"),
        with(recorded("rule-ask"), |card| {
            media_mut(card).insert("rule".to_owned(), limit_rule())
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("rule-ask"),
        with(recorded("rule-ask"), |card| {
            media_mut(card)["rule"]["limit_nanos"] = json!(1)
        }),
        Expect::OnlyDeny,
    );
    let ask_beside_crossed = with(recorded("rule-ask"), |card| {
        media_mut(card).insert("allowances".to_owned(), json!([allowance_entry()]));
        media_mut(card).insert(
            "limits".to_owned(),
            json!([limit_entry("alfonso", Some("example-agent"))]),
        );
    });
    check(&ask_beside_crossed, Expect::Fits);

    // `allowance` requires its first crossed allowance to be the deciding rule filed again.
    let base = recorded("allowance-exhausted");
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            media_mut(card).insert("allowances".to_owned(), json!([]))
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            media_mut(card)["rule"]["period"] = json!("month")
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            media_mut(card)["rule"]["limit_nanos"] = json!(2_000_000_001u64)
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            media_mut(card)["rule"]["id"] = json!("other-agent")
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            media_mut(card)["rule"]
                .as_object_mut()
                .unwrap()
                .remove("spent_nanos");
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            media_mut(card).insert("rule_id".to_owned(), json!("project-media"))
        }),
        Expect::OnlyDeny,
    );
    // First allowance's balance is checked against the deciding rule's spent amount even when the allowance omits `spent_nanos`.
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            card["scope"]["media"]["allowances"][0]["remaining_nanos"] = json!(1);
        }),
        Expect::OnlyDeny,
    );
}

fn limit_rule() -> Value {
    sample(&format!("{SET}/allowance-exhausted-phone-get-reply.json"))["result"]["scope"]["media"]["rule"]
        .clone()
}

#[test]
fn balances_agree_wherever_both_spent_and_remaining_are_filed() {
    // A limit whose `remaining_nanos` contradicts `limit_nanos - spent_nanos`.
    expect_unfit(
        recorded("allowance-exhausted"),
        with(recorded("allowance-exhausted"), |card| {
            card["scope"]["media"]["limits"][0]["remaining_nanos"] = json!(320_000_001u64);
        }),
        Expect::OnlyDeny,
    );
    // The deciding rule's own `remaining_nanos` when filed must agree, though it may be absent (recorded has none).
    expect_unfit(
        recorded("allowance-exhausted"),
        with(recorded("allowance-exhausted"), |card| {
            media_mut(card)["rule"]["remaining_nanos"] = json!(1);
        }),
        Expect::OnlyDeny,
    );
    // An overspent limit has nothing left, never a negative number.
    let overspent = with(recorded("allowance-exhausted"), |card| {
        card["scope"]["media"]["limits"][0]["spent_nanos"] = json!(2_500_000_000u64);
        card["scope"]["media"]["limits"][0]["remaining_nanos"] = json!(0);
    });
    let page = check(&overspent, Expect::Fits);
    assert_eq!(
        page.what.as_ref().unwrap().media.as_ref().unwrap().limits[0].left_nanos(),
        0
    );
}

// ---- Rules and limits that can't be read, belong to others, or don't cover this media ----

#[test]
fn rules_and_limits_must_belong_to_this_request_and_cover_this_media() {
    let base = recorded("allowance-exhausted");

    // Limit scopes and ids.
    let scopes: [(&str, Option<&str>, bool); 11] = [
        ("overall", None, true),
        ("overall", Some("example-agent"), false),
        ("alfonso", Some("example-agent"), true),
        ("alfonso", Some("other-agent"), false),
        ("alfonso", None, false),
        ("project", Some("example-project"), true),
        ("project", Some("other-project"), false),
        ("sign_in", Some("apikey:openrouter:work"), true),
        ("sign_in", None, false),
        ("workspace", Some("example-workspace"), false),
        ("fleet", None, false),
    ];
    for (scope, id, fits) in scopes {
        let card = with(recorded("ordinary-limit-only"), |card| {
            media_mut(card).insert("limits".to_owned(), json!([limit_entry(scope, id)]));
        });
        if fits {
            let page = check(&card, Expect::Fits);
            let media = page.what.as_ref().unwrap().media.as_ref().unwrap();
            assert_eq!(media.limits[0].scope, scope);
            assert_eq!(media.limits[0].id.as_deref(), id);
        } else {
            expect_unfit(recorded("ordinary-limit-only"), card, Expect::OnlyDeny);
        }
    }

    // Periods: ordinary limits are day or month only; allowances and limit rules may also be once.
    for period in ["once", "week"] {
        let card = with(recorded("ordinary-limit-only"), |card| {
            card["scope"]["media"]["limits"][0]["period"] = json!(period);
        });
        expect_unfit(recorded("ordinary-limit-only"), card, Expect::OnlyDeny);
    }
    let allowance_once = with(base.clone(), |card| {
        card["scope"]["media"]["allowances"][1]["period"] = json!("once");
    });
    check(&allowance_once, Expect::Fits);
    let limit_period_bad = with(base.clone(), |card| {
        card["scope"]["media"]["allowances"][1]["period"] = json!("week");
    });
    check(&limit_period_bad, Expect::OnlyDeny);

    // Project and workspace limits and allowances on the request's own project and workspace.
    let no_project = with(recorded("ordinary-limit-only"), |card| {
        scope_mut(card).remove("project_id");
        media_mut(card).insert(
            "limits".to_owned(),
            json!([limit_entry("project", Some("example-project"))]),
        );
    });
    check(&no_project, Expect::OnlyDeny);

    let workspace_ok = with(base.clone(), |card| {
        card["scope"]["media"]["allowances"][1]["scope"] = json!("workspace");
        card["scope"]["media"]["allowances"][1]["id"] = json!("example-workspace");
    });
    check(&workspace_ok, Expect::Fits);
    let no_workspace = with(workspace_ok.clone(), |card| {
        scope_mut(card).remove("workspace_id");
    });
    check(&no_workspace, Expect::OnlyDeny);
    let other_workspace = with(workspace_ok.clone(), |card| {
        card["scope"]["media"]["allowances"][1]["id"] = json!("workspace-b");
    });
    check(&other_workspace, Expect::OnlyDeny);

    // What a rule or allowance covers.
    expect_unfit(
        recorded("rule-ask"),
        with(recorded("rule-ask"), |card| {
            media_mut(card)["rule"]["covers"] = json!("image")
        }),
        Expect::OnlyDeny,
    );
    let covers_all = with(recorded("rule-ask"), |card| {
        media_mut(card)["rule"]["covers"] = json!("media")
    });
    check(&covers_all, Expect::Fits);
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            card["scope"]["media"]["allowances"][1]["covers"] = json!("hologram");
        }),
        Expect::OnlyDeny,
    );

    // Rule scopes: workspace yes, sign_in no; overall needs no id.
    let rule_overall = with(recorded("rule-ask"), |card| {
        media_mut(card)["rule"]["scope"] = json!("overall");
        media_mut(card)["rule"]
            .as_object_mut()
            .unwrap()
            .remove("id");
    });
    check(&rule_overall, Expect::Fits);
    let rule_overall_with_id = with(recorded("rule-ask"), |card| {
        media_mut(card)["rule"]["scope"] = json!("overall");
    });
    check(&rule_overall_with_id, Expect::OnlyDeny);
    let rule_sign_in = with(recorded("rule-ask"), |card| {
        media_mut(card)["rule"]["scope"] = json!("sign_in");
        media_mut(card)["rule"]["id"] = json!("apikey:openrouter:work");
    });
    check(&rule_sign_in, Expect::OnlyDeny);
    let rule_scope_unknown = with(recorded("rule-ask"), |card| {
        media_mut(card)["rule"]["scope"] = json!("fleet");
    });
    check(&rule_scope_unknown, Expect::OnlyDeny);
    let rule_mode_unknown = with(recorded("rule-ask"), |card| {
        media_mut(card)["rule"]["mode"] = json!("block");
    });
    check(&rule_mode_unknown, Expect::OnlyDeny);

    // Amount as text in one limit entry.
    expect_unfit(
        base.clone(),
        with(base, |card| {
            card["scope"]["media"]["limits"] = json!([
                {"scope": "overall", "period": "day", "limit_nanos": "1", "remaining_nanos": 1}
            ]);
        }),
        Expect::OnlyDeny,
    );

    // One unreadable crossing makes the whole card unreadable, even if every other crossing is fine.
    let mut two_limits = vec![
        limit_entry("overall", None),
        limit_entry("alfonso", Some("example-agent")),
    ];
    two_limits[1]["limit_nanos"] = json!("not a number");
    expect_unfit(
        recorded("ordinary-limit-only"),
        with(recorded("ordinary-limit-only"), |card| {
            media_mut(card).insert("limits".to_owned(), json!(two_limits))
        }),
        Expect::OnlyDeny,
    );
    // Scope and currency and use.
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("currency".to_owned(), json!("EUR"))
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("use".to_owned(), json!("workspace"))
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("kind".to_owned(), json!("hologram"))
        }),
        Expect::OnlyDeny,
    );
    for key in ["output", "provider", "model"] {
        expect_unfit(
            recorded("default-ask"),
            with(recorded("default-ask"), |card| {
                media_mut(card).insert(key.to_owned(), json!("  \n "))
            }),
            Expect::OnlyDeny,
        );
    }
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            media_mut(card).insert("output".to_owned(), json!("a\u{202e}b"))
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        recorded("default-ask"),
        with(recorded("default-ask"), |card| {
            scope_mut(card).remove("agent_id")
        }),
        Expect::OnlyDeny,
    );
}

// ---- Parts a media card never has ----

#[test]
fn parts_a_media_card_never_has_make_it_unreadable_even_empty_or_null() {
    let parts: [(&str, Value); 13] = [
        ("preview", json!({"label": "Prompt", "text": "A sunset"})),
        (
            "explanation",
            json!({"label": "Why", "text": "Launch video"}),
        ),
        ("changes", json!({"label": "New", "text": "Bigger"})),
        (
            "warnings",
            json!(["This provider keeps uploads for 30 days."]),
        ),
        ("comparison", json!({"against": "Last request", "rows": []})),
        (
            "capabilities",
            json!({"rows": [{"label": "A", "value": "B"}]}),
        ),
        ("source", json!({"language": "text", "text": "run"})),
        (
            "dryRunText",
            json!({"summary": "ok", "would": [], "problems": []}),
        ),
        ("cardPicks", json!({"sections": []})),
        ("picksDigest", json!("digest")),
        (
            "package",
            json!({"package": "pkg", "version": 1, "code_hash": "abc"}),
        ),
        ("secretUse", json!({"items": []})),
        ("flowInstall", json!({"identity": {}})),
    ];
    let base = recorded("default-ask");
    for (key, value) in parts {
        for bad in [value, json!([]), json!({}), Value::Null] {
            let changed = with(base.clone(), |card| {
                card[key] = bad.clone();
            });
            expect_unfit(base.clone(), changed, Expect::OnlyDeny);
        }
    }

    // Text to read first (`transientPreview`) is never on a media card either, and never stays as `Page.text`.
    for marker in [
        json!({"label": "Draft", "bytes": 12}),
        json!({"label": "Draft", "bytes": 12, "complete": true}),
        json!({"label": "Draft"}),
        Value::Null,
    ] {
        let changed = with(base.clone(), |card| card["transientPreview"] = marker);
        let page = check(&changed, Expect::OnlyDeny);
        assert_eq!(
            page.text, None,
            "no text to read stays on a marked media card"
        );
    }
}

#[test]
fn inputs_and_input_supplied_follow_the_media_rules() {
    let base = recorded("default-ask");
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| {
            card["inputs"] = json!([{"kind": "text", "label": "Code"}])
        }),
        Expect::OnlyDeny,
    );
    expect_unfit(
        base.clone(),
        with(base.clone(), |card| card["inputs"] = Value::Null),
        Expect::OnlyDeny,
    );

    let empty = with(base.clone(), |card| {
        card["inputs"] = json!([]);
        card["input_supplied"] = json!(false);
    });
    check(&empty, Expect::Fits);

    for value in [json!(true), Value::Null, json!(0), json!(1)] {
        expect_unfit(
            base.clone(),
            with(base.clone(), |card| card["input_supplied"] = value),
            Expect::OnlyDeny,
        );
    }

    // The computer's sign-in button note is drawn on media cards, so it doesn't make one unreadable.
    let with_sign_in = with(base, |card| {
        card["signIn"] = json!({"label": "Sign in again", "provider": "example"});
    });
    let page = check(&with_sign_in, Expect::Fits);
    assert!(page.what.unwrap().has_sign_in);
}

#[test]
fn an_option_carrying_a_permission_never_fits_a_media_card() {
    // A real, readable permission behind an option: on an ordinary card it puts `signs` on the yes.
    let grant = option_grant();
    let mut control = crate::choice_support::asks_always(grant.clone());
    control["requesterLabel"] = json!("reserved:astrocyte");
    let control_page = opened_signable(&control).page();
    assert!(
        control_page
            .options
            .iter()
            .any(|offer| offer.signs.is_some()),
        "the control permission is one this reader would sign behind an option: {control_page:?}"
    );

    // Behind `allow_once` on a media card it makes the card unreadable as media, and `allow_once` is never offered.
    let on_allow = with(recorded("default-ask"), |card| {
        card["options"][0]["grant"] = grant.clone();
    });
    check(&on_allow, Expect::OnlyDeny);
    assert!(
        opened_signable(&on_allow)
            .page()
            .options
            .iter()
            .all(|offer| offer.signs.is_none()),
        "no option on the media page signs anything"
    );

    // Even a malformed or null `grant` member refuses.
    for member in [grant.clone(), json!({}), Value::Null] {
        let changed = with(recorded("default-ask"), |card| {
            card["options"][0]["grant"] = member
        });
        check(&changed, Expect::OnlyDeny);
    }

    // A permission behind `deny` means `deny` isn't a plain decline either: nothing can be offered at all.
    for member in [grant, json!({}), Value::Null] {
        let changed = with(recorded("default-ask"), |card| {
            card["options"][1]["grant"] = member
        });
        check(&changed, Expect::Nothing);
    }
}

fn opened_signable(card: &Value) -> Phone {
    let mut card = card.clone();
    card.as_object_mut().unwrap().remove("expiresAtMs");
    let mut phone = Phone::with(&card);
    phone.does(phone_approval::Event::Names(
        crate::signed_support::all_names(),
    ));
    phone.waits(SECOND);
    phone
}

fn option_grant() -> Value {
    use crate::signed_support::{canonical, digest, encode};
    use cingulate_grant::{GrantPayload, Names, RecordFacts, render};

    let grant_id = format!("{:032x}", 77);
    let computers = [
        crate::choice_support::FIRST.to_owned(),
        crate::choice_support::SECOND_ONE.to_owned(),
    ];
    let payload = canonical(&json!({
        "kind": "grant-payload/v1", "grant_id": grant_id, "issuer": "astrocyte", "decision": "use",
        "computers": computers, "expires_at_ms": null, "replaces": [],
        "rows": [crate::choice_support::everyday_row("lark")],
    }));
    let hash = digest(&payload);
    let record = canonical(&json!({
        "kind": "fleet-grant/v1", "id": grant_id, "fleet_id": "12".repeat(16), "issuer": "astrocyte",
        "computers": computers, "payload_digest": hash, "issued_at_ms": START,
        "deliver_until_ms": START + 3_600_000,
    }));
    let facts = RecordFacts {
        id: &grant_id,
        computers: &computers,
        payload_digest: &hash,
        issued_at_ms: START,
    };
    let drawn = render(
        &GrantPayload::decode(&payload, facts).expect("one permission"),
        &Names::default(),
    );
    json!({
        "record_b64url": encode(&record), "payload_b64url": encode(&payload), "card": drawn, "signing": "tap",
    })
}

// ---- Choices other than the exact yes and no ----

#[test]
fn only_the_exact_allow_once_and_deny_fit_a_readable_media_card() {
    let base = recorded("default-ask");

    // Extra or differently named choices, or choices in a group, fail media facts but leave the plain `deny`.
    let variants = [
        with(base.clone(), |card| {
            card["options"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id": "allow_always", "effect": "grant", "label": "Always"}));
        }),
        with(base.clone(), |card| {
            card["options"][0]["id"] = json!("allow")
        }),
        with(base.clone(), |card| {
            card["options"][0]["effect"] = json!("maybe")
        }),
        with(base.clone(), |card| {
            card["options"][0]["group"] = json!("danger")
        }),
        with(base.clone(), |card| {
            card["options"][0]["group"] = json!("something_else")
        }),
        with(base.clone(), |card| {
            card["options"][0]["group"] = Value::Null
        }),
        with(base.clone(), |card| {
            card["options"][0]["detail"] = json!("prompt detail")
        }),
        with(base.clone(), |card| card["options"][0]["detail"] = json!(7)),
        with(base.clone(), |card| {
            card["options"][0]["detail"] = Value::Null
        }),
        with(base.clone(), |card| {
            card["options"][0]["once"] = json!(true)
        }),
        with(base.clone(), |card| card["options"][0]["once"] = json!(1)),
    ];
    for changed in variants {
        expect_unfit(base.clone(), changed, Expect::OnlyDeny);
    }

    // Choices in another order still fit, in the card's own order on the page.
    let mut swapped = base.clone();
    swapped["options"].as_array_mut().unwrap().reverse();
    let page = check(&swapped, Expect::Fits);
    assert!(!page.options[0].allows && page.options[1].allows);

    // Option-level presence and `once: false` are readable and honored.
    let option_presence = with(base.clone(), |card| {
        card["options"][0]["require_presence"] = json!(true)
    });
    let page = check(&option_presence, Expect::Fits);
    assert!(
        page.options
            .iter()
            .find(|offer| offer.id == "allow_once")
            .unwrap()
            .needs_check
    );
    let once_false = with(base.clone(), |card| {
        card["options"][0]["once"] = json!(false)
    });
    let page = check(&once_false, Expect::Fits);
    assert!(page.options.iter().all(|offer| !offer.takes_two_taps));

    // Without an exact `deny`, a marked card that doesn't fit offers nothing at all.
    for options in [
        json!([
            {"id": "allow_once", "effect": "grant", "label": "Allow once"},
            {"id": "no", "effect": "decline", "label": "Don't allow"},
        ]),
        json!([
            {"id": "allow_once", "effect": "grant", "label": "Allow once"},
            {"id": "deny", "effect": "decline", "label": "Don't allow"},
            {"id": "deny", "effect": "grant", "label": "Allow"},
        ]),
        json!([
            {"id": "deny", "effect": "grant", "label": "Allow"},
            {"id": "deny", "effect": "decline", "label": "Don't allow"},
        ]),
        // Two ordinary declines: nobody knows which one `deny` stands for.
        json!([
            {"id": "allow_once", "effect": "grant", "label": "Allow once"},
            {"id": "deny", "effect": "decline", "label": "Don't allow"},
            {"id": "also_no", "effect": "decline", "label": "No"},
        ]),
        json!([
            {"id": "allow_once", "effect": "decline", "label": "No"},
            {"id": "deny", "effect": "decline", "label": "Don't allow"},
        ]),
        // `deny` itself in a group isn't an ordinary decline.
        json!([
            {"id": "allow_once", "effect": "grant", "label": "Allow once"},
            {"id": "deny", "effect": "decline", "label": "Don't allow", "group": "danger"},
        ]),
        // No decline option at all.
        json!([
            {"id": "allow_once", "effect": "grant", "label": "Allow once"},
            {"id": "other", "effect": "grant", "label": "Also allow"},
        ]),
        // Some choice didn't decode whole (`optionsIncomplete` on the phone).
        json!([
            {"id": "allow_once", "effect": "grant"},
            {"id": "deny", "effect": "decline", "label": "Don't allow"},
        ]),
        json!([
            {"id": "allow_once", "label": "Allow once", "effect": "grant"},
            {"effect": "decline", "label": "Don't allow"},
        ]),
    ] {
        let changed = with(base.clone(), |card| card["options"] = options);
        check(&changed, Expect::Nothing);
    }

    // A blank label on `allow_once` leaves an unreadable choice, so no decline is offered; non-blank unknown effect is
    // still one known choice with another effect, and `deny` is offered alone.
    let blank_label = with(base.clone(), |card| {
        card["options"][0]["label"] = json!("  ")
    });
    check(&blank_label, Expect::Nothing);
    let grouped_other_decline = with(base.clone(), |card| {
        card["options"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "no", "effect": "decline", "label": "No", "group": "danger"}));
    });
    check(&grouped_other_decline, Expect::OnlyDeny);

    // A `deny` with a detail keeps it on its button.
    let deny_detail = with(base, |card| {
        card["options"][1]["detail"] = json!("Keeps the money")
    });
    let page = check(&deny_detail, Expect::OnlyDeny);
    assert_eq!(
        page.options[0].detail,
        Some(CardText {
            text: "Keeps the money".to_owned(),
            at: phone_approval::At::Card("options/deny/detail".into())
        })
    );
}

// ---- Deadlines ----

#[test]
fn a_deadline_must_be_whole_milliseconds_within_i64() {
    let base = recorded("default-ask");
    assert_eq!(base["expiresAtMs"].as_u64(), Some(86_410_000));

    let valid = with(base.clone(), |card| {
        card["expiresAtMs"] = json!(86_500_000u64)
    });
    let page = check(&valid, Expect::Fits);
    assert!(matches!(page.end, End::At(_)), "{:?}", page.end);

    let absent = with(base.clone(), |card| {
        card.as_object_mut().unwrap().remove("expiresAtMs");
    });
    let page = check(&absent, Expect::Fits);
    assert_eq!(page.end, End::Never);
    assert_eq!(glance(&raw(&absent), &names()).glance().expires_at_ms, None);

    // `0` is a whole non-negative deadline, whatever moment on the clock it names.
    let zero = with(base.clone(), |card| card["expiresAtMs"] = json!(0));
    check(&zero, Expect::Fits);

    let max_i64 = with(base.clone(), |card| {
        card["expiresAtMs"] = json!(i64::MAX as u64);
    });
    check(&max_i64, Expect::Fits);

    let past_i64 = with(base.clone(), |card| {
        card["expiresAtMs"] = json!(i64::MAX as u64 + 1);
    });
    expect_unfit(base.clone(), past_i64, Expect::OnlyDeny);

    for bad in [
        json!("86410000"),
        json!(86_410_000.5),
        json!(true),
        Value::Null,
        json!(-1),
        json!(u64::MAX),
    ] {
        let changed = with(base.clone(), |card| card["expiresAtMs"] = bad);
        // Whatever the page's clock makes of it, the card can't be allowed and only its `deny` is offered.
        check(&changed, Expect::OnlyDeny);
    }

    // Written as `86410000.0` with a decimal point it is a float-typed number, which is refused too.
    let text = base
        .to_string()
        .replace("\"expiresAtMs\":86410000", "\"expiresAtMs\":86410000.0");
    assert!(text.contains("86410000.0"));
    let float_typed: Value = serde_json::from_str(&text).unwrap();
    assert!(float_typed["expiresAtMs"].is_f64());
    check(&float_typed, Expect::OnlyDeny);
}

// ---- A changed card is a changed page, and stops a yes under way ----

#[test]
fn a_changed_media_fact_is_a_changed_card_and_old_taps_dont_count() {
    let base = recorded("default-ask");
    let mut phone = opened(&base);
    let first = phone.page();
    assert_eq!(phone.page().only_decline, None);

    let mut changed = base.clone();
    media_mut(&mut changed).insert("max_cost_nanos".to_owned(), json!(1_680_000_001u64));
    phone.hears(&changed);
    phone.waits(SECOND);
    let second = phone.page();
    assert_ne!(
        first.version, second.version,
        "a one-nanodollar change bumps the version"
    );
    assert_eq!(
        second
            .what
            .as_ref()
            .unwrap()
            .media
            .as_ref()
            .unwrap()
            .maximum_nanos,
        Some(1_680_000_001)
    );

    // A tap naming the version before the price change sends nothing.
    let stale = phone.does(phone_approval::Event::Tap(phone_approval::Tap {
        version: first.version,
        choices: first.choices,
        option: "allow_once".to_owned(),
    }));
    assert!(
        answer_of(&stale).is_none(),
        "a tap on the old price never answers: {stale:?}"
    );
    assert!(phone.state() == State::Open { without: None });

    // And a change inside `limit.extensions` counts too, though it isn't shown.
    let ext1 = with(recorded("allowance-exhausted"), |card| {
        card["scope"]["media"]["limits"][0]["window"] = json!(1);
    });
    let mut phone = opened(&ext1);
    let page1 = phone.page();
    let ext2 = with(ext1.clone(), |card| {
        card["scope"]["media"]["limits"][0]["window"] = json!(2);
    });
    phone.hears(&ext2);
    phone.waits(SECOND);
    assert_ne!(
        page1.version,
        phone.page().version,
        "extensions are part of the card's terms"
    );
}

#[test]
fn a_check_under_way_is_closed_when_a_media_card_stops_fitting() {
    let mut phone = opened(&recorded("allowance-exhausted"));
    let check = check_of(&phone.taps("allow_once")).expect("owner check begins");
    assert_eq!(
        phone.state(),
        State::Checking {
            option: "allow_once".to_owned()
        }
    );

    // The card comes back with a part a media card never draws.
    let broken = with(recorded("allowance-exhausted"), |card| {
        card["warnings"] = json!(["Keeps uploads"]);
    });
    let actions = phone.hears(&broken);
    assert!(
        actions.contains(&Action::EndCheck(check)),
        "the check is closed: {actions:?}"
    );
    assert_eq!(
        phone.is_checked(check, Checked::Verified),
        [],
        "an old verification allows nothing"
    );
    assert!(phone.page().what.as_ref().unwrap().media.is_none());
    assert_eq!(phone.page().only_decline, Some(OnlyDecline::NotReadable));
    assert_eq!(phone.offered(), ["deny"]);
}
