//! What stands on the page.

use bot_links::{Beside, Device, Does, Source, Sources, chats::List, page};
use serde_json::{Value, json};

use crate::world::{Chats, clio, fonso_on, github, juniper, only_chats, page_lines, sources};

fn first(chats: &Chats) -> String {
    page_lines(&clio(), &only_chats(&chats.read()))[0].clone()
}

fn ready() -> Value {
    json!({"state": "ready", "slug": "clio-orchard", "repositories": ["a/b", "a/c"]})
}

#[test]
fn the_order_never_changes_and_a_service_with_a_bot_isnt_offered_again() {
    let bot = github(ready());
    let list = Chats::empty()
        .with_bot("telegram", json!({"bot_id": "cb_2", "handle": "@second"}))
        .with_bot("discord", json!({"where": {"servers": 3}}))
        .with_bot("telegram", json!({"bot_id": "cb_1", "handle": "@first"}))
        .with_bot("slack", json!({"agent_id": "agent_juniper"}))
        .read();
    let sources = sources(Source::Said(&bot), Source::Said(&list));
    assert_eq!(
        page_lines(&clio(), &sources),
        [
            "GitHub: Writes as clio-orchard in 2 repositories",
            "Discord: On 3 servers",
            // Two bots of one service are two rows.
            "Telegram: @second · only you can write to it",
            "Telegram: @first · only you can write to it",
            // The one there is Juniper's.
            "+ Slack: Clio answers in your workspace when somebody mentions it | [Connect…]",
        ]
    );
    assert_eq!(page(&clio(), &sources).count, Some(4));
}

/// What stands at the end of the row that leads to the page.
fn needs_you(sources: &Sources<'_>) -> Option<String> {
    let page = page(&clio(), sources);
    let words = bot_links::words::page(sentences::Language::English, &page);
    words.needs_you.as_ref().map(crate::world::say)
}

#[test]
fn the_row_that_leads_here_says_how_many_people_wait() {
    let waiting = |chats: &Chats| needs_you(&only_chats(&chats.read()));
    let all = Chats::empty()
        .with_bot("slack", json!({}))
        // Two bots of one service have the same people.
        .with_bot("telegram", json!({"bot_id": "cb_1", "handle": "@first"}))
        .with_bot("telegram", json!({"bot_id": "cb_2", "handle": "@second"}))
        .with_person("slack", "allowed", "Lin", json!({}))
        .with_person("slack", "ignored", "Max", json!({}))
        // There is no bot of hers on Discord, and the other one waits for another Fonso.
        .with_person("discord", "waiting", "Ben", json!({}))
        .with_person(
            "slack",
            "waiting",
            "Noa",
            json!({"fonsos": ["agent_juniper"]}),
        );
    assert_eq!(waiting(&all), None);
    let one = all.with_person("telegram", "waiting", "Sam", json!({}));
    assert_eq!(waiting(&one).unwrap(), "1 person waits for your yes");
    // The bot on Slack doesn't know its owner, so its own row says that, and the people still count.
    let more = one
        .with_person("slack", "waiting", "Kim", json!({}))
        .owner_unknown("slack");
    assert_eq!(waiting(&more).unwrap(), "2 people wait for your yes");
}

/// Nobody can write to a bot that is off, so that comes before the people who wait.
#[test]
fn the_row_that_leads_here_says_first_that_a_bot_is_switched_off() {
    let needs = |chats: &Chats| needs_you(&only_chats(&chats.read()));
    let off = json!({"state": "stopped", "reason": "switched_off"});
    let waits = Chats::empty().with_bot("telegram", json!({})).with_person(
        "telegram",
        "waiting",
        "Sam",
        json!({}),
    );
    assert_eq!(needs(&waits).unwrap(), "1 person waits for your yes");
    let one = waits.with_bot("slack", off.clone());
    assert_eq!(needs(&one).unwrap(), "Its Slack bot is switched off");
    let two = one.clone().with_bot("discord", off.clone());
    assert_eq!(needs(&two).unwrap(), "2 bots are switched off");
    // Two of one service are two bots.
    let mut second = off.clone();
    second["bot_id"] = json!("cb_2");
    let two = one.with_bot("slack", second);
    assert_eq!(needs(&two).unwrap(), "2 bots are switched off");

    // Another Fonso's bot doesn't count here, and a bot that stopped for another reason says so only in its own row.
    let mut of_juniper = off;
    of_juniper["agent_id"] = json!("agent_juniper");
    let none = Chats::empty().with_bot("slack", of_juniper).with_state(
        "telegram",
        "stopped",
        "token_refused",
    );
    assert_eq!(needs(&none), None);
    // The person has switched that one off.
    let disabled = github(json!({"state": "disabled", "slug": "clio-orchard"}));
    let sources = sources(Source::Said(&disabled), Source::NotOffered);
    assert_eq!(needs_you(&sources), None);
}

