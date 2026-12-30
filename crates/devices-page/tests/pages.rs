//! Every state of the section in every language, in files that a person can read.

use std::{fmt::Write as _, fs, path::Path};

use computer_devices::{
    Action, Blocked, Clock, Effect, Identity, Machine, MutationReply, NotSent, Operations, Outcome,
    PageId, Refusal, Session, SessionId,
};
use devices_page::{Button, Naming, Section, outcome, question, section};
use sentences::{Language, Sentence, text};
use serde_json::{Value, json};

const COMPUTER: &str = "8cc5e76e360c2208d19ea6a490354c2f";
const PHONE: &str = "fbb9909c372069e8fb2edcbd4ef1f17a";
const LAPTOP: &str = "1663945714ac14c3d81ca17232fcd264";
const START: Clock = Clock {
    epoch: 1,
    steady_ms: 10,
};

fn known(id: &str) -> Option<String> {
    (id == "42bb44f0cde5c2b242eb0164777cae63").then(|| "Attic".to_owned())
}

fn naming(language: Language) -> Naming<'static> {
    Naming {
        language,
        computer: "Studio",
        known: &known,
    }
}

fn session() -> Session {
    Session {
        id: SessionId(1),
        authenticated: Identity::new(COMPUTER, PHONE).unwrap(),
        production_phone: true,
        operations: Operations {
            read: true,
            watch: true,
            rename: true,
            unpair: true,
            introduce: true,
        },
        approval_key: None,
    }
}

/// A computer's answer with each kind of row: the main computer, two of one name, one without any, one that this phone knows, a phone
/// that can approve things, a simulator, a kind from a later version, and this phone.
fn answer() -> Value {
    let id = |n: u32| format!("00000000-0000-4000-8000-000000000022:{n}");
    let row = |fingerprint: &str, name: Option<&str>, class: &str, connected: bool, can: &str| {
        let mut row = json!({"fingerprint": fingerprint, "class": class, "connected": connected, "pairing_id": id(0), "can": {"unpair": can}});
        if let Some(name) = name {
            row["name"] = json!(name);
        }
        row
    };
    let mut laptop = row(LAPTOP, Some("Laptop"), "computer", false, "yes");
    laptop["last_seen_ms"] = json!(1_789_999_998_000_u64);
    json!({
        "computer": {"fingerprint": COMPUTER, "name": "Studio at home"}, "phone": PHONE, "served_at_ms": 1_790_000_000_000_u64,
        "main": {"fingerprint": LAPTOP, "name": "Laptop"}, "can": {"rename": "yes", "leave": "yes"},
        "devices": [
            laptop,
            row("42bb44f0cde5c2b242eb0164777cae63", None, "computer", true, "yes"),
            row("bae93fea81e79281b7ba008980d59f0a", Some("Phone"), "phone", true, "check"),
            row("f607f61561f553af45ab936be7baa672", Some("Phone"), "phone", false, "unavailable"),
            row("7f343b4e27b5f5b85a5c9ec725811987", None, "sim", false, "yes"),
            row("daba700a7d933651835618c4a927d9ed", Some("Glasses"), "glasses", true, "yes"),
            row(PHONE, Some("Pocket phone"), "phone", true, "self"),
        ],
        "missing_links": [{"left": LAPTOP, "right": "42bb44f0cde5c2b242eb0164777cae63", "state": "not_paired", "can": {"introduce": "yes"}}],
    })
}

fn open(session: Session, answer: Option<&Value>) -> Machine {
    let mut machine = Machine::new(PageId(1), Identity::new(COMPUTER, PHONE).unwrap());
    let effects = machine.set_session(Some(session));
    if let (Some(Effect::Read(call)), Some(answer)) = (effects.first(), answer) {
        machine.page_reply(&call.ticket, &answer.to_string(), START);
    }
    machine
}

/// Pairs the two computers and loses the answer.
fn unsettled() -> Machine {
    let mut machine = open(session(), Some(&answer()));
    let key = machine
        .view()
        .controls
        .iter()
        .find(|c| matches!(c.action, Action::Introduce { .. }))
        .unwrap()
        .key
        .unwrap();
    let effects = machine.press(&key, None);
    let Some(Effect::Mutation(call)) = effects.first() else {
        panic!()
    };
    machine.dispatch(&call.ticket, START).unwrap();
    let effects = machine.mutation_reply(&call.ticket, MutationReply::Unknown);
    let read = effects.iter().find_map(|effect| match effect {
        Effect::Read(call) => Some(call.ticket),
        _ => None,
    });
    machine.page_reply(&read.unwrap(), &answer().to_string(), START);
    machine
}

