//! What stands behind a row: the buttons, and who can write to the Fonso.

use bot_links::{BotPage, Device, Does, chats::List, words};
use sentences::Language;
use serde_json::{Value, json};

use crate::world::{
    Chats, DAY, NOW, behind, body, change, clio, clock, find, fonso_on, juniper, label, say,
};

fn slack() -> Chats {
    Chats::empty().with_bot("slack", json!({}))
}

fn page(chats: &Chats) -> BotPage {
    behind(&clio(), &chats.read(), "cb_slack")
}

/// A line for each person: the name, what stands below, and the buttons, with those behind the menu in brackets.
fn people(chats: &Chats) -> Vec<String> {
    let page = page(chats);
    let words = words::bot(Language::English, &page, &clock());
    let rows = words.people.iter().zip(&page.people);
    rows.map(|(words, row)| {
        let mut line = format!("{}: {}", say(&words.name), say(&words.says));
        for warning in &words.warnings {
            line += &format!(" ! {}", say(warning));
        }
        for button in &row.buttons {
            line += &format!(" {}", label(button));
        }
        for button in &row.more {
            line += &format!(" ({})", label(button));
        }
        line
    })
    .collect()
}

fn names(chats: &Chats) -> Vec<String> {
    let all = people(chats);
    all.iter()
        .map(|line| line.split_once(": ").unwrap().0.to_owned())
        .collect()
}

#[test]
fn the_person_first_then_who_waits_then_the_allowed_by_name() {
    let days_ago = |days: i64| json!({"since_ms": NOW - days * DAY});
    let chats = slack()
        .with_person("slack", "allowed", "zoe", json!({}))
        .with_person("slack", "allowed", "Émile", json!({}))
        .with_person("slack", "allowed", "Frank", json!({"all": true}))
        .with_person("slack", "waiting", "Old", days_ago(5))
        .with_person("slack", "waiting", "Undated", json!({"since_ms": 0}))
        .with_person("slack", "waiting", "New", days_ago(1))
        .with_person("slack", "owner", "Ada", json!({"fonsos": null}))
        .with_person(
            "slack",
            "allowed",
            "Other",
            json!({"fonsos": ["agent_juniper"]}),
        )
        .with_person("discord", "allowed", "Elsewhere", json!({}));
    assert_eq!(
        names(&chats),
        ["Ada, you", "New", "Old", "Undated", "Émile", "Frank", "zoe"]
    );
}

#[test]
fn ignored_people_are_a_number_that_opens() {
    let chats = slack()
        .with_person("slack", "ignored", "Max", json!({"fonsos": null}))
        .with_person("slack", "ignored", "Kim", json!({"fonsos": ["agent_clio"]}))
        .with_person(
            "slack",
            "ignored",
            "Ben",
            json!({"fonsos": ["agent_juniper"]}),
        );
    let page = page(&chats);
    assert!(page.people.is_empty());
    let words = words::bot(Language::English, &page, &clock());
    assert_eq!(say(&words.ignored.unwrap()), "2 people are ignored");
    assert_eq!(say(&words.ignored_people[0].says), "Ignored");
    // They can be found again and allowed.
    let buttons = &page.ignored[0].buttons;
    assert_eq!(label(&buttons[0]), "[Allow for Clio (check)]");
}

#[test]
fn a_handle_stands_before_the_name_of_somebody_who_waits() {
    let chats = slack()
        .with_person(
            "slack",
            "waiting",
            "Sam Ortiz",
            json!({"handle": "sam_o", "since_ms": NOW}),
        )
        .with_person("slack", "waiting", "Kim", json!({"since_ms": NOW - DAY}))
        .with_person(
            "slack",
            "allowed",
            "Lin Park",
            json!({"handle": "lin", "since_ms": 0}),
        );
    assert_eq!(
        people(&chats),
        [
            "@sam_o · Sam Ortiz: Wrote to Clio today and waits [Ignore] [Allow for Clio (check)] \
             ([Allow for all my Fonsos on Slack])",
            "Kim: Wrote to Clio yesterday and waits ! Anybody can take this name. [Ignore] \
             [Allow for Clio (check)] ([Allow for all my Fonsos on Slack])",
            "Lin Park: Allowed [Remove] ([Allow for all my Fonsos on Slack])",
        ]
    );
    let page = page(&chats);
    let words = words::bot(Language::English, &page, &clock());
    assert_eq!(say(words.people[2].handle.as_ref().unwrap()), "@lin");
    assert!(words.people[0].handle.is_none());
}

