//! What a service says: whole, or nothing at all.

use bot_links::{Source, chats::List, github};
use serde_json::{Value, json};

use crate::world::{Chats, clio, juniper, only_chats, page_lines, sources};

fn list(value: &Value) -> Option<List> {
    List::read(value.to_string().as_bytes())
}

#[test]
fn a_list_that_cant_be_read_whole_is_none() {
    let good = Chats::empty().0;
    assert!(list(&good).is_some());
    assert!(list(&json!({ "result": good })).is_some());
    for member in ["services", "bots", "people", "who_can_ask"] {
        for bad in [Value::Null, json!({}), json!(7)] {
            let mut broken = good.clone();
            broken[member] = bad;
            assert!(list(&broken).is_none(), "{member}");
        }
        let mut broken = good.clone();
        broken.as_object_mut().unwrap().remove(member);
        assert!(list(&broken).is_none(), "{member} is missing");
    }
    let mut refused = good;
    refused["error"] = json!({"code": "store_damaged"});
    for bytes in [
        refused.to_string().as_bytes(),
        b"",
        b"[]",
        b"null",
        b"{\"bots\": [",
    ] {
        assert!(List::read(bytes).is_none());
    }
}

#[test]
fn a_bot_on_github_that_cant_be_read_whole_is_none() {
    for answer in [
        json!({"state": "none", "slug": "clio-orchard"}),
        json!({"state": "none", "refused": [{"repository": "a/b", "code": "declined"}]}),
        json!({"state": "moving"}),
        json!({"state": "later"}),
        json!({"state": "ready", "slug": "clio-orchard"}),
        json!({"state": "ready", "slug": "clio-orchard", "repositories": []}),
        json!({"state": "ready", "slug": "clio/../evil", "repositories": ["a/b"]}),
        json!({"state": "waiting_for_approval", "slug": "clio-orchard", "repositories": ["a/b"]}),
        json!({"state": "waiting_for_approval", "slug": "clio-orchard", "repositories": [], "card_id": null}),
        json!({"state": "ready", "slug": "clio-orchard", "repositories": ["a/b"], "refused": [{"code": "declined"}]}),
        json!({"state": "none", "error": {"code": "unavailable"}}),
        json!({"error": {"code": "unavailable"}}),
        json!([]),
    ] {
        let bytes = answer.to_string();
        assert!(github::Bot::read(bytes.as_bytes()).is_none(), "{answer}");
    }
}

/// Otherwise somebody makes a second bot.
#[test]
fn what_cant_be_read_offers_nothing_to_connect() {
    let (bot, list) = (github::Bot::read(b"{}"), List::read(b"{}"));
    let silent = sources(
        Source::from_read(bot.as_ref()),
        Source::from_read(list.as_ref()),
    );
    assert_eq!(
        page_lines(&clio(), &silent),
        [
            "? GitHub can’t be read right now.",
            "? Slack, Discord and Telegram can’t be read right now.",
        ]
    );
    assert_eq!(bot_links::page(&clio(), &silent).count, None);
}

#[test]
fn members_that_nobody_knows_and_the_revision_change_nothing() {
    let chats = Chats::empty().with_bot("telegram", json!({"handle": "@clio_orders_bot"}));
    let mut more = chats.clone();
    more.0["revision"] = json!("another kind");
    more.0["later"] = json!([1]);
    more.bot("cb_telegram")["later"] = json!({"a": 1});
    assert_eq!(chats.read(), more.read());
}

#[test]
fn a_service_that_nobody_knows_is_left_out_without_a_word() {
    let mut chats = Chats::empty();
    let services = chats.0["services"].as_array_mut().unwrap();
    services.push(json!({"service": "matrix", "connect": "by_magic"}));
    let chats = chats.with_bot("matrix", json!({"state": 7})).with_person(
        "matrix",
        "allowed",
        "Ada",
        json!({}),
    );
    assert_eq!(chats.read(), Chats::empty().read());
}

