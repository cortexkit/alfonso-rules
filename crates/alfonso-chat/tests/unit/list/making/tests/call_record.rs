//! The card of a voice call: the recorded calls of `fixtures/call-card-v1`,
//! each on an entry of a list, the recorded lists with calls in them of
//! `fixtures/chat-list-voice-call-v2`, and what becomes of made-up ones.

use super::*;
use crate::call_record::{Who, start_missing};
use crate::rows::items::{CallCard, PassedOn};

/// The record as it stands on an entry, from the request that wrote it.
fn recorded(file: &str) -> Value {
    let request: Value = serde_json::from_str(file).unwrap();
    let body = &request["arguments"]["body"];
    let view = body["view"].as_str().unwrap();
    record(view, body["data"].clone())
}

fn record(view: &str, data: Value) -> Value {
    json!({"sender": "colliculus", "view": format!("nv1:colliculus:{view}"), "data": data})
}

/// A short call that passed on two messages, begun at noon.
fn call() -> Value {
    let data = json!({"call_id": "a-call", "started_at_ms": NOON, "duration_ms": 372_000,
        "lines": [{"who": "person", "text": "Is the walk open?"},
            {"who": "fonso", "text": "It is, all day."}],
        "omitted_lines": 0, "passed_on": ["send-1", "send-2"]});
    record("call:1", data)
}

/// The message that ends a call, as `kind`, with this record.
fn ends(kind: Kind, record: Value) -> Entry {
    let content = json!({"text": "The call has ended. It went like this:",
        "sentBy": {"module": "colliculus"}, "noticeRecord": record});
    entry("end", kind, 9, content)
}

/// The person's words that a call passed on.
fn passed_on(id: &str, at: u32, said: &str) -> Entry {
    let record = record("hand_off:1", json!({"said": said}));
    let content = json!({"text": "The person said on a call:", "noticeRecord": record});
    let mut entry = entry(id, Kind::HandOff, at, content);
    entry.message = Some(format!("stored-{id}"));
    entry
}

fn card(bench: &Bench) -> CallCard {
    match bench.item("end:handOff") {
        Item::CallCard(card) => card,
        item => panic!("{item:?}"),
    }
}

/// Everything a chat shows, by its key and in words.
fn shown(bench: &Bench) -> Vec<String> {
    let parts = bench.making.parts().iter();
    parts
        .map(|part| match &part.what {
            Thing::Item(item) => match &**item {
                Item::User(user) => format!("{}: {}", part.key, user.text),
                Item::Line(line) => format!("{}: {}", part.key, line.text),
                Item::CallCard(call) => format!("{}: {}", part.key, call.label()),
                Item::Arrivals(came) => format!("{}: {}", part.key, came.rows[0].text),
                item => format!("{}: {item:?}", part.key),
            },
            Thing::Entry(entry) => format!("{}: {entry:?}", part.key),
        })
        .collect()
}

#[test]
fn each_recorded_call_is_a_card_with_everything_that_was_said() {
    let camera = recorded(fixture!("call-card-v1/display_write_gpt_live_camera.json"));
    let short = recorded(fixture!("call-card-v1/display_write_gemini_no_camera.json"));
    let long = recorded(fixture!("call-card-v1/display_write_long_call.json"));
    let made = |record: Value| {
        let mut bench = Bench::of(vec![ends(Kind::HandOff, record)]);
        // The calls were recorded on 15 January 2027, at eight in the morning.
        bench.setting.now = 1_800_000_000_000;
        bench.set();
        card(&bench)
    };
    let heading = |card: &CallCard| {
        card.call
            .heading(1_800_000_000_000, Zone::Utc, crate::Language::English)
    };

    let camera = made(camera);
    assert_eq!(camera.title, "Call \u{b7} 45 s");
    assert_eq!(camera.under, "08:00 \u{b7} Read the whole conversation");
    assert_eq!(
        camera.label(),
        "Call \u{b7} 45 s. 08:00 \u{b7} Read the whole conversation"
    );
    assert_eq!(
        heading(&camera),
        "Today, 08:00 \u{b7} 45 s \u{b7} Camera on"
    );
    let lines = camera.call.lines.iter();
    let lines: Vec<(Who, &str)> = lines.map(|line| (line.who, &*line.text)).collect();
    assert_eq!(
        lines,
        [
            (Who::Person, "Is the release ready?"),
            (Who::Fonso, "Yes, it's been ready since this morning."),
            (Who::Person, "Then please publish it."),
            (Who::Fonso, "I've passed it on. \"Publish\" it is."),
        ]
    );
    assert_eq!(camera.call.passed_on.len(), 1);
    assert!(camera.passed_on.is_empty(), "the chat doesn't hold it");

    let short = made(short);
    assert_eq!(short.title, "Call \u{b7} 12 s");
    assert_eq!(heading(&short), "Today, 08:00 \u{b7} 12 s");
    assert_eq!(short.call.lines.len(), 3);

    let long = made(long);
    assert_eq!(heading(&long), "Today, 08:00 \u{b7} 40 s");
    assert_eq!((long.call.omitted_lines, long.call.lines.len()), (134, 266));
    assert_eq!(long.call.lines[0].text, "What about chapter 68?");
    assert!(start_missing(crate::Language::English).starts_with("The start of this call"));
}