/// Slack sends the name a moment after the message, and nobody should allow somebody whose name they can't read.
#[test]
fn somebody_without_a_name_cant_be_allowed_yet() {
    let waits = slack().with_person("slack", "waiting", "Sam", json!({"since_ms": NOW}));
    let with = |role: &str, name: Value, handle: Value| {
        let mut chats = waits.clone();
        let person = chats.person("cp_Sam");
        person["role"] = json!(role);
        person["handle"] = handle;
        match name {
            Value::Null => person.as_object_mut().unwrap().remove("name"),
            name => person.as_object_mut().unwrap().insert("name".into(), name),
        };
        chats
    };
    for name in [
        Value::Null,
        json!(""),
        json!(" "),
        json!("\u{200b}\u{2800}\u{202e}"),
    ] {
        let line = "Somebody on Slack: Wrote to Clio today and waits [Ignore]";
        let nobody = with("waiting", name.clone(), Value::Null);
        assert_eq!(people(&nobody), [line], "{name}");
        let handle = with("waiting", name.clone(), json!("sam_o"));
        assert_eq!(people(&handle), [format!("@sam_o · {line}")], "{name}");
        // Nothing was unreadable, so nothing is said about it.
        let words = words::bot(Language::English, &page(&nobody), &clock());
        assert!(words.above.is_empty(), "{name}");

        let page = page(&with("ignored", name.clone(), Value::Null));
        let words = words::bot(Language::English, &page, &clock());
        assert_eq!(say(&words.ignored_people[0].name), "Somebody on Slack");
        let row = &page.ignored[0];
        assert!(row.buttons.is_empty() && row.more.is_empty(), "{name}");

        // Somebody who can write to the Fonso already keeps the other words and can be taken away.
        assert_eq!(
            people(&with("allowed", name.clone(), Value::Null)),
            [format!(
                "Somebody without a visible name: Allowed since <day of {NOW}> [Remove]"
            )],
            "{name}"
        );
        assert_eq!(
            names(&with("owner", name.clone(), Value::Null)),
            ["You"],
            "{name}"
        );
    }
    // The next list has the name, and the buttons are there. They allow exactly this name.
    let named = with("waiting", json!("Sam Ortiz"), json!("sam_o"));
    assert_eq!(
        people(&named),
        [
            "@sam_o · Sam Ortiz: Wrote to Clio today and waits [Ignore] [Allow for Clio (check)] \
             ([Allow for all my Fonsos on Slack])"
        ]
    );
    let allow = change(&page(&named).people[0].buttons[1]);
    assert_eq!(
        body(&allow)["params"]["shown"],
        json!({"name": "Sam Ortiz", "handle": "sam_o"})
    );
    // Something that is no name at all still makes the entry one that can't be read.
    assert!(people(&with("waiting", json!(7), Value::Null)).is_empty());
}

#[test]
fn a_day_stands_there_only_if_it_has_been() {
    let wrote = |since: i64| {
        let chats = slack().with_person("slack", "waiting", "Kim", json!({"since_ms": since}));
        people(&chats)[0].split(" ! ").next().unwrap().to_owned()
    };
    // 07:53 UTC, so today began less than eight hours ago.
    assert_eq!(
        wrote(NOW - 7 * 3_600_000),
        "Kim: Wrote to Clio today and waits"
    );
    assert_eq!(
        wrote(NOW - 9 * 3_600_000),
        "Kim: Wrote to Clio yesterday and waits"
    );
    let day = NOW - 3 * DAY;
    assert_eq!(
        wrote(day),
        format!("Kim: Wrote to Clio on <day of {day}> and waits")
    );
    for odd in [0, -5, NOW + 3 * DAY] {
        assert_eq!(wrote(odd), "Kim: Wrote to Clio and waits");
    }
}