fn write(name: &str, section: Option<&Section>) -> String {
    let mut out = format!("{name}\n");
    let Some(section) = section else {
        out.push_str("  no section\n");
        return out;
    };
    let mut line =
        |mark: &str, sentence: &str| writeln!(out, "  {mark} {}", sentence.trim_end()).unwrap();
    let words = |button: &Option<Button>| {
        button.as_ref().map(|button| {
            format!(
                "[{}{}]",
                text(&button.label),
                if button.key.is_some() { "" } else { ", gray" }
            )
        })
    };
    let list = |sentences: &[Sentence]| sentences.iter().map(text).collect::<Vec<_>>().join(" · ");
    line("title ", &text(&section.title));
    if let Some(rename) = &section.rename {
        let mut name = rename.name.clone().unwrap_or(text(&rename.no_name));
        if let Some(main) = &rename.main {
            write!(name, " · {}", text(main)).unwrap();
        }
        line(
            "name  ",
            &format!(
                "{}: {name} {}",
                text(&rename.label),
                words(&rename.button).unwrap_or_default()
            ),
        );
        rename.why.iter().for_each(|why| line("     -", &text(why)));
        line(
            "field ",
            &list(&[
                rename.ask.clone(),
                rename.text.clone(),
                rename.save.clone(),
                rename.cancel.clone(),
            ]),
        );
    }
    for row in &section.rows {
        line(
            "device",
            &format!(
                "{} ({:?}): {} {}",
                text(&row.name),
                row.icon,
                list(&row.details),
                words(&row.button).unwrap_or_default()
            ),
        );
        row.why.iter().for_each(|why| line("     -", &text(why)));
    }
    for link in &section.links {
        line(
            "link  ",
            &format!(
                "{} {}",
                text(&link.text),
                words(&link.button).unwrap_or_default()
            ),
        );
        link.why.iter().for_each(|why| line("     -", &text(why)));
    }
    section
        .lines
        .iter()
        .for_each(|sentence| line("line  ", &text(sentence)));
    out
}

fn pages(language: Language) -> String {
    let naming = naming(language);
    let whole = answer();
    let mut signed_out = answer();
    signed_out["can"]["rename"] = json!("not_signed_in");
    signed_out["computer"] = json!({ "fingerprint": COMPUTER });
    signed_out["missing_links"][0]["can"]["introduce"] = json!("not_signed_in");
    let mut offline = open(session(), Some(&whole));
    offline.set_session(None);
    let unproven = Session {
        production_phone: false,
        ..session()
    };
    let other = Session {
        authenticated: Identity::new(LAPTOP, PHONE).unwrap(),
        ..session()
    };
    let old = Session {
        operations: Operations::default(),
        ..session()
    };
    let reads_only = Session {
        operations: Operations {
            read: true,
            ..Operations::default()
        },
        ..session()
    };
    let mut out = String::new();
    for (name, machine) in [
        ("reading", open(session(), None)),
        ("all of it", open(session(), Some(&whole))),
        ("not signed in", open(session(), Some(&signed_out))),
        ("offline", offline),
        ("the app isn’t confirmed", open(unproven, None)),
        ("another computer answered", open(other, None)),
        ("a computer that only reads", open(reads_only, Some(&whole))),
        ("a computer that is too old", open(old, None)),
        ("an answer was lost", unsettled()),
    ] {
        out.push_str(&write(name, section(&machine.view(), &naming).as_ref()));
        out.push('\n');
    }

    let machine = open(session(), Some(&whole));
    let actions: Vec<Action> = machine
        .view()
        .controls
        .into_iter()
        .map(|c| c.action)
        .collect();
    let unpair = |check: bool| {
        actions
            .iter()
            .find(|action| matches!(action, Action::Unpair { check: found, .. } if *found == check))
            .unwrap()
    };
    let introduce = actions.last().unwrap();
    for check in [false, true] {
        let asked = question(unpair(check), &naming).unwrap();
        let texts: Vec<String> = asked.texts.iter().map(text).collect();
        writeln!(
            out,
            "question: {} | {} | [{}] [{}]",
            text(&asked.title),
            texts.join(" "),
            text(&asked.no),
            text(&asked.yes)
        )
        .unwrap();
    }
    assert!(question(&Action::Rename, &naming).is_none() && question(introduce, &naming).is_none());

    out.push('\n');
    let mut say = |action: &Action, name: Option<&str>, came: Outcome| {
        let said = outcome(action, name, came, &naming).map_or("nothing".to_owned(), |s| text(&s));
        writeln!(out, "{came:?}: {said}").unwrap();
    };
    say(&Action::Rename, Some("Workshop"), Outcome::Confirmed);
    say(unpair(true), None, Outcome::Confirmed);
    say(introduce, None, Outcome::Confirmed);
    say(unpair(true), None, Outcome::Cancelled);
    say(unpair(true), None, Outcome::Unknown);
    for why in [
        NotSent::Superseded,
        NotSent::InvalidName,
        NotSent::Clock,
        NotSent::Signature,
        NotSent::SigningFailed,
        NotSent::Transport,
        NotSent::Unsettled,
    ] {
        say(unpair(true), None, Outcome::NotSent(why));
    }
    for why in [
        Refusal::ApprovalRequired,
        Refusal::InvalidApproval,
        Refusal::Unavailable,
        Refusal::NotExposed,
        Refusal::BadRequest,
        Refusal::PairingChanged,
    ] {
        say(unpair(true), None, Outcome::Refused(why));
    }
    out
}

