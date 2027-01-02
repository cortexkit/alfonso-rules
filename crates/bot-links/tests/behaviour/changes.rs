//! What a press sends, and what came of it.

use bot_links::{After, Change, Does, Saved, Service, Then, Tokens, setup, words};
use sentences::Language;
use serde_json::{Value, json};

use crate::world::{Chats, behind, body, change, clio, find, juniper, of_person, say};

const TELEGRAM: &str = "cb_telegram";

fn says(after: &After) -> Vec<String> {
    let all = words::after(Language::English, after);
    all.iter().map(say).collect()
}

fn pasted(chats: &Chats, service: Service) -> Tokens {
    let setup = setup(&clio(), &chats.read(), service).unwrap();
    let Does::Save(tokens) = &setup.steps[1].button.as_ref().unwrap().does else {
        panic!()
    };
    tokens.clone()
}

fn saved() -> Saved {
    Saved::new("cred_new", Some("0123456789abcdef"))
}

/// Each change, the list from before it, and the list in which it has happened.
struct Case {
    name: &'static str,
    change: Change,
    before: Chats,
    after: Chats,
    asks_check: bool,
}

fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    let mut add = |name, asks_check, before: &Chats, after: Chats, change| {
        out.push(Case {
            name,
            change,
            before: before.clone(),
            after,
            asks_check,
        });
    };
    let empty = Chats::empty();
    let connect = pasted(&empty, Service::Telegram).connect(saved());
    // It stands in the list before it's ready.
    let begun = json!({"state": "connecting", "reason": "starting", "credential": "cred_new"});
    add(
        "connect a bot",
        true,
        &empty,
        empty.clone().with_bot("telegram", begun),
        connect,
    );

    let fresh = empty.clone().workspace("not_connected");
    let connect = pasted(&fresh, Service::Slack).connect(saved());
    add(
        "connect the workspace",
        true,
        &fresh,
        empty.clone(),
        connect,
    );

    let own = setup(&clio(), &empty.read(), Service::Slack).unwrap();
    let connect = change(own.steps[2].button.as_ref().unwrap());
    let begun = json!({"state": "needs_you", "reason": "approval_in_slack"});
    add(
        "connect an own bot on Slack",
        true,
        &empty,
        empty.clone().with_bot("slack", begun),
        connect,
    );

    let telegram = empty
        .clone()
        .with_bot("telegram", json!({"credential": "cred_1"}));
    let page = behind(&clio(), &telegram.read(), TELEGRAM);
    let give = change(&page.give_to(&juniper()).unwrap().yes);
    let mut given = telegram.clone();
    given.bot(TELEGRAM)["agent_id"] = json!("agent_juniper");
    add("give a bot away", false, &telegram, given, give);
    add(
        "remove a bot",
        false,
        &telegram,
        telegram.clone().without("bots", TELEGRAM),
        change(&page.remove),
    );

    let off = json!({"credential": "cred_1", "state": "stopped", "reason": "switched_off"});
    let off = empty.clone().with_bot("telegram", off);
    let page = behind(&clio(), &off.read(), TELEGRAM);
    // It stands in the list before it's connected.
    let mut begun = off.clone();
    begun.bot(TELEGRAM)["state"] = json!("connecting");
    begun.bot(TELEGRAM)["reason"] = json!("starting");
    add(
        "switch on",
        true,
        &off,
        begun,
        change(page.switch_on.as_ref().unwrap()),
    );

    let unknown = telegram.clone().owner_unknown("telegram");
    let page = behind(&clio(), &unknown.read(), TELEGRAM);
    add(
        "this is me",
        true,
        &unknown,
        telegram.clone(),
        change(page.this_is_me.as_ref().unwrap()),
    );

    let person =
        |role: &str, more: Value| telegram.clone().with_person("telegram", role, "Sam", more);
    let press = |chats: &Chats, button: &str| {
        change(&of_person(&chats.read(), Service::Telegram, 0, button))
    };
    let waits = person("waiting", json!({"handle": "sam_o"}));
    add(
        "allow",
        true,
        &waits,
        person("allowed", json!({})),
        press(&waits, "Allow for Clio"),
    );
    let all = || person("allowed", json!({"all": true}));
    let to_all = "Allow for all my Fonsos on Telegram";
    add("allow for all", true, &waits, all(), press(&waits, to_all));
    let one = person("allowed", json!({}));
    add(
        "allow for all, allowed for one already",
        true,
        &one,
        all(),
        press(&one, to_all),
    );
    let ignored = person("ignored", json!({"fonsos": null}));
    add("ignore", false, &waits, ignored, press(&waits, "Ignore"));
    let juniper_only = || person("allowed", json!({"fonsos": ["agent_juniper"]}));
    let both = person(
        "allowed",
        json!({"fonsos": ["agent_clio", "agent_juniper"]}),
    );
    add(
        "take away",
        false,
        &both,
        juniper_only(),
        press(&both, "Remove"),
    );
    add(
        "take away from all",
        false,
        &all(),
        juniper_only(),
        press(&all(), "Remove…"),
    );
    let owner = person("owner", json!({"fonsos": null}));
    add("not me", false, &owner, unknown, press(&owner, "Not me…"));
    out
}