#[test]
fn somebody_from_another_company_is_marked_in_every_role() {
    for role in ["waiting", "allowed"] {
        let more = json!({"handle": "sam", "other_workspace": true});
        let chats = slack().with_person("slack", role, "Sam", more);
        assert!(
            people(&chats)[0].contains(" ! From another company’s Slack "),
            "{role}"
        );
    }
}

/// It's only said where the service says it, too. And no page ever says that an approval can be given in a chat.
#[test]
fn what_the_person_writes_there_counts_only_if_the_service_says_so() {
    let owner = |requests: Value| {
        let mut chats = slack().with_person("slack", "owner", "Ada", json!({}));
        chats.service("slack")["owner_requests"] = requests;
        people(&chats)[0].clone()
    };
    assert_eq!(
        owner(json!(true)),
        "Ada, you: Clio takes what you write there as work from you. Your yes counts only in Alfonso. [Not me…]"
    );
    let careful = "Ada, you: Clio sees that they’re from you. [Not me…]";
    assert_eq!(owner(json!(false)), careful);
    assert_eq!(owner(Value::Null), careful);
}

#[test]
fn only_the_owner_can_ask_says_so_above_the_people() {
    let mut chats = slack().with_person("slack", "waiting", "Sam", json!({"handle": "sam"}));
    chats.0["who_can_ask"] = json!("owner");
    let page = page(&chats);
    let words = words::bot(Language::English, &page, &clock());
    let above: Vec<_> = words.above.iter().map(say).collect();
    assert_eq!(
        above,
        ["Only you can ask Clio right now, whoever is allowed here."]
    );
    find(&page.people[0].buttons, "Allow for Clio");
}

#[test]
fn a_bot_that_doesnt_know_the_person_asks_for_it() {
    let chats = slack().owner_unknown("slack");
    let page = page(&chats);
    let words = words::bot(Language::English, &page, &clock());
    assert_eq!(
        label(page.this_is_me.as_ref().unwrap()),
        "[This is me (check)]"
    );
    assert_eq!(say(&words.above[0]), "Nobody can write to Clio there yet.");
    let allowed = chats
        .clone()
        .with_person("slack", "allowed", "Sam", json!({}));
    let page = self::page(&allowed);
    assert!(page.this_is_me.is_some());
    assert!(
        words::bot(Language::English, &page, &clock())
            .above
            .is_empty()
    );
    // Then the allowed ones don't count, and the person isn't known: nobody is left.
    let mut only_owner = allowed.clone();
    only_owner.0["who_can_ask"] = json!("owner");
    let words = words::bot(Language::English, &self::page(&only_owner), &clock());
    let above: Vec<_> = words.above.iter().map(say).collect();
    assert_eq!(above, ["Nobody can write to Clio there yet."]);
    // Somebody who can't be read may be allowed.
    let hidden = chats.with_person("slack", "helper", "Sam", json!({}));
    let words = words::bot(Language::English, &self::page(&hidden), &clock());
    assert_eq!(
        say(&words.above[0]),
        "Something here needs a newer Alfonso."
    );
    // It can't hear a code before it's connected.
    let starting = Chats::empty()
        .with_state("slack", "connecting", "starting")
        .owner_unknown("slack");
    assert!(self::page(&starting).this_is_me.is_none());
}

#[test]
fn somebody_who_cant_be_read_is_told() {
    let chats = slack().with_person("slack", "helper", "Sam", json!({}));
    let words = words::bot(Language::English, &page(&chats), &clock());
    assert_eq!(
        say(&words.above[0]),
        "Something here needs a newer Alfonso."
    );
}

