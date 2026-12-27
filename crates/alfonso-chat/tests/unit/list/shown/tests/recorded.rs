//! The recorded chats of every runner, notice by notice, on a screen that
//! draws a frame every 16 milliseconds.

use super::*;
use crate::list::making::tests::recorded::recorded;

/// A chat to play: what the watch opens with and what it tells after that.
pub(in crate::list) struct Told {
    pub name: &'static str,
    pub opened: Answer,
    pub notices: Vec<Answer>,
}

/// A chat that is recorded whole, without the notices it came in. So it is
/// told entry by entry, each in one piece, above a message that waits.
fn one_by_one(name: &'static str, json: &str) -> Told {
    let whole: Answer = serde_json::from_str(json).unwrap();
    let waits = fixture!("chat-list-draft-6/waiting.json");
    let waits: Value = serde_json::from_str(waits).unwrap();
    let waits: Vec<Entry> = serde_json::from_value(waits["entries"].clone()).unwrap();
    let mut opened = answer(1);
    opened.view = whole.view;
    opened.stretches = vec![Stretch::default()];
    let entries = waits.into_iter().chain(whole.entries);
    let notices = entries.zip(2..).map(|(mut entry, at)| {
        let mut notice = answer(at);
        notice.view = whole.view;
        notice.after = Some(at - 1);
        entry.rev = at;
        notice.entries = vec![entry];
        notice
    });
    Told {
        name,
        opened,
        notices: notices.collect(),
    }
}

/// What only the chat's own state says.
fn states() -> Told {
    let states = fixture!("chat-list-draft-6/chat-states.json");
    let states: serde_json::Map<String, Value> = serde_json::from_str(states).unwrap();
    let mut opened = answer(1);
    opened.stretches = vec![Stretch::default()];
    opened.entries = vec![person("p", 1, "Hello")];
    let notices = states.into_iter().zip(2..).map(|((_, content), at)| {
        let mut notice = answer(at);
        notice.after = Some(at - 1);
        let mut chat = entry("chat", Kind::Chat, 0, content);
        (chat.rev, chat.place) = (at, "~~".into());
        notice.entries = vec![chat];
        notice
    });
    Told {
        name: "chat-states",
        opened,
        notices: notices.collect(),
    }
}

pub(in crate::list) fn chats() -> Vec<Told> {
    let recorded = recorded().map(|(name, chat)| Told {
        name,
        opened: chat.opened,
        notices: chat.notices,
    });
    let kinds = fixture!("chat-list-draft-6/every-kind.json");
    let simple = fixture!("chat-list-draft-6/every-kind-simple.json");
    let plain = fixture!("chat-list-draft-6/plain-text.json");
    let several = fixture!("chat-list-draft-6/several-in-one.json");
    recorded
        .chain([
            one_by_one("every-kind", kinds),
            one_by_one("every-kind-simple", simple),
            one_by_one("plain-text", plain),
            one_by_one("several-in-one", several),
            states(),
        ])
        .collect()
}

impl Pane {
    fn told(chat: &Told) -> Self {
        let mut pane = Self::new();
        pane.view = chat.opened.view;
        assert_eq!(pane.held.opened(&chat.opened), Taken::Done);
        pane.changed();
        pane.looks();
        pane
    }

    fn tell(&mut self, notice: &Answer) {
        assert_eq!(self.held.noticed(notice), Taken::Done);
        self.changed();
    }
}

/// [`Pane::looks`] holds after each notice and at each frame that what shows
/// is the beginning of the list with the person's own messages, that no row
/// changes its place and that nothing which shows goes away.
#[test]
fn a_recorded_chat_shows_from_its_beginning_up_to_the_front_and_ends_whole() {
    let mut waited = 0;
    for chat in chats() {
        // The next notice comes at once, in the middle of a word, or once
        // everything shows. With and without thinking in full.
        for (frames, thinking) in [(0, true), (1, false), (4, true), (4, false), (ALL, true)] {
            let mut pane = Pane::told(&chat);
            pane.thinking = thinking;
            pane.looks();
            for notice in &chat.notices {
                pane.tell(notice);
                waited += usize::from(pane.looks().due.is_some());
                pane.plays(frames);
            }
            pane.plays(ALL);
            assert_eq!(pane.shown.pace.front(), None, "{}", chat.name);
            assert_eq!(pane.looks().due, None);
            pane.is_whole();
            assert_eq!(pane.shown.above(), Edge::Whole);
            assert_eq!(pane.shown.below(), Edge::Whole);
        }
    }
    assert!(waited > 100, "little ever waited: {waited}");
}

#[test]
fn leaving_and_coming_back_at_any_notice_shows_the_same_rows_whole() {
    let mut cut_short = 0;
    for chat in chats() {
        for left in 0..=chat.notices.len() {
            // Nothing new while nobody looked, and one notice.
            for missed in 0..=1 {
                let mut pane = Pane::told(&chat);
                let (seen, rest) = chat.notices.split_at(left);
                for notice in seen {
                    pane.tell(notice);
                    pane.looks();
                    pane.plays(1);
                }
                cut_short += usize::from(pane.looks().due.is_some());
                let before = pane.keys();
                pane.shown.leave();
                assert_eq!(pane.keys(), before, "it stays as it is");
                let (missed, rest) = rest.split_at(missed.min(rest.len()));
                for notice in missed {
                    pane.tell(notice);
                }
                pane.now += FRAME;
                let took = pane.looks();
                assert_eq!(took.due, None, "{}: words are played again", chat.name);
                pane.is_whole();
                // The rows from before stand there in their order.
                let after = pane.keys();
                let mut after = after.iter();
                if missed.is_empty() {
                    let still = |key: &String| after.any(|other| other == key);
                    let notes = |key: &&String| !key.ends_with(":fallback");
                    assert!(before.iter().filter(notes).all(still), "{}", chat.name);
                }
                // What comes next comes at the pace again.
                for notice in rest {
                    pane.tell(notice);
                    pane.looks();
                }
                pane.plays(ALL);
                pane.is_whole();
            }
        }
    }
    assert!(cut_short > 20, "it was hardly ever left early: {cut_short}");
}