#[test]
fn a_press_that_never_left_has_changed_nothing() {
    for Case { name, change, .. } in cases() {
        let after = change.not_sent();
        assert_eq!(
            says(&after),
            ["That didn’t reach the computer, so nothing has changed."],
            "{name}"
        );
        assert_eq!(after.again, Some(change), "{name}");
        assert_eq!(after.then, Then::Nothing, "{name}");
        assert!(
            after.take_back.is_none() && after.delete.is_none(),
            "{name}"
        );
    }
}

#[test]
fn after_a_lost_reply_the_list_says_whether_it_happened() {
    let cases = cases();
    assert_eq!(cases.len(), 14);
    for Case {
        name,
        change,
        before,
        after,
        ..
    } in cases
    {
        assert!(!change.stands_in(&before.read()), "{name}: not yet");
        let lost = change.lost(&before.read());
        assert_eq!(
            says(&lost),
            ["No answer came. This is how it stands now."],
            "{name}"
        );
        // The button is back, and only a press sends it.
        assert_eq!(lost.again, Some(change.clone()), "{name}");
        assert!(lost.take_back.is_none() && lost.delete.is_none(), "{name}");

        assert!(change.stands_in(&after.read()), "{name}: done");
        let done = change.lost(&after.read());
        assert!(done.again.is_none(), "{name}");
        assert!(!says(&done).contains(&"No answer came. This is how it stands now.".into()));
    }
}

#[test]
fn letting_somebody_in_asks_for_a_check_and_taking_away_doesnt() {
    for Case {
        name,
        change,
        asks_check,
        ..
    } in cases()
    {
        assert_eq!(change.asks_check(), asks_check, "{name}");
        let wait = change.request().wait.as_secs();
        assert_eq!(wait >= 300, asks_check, "{name}");
        assert_eq!(change.request().part, "wernicke");
        assert_eq!(body(&change)["method"], change.request().operation);
    }
}

fn switch_on() -> (Change, Chats) {
    let off = Chats::empty().with_state("telegram", "stopped", "switched_off");
    let page = behind(&clio(), &off.read(), TELEGRAM);
    (change(page.switch_on.as_ref().unwrap()), off)
}

#[test]
fn switching_on_sends_only_the_bot() {
    let (on, _) = switch_on();
    let request = on.request();
    assert_eq!(
        request.body,
        r#"{"method":"chat_bots.switch_on","params":{"bot_id":"cb_telegram"}}"#
    );
    assert_eq!(request.operation, "chat_bots.switch_on");
    let after = on.answered(b"{}", 0);
    assert_eq!((after.then, after.again.is_none()), (Then::Read, true));
    assert!(says(&after).is_empty());
}

/// Otherwise the page would say that a bot runs that is still off, or that isn't there any more.
#[test]
fn a_bot_counts_as_switched_on_only_if_the_list_says_so() {
    let (on, off) = switch_on();
    let with = |state: Value, reason: Value| {
        let mut chats = off.clone();
        chats.bot(TELEGRAM)["state"] = state;
        chats.bot(TELEGRAM)["reason"] = reason;
        on.stands_in(&chats.read())
    };
    // It's on, whatever else is the matter with it.
    assert!(with(json!("connected"), Value::Null));
    assert!(with(json!("connecting"), json!("connected_elsewhere")));
    assert!(with(json!("stopped"), json!("token_refused")));
    // The bot, its state or its reason can't be read.
    assert!(!with(Value::Null, Value::Null));
    assert!(!with(json!("asleep"), json!("switched_off")));
    assert!(!with(json!("stopped"), json!("a_new_reason")));
    let gone = off.clone().without("bots", TELEGRAM);
    assert!(!on.stands_in(&gone.read()));
    // Another bot of the same Fonso doesn't count for it.
    let other = gone.with_bot("telegram", json!({"bot_id": "cb_other"}));
    assert!(!on.stands_in(&other.read()));
}

