//! The answers of Chat Bots, written by hand from its contract, in `fixtures/chat-bots-by-hand`. They are for what the service's own
//! recordings in `chats_recorded.rs` don't have yet.
//!
//! The first two tests are the picture that the person has approved.

use bot_links::{Service, Source, chats::List, setup, words};
use sentences::Language;
use serde_json::{Value, json};

use crate::world::{
    behind, change, clio, clock, find, fonso_on, github, juniper, label, page_lines, say, sources,
};

fn answer(name: &str) -> String {
    let path = format!(
        "{}/fixtures/chat-bots-by-hand/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path).unwrap()
}

fn list() -> List {
    List::read(answer("list").as_bytes()).unwrap()
}

#[test]
fn the_page_reads_as_in_the_picture() {
    let bot =
        github(json!({"state": "ready", "slug": "clio-orchard", "repositories": ["orchard/shop"]}));
    let list = list();
    let sources = sources(Source::Said(&bot), Source::Said(&list));
    assert_eq!(
        page_lines(&clio(), &sources),
        [
            "GitHub: Writes as clio-orchard in 1 repository",
            "Slack: Clio in the Orchard workspace | 1 person waits for your yes (!)",
            "Telegram: @clio_orders_bot · only you can write to it",
            "+ Discord: Clio answers on a server when somebody mentions it | [Connect…]",
        ]
    );
    let page = bot_links::page(&clio(), &sources);
    assert_eq!(page.count, Some(3));
    let words = words::page(Language::English, &page);
    assert_eq!(say(&words.title), "Bot links");
    assert_eq!(say(&words.not_linked.unwrap()), "Not linked yet");
    assert_eq!(
        say(&words.below),
        "A bot has a name of its own. With a plugin, Clio works in your name."
    );
}

#[test]
fn the_page_behind_slack_reads_as_in_the_picture() {
    let page = behind(&clio(), &list(), "cb_slack_clio");
    let words = words::bot(Language::English, &page, &clock());
    assert_eq!(say(&words.says), "Clio in the Orchard workspace");
    assert_eq!(say(&words.state.unwrap()), "Connected");
    assert_eq!(label(&page.open.unwrap()), "[Open Slack]");
    assert_eq!(
        say(&words.heading.unwrap()),
        "Who can write to Clio on Slack"
    );
    assert!(words.above.is_empty() && words.ignored.is_none() && page.this_is_me.is_none());
    let rows: Vec<_> = words
        .people
        .iter()
        .zip(&page.people)
        .map(|(words, row)| {
            let buttons: Vec<_> = row.buttons.iter().map(label).collect();
            (say(&words.name), say(&words.says), buttons.join(" "))
        })
        .collect();
    let row = |name: &str, says: &str, buttons: &str| {
        (name.to_owned(), says.to_owned(), buttons.to_owned())
    };
    assert_eq!(
        rows,
        [
            row(
                "Ada, you",
                "Clio takes what you write there as work from you. Your yes counts only in Alfonso.",
                "[Not me…]"
            ),
            // Who waits stands before the allowed ones, and with the handle before the name. The approved picture had both the other way round.
            row(
                "@sam_o · Sam Ortiz",
                "Wrote to Clio today and waits",
                "[Ignore] [Allow for Clio (check)]"
            ),
            row(
                "Lin Park",
                "Allowed since <day of 1798448340000>",
                "[Remove]"
            ),
        ]
    );
    assert_eq!(
        say(&words.below.unwrap()),
        "Clio answers everybody else: “Only people that my owner allows can ask me.” \
         What needs your approval is never answered on Slack, only in Alfonso."
    );
    assert_eq!(label(&page.remove), "[Remove this bot…]");
}

#[test]
fn a_setup_that_was_begun_stands_on_the_page_of_its_fonso() {
    let list = list();
    let cedar = fonso_on("agent_cedar", "Cedar", bot_links::Device::Phone);
    let page = |fonso: &bot_links::Fonso| page_lines(fonso, &crate::world::only_chats(&list));
    assert_eq!(page(&juniper())[0], "Discord: It isn’t on a server yet (!)");
    assert_eq!(page(&cedar)[0], "Slack: Slack still has to install it (!)");
    let steps = setup(&cedar, &list, Service::Slack).unwrap().steps;
    assert_eq!(label(steps[2].button.as_ref().unwrap()), "[Go on in Slack]");
}

#[test]
fn every_answer_to_a_change_is_understood() {
    let all: Value = serde_json::from_str(&answer("changes")).unwrap();
    let after = |change: &bot_links::Change, name: &str| {
        let after = change.answered(all[name].to_string().as_bytes(), 1_000);
        assert_eq!(after.then, bot_links::Then::Read, "{name}");
        assert!(after.again.is_none(), "{name}");
        after
    };
    let list = list();
    let telegram = behind(&clio(), &list, "cb_telegram_clio");
    let slack = behind(&clio(), &list, "cb_slack_clio");
    let gone = after(&change(&telegram.remove), "remove_bot");
    assert_eq!(gone.delete.unwrap().as_str(), "cred_telegram_clio");
    assert!(
        after(&change(&slack.remove), "remove_bot_of_slack")
            .delete
            .is_none()
    );
    let allow = change(find(&slack.people[1].buttons, "Allow for Clio"));
    assert!(words::after(Language::English, &after(&allow, "allow")).is_empty());
    let give = telegram.give_to(&juniper()).unwrap();
    after(&change(&give.yes), "set_agent");
    let take_away = change(find(&slack.people[2].buttons, "Remove"));
    let words = |name| {
        let after = after(&take_away, name);
        words::after(Language::English, &after)
            .iter()
            .map(say)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words("remove_person"),
        ["What a Fonso has already started goes on."]
    );
    assert_eq!(
        words("remove_person_later"),
        [
            "Can’t write to Clio any more. What’s stored about Lin Park is deleted as soon as possible.",
            "What a Fonso has already started goes on.",
        ]
    );
    // Each refusal of the contract has a sentence of its own.
    let refusals = all["refusals"].as_array().unwrap();
    let says = |code: &str| {
        let after = allow.refused(code);
        say(&words::after(Language::English, &after)[0])
    };
    let sentences: std::collections::BTreeSet<_> = refusals
        .iter()
        .map(|code| says(code.as_str().unwrap()))
        .chain([says("a_new_code")])
        .collect();
    assert_eq!(sentences.len(), refusals.len() + 1);
    assert_eq!(refusals.len(), 15);
}