#[test]
fn a_bot_that_is_switched_off_is_a_row_that_needs_the_person() {
    let list = Chats::empty()
        .with_state("telegram", "stopped", "switched_off")
        .with_person("telegram", "waiting", "Sam", json!({}))
        .owner_unknown("telegram")
        .read();
    let sources = only_chats(&list);
    // Nothing else stands at its end, and the service offers no second one.
    assert_eq!(
        page_lines(&clio(), &sources),
        [
            "Telegram: Switched off since the restore (!)",
            "+ Slack: Clio answers in your workspace when somebody mentions it | [Connect…]",
            "+ Discord: Clio answers on a server when somebody mentions it | [Connect…]",
        ]
    );
    assert_eq!(page(&clio(), &sources).count, Some(1));
}

#[test]
fn a_setup_that_was_begun_counts() {
    let list = Chats::empty()
        .with_state("discord", "needs_you", "not_in_a_server")
        .read();
    let page = page(&clio(), &only_chats(&list));
    assert_eq!((page.count, page.not_linked.len()), (Some(1), 2));
}

#[test]
fn chats_that_arent_offered_dont_stand_there_at_all() {
    let bot = github(ready());
    let page = page(&clio(), &sources(Source::Said(&bot), Source::NotOffered));
    let words = bot_links::words::page(sentences::Language::English, &page);
    assert!(words.not_linked.is_none() && words.trouble.is_empty());
    assert_eq!(page.count, Some(1));
}

#[test]
fn what_is_still_being_read_is_neither_silent_nor_empty() {
    let list = Chats::empty().read();
    let page = page(&clio(), &sources(Source::Reading, Source::Said(&list)));
    assert!(page.is_reading);
    assert_eq!(page.count, None);
    assert_eq!(
        page_lines(&clio(), &sources(Source::Reading, Source::Reading)),
        [] as [&str; 0]
    );
}

/// The worst comes first, and only one stands there.
#[test]
fn a_row_has_one_attention_at_most() {
    let crowd = |chats: Chats| {
        chats
            .with_person("slack", "waiting", "Sam", json!({}))
            .with_person("slack", "waiting", "Kim", json!({}))
            .with_person(
                "slack",
                "waiting",
                "Ben",
                json!({"fonsos": ["agent_juniper"]}),
            )
    };
    let slack = |state: &str, reason: Value| {
        let bot = json!({"state": state, "reason": reason});
        crowd(Chats::empty().with_bot("slack", bot))
    };
    let connected = slack("connected", Value::Null);
    assert_eq!(
        first(&connected),
        "Slack: Clio in the Orchard workspace | 2 people wait for your yes (!)"
    );
    assert_eq!(
        first(&connected.clone().owner_unknown("slack")),
        "Slack: Clio in the Orchard workspace | Show that it’s you (!)"
    );
    let step = slack("needs_you", json!("approval_in_slack")).owner_unknown("slack");
    assert_eq!(first(&step), "Slack: Slack still has to install it (!)");
    let stopped = slack("stopped", json!("token_missing")).owner_unknown("slack");
    assert_eq!(
        first(&stopped),
        "Slack: Its token isn’t in your vault any more. Remove the bot and connect it again. (!)"
    );
    let quiet = Chats::empty().with_bot("slack", json!({}));
    assert_eq!(first(&quiet), "Slack: Clio in the Orchard workspace");
}

