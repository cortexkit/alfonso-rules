//! The recorded chats of every runner, answer by answer and in any order.

use super::*;

const CHATS: [(&str, &str); 9] = [
    (
        "antigravity",
        fixture!("chat-list-played-draft-6/antigravity.json"),
    ),
    (
        "anthropic",
        fixture!("chat-list-played-draft-6/anthropic.json"),
    ),
    (
        "claude-code",
        fixture!("chat-list-played-draft-6/claude-code.json"),
    ),
    ("gemini", fixture!("chat-list-played-draft-6/gemini.json")),
    (
        "openai-chat",
        fixture!("chat-list-played-draft-6/openai-chat.json"),
    ),
    (
        "openai-responses",
        fixture!("chat-list-played-draft-6/openai-responses.json"),
    ),
    (
        "openai-responses-no-summary",
        fixture!("chat-list-played-draft-6/openai-responses-no-summary.json"),
    ),
    (
        "opencode2",
        fixture!("chat-list-played-draft-6/opencode2.json"),
    ),
    ("pi", fixture!("chat-list-played-draft-6/pi.json")),
];

#[derive(serde::Deserialize)]
pub(in crate::list) struct Recorded {
    pub opened: Answer,
    pub notices: Vec<Answer>,
    pub screen: Vec<Entry>,
}

pub(in crate::list) fn recorded() -> impl Iterator<Item = (&'static str, Recorded)> {
    let read = |json| serde_json::from_str(json).unwrap();
    CHATS
        .into_iter()
        .map(move |(name, json)| (name, read(json)))
}

/// What a row says, in short.
fn says(thing: &Thing) -> String {
    match thing {
        Thing::Item(item) => match &**item {
            Item::User(user) => format!("person: {}", user.text),
            Item::Said(said) => format!("said: {}", said.markdown),
            Item::Commentary { text, .. } => format!("between calls: {text}"),
            Item::Line(line) => format!("line: {}", line.text),
            Item::Message(sent) => format!("to another: {}", sent.text),
            Item::Ask(card) => format!("ask: {} ({})", card.question, card.stands),
            Item::Arrivals(card) => {
                let how = card
                    .delivery
                    .as_ref()
                    .map(|delivery| delivery.label(crate::Language::English));
                let rows = card.rows.iter().map(|row| {
                    let said = [&row.subject, &row.lead, &Some(row.text.clone())];
                    let said = said.into_iter().flatten().cloned();
                    said.collect::<Vec<_>>().join(" | ")
                });
                format!("{how:?}: {}", rows.collect::<Vec<_>>().join("; "))
            }
            other => format!("{other:?}"),
        },
        Thing::Entry(entry) => match &**entry {
            items::Entry::Call(call) => {
                format!("call: {} {:?} {}", call.title, call.trailing, call.took)
            }
            items::Entry::Reasoning(thought) => format!("thought: {}", thought.text),
            items::Entry::Notice(notice) => format!("notice: {}", notice.text),
        },
    }
}

/// Holds a list to the entries the recording says a screen shows.
fn shows(bench: &Bench, screen: &[Entry], name: &str) {
    let mut whole = Bench::of(screen.to_vec());
    whole.setting = bench.setting.clone();
    same(name, &parts(&bench.making), &parts(&whole.making));
    let keys: Vec<String> = screen.iter().map(|one| key(&one.id, one.kind)).collect();
    let drawn = bench.making.parts().iter().map(|part| part.key.to_string());
    same(name, &drawn.collect::<Vec<_>>(), &keys);
}

#[test]
fn every_recorded_chat_ends_as_its_screen_says() {
    for (name, chat) in recorded() {
        let mut bench = Bench::new();
        assert_eq!(bench.held.opened(&chat.opened), Taken::Done);
        bench.draw();
        for notice in &chat.notices {
            assert_eq!(bench.held.noticed(notice), Taken::Done);
            bench.draw();
        }
        shows(&bench, &chat.screen, name);
    }
}

