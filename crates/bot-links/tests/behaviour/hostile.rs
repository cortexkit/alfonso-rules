//! Names that strangers have chosen, and addresses that lead elsewhere.

use bot_links::{Link, Private, words};
use sentences::{Language, Piece};
use serde_json::json;

use crate::world::{Chats, behind, body, change, clio, clock, find, only_chats, page_lines, say};

#[test]
fn a_name_is_one_short_line_and_a_piece_of_its_own() {
    let name = format!("Sam\n\u{202e}\u{200b}Ortiz\u{7}{}", "x".repeat(200));
    let handle = "@@evil\r\n\u{2066}name";
    let chats = Chats::empty().with_bot("slack", json!({})).with_person(
        "slack",
        "waiting",
        &name,
        json!({"person_id": "p", "handle": handle}),
    );
    let page = behind(&clio(), &chats.read(), "cb_slack");
    for language in Language::ALL {
        let words = words::bot(language, &page, &clock());
        let shown = &words.people[0].name;
        assert!(matches!(shown.pieces[0], Piece::Name { .. }));
        assert!(matches!(shown.pieces[2], Piece::Name { .. }));
        let text = say(shown);
        assert!(text.starts_with("@evil name · Sam Ortizxxx"), "{text}");
        assert!(text.ends_with('…'));
        assert!(text.chars().count() <= 64 + 3 + 64);
        let bad = |ch: char| ch.is_control() || matches!(ch, '\u{200b}' | '\u{202e}' | '\u{2066}');
        assert!(!text.contains(bad));
    }
    // What is allowed is the name that the service knows, and it's refused if that one changes.
    let allow = change(find(&page.people[0].buttons, "Allow for Clio"));
    assert_eq!(
        body(&allow)["params"]["shown"],
        json!({"name": name, "handle": handle})
    );
}

/// Otherwise somebody could give themselves a name of nothing, and nobody would see that they can write to the Fonso.
#[test]
fn somebody_whose_name_nobody_can_see_still_stands_there() {
    let chats = Chats::empty()
        .with_bot("slack", json!({}))
        .with_person("slack", "allowed", "\u{200b}\u{2800}", json!({"all": true}))
        .with_person("slack", "waiting", " ", json!({"handle": "sam"}))
        .with_person("slack", "owner", "\u{200b}", json!({}));
    let page = behind(&clio(), &chats.read(), "cb_slack");
    let words = words::bot(Language::English, &page, &clock());
    let names: Vec<_> = words.people.iter().map(|one| say(&one.name)).collect();
    assert_eq!(
        names,
        [
            "You",
            "@sam · Somebody on Slack",
            "Somebody without a visible name"
        ]
    );
    let bot_links::Does::Ask(question) = &page.people[2].buttons[0].does else {
        panic!()
    };
    let words = words::question(Language::English, question);
    assert_eq!(
        say(&words.title),
        "Stop somebody without a visible name from writing to Clio?"
    );
    assert!(say(&words.text).starts_with("Somebody without a visible name can still write"));
}

#[test]
fn a_right_to_left_name_keeps_its_direction_to_itself() {
    let chats = Chats::empty().with_bot("slack", json!({})).with_person(
        "slack",
        "allowed",
        "سام",
        json!({}),
    );
    let page = behind(&clio(), &chats.read(), "cb_slack");
    let words = words::bot(Language::English, &page, &clock());
    assert_eq!(say(&words.people[0].name), "\u{2068}سام\u{2069}");
}

#[test]
fn the_names_of_a_workspace_and_of_a_bot_are_cleaned_too() {
    let mut chats = Chats::empty()
        .with_bot(
            "slack",
            json!({"where": {"workspace": "Or\nchard\u{202e}"}}),
        )
        .with_bot("telegram", json!({"handle": "@clio\n\u{202e}bot"}));
    chats.0["revision"] = json!(2);
    let list = chats.read();
    let lines = page_lines(&clio(), &only_chats(&list));
    assert_eq!(lines[0], "Slack: Clio in the Or chard workspace");
    assert_eq!(lines[1], "Telegram: @clio bot · only you can write to it");
}

