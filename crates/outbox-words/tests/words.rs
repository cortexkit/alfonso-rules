//! Read every rendered form and the recorded chat waits and refusals in each language.

mod cases;

use std::{collections::BTreeMap, fmt::Write as _, fs, path::Path};

use chat_outbox::{
    Address, Awaits, Command, ComputerId, FonsoId, ForNow, Offers, Room, Shows, State, To, WaitsFor,
};
use outbox_words::{Around, Device, Language, Names, Says, buttons, held, message, unsent};
use sentences::{Of, Piece, TimeForm, text};
use serde_json::Value;

struct Named {
    here: bool,
}

impl Names for Named {
    fn fonso(&self, _: &FonsoId) -> Option<String> {
        Some("Rowan".into())
    }
    fn computer(&self, _: &ComputerId) -> Option<String> {
        Some("Den".into())
    }
    fn room(&self, _: &Room) -> Option<String> {
        Some("The Lantern".into())
    }
    fn model(&self, _: &str, _: &str) -> Option<String> {
        Some("Example 2".into())
    }
    fn is_here(&self, _: &ComputerId) -> bool {
        self.here
    }
}

#[test]
fn references() {
    let computer = ComputerId::new("computer-1");
    let to = [
        (
            "Fonso",
            To::Fonso {
                fonso: FonsoId::new("fonso-1"),
                mode: None,
            },
        ),
        (
            "chat",
            To::Chat {
                chat: Address {
                    computer: computer.clone(),
                    harness: "claude-code".into(),
                    session: "chat-1".into(),
                },
                mode: None,
            },
        ),
        (
            "room",
            To::Room {
                room: Room {
                    computer: computer.clone(),
                    room: "room-1".into(),
                },
                urgent: false,
                answers: None,
            },
        ),
    ];
    let remote = Named { here: false };
    let local = Named { here: true };
    let forms: [(&str, Device, &dyn Names); 7] = [
        ("Android named", Device::AndroidPhone, &remote),
        ("Android unnamed", Device::AndroidPhone, &()),
        ("iPhone named", Device::IPhone, &remote),
        ("iPad named", Device::IPad, &remote),
        ("computer here", Device::Computer, &local),
        ("computer remote named", Device::Computer, &remote),
        ("computer unnamed", Device::Computer, &()),
    ];
    let records = recordings();
    assert!(records.len() >= 20, "recorded chat messages weren't read");
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/words");
    let mut changed = Vec::new();
    for language in Language::ALL {
        let around = |device, names| Around {
            language,
            device,
            is_offline: false,
            names,
            fonso_is_on: Some(&computer),
        };
        let mut page = String::new();
        for (case, state, offline) in cases::states(&computer) {
            let _ = writeln!(page, "{case}");
            let mut rows: Vec<(String, Vec<String>)> = Vec::new();
            for (to_label, to) in &to {
                for (form, device, names) in forms {
                    let mut a = around(device, names);
                    a.is_offline = offline;
                    let line = message(&state, to, &a)
                        .map(|says| reading(says, language))
                        .unwrap_or_else(|| "—".to_owned());
                    let label = format!("{to_label} / {form}");
                    if let Some((_, same)) = rows.iter_mut().find(|(old, _)| old == &line) {
                        same.push(label);
                    } else {
                        rows.push((line, vec![label]));
                    }
                }
            }
            for (line, labels) in rows {
                if labels.len() == to.len() * forms.len() {
                    let _ = writeln!(page, "  {line}");
                } else {
                    let _ = writeln!(page, "  {}\n    {line}", labels.join(", "));
                }
            }
            page.push('\n');
        }

        let _ = writeln!(page, "Buttons");
        let offers = Offers {
            agree: true,
            try_now: true,
            send_again: true,
            edit: true,
            delete: true,
        };
        for (command, label) in buttons(&offers, language) {
            assert_eq!(label.language, language);
            let _ = writeln!(page, "  {command:?}: {}", text(&label));
        }

        let _ = writeln!(page, "\nRecorded chat entries");
        for (key, shows) in &records {
            let a = around(Device::IPhone, &remote);
            let (_, chat) = &to[1];
            let says = match shows {
                Shows::Waits { awaits } => {
                    held(awaits.as_ref().unwrap_or(&Awaits::default()), chat, &a)
                }
                Shows::Refused(failure) => unsent(failure, chat, &a),
                _ => panic!("a recording without a wait or refusal"),
            };
            let _ = writeln!(page, "  {key}\n    {}", reading(says, language));
        }

        let path = folder.join(format!("{}.txt", language.tag()));
        if std::env::var_os("UPDATE").is_some() {
            fs::create_dir_all(&folder).unwrap();
            fs::write(&path, &page).unwrap();
        }
        if fs::read_to_string(&path).ok().as_deref() != Some(&page) {
            changed.push(path);
        }
    }
    assert!(
        changed.is_empty(),
        "read and update these references: {changed:?}"
    );
}