#[test]
fn a_refused_switch_says_why() {
    let (on, _) = switch_on();
    for (code, again, text) in [
        (
            "operator_only",
            true,
            "This can only be changed from a device that’s paired with studio.",
        ),
        (
            "verify_refused",
            true,
            "You weren’t verified. Nothing changed.",
        ),
        (
            "bad_request",
            true,
            "That didn’t work, and nothing changed. Alfonso or CortexKit may need an update.",
        ),
        ("not_found", false, "It isn’t there any more."),
        (
            "agent_unknown",
            false,
            "This Fonso isn’t on studio. Nothing changed.",
        ),
        (
            "already_connected",
            false,
            "It’s connected already, or it’s being connected right now.",
        ),
        (
            "token_refused",
            false,
            "Telegram doesn’t take its token any more. Remove the bot and connect it again.",
        ),
        (
            "token_missing",
            false,
            "Its token isn’t in your vault any more. Remove the bot and connect it again.",
        ),
        (
            "vault_unavailable",
            true,
            "The Credential Vault doesn’t answer right now. Try again in a moment.",
        ),
        (
            "service_unreachable",
            true,
            "Telegram can’t be reached right now. Try again in a moment.",
        ),
        (
            "store_damaged",
            true,
            "Chat Bots can’t read or save its data on studio. Nothing changed.",
        ),
        (
            "a_new_code",
            true,
            "That didn’t work. This is how it stands now.",
        ),
    ] {
        let after = on.refused(code);
        assert_eq!(says(&after), [text], "{code}");
        assert_eq!(after.again, again.then(|| on.clone()), "{code}");
        assert!(after.take_back.is_none() && after.delete.is_none());
        assert!(after.beside.is_none(), "{code}");
    }
}

/// Something that can't be read can be the very thing that should be gone.
#[test]
fn nobody_is_called_gone_who_only_cant_be_read() {
    let allowed = Chats::empty()
        .with_bot("telegram", json!({"credential": "cred_1"}))
        .with_person("telegram", "allowed", "Sam", json!({}));
    let list = allowed.read();
    let take_away = change(&of_person(&list, Service::Telegram, 0, "Remove"));
    let remove = change(&behind(&clio(), &list, TELEGRAM).remove);
    let mut person = allowed.clone();
    person.person("cp_Sam")["role"] = json!("helper");
    assert!(!take_away.stands_in(&person.read()));
    person.person("cp_Sam")["person_id"] = json!("cp_other");
    assert!(take_away.stands_in(&person.read()));
    person.person("cp_other")["person_id"] = Value::Null;
    assert!(!take_away.stands_in(&person.read()));
    let mut bot = allowed;
    bot.bot(TELEGRAM)["state"] = Value::Null;
    assert!(!remove.stands_in(&bot.read()));
}

/// Two bots of one service: the old one doesn't show that the new one has arrived.
#[test]
fn a_bot_from_before_doesnt_count_for_a_new_one() {
    let other = json!({"bot_id": "cb_juniper", "agent_id": "agent_juniper"});
    let before = Chats::empty().with_bot("telegram", other);
    let connect = pasted(&before, Service::Telegram).connect(saved());
    assert!(!connect.stands_in(&before.read()));
    // A new one counts, whether the list names its token or not.
    assert!(connect.stands_in(&before.with_bot("telegram", json!({})).read()));
}

#[test]
fn not_me_has_arrived_only_when_the_service_forgets_the_person() {
    let owner = Chats::empty().with_bot("telegram", json!({})).with_person(
        "telegram",
        "owner",
        "Ada",
        json!({}),
    );
    let not_me = change(&of_person(&owner.read(), Service::Telegram, 0, "Not me…"));
    let gone = owner.without("people", "cp_Ada");
    assert!(!not_me.stands_in(&gone.read()));
    assert!(not_me.stands_in(&gone.owner_unknown("telegram").read()));
}

