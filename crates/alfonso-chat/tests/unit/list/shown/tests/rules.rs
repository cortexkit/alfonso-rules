//! The rules about the front, each by name.

use super::*;

const LONG: &str = "Some words that take their time to come in here, one by one. ";

#[test]
fn queued_pool_reset_counts_down_and_is_cleared_on_reread() {
    let mut queued = waiting("q1", "Please check.");
    queued.content.insert(
        "awaits".into(),
        json!({
            "party": "runner", "reason": "account_limit", "sinceMs": 0, "nextMs": 600_000,
            "poolReset": {"accounts": 2, "resetsAtMs": 120_000, "limitWindow": "five_hour"}
        }),
    );
    let mut pane = Pane::new();
    pane.setting.now = 0;
    pane.opens(None, vec![queued.clone()]);
    let words = |pane: &Pane| {
        let Item::User(user) = pane.item("q1:person") else {
            panic!("the queued message lost its row")
        };
        user.sending.unwrap().text
    };
    assert_eq!(pane.looks().due, Some(Duration::from_millis(1)));
    assert!(words(&pane).ends_with("Next account reset in 2 min."));
    pane.setting.now = 1;
    pane.now += Duration::from_millis(1);
    assert_eq!(pane.looks().due, Some(Duration::from_secs(60)));
    assert!(words(&pane).ends_with("Next account reset in 1 min."));
    queued
        .content
        .get_mut("awaits")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("poolReset");
    pane.opens(None, vec![queued]);
    assert_eq!(pane.looks().due, None);
    assert_eq!(
        words(&pane),
        "Waiting for the Fonso’s account. Trying again at 00:10."
    );
}

/// The person asks, and the Fonso's words come in with these behind them.
fn with_behind(before: Vec<Entry>, behind: Vec<Entry>) -> Pane {
    let mut pane = Pane::of(before);
    let mut news = vec![writes("t", 50, LONG)];
    news.extend(behind);
    pane.notice(news);
    pane
}

/// The words before the front are written, and the front goes past them.
fn finishes(pane: &mut Pane) {
    pane.notice(vec![reply("t", 50, LONG)]);
    pane.plays(ALL);
}

/// Every key of what shows, with whether an ask's card stands in full.
fn is_full(pane: &Pane, key: &str) -> bool {
    match pane.item(key) {
        Item::Ask(card) => !card.stub,
        item => panic!("{item:?}"),
    }
}

#[test]
fn an_asks_card_stays_in_full_until_its_newer_place_shows() {
    let filed = json!({"action": "create", "askId": "ask_1"});
    let asks = call("c", 2, "ask", json!({"question": "Ship it?"}));
    let before = vec![person("p", 1, "Go"), with_record(asks, filed)];
    let mut pane = with_behind(before, vec![answered("a", 51, "ask_1", "Yes")]);
    for _ in 0..ALL {
        assert_eq!(pane.keys()[..2], ["p:person", "c:call"]);
        assert!(!pane.keys().contains(&"a:askAnswer".to_owned()));
        assert!(is_full(&pane, "c:call"), "its newer place doesn't show");
        pane.plays(1);
    }
    finishes(&mut pane);
    assert!(!is_full(&pane, "c:call"));
    assert!(is_full(&pane, "a:askAnswer"));
}

#[test]
fn a_quote_is_added_only_when_the_second_answer_shows() {
    let quote = |pane: &Pane, key: &str| match pane.item(key) {
        Item::Said(said) => said.quote,
        item => panic!("{item:?}"),
    };
    let before = vec![
        person("p", 1, "Is it? And is that?"),
        say("r", 2, "Yes.", Some(("p", "Is it?"))),
    ];
    let second = say("s", 51, "No.", Some(("p", "is that?")));
    let mut pane = with_behind(before, vec![second]);
    for _ in 0..ALL {
        assert_eq!(quote(&pane, "r:say"), None, "the only answer that shows");
        pane.plays(1);
    }
    finishes(&mut pane);
    assert_eq!(quote(&pane, "r:say").as_deref(), Some("Is it?"));
    assert_eq!(quote(&pane, "s:say").as_deref(), Some("is that?"));
}