/// A recorded answer about a chat, shown in the view it was asked in.
fn replayed(answer: Value) -> Bench {
    let answer: Answer = serde_json::from_value(answer).unwrap();
    let mut bench = Bench::new();
    bench.view = answer.view;
    assert_eq!(bench.held.opened(&answer), Taken::Done);
    bench.draw();
    bench
}

/// A call that ended is an entry of a kind of its own.
#[test]
fn each_recorded_list_shows_the_calls_in_it_as_cards() {
    let full = fixture!("chat-list-voice-call-v2/full.json");
    let simple = fixture!("chat-list-voice-call-v2/simple.json");
    let short = "Call \u{b7} 45 s. 15 Jan 2027 08:00 \u{b7} Read the whole conversation";
    let other = "Call \u{b7} 12 s. 15 Jan 2027 08:00 \u{b7} Read the whole conversation";
    for (file, passages) in [(full, 2), (simple, 0)] {
        let recorded: Value = serde_json::from_str(file).unwrap();
        let bench = replayed(recorded.clone());
        let shown = shown(&bench);
        assert_eq!(shown.len(), 4 + passages, "{shown:?}");
        for line in [
            "m1:person: I'll call you.".to_owned(),
            "m2:handOff: Then please publish it.".to_owned(),
            format!("m4:voiceCall: {short}"),
            format!("m6:voiceCall: {other}"),
        ] {
            assert!(shown.contains(&line), "{line} isn't in {shown:?}");
        }
        let card = |bench: &Bench, key: &str| match bench.item(key) {
            Item::CallCard(card) => card,
            item => panic!("{item:?}"),
        };
        assert_eq!(card(&bench, "m4:voiceCall").call.lines.len(), 4);
        assert_eq!(card(&bench, "m6:voiceCall").call.lines.len(), 3);
        let named = PassedOn {
            message: "m2".into(),
            words: "Then please publish it.".into(),
        };
        assert_eq!(card(&bench, "m4:voiceCall").passed_on, [named]);
        assert!(card(&bench, "m6:voiceCall").passed_on.is_empty());

        // Without a record on that message nobody knows its words.
        let mut without_words = recorded;
        let message = without_words["entries"][1]["content"].as_object_mut();
        assert!(message.unwrap().remove("noticeRecord").is_some());
        let bench = replayed(without_words);
        assert!(card(&bench, "m4:voiceCall").passed_on.is_empty());
    }
}

#[test]
fn a_call_whose_words_were_lost_says_so_and_opens_nothing() {
    let mut lost = call();
    lost["data"]["lines"] = json!([]);
    lost["data"]["passed_on"] = json!([]);
    let card = card(&Bench::of(vec![ends(Kind::HandOff, lost)]));
    assert_eq!(card.title, "Call \u{b7} 6 min");
    assert_eq!(
        card.under,
        "12:00 \u{b7} What was said on this call wasn\u{2019}t kept."
    );
    assert!(!card.opens());
}

#[test]
fn the_record_makes_the_card_whatever_the_entry_is() {
    for (kind, name) in [
        (Kind::HandOff, "handOff"),
        (Kind::Arrival, "arrival"),
        (Kind::VoiceCall, "voiceCall"),
        // A kind from a newer Chat Views, which the shared crate can't name.
        (Kind::Other, "other"),
    ] {
        let bench = Bench::of(vec![ends(kind, call())]);
        let item = bench.item(&format!("end:{name}"));
        assert!(matches!(item, Item::CallCard(_)), "{name}: {item:?}");
    }
    // The card would hide what else came with it.
    let mut both = ends(Kind::Arrival, call());
    let one = json!({"kind": "notice", "refs": {}, "at": NOON, "excerpt": "Read this, too."});
    both.content
        .insert("wake".into(), json!({"items": [one, one]}));
    let bench = Bench::of(vec![both]);
    assert!(matches!(bench.item("end:arrival"), Item::Arrivals(_)));
}

