//! Chat Bots' own recordings of its operations, in `fixtures/bot-links-v1`.

use std::collections::BTreeSet;

use bot_links::{Change, Device, Does, Saved, Service, Then, Tokens, chats::List, setup, words};
use sentences::Language;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::world::{behind, body, change, clock, find, fonso_on, only_chats, page_lines, say};

const SAMPLES: &str = include_str!("../../fixtures/bot-links-v1/operations.json");

fn sample(name: &str) -> Value {
    let all: Value = serde_json::from_str(SAMPLES).unwrap();
    let all = all["samples"].as_array().unwrap();
    let found = all.iter().find(|one| one["name"] == name);
    found.unwrap_or_else(|| panic!("no sample {name}")).clone()
}

fn reply(name: &str) -> Vec<u8> {
    sample(name)["reply"]["body"].to_string().into_bytes()
}

fn list(name: &str) -> List {
    List::read(&reply(name)).unwrap()
}

fn cedar() -> bot_links::Fonso {
    fonso_on("agent_cedar", "Cedar", Device::ItsComputer)
}

fn clio() -> bot_links::Fonso {
    fonso_on("agent_clio", "Clio", Device::ItsComputer)
}

fn tokens_of(fonso: &bot_links::Fonso, list: &List, service: Service) -> Tokens {
    let page = setup(fonso, list, service).unwrap();
    let buttons = page.steps.iter().flat_map(|step| &step.button);
    let found = buttons.into_iter().find_map(|button| match &button.does {
        Does::Save(tokens) => Some(tokens.clone()),
        _ => None,
    });
    found.unwrap()
}

/// The change asks for exactly what was recorded, and its answer is understood.
fn plays(name: &str, change: &Change) -> bot_links::After {
    assert_eq!(body(change), sample(name)["request"], "{name}");
    let after = change.answered(&reply(name), 1_000);
    assert_eq!(after.then, Then::Read, "{name}");
    assert!(after.again.is_none(), "{name}");
    after
}

/// A button of the person in the recorded list, on the page of a Fonso's bot.
fn of_person(fonso: &bot_links::Fonso, list: &List, bot: &str, name: &str, wanted: &str) -> Change {
    let page = behind(fonso, list, bot);
    let words = words::bot(Language::English, &page, &clock());
    let at = words
        .people
        .iter()
        .position(|one| say(&one.name).contains(name));
    let row = &page.people[at.unwrap_or_else(|| panic!("{name} isn't there"))];
    change(find(row.buttons.iter().chain(&row.more), wanted))
}

#[test]
fn the_recordings_are_unchanged() {
    let sums = include_str!("../../fixtures/bot-links-v1/SHA256SUMS");
    let sum = hex::encode(Sha256::digest(SAMPLES));
    assert!(sums.contains(&format!("{sum}  operations.json")));
}

fn page_of(name: &str, id: &str, called: &str) -> Vec<String> {
    page_lines(
        &fonso_on(id, called, Device::ItsComputer),
        &only_chats(&list(name)),
    )
}