#[test]
fn the_note_of_a_stand_in_moves_only_when_its_newer_place_shows() {
    let stood_in = |id: &str, at, text: &str| {
        let mut said = reply(id, at, text);
        let models = json!({"requested": "a/first", "answered": "b/second"});
        said.content
            .insert("step".into(), json!({"modelFallback": models}));
        said.message = Some("m".into());
        said
    };
    let before = vec![person("p", 1, "Why?"), stood_in("m#0", 2, "So.")];
    let mut pane = with_behind(before, vec![stood_in("m#2", 51, "And so.")]);
    let note = |pane: &Pane| {
        let keys = pane.keys().into_iter();
        let notes: Vec<String> = keys.filter(|key| key.ends_with(":fallback")).collect();
        notes
    };
    for _ in 0..ALL {
        assert_eq!(note(&pane), ["m#0:passage:fallback"]);
        pane.plays(1);
    }
    // The front comes to the newer place before its first word shows.
    pane.notice(vec![reply("t", 50, "Some")]);
    while pane
        .shown
        .pace
        .front()
        .is_some_and(|front| front.shown == 0)
    {
        assert_eq!(note(&pane), ["m#0:passage:fallback"]);
        pane.plays(1);
    }
    pane.plays(ALL);
    assert_eq!(note(&pane), ["m#2:passage:fallback"]);
}

#[test]
fn the_persons_own_messages_show_behind_the_front() {
    let record = json!({"sender": "colliculus", "view": "nv1:colliculus:hand_off:1",
        "data": {"said": "Do X, please."}});
    let said = entry("h", Kind::HandOff, 53, json!({"noticeRecord": record}));
    let behind = vec![
        call("c", 51, "read", json!({"filePath": "/a.rs"})),
        person("q", 52, "And this"),
        said,
        waiting("w", "And that"),
    ];
    let mut pane = with_behind(vec![person("p", 1, "Go")], behind);
    let own = ["p:person", "q:person", "h:handOff", "w:person"];
    assert_eq!(pane.keys(), own, "no word shows yet");
    pane.plays(ALL);
    let own = ["p:person", "t:passage", "q:person", "h:handOff", "w:person"];
    assert_eq!(pane.keys(), own);
    finishes(&mut pane);
    assert_eq!(pane.keys()[1..3], ["t:passage", "c:call"]);
    pane.is_whole();
}

/// What is open at the front is closed, and a tagged reply isn't taken for
/// a whole one while the end of a tag doesn't show.
#[test]
fn the_fronts_entry_is_made_from_the_words_that_show() {
    let mut pane = Pane::of(vec![person("p", 1, "Go")]);
    let rich = json!({"dialect": "d", "catalogDigest": "c"});
    let mut said = reply("r", 2, "It is **very important** to know that this works. ");
    said.content.insert("richUi".into(), rich);
    pane.notice(vec![said.clone()]);
    let mut closed = 0;
    while pane.shown.pace.front().is_some() {
        if pane.keys().len() == 2 {
            let Item::Said(said) = pane.item("r:passage") else {
                panic!("words to the person");
            };
            assert!(matches!(said.rich, Some((_, true))), "more of it comes");
            assert!(said.markdown.matches("**").count() % 2 == 0);
            closed += usize::from(said.markdown == "It is **very** ");
        }
        pane.plays(1);
    }
    assert!(closed > 0, "no frame stood between the signs");
    let Item::Said(whole) = pane.item("r:passage") else {
        panic!("words to the person");
    };
    assert!(matches!(whole.rich, Some((_, false))));
    pane.is_whole();
}

#[test]
fn everything_stands_there_at_once_when_the_view_or_thinking_changes() {
    let begins = |pane: &mut Pane| {
        let mut thought = entry("t", Kind::Thinking, 2, json!({"text": LONG}));
        thought.state = State::Writing;
        pane.notice(vec![thought]);
        pane.notice(vec![writes("r", 3, LONG)]);
    };
    for change in [
        (|pane: &mut Pane| pane.thinking = false) as fn(&mut Pane),
        |pane| pane.view = View::Simple,
        |pane| pane.around = Some("p".into()),
    ] {
        let mut first = person("p", 1, "Go");
        first.simple = true;
        let mut pane = Pane::of(vec![first]);
        begins(&mut pane);
        assert!(pane.looks().due.is_some(), "words wait");
        change(&mut pane);
        assert_eq!(pane.looks().due, None);
        pane.is_whole();
    }
}