fn reading(says: Says, language: Language) -> String {
    assert_eq!(says.title.language, language);
    let mut line = text(&says.title);
    assert!(!line.trim().is_empty(), "empty title in {language:?}");
    if let Some(body) = says.text {
        assert_eq!(body.language, language);
        let body = text(&body);
        assert!(!body.trim().is_empty(), "empty text under {line}");
        let _ = write!(line, " | {body}");
    }
    if let Some(help) = says.helps {
        let _ = write!(line, " [{help:?}]");
    }
    line
}

fn recordings() -> BTreeMap<String, Shows> {
    fn read(value: &Value, out: &mut Vec<Shows>) {
        match value {
            Value::Object(object) => {
                if let Some((state, content)) = match object.get("state").and_then(Value::as_str) {
                    Some("waiting" | "refused")
                        if object.get("kind").and_then(Value::as_str) == Some("person") =>
                    {
                        object
                            .get("state")
                            .and_then(Value::as_str)
                            .zip(object.get("content").and_then(Value::as_object))
                    }
                    Some("queued") if object.contains_key("clientMessageId") => {
                        Some(("waiting", object))
                    }
                    Some("unsent") if object.contains_key("clientMessageId") => {
                        Some(("refused", object))
                    }
                    _ => None,
                } {
                    out.push(Shows::read(state, content));
                }
                for child in object.values() {
                    read(child, out);
                }
            }
            Value::Array(values) => values.iter().for_each(|child| read(child, out)),
            _ => {}
        }
    }

    fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<String, Shows>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, root, out);
            } else if path.extension().is_some_and(|ext| ext == "json") {
                let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                let mut entries = Vec::new();
                read(&value, &mut entries);
                for (i, shows) in entries.into_iter().enumerate() {
                    let file = path.strip_prefix(root).unwrap().to_string_lossy();
                    out.insert(format!("{file} #{}", i + 1), shows);
                }
            }
        }
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../chat-outbox/fixtures");
    let mut rows = BTreeMap::new();
    walk(&root, &root, &mut rows);
    rows
}

#[test]
fn names_stay_one_visible_piece_and_never_show_an_id() {
    struct Odd;
    impl Names for Odd {
        fn fonso(&self, _: &FonsoId) -> Option<String> {
            Some("A\nB\u{200b}".into())
        }
        fn computer(&self, _: &ComputerId) -> Option<String> {
            Some("\u{200b}".into())
        }
        fn room(&self, _: &Room) -> Option<String> {
            None
        }
        fn model(&self, _: &str, _: &str) -> Option<String> {
            None
        }
    }
    let computer = ComputerId::new("opaque-id");
    let to = To::Fonso {
        fonso: FonsoId::new("another-id"),
        mode: None,
    };
    for language in Language::ALL {
        let a = Around {
            language,
            device: Device::AndroidPhone,
            is_offline: false,
            names: &Odd,
            fonso_is_on: Some(&computer),
        };
        let says = held(&Awaits::default(), &to, &a);
        assert!(says.title.pieces.contains(&Piece::Name {
            text: "A B".into(),
            of: Of::Fonso,
            id: Some("another-id".into())
        }));
        let line = text(&says.title);
        assert!(!line.contains("opaque-id") && !line.contains("another-id"));
        assert!(!line.contains(['\n', '\u{200b}']));
    }
}