#[test]
fn the_page_of_a_fonso_says_what_was_recorded() {
    let slack = "+ Slack: Cedar answers in your workspace when somebody mentions it | [Connect…]";
    let discord = "+ Discord: Cedar answers on a server when somebody mentions it | [Connect…]";
    let telegram = "+ Telegram: Cedar answers when you write to its bot | [Connect…]";
    assert_eq!(
        page_of("empty", "agent_cedar", "Cedar"),
        [slack, discord, telegram]
    );
    assert_eq!(
        page_of("all_states_and_roles", "agent_cedar", "Cedar"),
        [
            "Discord: Discord doesn’t let it read messages yet. Switch on “Message Content Intent” on the page of the bot. (!)",
            "Discord: It isn’t on a server yet (!)",
            "Discord: Connected | Show that it’s you (!)",
            "Telegram: Another program uses the same token. Once that one ends, the bot connects by itself.",
            "Telegram: Its Fonso isn’t here any more. (!)",
            "Telegram: Its token isn’t in your vault any more. Remove the bot and connect it again. (!)",
            "Telegram: The connection to Telegram broke off. It’s being connected again.",
            "Telegram: Telegram doesn’t take its token any more. Remove the bot and connect it again. (!)",
            "Telegram: It’s being connected",
            "Telegram: It isn’t running any more. If it doesn’t start again by itself, remove the bot and connect it again. (!)",
            "Telegram: Telegram can’t be reached right now. The bot connects by itself as soon as it can.",
            "Telegram: The Credential Vault doesn’t answer right now. The bot connects by itself as soon as it does.",
            slack,
        ]
    );
    // One bot still has the technical name that it got on the command line. It stands nowhere.
    let clio = page_of("all_states_and_roles", "agent_clio", "Cedar");
    assert_eq!(
        clio,
        [
            "Discord: It’s being connected | 1 person waits for your yes (!)",
            "Telegram: @juniper_bot · only you can write to it",
            slack,
        ]
    );
    // After “Ignore” nobody waits any more.
    let clio = page_of("allowed_and_ignored", "agent_clio", "Cedar");
    assert_eq!(clio[0], "Discord: It’s being connected");
    let oak = page_of("all_states_and_roles", "agent_oak", "Cedar");
    assert_eq!(
        oak[0],
        "Slack: Slack may have made the app already. Look for it in Slack and delete it there. Then remove this bot and connect it \
         again. (!)"
    );
    let elm = page_of("all_states_and_roles", "agent_elm", "Cedar");
    assert_eq!(
        elm[0],
        "Slack: Its app in Slack was deleted. Remove the bot and connect it again. (!)"
    );
    let waits = "Slack: Slack still has to install it (!)";
    for (name, id) in [
        ("all_states_and_roles", "agent_pine"),
        ("slack_pending", "agent_fixture"),
    ] {
        assert_eq!(page_of(name, id, "Cedar"), [waits, discord, telegram]);
    }
}

#[test]
fn the_same_person_is_allowed_for_one_fonso_and_waits_for_another() {
    let rows = |name: &str, fonso: &bot_links::Fonso, bot: &str| -> Vec<String> {
        let page = behind(fonso, &list(name), bot);
        let words = words::bot(Language::English, &page, &clock());
        let names = words.people.iter().chain(&words.ignored_people);
        names.map(|one| say(&one.name)).collect()
    };
    let (maple, clios) = ("cb_000000000002", "cb_00000000000e");
    let all = "all_states_and_roles";
    assert_eq!(rows(all, &cedar(), maple), ["Sam Ortiz", "@max · Max"]);
    assert_eq!(
        rows(all, &clio(), clios),
        ["@sam · Sam Ortiz", "@max · Max"]
    );
    // Ignored for everybody, and still allowed for Cedar.
    let after = "allowed_and_ignored";
    assert_eq!(rows(after, &cedar(), maple), ["Sam Ortiz", "@max · Max"]);
    let page = behind(&clio(), &list(after), clios);
    assert!(page.people.is_empty());
    assert_eq!(page.ignored.len(), 2);
}