#[test]
fn how_a_turn_ended_stands_under_the_list_once_the_front_has_passed_it() {
    let mut pane = Pane::of(vec![person("p", 1, "Go")]);
    pane.unsent = vec![unsent("u", "Hurry")];
    pane.looks();
    assert!(!pane.shown.is_writing());
    pane.notice(vec![writes("t", 50, LONG)]);
    assert!(pane.shown.is_writing());
    // Words that are being written take longer than finished ones.
    pane.plays(2 * ALL);
    // The Fonso may go on, but nothing the list has is missing.
    assert!(!pane.shown.is_writing());

    let looks = call("c", 51, "read", json!({"filePath": "/a.rs"}));
    let more = format!("{LONG}And the last of them.");
    pane.hears(vec![reply("t", 50, &more), looks], Vec::new());
    pane.ending = Some(ended("You stopped it."));
    pane.looks();
    let mut frames = 0;
    while pane.shown.is_writing() {
        assert_eq!(pane.keys(), ["p:person", "t:passage", "u:person"]);
        pane.plays(1);
        frames += 1;
    }
    assert!(frames > 5, "{frames}");
    let after = ["p:person", "t:passage", "c:call", "end", "u:person"];
    assert_eq!(pane.keys(), after);
    let part = pane.shown.making().parts().get("end").expect("the line");
    assert_eq!(part.entry, None);

    // Other words for it change its row alone.
    pane.ending = Some(ended("You stopped it at noon."));
    let touched = pane.looks().touched;
    assert_eq!((touched.messages, touched.parts()), (0, 1));
    pane.ending = None;
    pane.looks();
    assert_eq!(pane.keys(), ["p:person", "t:passage", "c:call", "u:person"]);
}

/// A thought that no pane draws in full has no words to wait for.
#[test]
fn a_thought_kept_to_a_line_holds_nothing_up() {
    let thought = || {
        let thought = entry("t", Kind::Thinking, 2, json!({"text": LONG}));
        in_state(thought, State::Writing)
    };
    let looks = || call("c", 3, "read", json!({"filePath": "/a.rs"}));
    for (thinking, shows) in [(false, 3), (true, 1)] {
        let mut pane = Pane::of(vec![person("p", 1, "Go")]);
        pane.thinking = thinking;
        pane.looks();
        pane.notice(vec![thought(), looks()]);
        assert_eq!(pane.keys().len(), shows);
    }
}

#[test]
fn what_is_due_is_said_until_nothing_waits() {
    let mut pane = Pane::of(vec![person("p", 1, "Go")]);
    let mut due = pane.notice(vec![writes("r", 2, LONG)]).due;
    let mut steps = 0;
    while let Some(wait) = due {
        assert!(
            !wait.is_zero() && wait < Duration::from_millis(500),
            "{wait:?}"
        );
        pane.now += wait;
        due = pane.looks().due;
        steps += 1;
    }
    assert!(steps > 5 && steps < 100, "{steps}");
    pane.is_whole();
}

#[test]
fn a_part_is_found_by_its_entry_its_stored_message_or_its_call() {
    let mut first = reply("m#0", 2, "One.");
    first.message = Some("m".into());
    let mut empty = reply("n#0", 3, " ");
    empty.message = Some("n".into());
    let mut last = reply("n#1", 4, "Two.");
    last.message = Some("n".into());
    // Sent with a call that has no row of its own.
    let mut said = reply("s", 5, "Sent.");
    said.content.insert("callKey".into(), json!("say-1"));
    let mut pane = Pane::of(vec![person("p", 1, "Go"), first, empty, last, said]);
    pane.unsent = vec![unsent("u", "More")];
    pane.notice(vec![
        writes("t", 50, LONG),
        call("c", 51, "read", json!({})),
    ]);
    let entry = |pane: &Pane, id: &str| {
        let part = pane.shown.part_of(&Target::Entry(id.into()));
        part.map(str::to_owned)
    };
    let message = |pane: &Pane, name: &str| {
        let part = pane.shown.part_of(&Target::Message(name.into()));
        part.map(str::to_owned)
    };
    assert_eq!(entry(&pane, "m#0").as_deref(), Some("m#0:passage"));
    assert_eq!(message(&pane, "m").as_deref(), Some("m#0:passage"));
    // What shows of it first, and not what it holds first.
    assert_eq!(message(&pane, "n").as_deref(), Some("n#1:passage"));
    assert_eq!(entry(&pane, "u").as_deref(), Some("u:person"));
    assert_eq!(entry(&pane, "c"), None, "it is behind the front");
    assert_eq!(message(&pane, "x"), None);
    let sent = pane.shown.part_of(&Target::Call("say-1".into()));
    assert_eq!(sent, Some("s:passage"));
    assert_eq!(pane.shown.part_of(&Target::Call("say-2".into())), None);
}

#[test]
fn words_that_it_was_stopped_at_show_whole_at_once() {
    let mut pane = with_behind(vec![person("p", 1, "Go")], Vec::new());
    pane.plays(1);
    assert!(pane.shown.pace.front().is_some(), "words wait");
    let stopped = entry("t", Kind::Passage, 50, json!({"text": LONG}));
    pane.notice(vec![in_state(stopped, State::Stopped)]);
    assert!(pane.shown.pace.front().is_none());
    let Item::Said(said) = pane.item("t:passage") else {
        panic!("the words");
    };
    assert_eq!(said.markdown, LONG.trim());
}
