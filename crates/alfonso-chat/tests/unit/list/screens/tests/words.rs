//! A word that comes in while nothing else happens: a pass looks at the text that
//! got it and at nothing else. What [`Both`] compares after each pass is that it
//! draws the same as one over the whole list.

use super::*;
use crate::list::making::tests::say;

/// How many passes over the chat `a` looked at nothing but what grew.
fn short(desk: &Desk) -> usize {
    desk.screens.chats[&Reading::own(&chat("a"))].short
}

/// Whether the next pass, after `tells`, looks at nothing but what grew.
fn is_short(desk: &mut Desk, tells: impl FnOnce(&mut Desk)) -> bool {
    tells(desk);
    let before = short(desk);
    desk.polls();
    short(desk) > before
}

fn thinks(id: &str, at: u32, text: &str) -> Entry {
    let thought = entry(id, Kind::Thinking, at, json!({"text": text}));
    in_state(thought, State::Writing)
}

/// Everything ends, and shows whole.
fn ends(desk: &mut Desk) {
    let all = desk.a().entries(View::Full).into_iter();
    let open = all.filter(|entry| entry.state == State::Writing);
    let ends = open.map(|entry| in_state(entry, State::Settled)).collect();
    desk.changes(ends);
    desk.rests();
    desk.is_whole(1);
}

/// Someone at the end of a chat, someone who reads above it, and someone who
/// reads the conversation alone.
fn desk(last: Vec<Entry>) -> Desk {
    let mut entries = history(40);
    entries.extend(last);
    let mut desk = Desk::of(entries);
    desk.a().brings = 60;
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.shows(2, "a", Level::Activity, Part::End);
    desk.shows(3, "a", Level::Conversation, Part::End);
    desk.polls();
    desk.pane(2).scrolls(-8);
    desk.rests();
    desk
}

#[test]
fn the_number_of_the_last_whole_pass_stays_while_only_words_come() {
    let mut desk = desk(vec![simple(writes("n1", 1, "It "))]);
    let whole = |desk: &Desk| desk.screens.last_whole(&Reading::own(&chat("a")));
    let before = whole(&desk);
    assert!(before > 0);
    for more in ["is ", "one more word "] {
        assert!(is_short(&mut desk, |desk| desk.grows("n1", more)));
        assert_eq!(whole(&desk), before);
    }
    ends(&mut desk);
    assert!(whole(&desk) > before);
}

#[test]
fn a_word_goes_the_short_way_while_others_read_and_scroll() {
    let mut desk = desk(vec![simple(writes("n1", 1, "It "))]);
    assert!(desk.pane(2).top.is_some(), "it stands above the end");
    for (more, scrolls) in [("is ", 0), ("one ", 2), ("more word ", -3), ("now ", 1)] {
        let is_short = is_short(&mut desk, |desk| {
            desk.pane(2).scrolls(scrolls);
            desk.grows("n1", more);
        });
        assert!(is_short, "{more:?}");
        desk.rests();
    }
    let compared = desk.screens.compared;
    assert!(compared > 10, "both ways were hardly compared: {compared}");
    assert!(says(&desk, "n1").contains("It is one more word"));
}

fn says(desk: &Desk, id: &str) -> String {
    let mut parts = desk.drawn(1).shown().making().parts().iter();
    let part = parts.find(|part| part.entry.as_deref() == Some(id));
    format!("{:?}", part.expect("it shows").what)
}

/// Thinking gives way to the text below it, in the pass in which that one gets
/// its first words, and texts that wait for each other keep their order.
#[test]
fn several_texts_that_grow_in_one_notice_go_the_short_way() {
    let mut desk = desk(Vec::new());
    desk.changes(vec![
        thinks("n1", 1, "Now some thoughts that take their time "),
        simple(writes("n2", 2, "")),
        simple(writes("n3", 3, "")),
    ]);
    desk.polls();
    for _ in 0..3 {
        let is_short = is_short(&mut desk, |desk| {
            let more = vec![("n3", "last "), ("n1", "first "), ("n2", "in between ")];
            let notice = desk.a().changes(Vec::new(), more);
            desk.notices("a", &notice);
        });
        assert!(is_short);
        desk.polls();
    }
    // The text is told whole, once as it goes on and once with other words.
    for text in ["last last last of all ", "Something else "] {
        assert!(is_short(&mut desk, |desk| {
            desk.changes(vec![simple(writes("n3", 3, text))]);
        }));
    }
    for id in ["n1", "n2", "n3"] {
        let ends = desk.a().has.entry(id).unwrap().clone();
        let ends = in_state(ends, State::Settled);
        assert!(!is_short(&mut desk, |desk| desk.changes(vec![ends])));
        desk.polls();
    }
    desk.rests();
    desk.is_whole(1);
}