/// Otherwise “only you can write to it” would stand there while the bot refuses the person, too.
#[test]
fn a_bot_whose_owner_isnt_confirmed_never_says_that_you_can_write() {
    let telegram = Chats::empty().with_bot("telegram", json!({"handle": "@clio_orders_bot"}));
    let allowed =
        |chats: Chats, name: &str| chats.with_person("telegram", "allowed", name, json!({}));
    let says = |chats: &Chats| first(chats).replace("Telegram: @clio_orders_bot · ", "");
    let two = allowed(allowed(telegram.clone(), "Sam"), "Kim");
    assert_eq!(says(&telegram), "only you can write to it");
    assert_eq!(says(&two), "you and 2 people can write to it");
    let one = allowed(telegram.clone(), "Sam");
    assert_eq!(says(&one), "you and 1 person can write to it");
    let end = " | Show that it’s you (!)";
    let unknown = |chats: Chats| says(&chats.owner_unknown("telegram"));
    assert_eq!(
        unknown(telegram),
        format!("nobody can write to it yet{end}")
    );
    assert_eq!(unknown(two), format!("2 people can write to it{end}"));
    assert_eq!(unknown(one), format!("1 person can write to it{end}"));
}

#[test]
fn nobody_is_counted_while_not_everybody_is_known() {
    let telegram = Chats::empty()
        .with_bot("telegram", json!({"handle": "@clio_orders_bot"}))
        .with_person("telegram", "allowed", "Sam", json!({}));
    let hidden = telegram
        .clone()
        .with_person("telegram", "helper", "Kim", json!({}));
    assert_eq!(first(&hidden), "Telegram: @clio_orders_bot");
    let mut setting = telegram.clone();
    setting.0["who_can_ask"] = json!("friends");
    assert_eq!(first(&setting), "Telegram: @clio_orders_bot");
    // Then the allowed ones can't ask either.
    setting.0["who_can_ask"] = json!("owner");
    assert_eq!(
        first(&setting),
        "Telegram: @clio_orders_bot · only you can write to it"
    );
    let mut silent = telegram;
    *silent.service("telegram") = json!({"service": "telegram"});
    assert_eq!(first(&silent), "Telegram: @clio_orders_bot");
}

/// Somebody who is allowed for all Fonsos counts on each page, and somebody in two roles once on each.
#[test]
fn one_person_in_two_roles_counts_for_each_fonso_in_the_right_one() {
    let chats = Chats::empty()
        .with_bot("slack", json!({}))
        .with_bot(
            "slack",
            json!({"bot_id": "cb_j", "agent_id": "agent_juniper"}),
        )
        .with_person(
            "slack",
            "allowed",
            "Sam",
            json!({"fonsos": ["agent_juniper"]}),
        )
        .with_person("slack", "waiting", "Sam", json!({}));
    let list = chats.read();
    let lines = |fonso: &bot_links::Fonso| page_lines(fonso, &only_chats(&list))[0].clone();
    assert!(lines(&clio()).ends_with("| 1 person waits for your yes (!)"));
    assert!(lines(&juniper()).ends_with("in the Orchard workspace"));
    // Twice for the same Fonso: the stronger role counts, and so it can be taken away.
    let twice = chats
        .without("people", "cp_Sam")
        .with_person("slack", "waiting", "Sam", json!({}))
        .with_person("slack", "allowed", "Sam", json!({"all": true}))
        .read();
    let page = crate::world::behind(&clio(), &twice, "cb_slack");
    assert_eq!(page.people.len(), 1);
    assert_eq!(crate::world::label(&page.people[0].buttons[0]), "[Remove…]");
}

/// Ignoring somebody is for the whole service, and whoever is allowed for another Fonso keeps that.
#[test]
fn somebody_who_is_allowed_for_another_fonso_can_be_ignored_here() {
    let bots = Chats::empty().with_bot("slack", json!({})).with_bot(
        "slack",
        json!({"bot_id": "cb_j", "agent_id": "agent_juniper"}),
    );
    let allowed = json!({"fonsos": ["agent_juniper"]});
    let ignored = json!({"fonsos": null});
    let one_way = bots
        .clone()
        .with_person("slack", "allowed", "Sam", allowed.clone())
        .with_person("slack", "ignored", "Sam", ignored.clone());
    let other_way = bots
        .with_person("slack", "ignored", "Sam", ignored)
        .with_person("slack", "allowed", "Sam", allowed);
    for list in [one_way.read(), other_way.read()] {
        let buttons = |fonso: &bot_links::Fonso, id: &str| {
            let page = crate::world::behind(fonso, &list, id);
            let of = |rows: &[bot_links::PersonRow]| -> Vec<String> {
                let first = rows.iter().map(|row| &row.buttons[0]);
                first.map(crate::world::label).collect()
            };
            (of(&page.people), of(&page.ignored))
        };
        let (people, ignored) = buttons(&clio(), "cb_slack");
        assert!(people.is_empty());
        assert_eq!(ignored, ["[Allow for Clio (check)]"]);
        let (people, ignored) = buttons(&juniper(), "cb_j");
        assert_eq!(people, ["[Remove]"]);
        assert!(ignored.is_empty());
    }
}