#[test]
fn a_call_that_was_not_today_has_its_day() {
    let mut bench = Bench::of(vec![ends(Kind::HandOff, call())]);
    bench.setting.now = NOON + 86_400_000;
    bench.set();
    assert_eq!(
        card(&bench).under,
        "14 Dec 12:00 \u{b7} Read the whole conversation"
    );
}

#[test]
fn the_card_takes_the_place_of_the_line_once_its_record_is_there() {
    let mut before = ends(Kind::HandOff, Value::Null);
    before.content.remove("noticeRecord");
    let said = person("p", 10, "And now?");
    let mut bench = Bench::of(vec![before, said]);
    let line = "end:handOff: From your call";
    let below = "p:person: And now?";
    assert_eq!(shown(&bench), [line, below]);
    let touched = bench.notice(vec![ends(Kind::HandOff, call())]);
    let card = "end:handOff: Call \u{b7} 6 min. 12:00 \u{b7} Read the whole conversation";
    assert_eq!(shown(&bench), [card, below]);
    assert_eq!(touched.parts(), 1, "nothing below it changed");
}

#[test]
fn a_record_that_is_not_this_card_leaves_the_line() {
    let mut newer = call();
    newer["view"] = "nv1:colliculus:call:2".into();
    let mut broken = call();
    broken["data"].as_object_mut().unwrap().remove("lines");
    for record in [newer, broken] {
        let bench = Bench::of(vec![ends(Kind::HandOff, record.clone())]);
        assert_eq!(shown(&bench), ["end:handOff: From your call"]);
        let bench = Bench::of(vec![ends(Kind::Arrival, record)]);
        let text = "end:arrival: The call has ended. It went like this:";
        assert_eq!(shown(&bench), [text]);
    }
}

#[test]
fn a_card_names_what_the_call_passed_on_as_far_as_the_chat_holds_it() {
    let one = |id: &str, words: &str| PassedOn {
        message: format!("stored-{id}"),
        words: words.into(),
    };
    let mut bench = Bench::of(vec![
        passed_on("send-1", 1, "Please add the benches."),
        passed_on("elsewhere", 2, "From another call."),
        ends(Kind::HandOff, call()),
    ]);
    let first = one("send-1", "Please add the benches.");
    assert_eq!(card(&bench).passed_on, std::slice::from_ref(&first));

    // The second comes late, and then the first is taken back.
    let second = one("send-2", "And the ramp.");
    bench.notice(vec![passed_on("send-2", 3, "And the ramp.")]);
    assert_eq!(card(&bench).passed_on, [first, second.clone()]);
    bench.takes_back("send-1");
    assert_eq!(card(&bench).passed_on, std::slice::from_ref(&second));
    // Without its words it isn't named.
    bench.notice(vec![passed_on("send-2", 3, " ")]);
    assert!(card(&bench).passed_on.is_empty());

    // The entry names them itself, and nothing is named twice.
    let mut own = ends(Kind::HandOff, call());
    let names = json!(["elsewhere", "send-1", "nowhere"]);
    own.content.insert("passedOn".into(), names);
    bench.notice(vec![passed_on("send-1", 1, "Please add the benches."), own]);
    let named = [
        one("elsewhere", "From another call."),
        one("send-1", "Please add the benches."),
    ];
    assert_eq!(card(&bench).passed_on, named);
}

/// While the cards are off, a chat with calls in it is as it was before
/// there was such a record.
#[test]
fn with_the_cards_off_nothing_in_a_chat_changes() {
    let ended = |id: &str, kind| {
        let mut entry = ends(kind, call());
        entry.id = id.into();
        entry
    };
    let chat = vec![
        person("p", 1, "Shall we talk?"),
        passed_on("send-1", 2, "Please add the benches."),
        ended("came", Kind::Arrival),
        ended("end", Kind::HandOff),
        ended("own", Kind::VoiceCall),
        reply("r", 12, "I\u{2019}ve added them."),
    ];
    let mut bench = Bench::of(chat);
    bench.setting.call_cards = false;
    bench.set();
    let shown = shown(&bench);
    assert_eq!(
        shown[..5],
        [
            "p:person: Shall we talk?",
            "send-1:handOff: Please add the benches.",
            "came:arrival: The call has ended. It went like this:",
            "end:handOff: From your call",
            "own:voiceCall: From your call",
        ]
    );
    assert_eq!(shown.len(), 6);
    let logged = crate::log::capture(|| {
        let mut broken = call();
        broken["data"] = json!({});
        bench.notice(vec![ends(Kind::HandOff, broken)]);
    });
    assert!(logged.is_empty(), "{logged:?}");
}