#[test]
fn only_the_services_own_pages_can_be_opened() {
    for good in [
        "https://slack.com/oauth/v2/authorize?client_id=1",
        "https://api.slack.com/apps?new_app=1&manifest_json=%7B%7D",
        "https://discord.com/oauth2/authorize",
        "https://t.me/clio_orders_bot?start=abc",
        "https://github.com/apps/clio-orchard",
        "https://t.me",
    ] {
        assert_eq!(Link::read(good).unwrap().as_str(), good);
    }
    for bad in [
        "http://slack.com/",
        "HTTPS://slack.com/",
        "https://evil.example/",
        "https://slack.com.evil.example/",
        "https://evil.slack.com/",
        "https://my-team.slack.com/",
        "https://slack.com@evil.example/",
        "https://user@slack.com/",
        "https://user:password@slack.com/",
        "https://slack.com:443/",
        "https://slack.com:8443/",
        "https://slack.com\\@evil.example/",
        "https://slack.com\t.evil.example/",
        "https://slack.com/\nhttps://evil.example",
        " https://slack.com/",
        "https:/slack.com/",
        "https:slack.com",
        "//slack.com/",
        "https://slack.com./",
        "https://Slack.com/",
        "https://sl\u{0430}ck.com/",
        "javascript:alert(1)//https://slack.com/",
        "slack://open",
        "",
    ] {
        assert_eq!(Link::read(bad), None, "{bad:?}");
    }
    let long = format!("https://slack.com/{}", "a".repeat(40_000));
    assert_eq!(Link::read(&long), None);
}

#[test]
fn a_bot_with_a_bad_link_has_no_button_for_it() {
    let bot = json!({"open_url": "https://t.me@evil.example/"});
    let list = Chats::empty().with_bot("telegram", bot).read();
    assert!(behind(&clio(), &list, "cb_telegram").open.is_none());
}

/// Everything that an app holds can be logged: names, handles, ids of saved keys and codes aren't in it.
#[test]
fn nothing_that_is_logged_has_a_name_in_it() {
    let chats = Chats::empty()
        .with_bot(
            "telegram",
            json!({"name": "SECRET", "handle": "@SECRET", "credential": "SECRET"}),
        )
        .with_bot(
            "slack",
            json!({"where": {"workspace": "SECRET"}, "open_url": "https://slack.com/SECRET"}),
        )
        .with_person(
            "telegram",
            "waiting",
            "SECRET",
            json!({"person_id": "p", "handle": "SECRET"}),
        )
        .with_person(
            "telegram",
            "allowed",
            "SECRET",
            json!({"person_id": "q", "all": true}),
        );
    let list = chats.read();
    let mut fonso = clio();
    fonso.name = "SECRET".into();
    fonso.computer.name = "SECRET".into();
    let sources = only_chats(&list);
    let page = bot_links::page(&fonso, &sources);
    let telegram = behind(&fonso, &list, "cb_telegram");
    let allow = change(&telegram.people[0].buttons[1]);
    let code =
        json!({"code": "SECRET", "expires_in_ms": 5, "open_url": "https://t.me/a?start=SECRET"});
    let after = allow.answered(code.to_string().as_bytes(), 0);
    let logged = format!(
        "{list:?} {fonso:?} {sources:?} {page:?} {telegram:?} {:?} {:?} {after:?} {:?}",
        behind(&fonso, &list, "cb_slack"),
        bot_links::setup(&fonso, &list, bot_links::Service::Telegram),
        allow.request(),
    );
    assert!(!logged.contains("SECRET"), "{logged}");
    assert_eq!(format!("{:?}", Private::from("SECRET")), "Private(6 bytes)");
}