#[test]
fn a_bot_says_in_each_state_what_is_the_matter() {
    for (service, state, reason, says) in [
        ("slack", "connecting", "starting", "It’s being connected"),
        (
            "slack",
            "connecting",
            "reconnecting",
            "The connection to Slack broke off. It’s being connected again.",
        ),
        (
            "discord",
            "connecting",
            "service_unreachable",
            "Discord can’t be reached right now. The bot connects by itself as soon as it can.",
        ),
        (
            "slack",
            "connecting",
            "vault_unavailable",
            "The Credential Vault doesn’t answer right now. The bot connects by itself as soon as it does.",
        ),
        (
            "slack",
            "connecting",
            "connected_elsewhere",
            "Another program uses the same token. Once that one ends, the bot connects by itself.",
        ),
        (
            "discord",
            "needs_you",
            "not_in_a_server",
            "It isn’t on a server yet (!)",
        ),
        (
            "slack",
            "needs_you",
            "approval_in_slack",
            "Slack still has to install it (!)",
        ),
        (
            "discord",
            "needs_you",
            "message_content_off",
            "Discord doesn’t let it read messages yet. Switch on “Message Content Intent” on the page of the bot. (!)",
        ),
        (
            "slack",
            "stopped",
            "create_unknown",
            "Slack may have made the app already. Look for it in Slack and delete it there. Then remove this bot and connect it again. (!)",
        ),
        (
            "telegram",
            "stopped",
            "token_refused",
            "Telegram doesn’t take its token any more. Remove the bot and connect it again. (!)",
        ),
        (
            "telegram",
            "stopped",
            "token_missing",
            "Its token isn’t in your vault any more. Remove the bot and connect it again. (!)",
        ),
        (
            "slack",
            "stopped",
            "fonso_gone",
            "Its Fonso isn’t here any more. (!)",
        ),
        (
            "slack",
            "stopped",
            "app_deleted",
            "Its app in Slack was deleted. Remove the bot and connect it again. (!)",
        ),
        (
            "telegram",
            "stopped",
            "service_unreachable",
            "It isn’t running any more. If it doesn’t start again by itself, remove the bot and connect it again. (!)",
        ),
        (
            "slack",
            "stopped",
            "switched_off",
            "Switched off since the restore (!)",
        ),
    ] {
        let line = first(&Chats::empty().with_state(service, state, reason));
        let (_, line) = line.split_once(": ").unwrap();
        assert_eq!(line, says, "{reason}");
    }
}

#[test]
fn names_that_are_missing_leave_no_gap() {
    let mut slack = Chats::empty().with_bot("slack", json!({}));
    slack.service("slack")["workspace"] = json!({"state": "connected"});
    assert_eq!(first(&slack), "Slack: Clio in your workspace");
    let telegram = Chats::empty().with_bot("telegram", json!({}));
    assert_eq!(first(&telegram), "Telegram: Connected");
    let discord = Chats::empty().with_bot("discord", json!({"where": {"servers": 0}}));
    assert_eq!(first(&discord), "Discord: Connected");
    let one = Chats::empty().with_bot("discord", json!({"where": {"servers": 1}}));
    assert_eq!(first(&one), "Discord: On 1 server");
}

#[test]
fn a_workspace_that_lost_its_tokens_stops_only_new_bots() {
    for state in ["token_refused", "vault_unavailable", "not_connected"] {
        let bot = Chats::empty().with_bot("slack", json!({}));
        assert_eq!(
            first(&bot.workspace(state)),
            "Slack: Clio in the Orchard workspace",
            "{state}"
        );
    }
    let says = "+ Slack: Clio answers in your workspace when somebody mentions it";
    assert_eq!(
        first(&Chats::empty().workspace("vault_unavailable")),
        format!("{says} | The Credential Vault doesn’t answer right now.")
    );
    for state in ["token_refused", "not_connected", "connected"] {
        let line = first(&Chats::empty().workspace(state));
        assert_eq!(line, format!("{says} | [Connect…]"), "{state}");
    }
}

