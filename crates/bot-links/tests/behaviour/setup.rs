//! How far a bot is set up.

use bot_links::{Code, Device, Does, Saved, Service, Setup, Standing, label, setup, tokens, words};
use sentences::Language;
use serde_json::json;

use crate::world::{Chats, body, change, clio, fonso_on, label as button, say};

fn of(chats: &Chats, service: Service) -> Setup {
    setup(&clio(), &chats.read(), service).unwrap()
}

/// A line for each step: its mark, its title, and its button.
fn steps(setup: &Setup) -> Vec<String> {
    let words = words::setup(Language::English, setup);
    let steps = words.steps.iter().zip(&setup.steps);
    steps
        .map(|(words, step)| {
            let mark = match step.standing {
                Standing::Done => "done",
                Standing::Now => "now",
                Standing::Later => "later",
            };
            assert!(step.standing == Standing::Now || step.button.is_none());
            let button = step.button.as_ref().map(button);
            let button = button.map_or_else(String::new, |button| format!(" {button}"));
            format!("{mark}: {}{button}", say(&words.title))
        })
        .collect()
}

fn trouble(setup: &Setup) -> Option<String> {
    let words = words::setup(Language::English, setup);
    words.trouble.as_ref().map(say)
}

#[test]
fn telegram_step_by_step() {
    let fresh = Chats::empty().owner_unknown("telegram");
    let now = of(&fresh, Service::Telegram);
    assert_eq!(
        steps(&now),
        [
            "now: Make a bot in Telegram [Open BotFather]",
            "now: Paste the token [Connect (check)]",
            "later: Show that it’s you",
        ]
    );
    let Does::Open(link) = &now.steps[0].button.as_ref().unwrap().does else {
        panic!()
    };
    assert_eq!(link.as_str(), "https://t.me/BotFather");
    assert!(now.stop.is_none() && now.you.is_none() && !now.is_done);
    // The sentences of the picture.
    let words = words::setup(Language::English, &now);
    assert_eq!(say(&words.title), "Connect Telegram");
    let how: Vec<_> = words
        .steps
        .iter()
        .map(|one| say(one.how.as_ref().unwrap()))
        .collect();
    assert_eq!(
        how,
        [
            "Write “/newbot” to BotFather there and give it a name. It answers with a token.",
            "It’s kept in your vault. No Fonso can read it.",
            "Alfonso opens the chat with Clio in Telegram, and you press Start there. From then on Clio knows your messages.",
        ]
    );

    let begun = fresh.clone().with_bot("telegram", json!({}));
    assert_eq!(
        steps(&of(&begun, Service::Telegram)),
        [
            "done: Make a bot in Telegram",
            "done: Paste the token",
            "now: Show that it’s you [This is me (check)]",
        ]
    );
    let mut done = begun.with_person("telegram", "owner", "Alice", json!({"handle": "alice"}));
    done.service("telegram")["owner_confirmed"] = json!(true);
    let done = of(&done, Service::Telegram);
    assert!(done.is_done && done.stop.is_none());
    // The account that the code has confirmed stands there, with “Not me…” beside it.
    let words = words::setup(Language::English, &done);
    assert_eq!(say(&words.you.unwrap()), "From now on this is you: @alice");
    assert_eq!(button(&done.you.unwrap().buttons[0]), "[Not me…]");
}

#[test]
fn a_person_who_is_known_has_the_last_step_done_from_the_start() {
    let setup = of(&Chats::empty(), Service::Telegram);
    assert_eq!(steps(&setup)[2], "done: Show that it’s you");
    assert!(!setup.is_done);
}