#[test]
fn a_bot_that_cant_be_read_is_told_and_its_service_offers_no_second_one() {
    let broken = Chats::empty().with_bot("slack", json!({"state": 7}));
    let list = broken.read();
    assert_eq!(
        page_lines(&clio(), &only_chats(&list)),
        [
            "+ Discord: Clio answers on a server when somebody mentions it | [Connect…]",
            "+ Telegram: Clio answers when you write to its bot | [Connect…]",
            "? Something here needs a newer Alfonso.",
        ]
    );
    assert_eq!(bot_links::page(&clio(), &only_chats(&list)).count, None);
    assert!(bot_links::setup(&clio(), &list, bot_links::Service::Slack).is_none());
    // It's another Fonso's bot, so it's none of this one's business.
    assert_eq!(page_lines(&juniper(), &only_chats(&list)).len(), 3);
    assert_eq!(
        bot_links::page(&juniper(), &only_chats(&list)).count,
        Some(0)
    );
}

#[test]
fn a_bot_whose_service_or_fonso_cant_be_read_can_be_anywhere() {
    let list = Chats::empty()
        .with_bot("slack", json!({"service": null}))
        .read();
    assert_eq!(
        page_lines(&clio(), &only_chats(&list)),
        ["? Something here needs a newer Alfonso."]
    );
    let list = Chats::empty()
        .with_bot("slack", json!({"agent_id": 7}))
        .read();
    let lines = page_lines(&juniper(), &only_chats(&list));
    assert!(!lines.iter().any(|line| line.contains("Slack")));
}

#[test]
fn a_service_that_cant_be_read_says_so_and_offers_nothing() {
    for broken in [
        json!({"service": "slack", "connect": "workspace", "owner_confirmed": true}),
        json!({"service": "slack", "connect": "by_magic", "owner_confirmed": true}),
        json!({"service": "slack", "connect": "workspace", "owner_confirmed": true, "workspace": {"state": "later"}}),
    ] {
        let mut chats = Chats::empty();
        *chats.service("slack") = broken;
        let list = chats.read();
        let lines = page_lines(&clio(), &only_chats(&list));
        assert!(!lines.iter().any(|line| line.starts_with("+ Slack")));
        assert!(lines.contains(&"? Slack can’t be read right now.".to_owned()));
    }
}

#[test]
fn a_state_or_a_reason_that_nobody_knows_is_a_row_that_can_only_be_removed() {
    for (state, reason) in [
        ("asleep", json!("starting")),
        ("connecting", json!("a_new_reason")),
        ("connecting", Value::Null),
        ("connected", json!("a_new_reason")),
    ] {
        let list = Chats::empty()
            .with_bot(
                "slack",
                json!({"state": state, "reason": reason, "open_url": "https://slack.com/a"}),
            )
            .with_person("slack", "waiting", "Sam", json!({}))
            .read();
        let lines = page_lines(&clio(), &only_chats(&list));
        assert_eq!(lines[0], "Slack: Needs a newer Alfonso to show its state");
        let page = crate::world::behind(&clio(), &list, "cb_slack");
        assert!(page.open.is_none() && page.this_is_me.is_none() && page.people.is_empty());
        assert_eq!(crate::world::label(&page.remove), "[Remove this bot…]");
    }
}

/// The state only repeats the reason, so the more exact one counts.
#[test]
fn a_state_and_a_reason_that_dont_fit_are_read_by_the_reason() {
    let list = Chats::empty()
        .with_state("slack", "connected", "token_refused")
        .read();
    assert_eq!(
        page_lines(&clio(), &only_chats(&list))[0],
        "Slack: Slack doesn’t take its token any more. Remove the bot and connect it again. (!)"
    );
}

#[test]
fn an_unknown_state_on_github_is_a_row_without_buttons() {
    let bot = crate::world::github(json!({"state": "later", "slug": "clio-orchard"}));
    let sources = sources(Source::Said(&bot), Source::NotOffered);
    assert_eq!(
        page_lines(&clio(), &sources),
        ["GitHub: Needs a newer Alfonso to show its state"]
    );
    let page = bot_links::github_bot(&clio(), &sources).unwrap();
    assert!(page.buttons.is_empty());
}
