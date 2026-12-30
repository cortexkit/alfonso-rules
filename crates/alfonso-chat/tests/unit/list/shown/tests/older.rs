//! The line above a chat of which the older messages can't be read (rule 9), in
//! the recorded answers `chat-list-rollback-v1` and in made-up ones.

use super::*;
use crate::list::making::About;
use crate::list::now::Now;

const UPDATE: &str = "Older messages need a newer version of CortexKit. \
                      Update it on studio to read them.";
const NO_ADVICE: &str = "Older messages can\u{2019}t be shown right now.";

const TAIL: &str = fixture!("chat-list-rollback-v1/tail.json");
const UNKNOWN: &str = fixture!("chat-list-rollback-v1/unknown.json");
const REOPENED: &str = fixture!("chat-list-rollback-v1/reopened.json");

fn recorded(answer: &str) -> Answer {
    serde_json::from_str(answer).unwrap()
}

fn on_studio() -> Pane {
    let mut pane = Pane::new();
    pane.app.computer = Some("studio".into());
    pane
}

/// The watch has opened with a recorded answer. Another log fills another list,
/// and the pane changes over to it.
fn opens(pane: &mut Pane, answer: &str) {
    let mut held = Held::new();
    assert_eq!(held.opened(&recorded(answer)), Taken::Done);
    pane.held = held;
    pane.changed();
    pane.looks();
    pane.plays(ALL);
}

/// What the line says, if it is there. It is the first row then, at every level.
fn line_above(pane: &Pane) -> Option<String> {
    let keys = pane.keys();
    let at = keys.iter().position(|key| *key == OLDER_UNAVAILABLE);
    for (level, view, rows) in &pane.levels {
        let row = rows.iter().position(|row| *row.key == *OLDER_UNAVAILABLE);
        assert_eq!(row, at, "{level:?}");
        // No entry gives it a time or a day, and nothing goes to it.
        let parts = pane.shown.making().parts();
        assert_eq!(view.first_entry(parts, OLDER_UNAVAILABLE), None);
        assert_eq!(view.span(parts, OLDER_UNAVAILABLE), None);
    }
    assert!(at.is_none_or(|at| at == 0), "{keys:?}");
    at?;
    let Item::Line(says) = pane.item(OLDER_UNAVAILABLE) else {
        panic!("it is a line of the app's");
    };
    // The words, and nothing beside them: no button, no countdown, no quote.
    let bare = line(says.id.clone(), LineTone::Quiet, says.text.clone());
    assert_eq!(says, bare);
    Some(says.text)
}

/// The keys of everything but that line.
fn messages(pane: &Pane) -> Vec<String> {
    let keys = pane.keys().into_iter();
    keys.filter(|key| key != OLDER_UNAVAILABLE).collect()
}

fn state(content: Value) -> Entry {
    let mut chat = entry("chat", Kind::Chat, 0, content);
    chat.place = "~~".into();
    chat.message = None;
    chat.simple = true;
    chat
}

#[test]
fn rule_9_the_recorded_answers_say_why_older_messages_are_missing() {
    let reads = |pane: &Pane| {
        let mut now = Now::new();
        now.take(&pane.held, &pane.held.runs(View::Full), None);
        now.older_unavailable
    };
    let mut pane = on_studio();
    opens(&mut pane, TAIL);
    assert_eq!(reads(&pane), Some(OlderUnavailable::NeedsUpdate));
    assert_eq!(line_above(&pane).as_deref(), Some(UPDATE));
    assert_eq!(messages(&pane)[0], "m21:person");
    assert_eq!(messages(&pane).len(), 19);
    pane.is_whole();

    let mut pane = on_studio();
    opens(&mut pane, UNKNOWN);
    assert_eq!(reads(&pane), Some(OlderUnavailable::Other));
    assert_eq!(line_above(&pane).as_deref(), Some(NO_ADVICE));
    assert_eq!(messages(&pane).len(), 19);

    let mut pane = on_studio();
    opens(&mut pane, REOPENED);
    assert_eq!((reads(&pane), line_above(&pane)), (None, None));
    assert_eq!(messages(&pane)[0], "m1:person");
}

#[test]
fn rule_9_the_messages_keep_their_keys_when_the_older_ones_come_and_go() {
    let mut pane = on_studio();
    opens(&mut pane, TAIL);
    let tail = messages(&pane);
    opens(&mut pane, REOPENED);
    assert_eq!(line_above(&pane), None);
    let all = messages(&pane);
    assert!(all.len() > tail.len() && all.ends_with(&tail));
    opens(&mut pane, TAIL);
    assert_eq!(line_above(&pane).as_deref(), Some(UPDATE));
    assert_eq!(messages(&pane), tail);
}