#[test]
fn the_token_of_a_removed_bot_is_deleted_also_after_a_lost_reply() {
    let remove = |service: &str| {
        let bot = json!({"credential": "cred_1"});
        let chats = Chats::empty().with_bot(service, bot);
        change(&behind(&clio(), &chats.read(), &format!("cb_{service}")).remove)
    };
    let gone = Chats::empty().read();
    let telegram = remove("telegram");
    let answered = telegram.answered(br#"{"credential": "cred_1"}"#, 0);
    assert_eq!(answered.delete.unwrap().as_str(), "cred_1");
    assert_eq!(telegram.lost(&gone).delete.unwrap().as_str(), "cred_1");
    // On Slack only the computer can delete them. An entry there would be the one of the whole workspace.
    assert!(remove("slack").lost(&gone).delete.is_none());
    assert_eq!(
        say(&words::token_left(Language::English)),
        "The bot is gone. Its token is still in Sign-ins & keys."
    );
}

/// The computers of an account share a saved token, and the old one may still use it for this bot.
#[test]
fn the_token_of_a_bot_that_is_switched_off_is_never_deleted() {
    let gone = Chats::empty().read();
    for service in ["slack", "discord", "telegram"] {
        let off = json!({"state": "stopped", "reason": "switched_off", "credential": "cred_1"});
        let list = Chats::empty().with_bot(service, off).read();
        let remove = change(&behind(&clio(), &list, &format!("cb_{service}")).remove);
        assert_eq!(
            body(&remove),
            json!({"method": "chat_bots.remove", "params": {"bot_id": format!("cb_{service}")}})
        );
        for answer in [&b"{}"[..], br#"{"credential": "cred_1"}"#] {
            let after = remove.answered(answer, 0);
            assert!(after.delete.is_none() && says(&after).is_empty());
            assert_eq!(after.then, Then::Read);
        }
        assert!(remove.stands_in(&gone));
        assert!(remove.lost(&gone).delete.is_none(), "{service}");
        assert!(remove.lost(&list).delete.is_none(), "{service}");
        assert!(remove.refused("not_found").delete.is_none(), "{service}");
    }
}

/// After a removal that is done, its saved token is deleted.
#[test]
fn a_refused_call_is_never_taken_for_done() {
    let bot = json!({"credential": "cred_1"});
    let list = Chats::empty().with_bot("telegram", bot).read();
    let remove = change(&behind(&clio(), &list, "cb_telegram").remove);
    for body in [
        &b""[..],
        b"{}",
        b"null",
        b"[]",
        b"no json",
        br#"{"credential": "cred_1"}"#,
        br#"{"code": ""}"#,
        br#"{"code": 7, "message": "x"}"#,
        br#"{"message": "x"}"#,
        br#"{"error": {}}"#,
        br#"{"code": "something_new"}"#,
    ] {
        let after = remove.refused_body(body);
        assert!(after.delete.is_none(), "{}", body.escape_ascii());
        assert!(!says(&after).is_empty() && after.again.is_some());
    }
    let named = remove.refused_body(br#"{"code": "operator_only"}"#);
    assert_eq!(named, remove.refused("operator_only"));
    // Somebody else was faster, so it's as the person wanted it.
    let gone = remove.refused_body(br#"{"code": "not_found", "message": "x"}"#);
    assert_eq!(gone, remove.refused("not_found"));
}

#[test]
fn allowing_sends_what_stood_on_the_screen() {
    let chats = Chats::empty()
        .with_bot("telegram", json!({}))
        .with_person(
            "telegram",
            "waiting",
            "Sam Ortiz",
            json!({"handle": "sam_o"}),
        )
        .with_person("telegram", "ignored", "Kim", json!({"fonsos": null}));
    let list = chats.read();
    let allow = |at, button| body(&change(&of_person(&list, Service::Telegram, at, button)));
    assert_eq!(
        allow(0, "Allow for Clio"),
        json!({"method": "chat_people.allow", "params": {"person_id": "cp_Sam Ortiz", "agent_id": "agent_clio",
            "shown": {"name": "Sam Ortiz", "handle": "sam_o"}}})
    );
    assert_eq!(
        allow(1, "Allow for all my Fonsos on Telegram"),
        json!({"method": "chat_people.allow", "params": {"person_id": "cp_Kim", "all": true, "shown": {"name": "Kim"}}})
    );
    assert_eq!(
        allow(0, "Ignore"),
        json!({"method": "chat_people.ignore", "params": {"person_id": "cp_Sam Ortiz"}})
    );
}

/// Nobody was allowed then. The same press would allow whoever has the name now, so it isn't offered again.
#[test]
fn a_changed_name_has_to_be_looked_at_again() {
    let chats = Chats::empty().with_bot("telegram", json!({})).with_person(
        "telegram",
        "waiting",
        "Sam",
        json!({}),
    );
    let allow = of_person(&chats.read(), Service::Telegram, 0, "Allow for Clio");
    let after = change(&allow).refused("person_changed");
    assert_eq!(
        says(&after),
        ["The name changed since you looked. Look again."]
    );
    assert_eq!((after.then, after.again.is_none()), (Then::Read, true));
    let row = &behind(&clio(), &chats.read(), TELEGRAM).people[0];
    assert_eq!(after.beside.as_ref(), Some(&row.key));
}

#[test]
fn a_refused_token_is_taken_back_without_a_question() {
    let tokens = pasted(&Chats::empty(), Service::Telegram);
    let after = tokens.connect(saved()).refused("token_refused");
    assert_eq!(
        says(&after),
        ["Telegram didn’t take this token. Copy it again and paste it."]
    );
    assert!(after.again.is_none());
    let take_back = after.take_back.unwrap();
    assert!(!take_back.asks_check());
    let request = take_back.request();
    assert_eq!(
        (request.part, request.operation),
        ("claustrum", "key.take_back")
    );
    assert_eq!(
        body(&take_back),
        json!({"method": "key.take_back", "params": {"id": "cred_new", "incarnation": "0123456789abcdef"}})
    );
    let done = take_back.answered(b"{}", 0);
    assert!(says(&done).is_empty() && done.then == Then::Nothing);
    for code in ["not_found", "a_new_code"] {
        let after = take_back.refused(code);
        assert_eq!(
            says(&after),
            ["The token that wasn’t taken is still in Sign-ins & keys."]
        );
        assert!(after.again.is_none() && after.take_back.is_none());
    }
    let unsent = take_back.not_sent();
    assert_eq!(
        says(&unsent),
        ["The token that wasn’t taken is still in Sign-ins & keys."]
    );
    assert!(unsent.again.is_none() && unsent.then == Then::Nothing);
    let lost = take_back.lost(&Chats::empty().read());
    assert_eq!(
        says(&lost),
        ["The token that wasn’t taken may still be in Sign-ins & keys."]
    );
    assert!(lost.again.is_none());

    // A vault that can't take it back.
    let after = tokens
        .connect(Saved::new("cred_new", None))
        .refused("token_refused");
    assert!(after.take_back.is_none());
    assert_eq!(after.then, Then::Read);
    assert_eq!(
        says(&after)[1],
        "The token that wasn’t taken is still in Sign-ins & keys."
    );

    let three = pasted(&Chats::empty().workspace("not_connected"), Service::Slack);
    let after = three.connect(saved()).refused("token_refused");
    assert!(after.take_back.is_some());
    assert_eq!(
        says(&after),
        ["Slack didn’t take these tokens. Copy them again and paste them."]
    );
}

#[test]
fn a_page_that_is_left_takes_back_only_what_nothing_uses() {
    let empty = Chats::empty();
    let tokens = pasted(&empty, Service::Telegram);
    let leave = |chats: &Chats| tokens.leave(&saved(), &chats.read());
    assert_eq!(leave(&empty).unwrap().request().operation, "key.take_back");
    let used = |more: Value| empty.clone().with_bot("telegram", more);
    assert!(leave(&used(json!({"credential": "cred_new"}))).is_none());
    assert!(leave(&used(json!({}))).is_none());
    let of_juniper = json!({"agent_id": "agent_juniper", "credential": "cred_new"});
    assert!(leave(&used(of_juniper)).is_none());
    // Nobody knows what a bot uses that can't be read.
    assert!(leave(&used(json!({"state": 7}))).is_none());
    let fresh = empty.clone().workspace("not_connected");
    let three = pasted(&fresh, Service::Slack);
    assert!(three.leave(&saved(), &fresh.read()).is_some());
    assert!(three.leave(&saved(), &empty.read()).is_none());
}

/// It means that the first press has arrived after all, or that another device was faster.
#[test]
fn already_connected_means_read_the_list() {
    let connect = pasted(&Chats::empty(), Service::Telegram).connect(saved());
    let after = connect.refused("already_connected");
    assert_eq!((after.then, after.again.is_none()), (Then::Read, true));
    assert!(after.take_back.is_none(), "the bot may use it");
    assert_eq!(
        says(&after),
        ["It’s connected already, or it’s being connected right now."]
    );
}

#[test]
fn the_same_press_is_offered_again_only_where_it_can_work() {
    let connect = pasted(&Chats::empty(), Service::Telegram).connect(saved());
    for (code, works) in [
        ("verify_refused", true),
        ("vault_unavailable", true),
        ("service_unreachable", true),
        ("bad_request", true),
        ("store_damaged", true),
        ("a_new_code", true),
        ("token_refused", false),
        ("token_missing", false),
        ("agent_unknown", false),
        ("already_connected", false),
    ] {
        let after = connect.refused(code);
        assert_eq!(after.again.is_some(), works, "{code}");
        let words = says(&after);
        assert!(!words.is_empty() && !words[0].contains(code), "{code}");
    }
}

#[test]
fn a_refusal_in_the_answer_is_the_same_as_its_code() {
    let connect = pasted(&Chats::empty(), Service::Telegram).connect(saved());
    for answer in [
        json!({"error": {"code": "service_unreachable", "message": "x"}}),
        json!({"error": "service_unreachable"}),
    ] {
        let after = connect.answered(answer.to_string().as_bytes(), 0);
        assert_eq!(after, connect.refused("service_unreachable"));
    }
    let unnamed = connect.answered(br#"{"error": {}}"#, 0);
    assert_eq!(
        says(&unnamed),
        ["That didn’t work. This is how it stands now."]
    );
    // An answer that can't be read says nothing about what happened.
    for bytes in [&b""[..], b"[]", b"not json"] {
        assert_eq!(connect.answered(bytes, 0).then, Then::ReadAndAsk);
    }
    let unknown = Chats::empty()
        .with_bot("telegram", json!({}))
        .owner_unknown("telegram");
    let page = behind(&clio(), &unknown.read(), TELEGRAM);
    let this_is_me = change(page.this_is_me.as_ref().unwrap());
    assert_eq!(this_is_me.answered(b"{}", 0).then, Then::ReadAndAsk);
}

#[test]
fn somebody_who_is_gone_already_is_what_the_person_wanted() {
    let chats = Chats::empty().with_bot("telegram", json!({})).with_person(
        "telegram",
        "allowed",
        "Sam",
        json!({}),
    );
    let list = chats.read();
    let take_away = change(&of_person(&list, Service::Telegram, 0, "Remove"));
    let gone = take_away.refused("not_found");
    assert_eq!(says(&gone), ["What a Fonso has already started goes on."]);
    assert!(
        says(&change(&behind(&clio(), &list, TELEGRAM).remove).refused("not_found")).is_empty()
    );
    let allow = of_person(
        &list,
        Service::Telegram,
        0,
        "Allow for all my Fonsos on Telegram",
    );
    assert_eq!(
        says(&change(&allow).refused("not_found")),
        ["It isn’t there any more."]
    );
}

#[test]
fn a_removal_that_still_has_to_erase_says_so_without_a_button() {
    let owner = Chats::empty().with_bot("telegram", json!({})).with_person(
        "telegram",
        "owner",
        "Ada",
        json!({"handle": "ada"}),
    );
    let page = behind(&clio(), &owner.read(), TELEGRAM);
    let not_me = change(find(&page.people[0].buttons, "Not me…"));
    let after = not_me.answered(br#"{"erase_pending": true}"#, 0);
    assert_eq!(
        says(&after),
        [
            "Can’t write to your Fonsos on Telegram any more. What’s stored about Ada is deleted as soon as possible.",
            "What a Fonso has already started goes on.",
        ]
    );
    assert!(after.again.is_none());
}

#[test]
fn a_bot_on_slack_is_refused_with_the_words_for_the_workspace() {
    let own = setup(&clio(), &Chats::empty().read(), Service::Slack).unwrap();
    let connect = change(own.steps[2].button.as_ref().unwrap());
    let after = connect.refused("token_refused");
    assert_eq!(
        says(&after),
        ["Slack doesn’t take the tokens of your workspace any more. Paste new ones."]
    );
    assert!(after.take_back.is_none());
}