/// The old computer may still be using it, and two computers with one bot would both answer.
#[test]
fn a_bot_that_came_back_with_a_restore_starts_only_with_a_press() {
    let off = Chats::empty()
        .with_state("slack", "stopped", "switched_off")
        .with_person("slack", "owner", "Ada", json!({}))
        .with_person("slack", "allowed", "Sam", json!({}));
    let page = page(&off);
    let words = words::bot(Language::English, &page, &clock());
    assert_eq!(
        say(&words.says),
        "It came back from your backup and is switched off. \
         Before you switch it on, make sure that the old computer doesn’t use it any more."
    );
    assert!(words.state.is_none() && page.open.is_none() && page.this_is_me.is_none());
    let button = page.switch_on.as_ref().unwrap();
    assert_eq!(label(button), "[Switch on (check)]");
    assert_eq!(button.look, bot_links::Look::Main);
    assert_eq!(label(&page.remove), "[Remove this bot…]");
    // The people stand there as with any other bot that has stopped.
    assert_eq!(names(&off), ["Ada, you", "Sam"]);
    let refused = Chats::empty()
        .with_state("slack", "stopped", "token_refused")
        .with_person("slack", "owner", "Ada", json!({}))
        .with_person("slack", "allowed", "Sam", json!({}));
    assert_eq!(people(&off), people(&refused));
    for other in [&refused, &slack()] {
        assert!(self::page(other).switch_on.is_none());
    }
}

fn opens(list: &List, id: &str) -> Option<(String, String)> {
    let page = behind(&clio(), list, id);
    let button = page.open?;
    let Does::Open(link) = &button.does else {
        panic!()
    };
    Some((label(&button), link.as_str().to_owned()))
}

#[test]
fn a_link_has_the_button_and_without_one_there_is_none() {
    for (service, state, reason, link, button) in [
        (
            "slack",
            "connected",
            Value::Null,
            "https://slack.com/app_redirect?app=A",
            "[Open Slack]",
        ),
        (
            "telegram",
            "connected",
            Value::Null,
            "https://t.me/clio_orders_bot",
            "[Open Telegram]",
        ),
        (
            "discord",
            "connected",
            Value::Null,
            "https://discord.com/channels/@me/1",
            "[Open Discord]",
        ),
        (
            "discord",
            "needs_you",
            json!("not_in_a_server"),
            "https://discord.com/oauth2/authorize?a",
            "[Choose a server]",
        ),
        (
            "discord",
            "needs_you",
            json!("message_content_off"),
            "https://discord.com/developers/applications/1/bot",
            "[Open Discord]",
        ),
        (
            "slack",
            "needs_you",
            json!("approval_in_slack"),
            "https://slack.com/oauth/v2/authorize?a",
            "[Go on in Slack]",
        ),
    ] {
        let id = format!("cb_{service}");
        let bot = json!({"state": state, "reason": reason});
        let mut chats = Chats::empty().with_bot(service, bot);
        assert_eq!(opens(&chats.read(), &id), None);
        chats.bot(&id)["open_url"] = json!(link);
        let wanted = Some((button.to_owned(), link.to_owned()));
        assert_eq!(opens(&chats.read(), &id), wanted);
    }
    // Slack's list of apps is the same for everybody.
    let unclear = Chats::empty().with_state("slack", "stopped", "create_unknown");
    let apps = ("[Open Slack]".into(), "https://api.slack.com/apps".into());
    assert_eq!(opens(&unclear.read(), "cb_slack"), Some(apps));
}

fn asks(button: &bot_links::Button) -> [String; 4] {
    let Does::Ask(question) = &button.does else {
        panic!("it asks nothing")
    };
    let words = words::question(Language::English, question);
    [words.title, words.text, words.yes, words.no].map(|one| say(&one))
}