/// The rows of two of them in words, so that a mistake that both ways of
/// making them share shows as well.
#[test]
fn a_recorded_chat_reads_as_it_was_told() {
    for (chat, rows) in [
        (
            "opencode2",
            vec![
                "person: Write a short reply and call the echo tool.",
                "between calls: Ordered reply",
                "call: conformance_echo None 570 ms",
                "between calls: All done",
            ],
        ),
        (
            "claude-code",
            vec![
                "person: Write a short reply and call the echo tool.",
                "between calls: Ordered reply",
                "call: conformance_echo Some(Running { elapsed: None }) ",
            ],
        ),
        (
            "anthropic",
            vec![
                "thought: Weighing the order.",
                "between calls: Checking the order.",
                // A call of this tool that names no action.
                "call: Work:  None 2 ms",
            ],
        ),
    ] {
        let (_, recorded) = recorded().find(|(name, _)| *name == chat).unwrap();
        let bench = Bench::of(recorded.screen);
        let said: Vec<String> = bench.things().iter().map(says).collect();
        assert_eq!(said, rows, "{chat}");
    }
}

/// One chat with every kind of entry but a file of a reply and a step that only
/// closed its turn. Its last entry is what a run was told before its first
/// message, and a chat draws nothing for that.
#[test]
fn a_chat_of_every_kind_reads_as_it_was_told() {
    let read = |json| -> Answer { serde_json::from_str(json).unwrap() };
    let whole = read(fixture!("chat-list-draft-6/every-kind.json"));
    let mut bench = Bench::new();
    assert_eq!(bench.held.opened(&whole), Taken::Done);
    bench.draw();
    let said: Vec<String> = bench.things().iter().map(says).collect();
    assert_eq!(
        said,
        [
            "person: Is the page ready?",
            "between calls: Working on it.",
            "Some(\"Woken\"): Agent Coordination | Inbox: 1 notice.",
            "person: What is wrong here?",
            "line: You stopped the previous reply.",
            "thought: The banner is cut off.",
            "between calls: Checking the picture.",
            "said: The banner is too wide for a phone.",
            "ask: Make the banner narrower? (Asked)",
            "call: false Some(Text(Note { text: \"Failed\", tone: Danger })) 300 ms",
            "to another: Thanks, that works.",
            "Some(\"Woken\"): No answer | The default applied. | Should the optional review run?",
            "person: Is the release ready to tag?",
            "line: No reply saved",
            "between calls: Answered by another model.",
            "line: This part of the chat can\u{2019}t be read.",
            "None: Automations | Flow run finished.",
        ]
    );
    assert!(
        bench.held.entry("m15").is_some(),
        "the instructions are held"
    );
    let Item::User(photo) = bench.item("c-photo:person") else {
        panic!("the person's bubble");
    };
    assert_eq!((photo.files.len(), photo.files[0].width), (1, Some(640)));

    // The Simple view of it, and the same chat as an app gets it that asks
    // for no more than that.
    bench.view = View::Simple;
    bench.draw();
    let mut simple = Bench::new();
    simple.view = View::Simple;
    let answer = read(fixture!("chat-list-draft-6/every-kind-simple.json"));
    assert_eq!(simple.held.opened(&answer), Taken::Done);
    simple.draw();
    same("Simple", &parts(&bench.making), &parts(&simple.making));

    // What the Fonso says may have display tags, in either view.
    for bench in [bench, simple] {
        let Item::Said(said) = bench.item("m6#ccall_say:say") else {
            panic!("words to the person");
        };
        let (stamp, goes_on) = said.rich.expect("the recording marks it as rich");
        assert_eq!((&*stamp.dialect, goes_on), ("1.0", false));
        assert!(stamp.catalog_digest.starts_with("4e256f56"));
    }
}