#[test]
fn only_offered_commands_are_buttons() {
    let result = buttons(
        &Offers {
            try_now: true,
            edit: true,
            ..Offers::default()
        },
        Language::English,
    );
    let result: Vec<_> = result
        .iter()
        .map(|(command, label)| (*command, text(label)))
        .collect();
    assert_eq!(
        result,
        [
            (Command::TryNow, "Try now".into()),
            (Command::Edit, "Edit".into())
        ]
    );
    assert!(buttons(&Offers::default(), Language::English).is_empty());
}

#[test]
fn the_earlier_time_wins_and_an_earlier_unconfirmed_try_takes_precedence() {
    let a = Around {
        language: Language::English,
        device: Device::Computer,
        is_offline: false,
        names: &(),
        fonso_is_on: None,
    };
    let to = To::Fonso {
        fonso: FonsoId::new("fonso-1"),
        mode: None,
    };
    let wait = |next, until, may_have_arrived| {
        let state = State::Waiting {
            what: WaitsFor::Refusal {
                by: ForNow::AccountLimit,
                next: Some(next),
                until: Some(until),
            },
            may_have_arrived,
            since: 9_000,
            causes: None,
            account_reset_at_ms: None,
        };
        message(&state, &to, &a).unwrap()
    };
    for (next, until, description) in [
        (1_000, 2_000, "Next try:"),
        (2_000, 1_000, "keeps trying until"),
        (1_000, 1_000, "keeps trying until"),
    ] {
        let says = wait(next, until, false);
        let body = if next < until {
            assert!(says.text.is_none());
            assert!(text(&says.title).starts_with("Usage limit reached. Next try:"));
            says.title
        } else {
            says.text.unwrap()
        };
        assert!(text(&body).contains(description));
        assert_eq!(
            body.pieces
                .iter()
                .filter(|piece| matches!(piece, Piece::Time { .. }))
                .collect::<Vec<_>>(),
            [&Piece::Time {
                at: 1_000,
                form: TimeForm::Moment
            }]
        );
    }
    let unsure = wait(1_000, 2_000, true);
    assert_eq!(text(&unsure.title), "No confirmation yet");
    assert!(
        !unsure
            .text
            .unwrap()
            .pieces
            .iter()
            .any(|piece| matches!(piece, Piece::Time { .. }))
    );
}

#[test]
fn chinese_sets_a_space_beside_a_fonso_without_a_name_and_none_beside_a_chat() {
    let a = Around {
        language: Language::SimplifiedChinese,
        device: Device::AndroidPhone,
        is_offline: false,
        names: &(),
        fonso_is_on: None,
    };
    let paused = |to: To| {
        let state = State::Stopped {
            why: chat_outbox::Why::Paused,
            code: None,
            since: 0,
            causes: None,
            account_reset_at_ms: None,
        };
        text(&message(&state, &to, &a).unwrap().text.unwrap())
    };
    let fonso = To::Fonso {
        fonso: FonsoId::new("fonso-1"),
        mode: None,
    };
    let chat = To::Chat {
        chat: Address {
            computer: ComputerId::new("computer-1"),
            harness: "claude-code".into(),
            session: "chat-1".into(),
        },
        mode: None,
    };
    assert_eq!(paused(fonso), "这个 Fonso 已暂停。");
    assert_eq!(paused(chat), "这段聊天已暂停。");
}