#[test]
fn removing_a_bot_says_what_goes_and_what_stays() {
    let remove = |chats: Chats, service: &str| {
        let page = behind(&clio(), &chats.read(), &format!("cb_{service}"));
        (label(&page.remove), asks(&page.remove))
    };
    let (button, [title, text, yes, no]) = remove(slack(), "slack");
    assert_eq!(button, "[Remove this bot…]");
    assert_eq!(title, "Remove Clio’s bot on Slack?");
    assert_eq!(
        text,
        "It leaves Slack, and its token is deleted. People there can’t write to Clio any more."
    );
    assert_eq!([yes, no], ["Remove", "Cancel"]);
    let (_, [_, text, ..]) = remove(Chats::empty().with_bot("telegram", json!({})), "telegram");
    assert_eq!(
        text,
        "Its token is deleted on all your computers. People there can’t write to Clio any more. The bot itself stays at Telegram until you delete it there."
    );
    let begun = Chats::empty().with_state("discord", "needs_you", "not_in_a_server");
    let (button, [title, _, yes, _]) = remove(begun, "discord");
    assert_eq!(button, "[Stop setting up…]");
    assert_eq!(title, "Stop setting up Clio’s bot on Discord?");
    assert_eq!(yes, "Stop");
    let unclear = Chats::empty().with_state("slack", "stopped", "create_unknown");
    let (button, [_, text, ..]) = remove(unclear, "slack");
    assert_eq!(button, "[Remove this bot…]");
    assert!(
        text.ends_with("If Slack has made the app already, it stays there until you delete it.")
    );
}

/// On a phone the vault asks before it deletes the saved token. The sign for that stands on the yes of the question, because the press leads there, and
/// the change itself doesn't wait for an answer.
#[test]
fn a_removal_on_a_phone_shows_the_check_if_a_saved_token_goes_with_it() {
    let saved = || json!({"credential": "apikey:juniper"});
    for (device, service, more, shows) in [
        (Device::Phone, "telegram", saved(), true),
        (Device::Phone, "telegram", json!({}), false),
        // For Slack the computer deletes the tokens itself.
        (Device::Phone, "slack", saved(), false),
        (Device::ItsComputer, "telegram", saved(), false),
        (Device::OtherComputer, "telegram", saved(), false),
    ] {
        let fonso = fonso_on("agent_clio", "Clio", device);
        let list = Chats::empty().with_bot(service, more).read();
        let page = behind(&fonso, &list, &format!("cb_{service}"));
        let Does::Ask(question) = &page.remove.does else {
            panic!("it asks first")
        };
        assert!(!page.remove.asks_check());
        assert_eq!(question.yes.asks_check(), shows, "{device:?} {service}");
        let change = change(&page.remove);
        assert_eq!(
            (change.asks_check(), change.asks_afterwards()),
            (false, shows)
        );
    }
}

/// Somebody who keeps the old computer running removes only what the new one has of the bot, and the bot still answers from the old one.
#[test]
fn removing_a_restored_bot_says_from_which_computer() {
    let text = |service: &str, name: &str, device, computer: &str| {
        let off = Chats::empty().with_state(service, "stopped", "switched_off");
        let mut fonso = fonso_on("agent_clio", "Clio", device);
        fonso.computer.name = computer.into();
        let page = behind(&fonso, &off.read(), &format!("cb_{service}"));
        assert_eq!(label(&page.remove), "[Remove this bot…]");
        let [title, text, yes, no] = asks(&page.remove);
        assert_eq!(title, format!("Remove Clio’s bot on {name}?"));
        assert_eq!([yes, no], ["Remove", "Cancel"]);
        text
    };
    let begins = "The bot is removed only from ";
    let stays = ". If the old computer still uses it, the bot goes on answering from there.";
    let token = " Its token stays under “Sign-ins & keys”.";
    for (service, name, token) in [
        ("slack", "Slack", ""),
        ("discord", "Discord", token),
        ("telegram", "Telegram", token),
    ] {
        let here = text(service, name, Device::ItsComputer, "studio");
        assert_eq!(here, format!("{begins}this computer{stays}{token}"));
        // The device that shows the page can be the old computer.
        for device in [Device::OtherComputer, Device::Phone] {
            assert_eq!(
                text(service, name, device, "studio"),
                format!("{begins}studio{stays}{token}")
            );
            assert_eq!(
                text(service, name, device, ""),
                format!("{begins}the Fonso’s computer{stays}{token}")
            );
        }
    }
}