/// The host wrote two messages of the person's and a notice into one stored
/// message. Each is a row of its own, and says who sent it.
#[test]
fn several_messages_in_one_stored_one_are_a_row_each() {
    let answer = fixture!("chat-list-draft-6/several-in-one.json");
    let answer: Answer = serde_json::from_str(answer).unwrap();
    let mut bench = Bench::new();
    assert_eq!(bench.held.opened(&answer), Taken::Done);
    bench.draw();
    let said: Vec<String> = bench.things().iter().map(says).collect();
    assert_eq!(
        said,
        [
            "person: First thing.",
            "person: Second thing.",
            "None: Agent Coordination | The build finished.",
            "between calls: Working on it.",
        ]
    );
    let parts = bench.making.parts().iter();
    let rows: Vec<(&str, Option<&str>)> = parts
        .map(|part| (&*part.key, part.origin.as_deref()))
        .collect();
    assert_eq!(
        rows,
        [
            ("c-first:person", Some("m1")),
            ("c-second:person", Some("m1")),
            ("m1#s2:arrival", Some("m1")),
            ("m2#k0:passage", Some("m2")),
        ]
    );
}

#[test]
fn a_recorded_message_that_waits_says_so() {
    #[derive(serde::Deserialize)]
    struct Waits {
        entries: Vec<Entry>,
    }
    let waits: Waits = serde_json::from_str(fixture!("chat-list-draft-6/waiting.json")).unwrap();
    let bench = Bench::of(waits.entries);
    let Item::User(user) = bench.item("c-1:person") else {
        panic!("the person's bubble");
    };
    assert_eq!(user.text, "And the hour before that?");
    let sending = user.sending.expect("it waits");
    // The runner is away and takes the message as soon as it is back.
    assert_eq!(sending.text, "Sending\u{2026}");
}

/// A Fonso without `say`: in its first turn the closing words alone are to
/// the person, in its second everything it writes. The notice came with the
/// result of the call it stands under.
#[test]
fn a_chat_without_say_shows_what_is_said_at_every_level() {
    let answer = fixture!("chat-list-draft-6/plain-text.json");
    let answer: Answer = serde_json::from_str(answer).unwrap();
    let mut bench = Bench::new();
    assert_eq!(bench.held.opened(&answer), Taken::Done);
    bench.draw();
    let read: Vec<String> = bench.things().iter().map(says).collect();
    assert_eq!(
        read,
        [
            "person: Which files are there?",
            "between calls: Let me look.",
            "call: ls None 300 ms",
            "notice: The background command finished.",
            "said: Only README.md.",
            "person: What does it say?",
            "said: I'm reading it.",
            "call: README.md None ",
            "said: It has one section.",
        ]
    );
    // The call and the notice are one block of work.
    let parts = bench.making.parts();
    assert!(!parts.get("rode/aft/bash-1:arrival").unwrap().begins_work);

    let to_the_person = |said: &String| said.starts_with("said") || said.starts_with("person");
    let expected: Vec<String> = read.into_iter().filter(to_the_person).collect();
    for (level, list) in Level::ALL.into_iter().zip(&bench.lists) {
        let items = list.iter().filter_map(|row| match &row.what {
            steps::What::Item(item) => Some(says(&Thing::Item(item.clone()))),
            _ => None,
        });
        let shown: Vec<String> = items.filter(to_the_person).collect();
        assert_eq!(shown, expected, "{}", level.name(crate::Language::English));
    }
}

/// Numbers by chance. The same seed always gives the same ones.
pub(in crate::list) struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn below(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides.max(1) as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }
}

/// A recorded chat as the computer has it after each of its notices, to
/// answer a read or an opening from any of these moments.
struct Computer {
    notices: Vec<Answer>,
    moments: Vec<(u64, Vec<Entry>)>,
}

