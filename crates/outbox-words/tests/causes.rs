//! What a message says when its computer has given a reason of its own.

mod cases;

use std::{fmt::Write as _, fs, path::Path};

use chat_outbox::{
    Causes, ComputerId, FonsoId, ForNow, PausedBy, Room, Shows, State, To, WaitsFor, Why,
};
use outbox_words::{Around, Device, Help, Language, Names, Says, Step, message, unsent};
use sentences::text;
use serde_json::{Value, json};

const NEXT: i64 = 1_800_000_060_000;
const END: i64 = 1_800_000_120_000;

struct Named;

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
        None
    }
}

fn causes(list: Value) -> Causes {
    serde_json::from_value(Value::String(list.to_string())).unwrap()
}

/// Only the person can end it.
fn key() -> Causes {
    causes(
        json!([{"module": "llm-runner", "code": "key_refused", "group": "sign_in",
        "values": {"provider": {"id": "anthropic"}}}]),
    )
}

/// It ends by itself. It has no module, so it's from whoever has answered.
fn stopping() -> Causes {
    causes(json!([{"code": "module_stopping", "group": "service"}]))
}

/// From a computer that is newer than the app.
fn later() -> Causes {
    causes(json!([{"code": "moon_is_full", "group": "permission", "values": {"phase": "full"}}]))
}

fn to_rowan() -> To {
    To::Fonso {
        fonso: FonsoId::new("fonso-1"),
        mode: None,
    }
}

fn to_the_room() -> To {
    To::Room {
        room: Room {
            computer: ComputerId::new("computer-1"),
            room: "room-1".into(),
        },
        urgent: false,
        answers: None,
    }
}

fn with(state: &State, its: Causes) -> State {
    let mut state = state.clone();
    if let State::Waiting { causes, .. } | State::Stopped { causes, .. } = &mut state {
        *causes = Some(its);
    }
    state
}

fn stopped(why: Why, its: Causes) -> State {
    State::Stopped {
        why,
        code: None,
        since: 0,
        causes: Some(its),
        account_reset_at_ms: None,
    }
}

fn waits(what: WaitsFor, its: Causes) -> State {
    State::Waiting {
        what,
        since: 0,
        may_have_arrived: false,
        causes: Some(its),
        account_reset_at_ms: None,
    }
}

fn says(state: &State, to: &To, language: Language) -> Says {
    let computer = ComputerId::new("computer-1");
    let around = Around {
        language,
        device: Device::IPhone,
        is_offline: false,
        names: &Named,
        fonso_is_on: Some(&computer),
    };
    message(state, to, &around).unwrap()
}

fn body(says: &Says) -> String {
    text(says.text.as_ref().unwrap())
}

fn is_a_reference(name: &str, page: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/causes")
        .join(name);
    if std::env::var_os("UPDATE").is_some() {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, page).unwrap();
    }
    assert!(
        fs::read_to_string(&path).is_ok_and(|was| was == page),
        "read and update {path:?}"
    );
}

/// Every reason to wait or to stop, and whether a cause may stand in the place of its sentence. A new one shows up in this list.
#[test]
fn where_a_computers_own_reason_may_stand() {
    let mut page = String::new();
    for (name, state, _) in cases::states(&ComputerId::new("computer-1")) {
        // The times beside a reason make no difference.
        let has_times = [", next", ", end", ", same", ", time"]
            .iter()
            .any(|time| name.contains(time));
        // Nothing is said while only the files are going out.
        let is_silent = matches!(
            state,
            State::Waiting {
                what: WaitsFor::Files,
                ..
            }
        );
        if !matches!(state, State::Waiting { .. } | State::Stopped { .. }) || has_times || is_silent
        {
            continue;
        }
        let own = says(&state, &to_rowan(), Language::English);
        let changes = |its| says(&with(&state, its), &to_rowan(), Language::English) != own;
        let place = match (changes(stopping()), changes(later())) {
            (false, false) => "no",
            (true, false) => "a known one",
            (true, true) => "any",
            (false, true) => panic!("{name}: only one that nobody knows"),
        };
        let _ = writeln!(page, "{name}: {place}");
    }
    is_a_reference("places.txt", &page);
}

