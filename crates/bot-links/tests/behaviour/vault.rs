//! The tokens, as the vault itself has recorded them.

use bot_links::{Service, Then, chats::List, setup, tokens, words};
use sentences::{Language, text};
use serde_json::Value;

use crate::world::{Chats, clio};

fn recorded(file: &str) -> Value {
    serde_json::from_str(file).unwrap()
}

fn answer(of: &Value) -> Vec<u8> {
    of["body"].to_string().into_bytes()
}

#[test]
fn the_form_is_the_one_that_the_vault_has() {
    let all = recorded(include_str!(
        "../../fixtures/chat-bot-key-v1-pretag/desktop.json"
    ));
    for service in Service::ALL {
        let form = tokens(service);
        let described = &all["connect.describe"]["providers"][form.provider];
        let fields: Vec<&str> = described["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| field["name"].as_str().unwrap())
            .collect();
        assert_eq!(fields, form.fields);
        assert_eq!(
            all["providers"][form.provider]["connectors.list"]["category"],
            "chat_bot"
        );
    }
}

/// The change that takes back what was saved for Telegram, as the phone and the computer get it after `token_refused`.
fn take_back(id: &str, incarnation: &str) -> bot_links::Change {
    let list: List = Chats::empty().read();
    let page = setup(&clio(), &list, Service::Telegram).unwrap();
    let pasted = page
        .steps
        .iter()
        .flat_map(|step| &step.button)
        .find_map(|button| match &button.does {
            bot_links::Does::Save(tokens) => Some(tokens.clone()),
            _ => None,
        })
        .unwrap();
    let saved = bot_links::Saved::new(id, Some(incarnation));
    let after = pasted.connect(saved).refused("token_refused");
    after.take_back.unwrap()
}

#[test]
fn a_token_is_taken_back_once_and_the_second_time_it_isnt_there() {
    let computer = recorded(include_str!(
        "../../fixtures/chat-bot-key-v1-pretag/desktop-take-back.json"
    ));
    let phone = recorded(include_str!(
        "../../fixtures/chat-bot-key-v1-pretag/phone-take-back.json"
    ));
    for (params, done, again) in [
        (&computer["params"], &computer["reply"], &computer["repeat"]),
        (
            &phone["remove"]["params"],
            &phone["remove"],
            &phone["repeat"],
        ),
    ] {
        let change = take_back(
            params["id"].as_str().unwrap(),
            params["incarnation"].as_str().unwrap(),
        );
        let body: Value = serde_json::from_str(&change.request().body).unwrap();
        assert_eq!(&body["params"], params);

        let after = change.answered(&answer(done), 0);
        assert!(words::after(Language::English, &after).is_empty());
        assert_eq!(after.then, Then::Nothing);

        // The refusal stands inside of `result` there. Read as an answer that says nothing, it would only be a maybe.
        let after = change.answered(&answer(again), 0);
        let said: Vec<String> = words::after(Language::English, &after)
            .iter()
            .map(text)
            .collect();
        assert_eq!(
            said,
            ["The token that wasn’t taken is still in Sign-ins & keys."]
        );
    }
}