#[test]
fn discord_has_a_server_before_the_code() {
    let fresh = Chats::empty().owner_unknown("discord");
    assert_eq!(
        steps(&of(&fresh, Service::Discord)),
        [
            "now: Make a bot at Discord [Open Discord]",
            "now: Paste the token [Connect (check)]",
            "later: Choose a server",
            "later: Show that it’s you",
        ]
    );
    let link = "https://discord.com/oauth2/authorize?client_id=1";
    let state = |reason: &str| json!({"state": "needs_you", "reason": reason, "open_url": link});
    let server = fresh.clone().with_bot("discord", state("not_in_a_server"));
    let setup = of(&server, Service::Discord);
    assert_eq!(
        steps(&setup)[2..],
        [
            "now: Choose a server [Choose a server]",
            "later: Show that it’s you"
        ]
    );
    assert_eq!(trouble(&setup), None, "the step says it");
    assert_eq!(button(&setup.stop.unwrap()), "[Stop setting up…]");
    // The switch belongs to the first step, so that one comes back.
    let switch = fresh
        .clone()
        .with_bot("discord", state("message_content_off"));
    let setup = of(&switch, Service::Discord);
    assert_eq!(
        steps(&setup),
        [
            "now: Make a bot at Discord [Open Discord]",
            "done: Paste the token",
            "later: Choose a server",
            "later: Show that it’s you",
        ]
    );
    assert!(
        trouble(&setup)
            .unwrap()
            .starts_with("Discord doesn’t let it read messages yet.")
    );
    let there = fresh.with_bot("discord", json!({"where": {"servers": 1}}));
    assert_eq!(
        steps(&of(&there, Service::Discord))[2..],
        [
            "done: Choose a server",
            "now: Show that it’s you [This is me (check)]"
        ]
    );
}

#[test]
fn slack_begins_with_the_workspace_and_goes_on_with_the_fonso() {
    let fresh = Chats::empty().owner_unknown("slack");
    let own = "Give Clio its own bot in the Orchard workspace";
    let workspace = of(&fresh.clone().workspace("not_connected"), Service::Slack);
    let asks_tokens = [
        "now: Make the app in Slack [Open Slack]".to_owned(),
        "now: Paste the three tokens [Connect (check)]".to_owned(),
        format!("later: {own}"),
        "later: Show that it’s you".to_owned(),
    ];
    assert_eq!(steps(&workspace), asks_tokens);
    assert_eq!(trouble(&workspace), None);
    let words = words::setup(Language::English, &workspace);
    let fields = &words.steps[1].fields;
    assert_eq!(fields.len(), tokens(Service::Slack).fields.len());
    assert!(say(&fields[2].place).contains("“connections:write”"));

    let connected = of(&fresh.clone().workspace("connected"), Service::Slack);
    assert_eq!(steps(&connected)[1], "done: Paste the three tokens");
    assert_eq!(
        steps(&connected)[2],
        format!("now: {own} [Connect (check)]")
    );
    assert_eq!(
        body(&change(connected.steps[2].button.as_ref().unwrap())),
        json!({"method": "chat_bots.connect", "params": {"service": "slack", "agent_id": "agent_clio"}})
    );

    let refused = of(&fresh.clone().workspace("token_refused"), Service::Slack);
    assert_eq!(steps(&refused), asks_tokens);
    assert_eq!(
        trouble(&refused).unwrap(),
        "Slack doesn’t take the tokens of your workspace any more. Paste new ones."
    );
    let silent = of(
        &fresh.clone().workspace("vault_unavailable"),
        Service::Slack,
    );
    assert!(silent.steps.iter().all(|step| step.button.is_none()));
    assert_eq!(
        trouble(&silent).unwrap(),
        "The Credential Vault doesn’t answer right now."
    );

    let link = "https://slack.com/oauth/v2/authorize?client_id=2";
    let waits = json!({"state": "needs_you", "reason": "approval_in_slack", "open_url": link});
    // The workspace's tokens don't matter any more for a bot that exists.
    let waits = of(
        &fresh.with_bot("slack", waits).workspace("token_refused"),
        Service::Slack,
    );
    assert_eq!(steps(&waits)[2], format!("now: {own} [Go on in Slack]"));
    let words = words::setup(Language::English, &waits);
    assert_eq!(
        say(words.steps[2].how.as_ref().unwrap()),
        "Slack still has to install it"
    );
}