#[test]
fn every_change_asks_for_what_was_recorded() {
    let empty = list("empty");
    let all = list("all_states_and_roles");
    for (name, service, saved) in [
        ("telegram_connect", Service::Telegram, "apikey:juniper"),
        ("discord_connect", Service::Discord, "apikey:maple"),
        ("connect_workspace", Service::Slack, "apikey:oak-manager"),
    ] {
        plays(
            name,
            &tokens_of(&cedar(), &empty, service).connect(Saved::new(saved, None)),
        );
    }
    let juniper = "cb_000000000001";
    let maple = "cb_000000000002";
    let before = String::from_utf8(reply("all_states_and_roles")).unwrap();
    let unknown = before.replace("\"owner_confirmed\":true", "\"owner_confirmed\":false");
    let unknown = List::read(unknown.as_bytes()).unwrap();
    let me = |fonso: &bot_links::Fonso, bot: &str| {
        change(behind(fonso, &unknown, bot).this_is_me.as_ref().unwrap())
    };
    let code = plays("link_me_telegram", &me(&clio(), juniper))
        .code
        .unwrap();
    assert_eq!(code.as_str(), "CK-0101010101");
    assert_eq!(
        code.open.unwrap().as_str(),
        "https://t.me/juniper_bot?start=CK-0101010101"
    );
    assert_eq!(code.until, 601_000);
    let code = plays("link_me_discord", &me(&cedar(), maple)).code.unwrap();
    assert!(code.open.is_none());

    // Before, the bot was Cedar's.
    let mut was: Value = serde_json::from_slice(&reply("all_states_and_roles")).unwrap();
    for one in was["bots"].as_array_mut().unwrap() {
        if one["bot_id"] == juniper {
            one["agent_id"] = json!("agent_cedar");
        }
    }
    let was = List::read(was.to_string().as_bytes()).unwrap();
    let give = behind(&cedar(), &was, juniper).give_to(&clio()).unwrap();
    plays("set_agent", &change(&give.yes));

    let gone = plays(
        "remove_telegram",
        &change(&behind(&clio(), &all, juniper).remove),
    );
    assert_eq!(gone.delete.unwrap().as_str(), "apikey:juniper");
    plays(
        "remove_person_for_agent",
        &of_person(&cedar(), &all, maple, "Sam", "Remove"),
    );
    plays(
        "ignore_while_allowed",
        &of_person(&clio(), &all, "cb_00000000000e", "Sam", "Ignore"),
    );
    assert!(change(&behind(&cedar(), &all, maple).remove).stands_in(&empty));
}

#[test]
fn whoever_is_let_in_goes_out_as_recorded() {
    // The lists from before these two presses weren't recorded, so here both still wait.
    let waits = |id: &str, agent: &str| {
        let mut all: Value = serde_json::from_slice(&reply("all_states_and_roles")).unwrap();
        let people = all["people"].as_array_mut().unwrap();
        people.retain(|one| one["person_id"] != id || one["role"] == "allowed");
        let one = people.iter_mut().find(|one| one["person_id"] == id);
        let one = one.unwrap().as_object_mut().unwrap();
        one.remove("all");
        one.insert("role".into(), json!("waiting"));
        one.insert("fonsos".into(), json!([agent]));
        List::read(all.to_string().as_bytes()).unwrap()
    };
    let list = waits("cp_fixture_sam", "agent_cedar");
    let allow = of_person(&cedar(), &list, "cb_000000000002", "Sam", "Allow for Cedar");
    plays("allow", &allow);
    assert!(allow.asks_check());
    let pine = fonso_on("agent_pine", "Pine", Device::ItsComputer);
    let list = waits("cp_ada", "agent_pine");
    let allow = of_person(
        &pine,
        &list,
        "cb_000000000011",
        "Ada",
        "Allow for all my Fonsos on Slack",
    );
    plays("allow_all", &allow);
    assert!(allow.asks_check());
}

#[test]
fn a_refusal_is_never_taken_for_an_answer() {
    let all: Value = serde_json::from_str(SAMPLES).unwrap();
    let list = list("all_states_and_roles");
    let allow = of_person(&clio(), &list, "cb_00000000000e", "Sam", "Allow for Clio");
    let mut codes = BTreeSet::new();
    let mut sentences = BTreeSet::new();
    for one in all["samples"].as_array().unwrap() {
        if one["reply"]["frame"] != "error" {
            continue;
        }
        let error = &one["reply"]["body"];
        let code = error["code"].as_str().unwrap();
        // An app can hand in the body as it came, or only the code.
        let after = allow.answered(error.to_string().as_bytes(), 0);
        assert_eq!(after, allow.refused(code), "{code}");
        assert!(List::read(error.to_string().as_bytes()).is_none());
        codes.insert(code.to_owned());
        sentences.insert(say(&words::after(Language::English, &after)[0]));
    }
    assert_eq!(codes.len(), 15);
    assert_eq!(sentences.len(), 15);
}