#[test]
fn references() {
    let refused = |by, next, until| WaitsFor::Refusal { by, next, until };
    let limit = || ForNow::AccountLimit;
    let ended = |until| Why::Refused { by: limit(), until };
    let service = || WaitsFor::Service(ComputerId::new("computer-1"));
    let paused = || ForNow::ReplyPaused(PausedBy::SignIn);
    let two = causes(json!([
        {"module": "llm-runner", "code": "message_not_delivered", "group": "other"},
        {"module": "occipital", "code": "module_stopping", "group": "service"},
    ]));
    let cases = [
        (
            "Waiting, end alone, key",
            waits(refused(limit(), None, Some(END)), key()),
        ),
        (
            "Waiting, end alone, stopping",
            waits(refused(limit(), None, Some(END)), stopping()),
        ),
        (
            "Waiting, next first, key",
            waits(refused(limit(), Some(NEXT), Some(END)), key()),
        ),
        (
            "Waiting, busy, unknown",
            waits(refused(ForNow::Busy, None, Some(END)), later()),
        ),
        (
            "Waiting, reply paused, key",
            waits(refused(paused(), None, None), key()),
        ),
        (
            "Waiting for the service, stopping",
            waits(service(), stopping()),
        ),
        ("Waiting for the service, key", waits(service(), key())),
        (
            "Waiting for the service, unknown",
            waits(service(), later()),
        ),
        ("Stopped, key", stopped(Why::Unknown, key())),
        ("Stopped, stopping", stopped(Why::Unknown, stopping())),
        ("Stopped, unknown", stopped(Why::Unknown, later())),
        ("Stopped, two", stopped(Why::NotDelivered(None), two)),
        ("Stopped after refusals, key", stopped(ended(None), key())),
        (
            "Stopped after refusals, stopping",
            stopped(ended(None), stopping()),
        ),
        (
            "Stopped until a time, key",
            stopped(ended(Some(END)), key()),
        ),
        (
            "Stopped until a time, stopping",
            stopped(ended(Some(END)), stopping()),
        ),
    ];
    for language in Language::ALL {
        let mut page = String::new();
        for (name, state) in &cases {
            if !page.is_empty() {
                page.push('\n');
            }
            let _ = writeln!(page, "{name}");
            for (form, to) in [("Fonso", to_rowan()), ("room", to_the_room())] {
                let says = says(state, &to, language);
                let _ = writeln!(page, "  {form}: {} | {}", text(&says.title), body(&says));
                if let Some(help) = &says.helps {
                    let _ = writeln!(page, "    [{help:?}]");
                }
                for line in says.details.iter().flat_map(|details| details.lines()) {
                    let _ = writeln!(page, "    > {line}");
                }
            }
        }
        is_a_reference(&format!("{}.txt", language.tag()), &page);
    }
}

/// The page opens what the cause is about, rather than what the app would have offered for its own sentence.
#[test]
fn what_helps_against_the_cause_is_offered() {
    let says = says(
        &stopped(Why::NotDelivered(None), key()),
        &to_rowan(),
        Language::English,
    );
    assert_eq!(says.helps, Some(Help::Step(Step::OpenSignIns)));
    let own = Why::Refused {
        by: ForNow::ReplyPaused(PausedBy::SpendLimit),
        until: None,
    };
    let says = self::says(&stopped(own, stopping()), &to_rowan(), Language::English);
    assert_eq!(
        says.helps,
        Some(Help::Step(Step::RaiseLimit)),
        "it's still the way out"
    );
}

#[test]
fn an_entry_of_the_list_says_it_like_the_message_itself() {
    let content = json!({"state":"unsent", "reason": "x", "detail": {"causes": [{"code": "module_stopping", "group": "service"}]}});
    let Shows::Refused(entry) = Shows::read("refused", content.as_object().unwrap()) else {
        panic!("it was refused");
    };
    let computer = ComputerId::new("computer-1");
    let around = Around {
        language: Language::English,
        device: Device::IPhone,
        is_offline: false,
        names: &Named,
        fonso_is_on: Some(&computer),
    };
    let its = unsent(&entry, &to_rowan(), &around);
    let state = stopped(Why::NotDelivered(Some("x".into())), stopping());
    assert_eq!(its, message(&state, &to_rowan(), &around).unwrap());
}

/// What comes from outside can't take the app's own sentence away.
#[test]
fn a_list_that_nobody_can_read_changes_nothing() {
    let bare = State::Stopped {
        why: Why::Unknown,
        code: None,
        since: 0,
        causes: None,
        account_reset_at_ms: None,
    };
    let own = says(&bare, &to_rowan(), Language::English);
    for list in [
        json!([{}]),
        json!([{"code": "X Y", "group": "service"}]),
        json!([{"code": 7, "group": "service"}]),
    ] {
        assert_eq!(
            says(&with(&bare, causes(list)), &to_rowan(), Language::English),
            own
        );
    }
}