impl Computer {
    fn new(chat: &Recorded) -> Self {
        let mut held = Held::new();
        assert_eq!(held.opened(&chat.opened), Taken::Done);
        let all = |held: &Held| -> Vec<Entry> {
            let runs = held.runs(View::Full);
            let runs = runs.iter().flat_map(|run| run.entries.iter().copied());
            runs.chain(held.chat()).cloned().collect()
        };
        let mut moments = vec![(chat.opened.as_of, all(&held))];
        for notice in &chat.notices {
            assert_eq!(held.noticed(notice), Taken::Done);
            moments.push((notice.as_of, all(&held)));
        }
        Self {
            notices: chat.notices.clone(),
            moments,
        }
    }

    /// Everything from one entry to another, as it was at a moment.
    fn stretch(&self, moment: usize, view: View, dice: Option<&mut Dice>) -> Answer {
        let (as_of, entries) = &self.moments[moment];
        let mut stretch = Stretch::default();
        if let Some(dice) = dice {
            let places: Vec<&String> = entries.iter().map(|entry| &entry.place).collect();
            let (a, b) = (dice.below(places.len()), dice.below(places.len()));
            stretch.from = (!dice.once_in(3)).then(|| places[a.min(b)].clone());
            stretch.before = (!dice.once_in(3)).then(|| places[a.max(b)].clone());
        }
        let mut answer = answer(*as_of);
        answer.view = view;
        let covered = entries.iter().filter(|entry| stretch.covers(&entry.place));
        let covered = covered.filter(|entry| view == View::Full || entry.simple);
        answer.entries = covered.cloned().collect();
        answer.stretches = vec![stretch];
        answer
    }
}

/// One chat over a bad line: notices get lost and come twice, answers to
/// reads come late and in any order, the watch is opened again, stretches are
/// let go, and the screen changes between its two views.
fn plays(chat: &Recorded, case: u64) -> Bench {
    let mut dice = Dice::new(case);
    let computer = Computer::new(chat);
    let last = computer.notices.len();
    let mut bench = Bench::new();
    let mut now = dice.below(last + 1);
    let opens = |bench: &mut Bench, now: usize, view: View, dice: &mut Dice| {
        let part = (!dice.once_in(2)).then_some(dice);
        let taken = bench.held.opened(&computer.stretch(now, view, part));
        assert_eq!(taken, Taken::Done);
    };
    opens(&mut bench, now, View::Full, &mut dice);
    bench.draw();
    let mut reads: Vec<(Answer, u32)> = Vec::new();
    for _ in 0..60 {
        match dice.below(8) {
            0..=2 if now < last => {
                let notice = &computer.notices[now];
                now += 1;
                if !dice.once_in(6) {
                    bench.held.noticed(notice);
                }
                if dice.once_in(4) {
                    bench.held.noticed(notice);
                }
            }
            3 => {
                let view = [View::Full, View::Simple][dice.below(2)];
                let answer = computer.stretch(now, view, Some(&mut dice));
                reads.push((answer, bench.held.openings()));
            }
            4 | 5 if !reads.is_empty() => {
                let (answer, openings) = reads.swap_remove(dice.below(reads.len()));
                bench.held.read(&answer, openings);
            }
            6 if dice.once_in(3) => {
                let view = [View::Full, View::Simple][dice.below(2)];
                opens(&mut bench, now, view, &mut dice);
            }
            7 if dice.once_in(3) => {
                bench.view = [View::Full, View::Simple][dice.below(2)];
            }
            7 if dice.once_in(4) => {
                let gone = computer.stretch(now, View::Full, Some(&mut dice));
                bench.held.let_go(&gone.stretches[0]);
            }
            _ => continue,
        }
        if !dice.once_in(5) {
            bench.draw();
        }
    }
    bench.view = View::Full;
    let whole = computer.stretch(last, View::Full, None);
    assert_eq!(bench.held.opened(&whole), Taken::Done);
    bench.draw();
    bench
}

#[test]
fn a_recorded_chat_ends_the_same_in_any_order_of_its_answers() {
    for (name, chat) in recorded() {
        for case in 0..150 {
            let bench = plays(&chat, case);
            shows(&bench, &chat.screen, &format!("{name}, case {case}"));
        }
    }
}