/// It can be done on a phone all the same.
#[test]
fn only_a_phone_hears_that_slacks_first_step_is_easier_on_a_computer() {
    let hints = |device, chats: &Chats, service| {
        let fonso = fonso_on("agent_clio", "Clio", device);
        let setup = setup(&fonso, &chats.read(), service).unwrap();
        let words = words::setup(Language::English, &setup);
        let hints = words.steps.iter().map(|one| one.hint.as_ref().map(say));
        assert!(setup.steps[0].button.is_some() || setup.steps[0].standing == Standing::Done);
        hints.collect::<Vec<_>>()
    };
    let chats = Chats::empty().workspace("not_connected");
    let easier = Some("This is easier on a computer.".to_owned());
    let all = hints(Device::Phone, &chats, Service::Slack);
    assert_eq!(all, [easier, None, None, None]);
    for device in [Device::ItsComputer, Device::OtherComputer] {
        assert_eq!(
            hints(device, &chats, Service::Slack),
            [None, None, None, None]
        );
    }
    let done = hints(Device::Phone, &Chats::empty(), Service::Slack);
    assert_eq!(done, [None, None, None, None]);
    assert_eq!(
        hints(Device::Phone, &chats, Service::Telegram),
        [None, None, None]
    );
}

#[test]
fn the_page_is_about_the_bot_that_isnt_finished() {
    let chats = Chats::empty()
        .with_bot("discord", json!({"bot_id": "cb_1"}))
        .with_bot(
            "discord",
            json!({"bot_id": "cb_2", "state": "needs_you", "reason": "not_in_a_server"}),
        );
    let setup = of(&chats, Service::Discord);
    let stop = body(&change(&setup.stop.unwrap()));
    assert_eq!(
        stop,
        json!({"method": "chat_bots.remove", "params": {"bot_id": "cb_2"}})
    );
    let stopped = Chats::empty().with_state("telegram", "stopped", "token_refused");
    assert!(
        trouble(&of(&stopped, Service::Telegram))
            .unwrap()
            .starts_with("Telegram doesn’t take")
    );
}

/// It was set up already, so nobody connects a second one because of it.
#[test]
fn a_bot_that_is_switched_off_offers_no_second_one() {
    for (service, id) in [
        (Service::Slack, "slack"),
        (Service::Discord, "discord"),
        (Service::Telegram, "telegram"),
    ] {
        let off = Chats::empty().with_state(id, "stopped", "switched_off");
        let setup = of(&off, service);
        assert!(setup.steps.iter().all(|step| step.button.is_none()), "{id}");
        assert!(!setup.is_done, "{id}");
        assert_eq!(
            trouble(&setup).unwrap(),
            "It came back from your backup and is switched off. \
             Before you switch it on, make sure that the old computer doesn’t use it any more."
        );
        assert_eq!(button(&setup.stop.unwrap()), "[Remove this bot…]");
    }
}

/// All of its steps were done once, so only the state of the bot says that it doesn't work.
#[test]
fn a_bot_that_stopped_is_never_done() {
    for reason in ["token_refused", "token_missing", "a_new_reason"] {
        for id in ["slack", "telegram"] {
            let service = if id == "slack" {
                Service::Slack
            } else {
                Service::Telegram
            };
            let stopped = Chats::empty().with_state(id, "stopped", reason);
            assert!(!of(&stopped, service).is_done, "{id}: {reason}");
        }
    }
}

#[test]
fn a_service_that_isnt_offered_has_no_setup() {
    let mut chats = Chats::empty();
    chats.0["services"].as_array_mut().unwrap().clear();
    assert!(setup(&clio(), &chats.read(), Service::Telegram).is_none());
    // One that was begun can still be stopped.
    let begun = chats.with_state("telegram", "connecting", "starting");
    assert!(of(&begun, Service::Telegram).stop.is_some());
}

#[test]
fn the_vault_hears_its_own_names() {
    let form = |service| (tokens(service).provider, tokens(service).fields);
    assert_eq!(
        form(Service::Telegram),
        ("telegram-bot", &["bot_token"][..])
    );
    assert_eq!(form(Service::Discord), ("discord-bot", &["bot_token"][..]));
    assert_eq!(
        form(Service::Slack),
        ("slack-bot", &["user_token", "bot_token", "app_token"][..])
    );
}