/// The setup on GitHub runs only on the computer on which the Fonso lives.
#[test]
fn other_devices_say_where_github_goes_on() {
    let line = |device, answer: Value, name: &str| {
        let bot = github(answer);
        let mut fonso = fonso_on("agent_clio", "Clio", device);
        fonso.computer.name = name.into();
        let sources = sources(Source::Said(&bot), Source::NotOffered);
        let page = bot_links::github_bot(&fonso, &sources);
        let behind = page.map(|page| {
            let words = bot_links::words::github(sentences::Language::English, &page);
            (
                words.note.as_ref().map(crate::world::say),
                page.buttons.len(),
            )
        });
        (page_lines(&fonso, &sources).remove(0), behind)
    };
    for device in [Device::Phone, Device::OtherComputer] {
        let none = json!({"state": "none"});
        let says = "+ GitHub: Clio can write there under its own name. | Set it up in Alfonso on";
        assert_eq!(
            line(device, none.clone(), "studio").0,
            format!("{says} studio.")
        );
        assert_eq!(
            line(device, none, "").0,
            format!("{says} its own computer.")
        );
        let (_, behind) = line(
            device,
            json!({"state": "setting_up", "slug": "c"}),
            "studio",
        );
        let note = "Go on in Alfonso on studio.".to_owned();
        assert_eq!(behind, Some((Some(note), 0)));
        let (_, behind) = line(
            device,
            json!({"state": "no_repository", "slug": "c"}),
            "studio",
        );
        let note = "Choose repositories in Alfonso on studio.".to_owned();
        assert_eq!(behind, Some((Some(note), 0)));
        let card = json!({"state": "waiting_for_approval", "slug": "c", "repositories": ["a/b"], "card_id": "card-1"});
        assert_eq!(line(device, card, "studio").1, Some((None, 1)));
        assert_eq!(line(device, ready(), "studio").1, Some((None, 1)));
    }
}

#[test]
fn what_only_the_desktop_knows_stands_beside_the_answer() {
    let line = |answer: Value, beside: Beside| {
        let bot = github(answer);
        let sources = Sources {
            github: Source::Said(&bot),
            chats: Source::NotOffered,
            beside,
        };
        let page = page(&clio(), &sources);
        (page_lines(&clio(), &sources).remove(0), page.count)
    };
    let none = || json!({"state": "none"});
    let as_person = Beside {
        writes_as_person: true,
        ..Beside::default()
    };
    assert_eq!(
        line(none(), as_person),
        ("+ GitHub: Writes as you | [Connect…]".into(), Some(0))
    );
    let setting_up = Beside {
        setting_up: true,
        ..Beside::default()
    };
    let begun = ("GitHub: Its bot is being set up (!)".to_owned(), Some(1));
    assert_eq!(line(none(), setting_up), begun);
    assert_eq!(
        line(json!({"state": "setting_up", "slug": "c"}), setting_up),
        begun
    );
    // Once the service knows more, that's what counts.
    assert_eq!(line(ready(), setting_up), line(ready(), Beside::default()));
    let unheard = Beside {
        unheard: true,
        ..Beside::default()
    };
    assert_eq!(
        line(ready(), unheard).0,
        "GitHub: Writes as clio-orchard, but doesn’t hear about new comments yet"
    );
}

#[test]
fn a_row_opens_its_own_bot() {
    let list: List = Chats::empty()
        .with_bot("telegram", json!({"bot_id": "cb_1"}))
        .with_bot("telegram", json!({"bot_id": "cb_2"}))
        .with_bot(
            "telegram",
            json!({"bot_id": "cb_3", "agent_id": "agent_juniper"}),
        )
        .read();
    let page = page(&clio(), &only_chats(&list));
    let keys: Vec<_> = page.rows.iter().map(|row| row.key.clone()).collect();
    let chat = |id: &str| bot_links::RowKey::Chat(id.into());
    assert_eq!(keys, [chat("cb_1"), chat("cb_2")]);
    assert!(bot_links::bot(&clio(), &list, "cb_3").is_none());
    assert!(bot_links::bot(&clio(), &list, "gone").is_none());
    let Some(button) = &page.not_linked[0].connect else {
        panic!()
    };
    assert_eq!(button.does, Does::Connect(bot_links::Service::Slack));
}