#[test]
fn not_me_is_for_the_whole_service_and_says_what_goes_on() {
    let chats = slack().with_person("slack", "owner", "Ada", json!({}));
    let button = &page(&chats).people[0].buttons[0];
    let [title, text, yes, _] = asks(button);
    assert_eq!(title, "Is this Slack account not yours?");
    assert_eq!(
        text,
        "None of your Fonsos on Slack will recognize your messages as yours, until you show again that it’s you. \
         What a Fonso has already started goes on."
    );
    assert_eq!(yes, "Not me");
    assert_eq!(
        body(&change(button)),
        json!({"method": "chat_people.remove", "params": {"person_id": "cp_Ada"}})
    );
}

#[test]
fn allowing_for_all_fonsos_says_what_that_means() {
    let chats = slack().with_person("slack", "waiting", "Sam Ortiz", json!({"handle": "sam_o"}));
    let button = &page(&chats).people[0].more[0];
    assert!(!button.asks_check(), "the question comes first");
    let [title, text, yes, _] = asks(button);
    assert_eq!(title, "Allow for all your Fonsos on Slack?");
    assert_eq!(
        text,
        "@sam_o · Sam Ortiz can then give work to every Fonso of yours that has a bot on Slack, also to ones that get a bot later."
    );
    assert_eq!(yes, "Allow for all my Fonsos on Slack");
    assert!(change(button).asks_check());
}

/// Taking away is always for the Fonso whose page it is. Somebody who has all of them keeps the others, so the page asks first.
#[test]
fn taking_somebody_away_names_this_fonso() {
    let of = |more| {
        let chats = slack().with_person("slack", "allowed", "Sam", more);
        page(&chats).people[0].buttons[0].clone()
    };
    let sent = json!({"method": "chat_people.remove", "params": {"person_id": "cp_Sam", "agent_id": "agent_clio"}});
    let one = of(json!({}));
    assert!(matches!(one.does, Does::Send(_)));
    assert_eq!(body(&change(&one)), sent);
    let all = of(json!({"all": true}));
    let [title, text, yes, _] = asks(&all);
    assert_eq!(title, "Stop Sam from writing to Clio?");
    assert_eq!(
        text,
        "Sam can still write to your other Fonsos that have a bot on Slack now, but not to ones that get a bot later."
    );
    assert_eq!(yes, "Remove");
    assert_eq!(body(&change(&all)), sent);
    assert_eq!(label(&all), "[Remove…]");
}

#[test]
fn a_bot_can_get_another_fonso_except_on_slack() {
    let list = Chats::empty().with_bot("telegram", json!({})).read();
    let telegram = behind(&clio(), &list, "cb_telegram");
    let question = telegram.give_to(&juniper()).unwrap();
    let words = words::question(Language::English, &question);
    assert_eq!(say(&words.title), "Give Clio’s bot on Telegram to Juniper?");
    assert_eq!(
        say(&words.text),
        "People who are allowed only for Clio can’t write to Juniper until you allow them again."
    );
    assert_eq!(
        body(&change(&question.yes)),
        json!({"method": "chat_bots.set_agent", "params": {"bot_id": "cb_telegram", "agent_id": "agent_juniper"}})
    );
    assert!(telegram.give_to(&clio()).is_none());
    assert!(page(&slack()).give_to(&juniper()).is_none());
}

#[test]
fn a_move_names_the_chats_that_stay_behind_and_never_github() {
    let says = |chats: Chats, name: &str| {
        let fonso = clio();
        let bots = bot_links::stay_behind(&fonso, &chats.read())?;
        let mut to = fonso_on("", "", bot_links::Device::Phone).computer;
        to.name = name.into();
        Some(say(&words::stay_behind(
            Language::English,
            &fonso,
            &bots,
            &to,
        )))
    };
    assert_eq!(says(Chats::empty(), "oak"), None);
    assert_eq!(
        says(slack(), "oak").unwrap(),
        "Clio’s bot on Slack doesn’t move along. After the move, connect it again on oak."
    );
    assert_eq!(
        says(slack().with_bot("telegram", json!({})), "oak").unwrap(),
        "Clio’s bots on Slack and Telegram don’t move along. After the move, connect them again on oak."
    );
    assert_eq!(
        says(slack(), "").unwrap(),
        "Clio’s bot on Slack doesn’t move along. After the move, connect it again on the other computer."
    );
}
