//! How much is made again for each kind of change, counted and never timed.

use super::*;

/// A chat of 3,000 entries whose last words are being written.
fn long() -> Bench {
    let entries = (1..=3_000).map(|at| {
        let id = format!("m{at}");
        match at {
            3_000 => in_state(reply(&id, at, "It"), State::Writing),
            _ if at % 10 == 1 => person(&id, at, "And then?"),
            _ if at % 10 == 0 => reply(&id, at, "That is all."),
            _ if at % 3 == 0 => entry(&id, Kind::Thinking, at, json!({"text": "Hm."})),
            _ => call(&id, at, "read", json!({"filePath": format!("/{at}.rs")})),
        }
    });
    let mut bench = Bench::of(entries.collect());
    bench.checks = false;
    bench
}

#[test]
fn one_more_word_in_a_chat_of_3000_entries_makes_one_thing() {
    let mut bench = long();
    for (onto, word) in (1..).zip([" is", " a", " long", " one."]) {
        let touched = bench.notices(Vec::new(), vec![grown("m3000", onto, word)]);
        assert_eq!((touched.messages, touched.parts()), (1, 1), "{word}");
    }
    let Item::Said(said) = bench.item("m3000:passage") else {
        panic!("words to the person");
    };
    assert_eq!(said.markdown, "It is a long one.");
}

#[test]
fn a_new_entry_makes_one_thing_and_one_that_is_taken_back_none() {
    let mut bench = long();
    let touched = bench.notice(vec![call("new", 3_001, "read", json!({"filePath": "/x"}))]);
    assert_eq!((touched.messages, touched.parts()), (1, 1));
    let touched = bench.takes_back("m500");
    assert_eq!(touched.messages, 0);
    assert!(touched.parts() <= 2, "{}", touched.parts());
}

/// An entry can get a higher version with nothing else, as all of them do
/// when Chat Views starts anew.
#[test]
fn a_higher_version_alone_makes_nothing() {
    let mut bench = long();
    let same = bench.held.entry("m7").unwrap().clone();
    let rev = same.rev;
    let touched = bench.notice(vec![same]);
    assert!(bench.held.entry("m7").unwrap().rev > rev);
    assert!(touched.is_empty());
    assert_eq!(touched.messages, 0);
}

#[test]
fn another_answer_of_the_app_makes_only_what_asked_for_it() {
    let mut bench = long();
    let send = |id: &str, at| {
        let to = json!({"agent_id": "agt_ben", "message": "Hello"});
        call(id, at, "peer_send", to)
    };
    bench.notice(vec![send("s1", 3_001), send("s2", 3_002)]);
    let to = |bench: &Bench| match bench.item("s1:call") {
        Item::Message(sent) => match sent.to {
            Some(Party::Alfonso { name, .. }) => name,
            to => panic!("to {to:?}"),
        },
        item => panic!("{item:?}"),
    };
    assert_eq!(to(&bench), "agt_ben", "its name isn't known yet");

    bench.app.names.insert("agt_ben".into(), "Ben".into());
    let touched = bench.heard(About::Name, &["agt_ben", "agt_else"]);
    assert_eq!(touched.messages, 2);
    assert_eq!(to(&bench), "Ben");

    // Nothing is made for an answer that is still the same.
    let touched = bench.ask_again(&[About::Name, About::Mark]);
    assert_eq!(touched.messages, 0);
    assert!(touched.is_empty());
}

#[test]
fn another_setting_or_day_makes_everything_again() {
    let mut bench = Bench::of(vec![person("p", 1, "Hello"), reply("r", 2, "Hello!")]);
    let time = |bench: &Bench| match bench.item("p:person") {
        Item::User(user) => user.time,
        item => panic!("{item:?}"),
    };
    assert_eq!(time(&bench), "12:00");
    bench.setting.now += 1_000;
    assert_eq!(bench.set().messages, 0, "a second later is the same day");
    bench.setting.now += 24 * 60 * 60 * 1_000;
    assert_eq!(bench.set().messages, 2);
    assert_eq!(time(&bench), "14 Dec 12:00");
}