/// A text gets more words, and one other member of it is different in the same
/// notice. The whole list is gone over then, so that both ways draw the same. The
/// tests beside [`Saw`] go over every member an entry has.
#[test]
fn a_text_that_changes_in_more_than_its_words_goes_the_whole_way() {
    type Changes = fn(&mut Entry);
    let changes: [(&str, Changes); 10] = [
        ("kind", |entry| entry.kind = Kind::Thinking),
        ("ended", |entry| entry.state = State::Settled),
        ("stopped", |entry| entry.state = State::Stopped),
        ("unknown state", |entry| entry.state = State::Other),
        ("turn", |entry| entry.turn = Some("t2".into())),
        ("message", |entry| entry.message = Some("m2".into())),
        ("ordinal", |entry| entry.ordinal = Some(9)),
        ("time", |entry| entry.at_ms = Some(1)),
        ("simple", |entry| entry.simple = false),
        ("content", |entry| {
            entry.content.insert("final".into(), false.into());
        }),
    ];
    for (name, change) in changes {
        let text = simple(writes("n1", 1, "It "));
        let mut desk = desk(vec![text.clone(), simple(writes("n2", 2, "Then "))]);
        assert!(is_short(&mut desk, |desk| desk.grows("n1", "is ")));
        let mut other = text;
        let words = "It is one more word and then some ";
        other.content.insert("text".into(), words.into());
        change(&mut other);
        let is_short = is_short(&mut desk, |desk| desk.changes(vec![other]));
        assert!(!is_short, "{name}");
        for _ in 0..3 {
            desk.grows("n2", "came another ");
            desk.polls();
        }
        ends(&mut desk);
    }
}

#[test]
fn what_is_new_beside_the_words_goes_the_whole_way() {
    type Happens = fn(&mut Desk);
    let text = || simple(writes("n1", 1, "It "));
    let others: [(&str, Happens); 6] = [
        ("an entry", |desk| {
            desk.changes(vec![call("n2", 2, "read", json!({}))]);
        }),
        ("a quote", |desk| {
            desk.changes(vec![say("n2", 2, "That", Some(("h36", "read")))]);
        }),
        ("how the chat stands", |desk| {
            desk.changes(vec![stands("working")]);
        }),
        ("the person sends", |desk| {
            desk.known().unsent.push(unsent("u", "Hurry"));
        }),
        ("the setting", |desk| desk.known().setting.prompts = true),
        ("a screen turns", |desk| {
            desk.shows(3, "a", Level::Everything, Part::End);
        }),
    ];
    for (name, happens) in others {
        let mut desk = desk(vec![text()]);
        let is_short = is_short(&mut desk, |desk| {
            desk.grows("n1", "is ");
            happens(desk);
        });
        assert!(!is_short, "{name}");
        ends(&mut desk);
    }
    // One that left can take a part of the chat with it, which the next pass
    // sees.
    let mut desk = desk(vec![text()]);
    desk.leaves(3);
    desk.panes.remove(&Screen(3));
    for goes in [false, true] {
        assert_eq!(is_short(&mut desk, |desk| desk.grows("n1", "is ")), goes);
    }
}

/// The recorded notices of every runner bring hardly any words alone: their
/// texts are short and came nearly whole. So each text is told here as a longer
/// one comes, its first word with the entry and then word after word. Whatever
/// a runner says beside its words, they have to go the short way. If they hardly
/// ever did, it would be right and good for nothing.
#[test]
fn the_words_of_every_recorded_chat_go_the_short_way() {
    let mut runners = 0;
    let (mut all, mut went) = (0, 0);
    for told in recorded::played() {
        let mut desk = recorded::desk(&told);
        let (mut words, mut short) = (0, 0);
        for notice in &told.notices {
            let mut entries = notice.entries.clone();
            let mut grows: Vec<(String, String)> = Vec::new();
            for entry in &mut entries {
                let is_new = desk.a().has.entry(&entry.id).is_none();
                let text = entry.text().unwrap_or_default().to_owned();
                if is_new && entry.state == State::Writing && !text.is_empty() {
                    let mut pieces = text.split_inclusive(' ');
                    let first = pieces.next().unwrap_or_default();
                    entry.content.insert("text".into(), first.into());
                    // It goes on after what was recorded, which the stored entry
                    // then takes back.
                    let more = pieces.chain(["and ", "so ", "on "]);
                    grows.extend(more.map(|word| (entry.id.clone(), word.to_owned())));
                }
            }
            let growth = notice.growth.iter();
            grows.extend(growth.map(|one| (one.id.clone(), one.text.clone())));
            if !entries.is_empty() {
                desk.changes(entries);
                desk.polls();
            }
            for (id, word) in grows {
                words += 1;
                short += usize::from(is_short(&mut desk, |desk| desk.grows(&id, &word)));
            }
        }
        println!("{}: {short} of {words}", told.name);
        runners += usize::from(words > 0);
        assert!(short * 10 >= words * 9, "{}: {short} of {words}", told.name);
        (all, went) = (all + words, went + short);
    }
    println!("all: {went} of {all}");
    assert!(runners >= 9 && went * 10 > all * 9, "{went} of {all}");
}