#[test]
fn a_label_is_plain_and_free() {
    let telegram = |name: &str, taken: &[&str]| label(Service::Telegram, name, taken);
    assert_eq!(telegram("Clio", &[]), "clio");
    assert_eq!(telegram("Clio", &["CLIO", "clio-2"]), "clio-3");
    assert_eq!(telegram("  Émile  Été ", &[]), "emile-ete");
    assert_eq!(telegram("Işıl", &[]), "isil");
    assert_eq!(telegram("../v1.2_beta/..", &[]), "v1.2_beta");
    assert_eq!(telegram("Clio 小明", &[]), "clio");
    assert_eq!(telegram("7", &[]), "7");
    for none in ["", "小明", "…", "._-", "\u{202e}"] {
        assert_eq!(telegram(none, &[]), "telegram-1", "{none:?}");
    }
    assert_eq!(
        telegram("小明", &["telegram-1", "telegram-2"]),
        "telegram-3"
    );
    let long = "a".repeat(100);
    assert_eq!(telegram(&long, &[]).len(), 64);
    let second = telegram(&long, &[&telegram(&long, &[])]);
    assert_eq!((second.len(), second.ends_with("a-2")), (64, true));
    let odd: String = (0..0x3000).filter_map(char::from_u32).collect();
    for start in 0..64 {
        let name: String = odd.chars().skip(start * 180).take(60).collect();
        let label = telegram(&name, &[]);
        assert!((1..=64).contains(&label.len()));
        let fits = |byte: u8| byte.is_ascii_alphanumeric() || b"._-".contains(&byte);
        assert!(label.bytes().all(fits), "{label}");
    }
}

#[test]
fn the_pasted_tokens_go_on_under_a_label() {
    let saved = || Saved::new("cred_1", Some("inc_1"));
    let paste = |service, chats: Chats| {
        let setup = of(&chats, service);
        let Does::Save(tokens) = &setup.steps[1].button.as_ref().unwrap().does else {
            panic!()
        };
        (tokens.label(&["clio"]), body(&tokens.connect(saved())))
    };
    let (label, sent) = paste(Service::Telegram, Chats::empty());
    assert_eq!(label, "clio-2");
    assert_eq!(
        sent,
        json!({"method": "chat_bots.connect", "params": {"service": "telegram", "agent_id": "agent_clio", "credential": "cred_1"}})
    );
    // Those of a workspace belong to no Fonso.
    let (label, sent) = paste(Service::Slack, Chats::empty().workspace("not_connected"));
    assert_eq!(label, "slack-1");
    assert_eq!(
        sent,
        json!({"method": "chat_bots.connect", "params": {"service": "slack", "credential": "cred_1"}})
    );
}

fn code(answer: serde_json::Value, now: i64) -> Option<Code> {
    let chats = Chats::empty()
        .with_bot("slack", json!({}))
        .owner_unknown("slack");
    let setup = of(&chats, Service::Slack);
    let link_me = change(setup.steps[3].button.as_ref().unwrap());
    assert_eq!(
        body(&link_me),
        json!({"method": "chat_people.link_me", "params": {"bot_id": "cb_slack"}})
    );
    link_me.answered(answer.to_string().as_bytes(), now).code
}

/// The time of day on the two computers can differ by hours, so only the length counts.
#[test]
fn a_code_ends_on_the_apps_steady_clock() {
    let answer = json!({"code": "K7M2QX", "expires_at_ms": 1, "expires_in_ms": 600_000});
    let code = code(answer, 5_000).unwrap();
    assert_eq!((code.as_str(), code.until), ("K7M2QX", 605_000));
    assert!(code.is_good(604_999) && !code.is_good(605_000));
    assert!(code.open.is_none());
    let words = words::code(Language::English, &code, &clio(), Service::Slack);
    assert_eq!(
        say(&words.how),
        "Write this code to Clio on Slack, in a direct message."
    );
    assert_eq!(say(&words.until), "It’s good for <left until 605000>.");
}

#[test]
fn a_code_that_cant_be_read_isnt_shown() {
    for answer in [
        json!({"expires_in_ms": 5}),
        json!({"code": "K7M2QX"}),
        json!({"code": "K7M2QX", "expires_in_ms": 0}),
        json!({"code": "K7 \n M2QX", "expires_in_ms": 5}),
        json!({"code": "x".repeat(65), "expires_in_ms": 5}),
    ] {
        assert!(code(answer.clone(), 0).is_none(), "{answer}");
    }
    let bad = json!({"code": "K7", "expires_in_ms": 5, "open_url": "https://evil.example/"});
    assert!(code(bad, 0).unwrap().open.is_none());
}