/// Pages above the boundary come as always, and the line comes with the last of
/// them.
#[test]
fn rule_9_it_waits_until_nothing_older_is_left_to_load() {
    let entries = recorded(TAIL).entries;
    let from = |place: &str| {
        let at = entries.iter().position(|entry| *entry.place >= *place);
        entries[at.unwrap()..].to_vec()
    };
    let between = |above: &str, below: &str| {
        let mut page = from(above);
        page.retain(|entry| *entry.place < *below);
        for entry in &mut page {
            entry.rev = 1;
        }
        page
    };
    let (last, middle) = ("0000000028", "0000000024");
    let mut pane = on_studio();
    pane.opens(Some(last), from(last));
    pane.looks();
    assert_eq!((pane.shown.above(), line_above(&pane)), (Edge::More, None));
    pane.reads(Some(middle), Some(last), between(middle, last));
    pane.looks();
    assert_eq!((pane.shown.above(), line_above(&pane)), (Edge::More, None));
    pane.reads(None, Some(middle), between("", middle));
    pane.looks();
    assert_eq!(pane.shown.above(), Edge::Whole);
    assert_eq!(line_above(&pane).as_deref(), Some(UPDATE));
    pane.is_whole();
    // A pane further up in the chat, with a gap below it, is at the same top.
    pane.held.let_go(&Stretch::new(
        Some("0000000025".into()),
        Some("0000000027".into()),
    ));
    pane.changed();
    pane.looks();
    assert_eq!((pane.shown.above(), line_above(&pane)), (Edge::More, None));
    pane.around = Some("m21".into());
    pane.looks();
    assert_eq!(pane.shown.below(), Edge::More);
    assert_eq!(line_above(&pane).as_deref(), Some(UPDATE));
}

#[test]
fn rule_9_it_comes_and_goes_with_what_the_chat_says() {
    let known = json!({"cause": "sealed_history_not_requested", "sealedThrough": 20});
    let mut pane = on_studio();
    pane.opens(
        None,
        vec![
            person("p", 1, "And then?"),
            reply("a", 2, "Then I read on."),
        ],
    );
    pane.unsent = vec![unsent("u", "Wait")];
    pane.ending = Some(ended("It failed."));
    pane.looks();
    let shows = ["p:person", "a:passage", "end", "u:person"];
    assert_eq!(
        (line_above(&pane), messages(&pane)),
        (None, shows.map(str::to_owned).into())
    );
    for (member, says) in [
        (known.clone(), Some(UPDATE)),
        // Members that this version doesn't know.
        (
            json!({"cause": "sealed_history_not_requested", "sealedThrough": "20", "why": {}}),
            Some(UPDATE),
        ),
        (json!({"cause": "a_cause_of_next_year"}), Some(NO_ADVICE)),
        (Value::Null, None),
        (json!({"cause": 7, "sealedThrough": -1}), Some(NO_ADVICE)),
        (json!({}), Some(NO_ADVICE)),
        (json!([]), Some(NO_ADVICE)),
        (json!("sealed_history_not_requested"), Some(NO_ADVICE)),
        (known.clone(), Some(UPDATE)),
    ] {
        let touched = pane.notice(vec![state(json!({"olderUnavailable": member}))]);
        assert!(touched.touched.messages <= 1, "no message is made again");
        assert_eq!(line_above(&pane).as_deref(), says, "{member}");
        assert_eq!(messages(&pane), shows, "{member}");
    }
    // The same log goes on without the member.
    pane.notice(vec![state(json!({}))]);
    assert_eq!(
        (line_above(&pane), messages(&pane)),
        (None, shows.map(str::to_owned).into())
    );
}

#[test]
fn rule_9_it_follows_the_computers_name_and_the_language() {
    let mut pane = Pane::new();
    opens(&mut pane, TAIL);
    let says = |pane: &Pane| line_above(pane).unwrap();
    assert!(says(&pane).ends_with("Update it on that computer to read them."));
    pane.app.computer = Some("studio".into());
    let seen = Seen {
        held: &pane.held,
        setting: &pane.setting,
        outside: &pane.app,
    };
    let making = pane.shown.making_mut();
    let touched = making.heard(seen, About::Computer, &[""]);
    pane.checks(&touched);
    assert_eq!(says(&pane), UPDATE);
    pane.app.computer = Some("this computer".into());
    pane.setting.takes_back = false;
    pane.changed();
    pane.looks();
    assert!(says(&pane).ends_with("Update it on this computer to read them."));
}