/// To write the files anew after a change: `WRITE_DEVICES_PAGES=1 cargo test -p devices-page --test pages`.
#[test]
fn every_page_reads_as_it_was_read_last() {
    for language in Language::ALL {
        let now = pages(language);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("WRITE_DEVICES_PAGES").is_some() {
            fs::write(&path, &now).unwrap();
        }
        assert!(
            fs::read_to_string(&path).is_ok_and(|kept| kept == now),
            "{language:?} reads differently now: write it anew and look at the difference"
        );
    }
}

/// A reason that holds for the whole list stands below it once, and each button stays where it was.
#[test]
fn the_main_computer_can_be_the_one_whose_page_is_open() {
    let vectors: Value = serde_json::from_str(include_str!(
        "../../computer-devices/fixtures/computer-page-v1-pretag/vectors.json"
    ))
    .unwrap();
    let read = |id: &str| {
        let case = vectors["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .unwrap();
        &case["steps"][0]["outcome"]["reply"]
    };
    let mut unlisted = read("this-computer-is-main").clone();
    unlisted["main"]["fingerprint"] = json!("daba700a7d933651835618c4a927d9ed");
    for language in Language::ALL {
        let render = |reply| {
            let machine = open(session(), Some(reply));
            section(&machine.view(), &naming(language)).unwrap()
        };
        let other = render(read("peer-is-main-read-and-watch"));
        let here = render(read("this-computer-is-main"));
        let no_main = render(read("no-main-computer"));
        assert_eq!(render(&unlisted), no_main);
        assert_eq!(other.rename, no_main.rename);
        let name = here.rename.as_ref().unwrap();
        let main = name.main.as_ref().unwrap();
        assert_eq!(main, &other.rows[0].details[0]);
        assert_eq!(name.name, None);
        assert_eq!(here.rows, no_main.rows);
        for (page, count) in [(&here, 1), (&other, 1), (&no_main, 0)] {
            assert_eq!(
                write("", Some(page)).matches(&text(main)).count(),
                count,
                "{language:?}"
            );
        }
    }
}

#[test]
fn a_lost_connection_turns_every_button_gray_and_says_why_once() {
    let mut machine = open(session(), Some(&answer()));
    let before = section(&machine.view(), &naming(Language::English)).unwrap();
    machine.set_session(None);
    let after = section(&machine.view(), &naming(Language::English)).unwrap();
    let shape = |section: &Section| -> Vec<(String, bool)> {
        section
            .rows
            .iter()
            .map(|row| (row.id.clone(), row.button.is_some()))
            .collect()
    };
    assert_eq!(shape(&before), shape(&after));
    assert!(
        before
            .rows
            .iter()
            .any(|row| row.button.as_ref().is_some_and(|b| b.key.is_some()))
    );
    assert!(after.rows.iter().all(|row| {
        row.why.is_none()
            && row
                .button
                .as_ref()
                .is_none_or(|button| button.key.is_none())
    }));
    assert_eq!(after.lines.len(), 2);
    let rename = after.rename.unwrap();
    assert!(rename.button.unwrap().key.is_none() && rename.why.is_none());
}

#[test]
fn names_distinguish_the_same_targets_in_rows_and_questions() {
    let mut page = answer();
    page["devices"][3]["fingerprint"] = json!("bae93fea61f553af45ab936be7baa672");
    page["devices"][0]["name"] = json!("Attic");
    let machine = open(session(), Some(&page));
    let view = machine.view();
    for language in Language::ALL {
        let names = naming(language);
        let shown = section(&view, &names).unwrap();
        let labels: Vec<_> = shown.rows.iter().map(|row| text(&row.name)).collect();
        assert_ne!(labels[2], labels[3]);
        assert_ne!(labels[0], labels[1]);
        for row in &shown.rows[..4] {
            let action = &view.controls.iter().find(|c| matches!(&c.action, Action::Unpair {target, ..} if target.peer.fingerprint.as_str() == row.id)).unwrap().action;
            let title = text(&question(action, &names).unwrap().title);
            assert!(title.contains(&text(&row.name)), "{title}");
        }
    }
}

#[test]
fn a_failed_initial_read_is_not_a_spinner_until_the_next_visit() {
    let names = naming(Language::English);
    for malformed in [true, false] {
        let mut machine = Machine::new(PageId(1), Identity::new(COMPUTER, PHONE).unwrap());
        let effects = machine.set_session(Some(session()));
        let Effect::Read(read) = &effects[0] else {
            panic!()
        };
        let message = |m: &Machine| text(&section(&m.view(), &names).unwrap().lines[0]);
        assert_eq!(message(&machine), "Reading the devices…");
        if malformed {
            machine.page_reply(&read.ticket, "{}", START);
        } else {
            machine.read_ended(&read.ticket);
        }
        assert_eq!(
            message(&machine),
            "The devices of Studio can’t be read right now."
        );
        assert!(machine.view().controls.is_empty());
        let fresh = machine.refresh();
        assert_eq!(message(&machine), "Reading the devices…");
        let Effect::Read(again) = &fresh[0] else {
            panic!()
        };
        machine.read_ended(&read.ticket);
        machine.page_reply(&again.ticket, &answer().to_string(), START);
        assert!(!machine.view().controls.is_empty());
    }
}

#[test]
fn an_unreadable_watch_never_repeats_connected_from_the_last_reading() {
    let mut machine = Machine::new(PageId(1), Identity::new(COMPUTER, PHONE).unwrap());
    let effects = machine.set_session(Some(session()));
    let ticket = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Watch(call) => Some(call.ticket),
            _ => None,
        })
        .unwrap();
    machine.watch_notice(&ticket, &answer().to_string(), START);
    let draw = |machine: &Machine| section(&machine.view(), &naming(Language::English)).unwrap();
    assert_eq!(text(&draw(&machine).rows[1].details[0]), "Connected");
    machine.watch_notice(&ticket, "{}", START);
    let stale = draw(&machine);
    assert!(stale.rows[1].details.is_empty());
    assert!(
        stale
            .lines
            .iter()
            .any(|line| text(line).contains("can’t be read"))
    );
}

/// The key on a button is the one that the rules take.
#[test]
fn a_button_hands_back_the_key_of_its_own_device() {
    let mut machine = open(session(), Some(&answer()));
    let shown = section(&machine.view(), &naming(Language::English)).unwrap();
    let row = shown.rows.iter().find(|row| row.id == LAPTOP).unwrap();
    let key = row.button.as_ref().unwrap().key.unwrap();
    let effects = machine.press(&key, None);
    let Some(Effect::Confirm { action, .. }) = effects.first() else {
        panic!()
    };
    let Action::Unpair { target, .. } = action else {
        panic!()
    };
    assert_eq!(target.peer.fingerprint.as_str(), LAPTOP);
    let busy = section(&machine.view(), &naming(Language::English)).unwrap();
    assert!(
        busy.rows
            .iter()
            .all(|row| row.button.as_ref().is_none_or(|b| b.key.is_none()))
    );
    assert_eq!(
        machine.view().controls.first().unwrap().key,
        Err(Blocked::Busy)
    );
}
