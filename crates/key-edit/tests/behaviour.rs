//! Tests the phone-facing interface and replays the vault's recordings.

#[path = "behaviour/login.rs"]
mod login;
#[path = "behaviour/pages.rs"]
mod pages;
#[path = "behaviour/random.rs"]
mod random;
#[path = "behaviour/recorded.rs"]
mod recorded;
#[path = "behaviour/state.rs"]
mod state;

use key_edit::{Action, Answer, Attempt, Event, IdInput, KeyEdit, Looked, Part, Reading};
use sentences::{Language, Sentence, text};
use serde_json::{Value, json};

const NAME: &str = "private-example";
const MEMBER: &str = "fed-computer:22222222222222222222222222222222";
const INC: &str = "0123456789abcdef0123456789abcdef";
const EN: Language = Language::English;

fn row(revision: u64) -> Value {
    json!({"name": NAME, "incarnation": INC, "revision": revision, "kind": "agent_api_key",
        "host": "private.example", "location": "authorization_bearer"})
}

fn got(edit: &mut KeyEdit, raw: Option<&Value>, ports: bool) -> Vec<Action> {
    let id = edit.begin_read();
    edit.apply(Event::Read {
        id,
        reading: Reading::Row(raw),
        rule_ports: ports,
    })
}

fn opened(raw: &Value, member: &str, ports: bool) -> KeyEdit {
    let mut edit = KeyEdit::new(
        raw["name"].as_str().unwrap().into(),
        member.into(),
        Some("Studio".into()),
    );
    edit.apply(Event::Access {
        connected: true,
        changes: Ok(()),
    });
    assert!(got(&mut edit, Some(raw), ports).is_empty());
    edit
}

fn fresh() -> KeyEdit {
    opened(&row(1), MEMBER, true)
}

fn change(edit: &mut KeyEdit, address: &str) {
    assert!(
        edit.apply(Event::WebsiteChanged(0, address.into()))
            .iter()
            .all(|a| !matches!(a, Action::Websites { .. } | Action::Key { .. }))
    );
}

fn key(edit: &mut KeyEdit) {
    edit.apply(Event::OpenReplace);
    edit.apply(Event::KeyChanged(Looked::Fine));
}

fn input(n: u64) -> IdInput {
    IdInput {
        unix_ms: n,
        random: [0; 10],
    }
}

fn press(edit: &mut KeyEdit, part: Part) -> Vec<Action> {
    edit.apply(Event::Press(part, input(100)))
}

fn attempt(actions: &[Action]) -> Attempt {
    actions
        .iter()
        .find_map(|action| match action {
            Action::Websites { attempt, .. } | Action::Key { attempt, .. } => Some(*attempt),
            _ => None,
        })
        .expect("one send action")
}

fn ended(edit: &mut KeyEdit, sent: &[Action], answer: Answer<'_>) -> Vec<Action> {
    edit.apply(Event::Ended(attempt(sent), answer))
}

fn shown(sentence: &Sentence) -> String {
    text(sentence)
}

fn has(actions: &[Action], sample: &Action) -> bool {
    actions
        .iter()
        .any(|a| std::mem::discriminant(a) == std::mem::discriminant(sample))
}
