//! What stands on the three pages while a computer doesn't count approvals from this device, in every language.
//!
//! `BLESS_KEY_STANDING=1 cargo test -p approval-words` writes the pages in `tests/pages/key-standing/` anew.

use std::{fmt::Write as _, fs};

use approval_standing::{AskAgain, AskFailed, Note, Standing};
use approval_words::{App, Device, Heading, page, standing};
use phone_approval::Event;
use sentences::{Language, Piece, Sentence};

use super::{APP, COMPUTER, Replay, cards, fixture, manifest, snapshot, text};

const PHONE: Device = Device::AndroidPhone;
const NOTES: [(&str, Note, Standing); 2] = [
    ("waits", Note::Waits, Standing::Waits),
    ("not_listed", Note::NotListed, Standing::NotListed),
];

fn asks(failed: Option<AskFailed>) -> AskAgain {
    AskAgain {
        can_press: true,
        is_under_way: false,
        failed,
    }
}

/// A recorded change of settings whose no has a line of its own above the buttons.
fn changed_settings() -> Replay {
    let sample = fixture("config-plan-authors-v1/added-in-place.json");
    let mut found = Vec::new();
    cards(&sample["watch"]["items"][1], "", &mut found);
    Replay::new(found[0].1)
}

fn told(phone: &mut Replay, standing: Standing) {
    phone.event(Event::Standing {
        computer: COMPUTER.to_owned(),
        standing,
    });
}

/// Every sentence on the three pages, with a name for it.
fn sentences(computer: &str, device: Device, language: Language) -> Vec<(&'static str, Sentence)> {
    let mut all = Vec::new();
    let mut heading = |names: [&'static str; 2], one: Heading| {
        assert_eq!(one.spoken, None);
        all.extend([(names[0], one.title), (names[1], one.line.unwrap())]);
    };
    let waits = standing::settings(Note::Waits, computer, device, language);
    assert_eq!(waits.open_computer, None);
    heading(["Settings, waits", "Below"], waits.note);
    let no = standing::settings(Note::NotListed, computer, device, language);
    heading(["Settings, not listed", "Below"], no.note);
    for (name, note) in [
        ("Verify, waits", Note::Waits),
        ("Verify, not listed", Note::NotListed),
    ] {
        heading(
            [name, "Below"],
            standing::verify(note, computer, device, language),
        );
    }
    let card = |failed| standing::on_its_page(&asks(failed), computer, device, language);
    let its = card(None);
    assert_eq!(its.failed, None);
    heading(["Computer's page", "Below"], its.note);
    all.push(("Link", no.open_computer.unwrap()));
    all.push(("Button", its.ask_again));
    for (name, failed) in [
        ("Refused", AskFailed::Refused),
        ("End unknown", AskFailed::Unknown),
    ] {
        all.push((name, card(Some(failed)).failed.unwrap()));
    }
    all
}

#[test]
fn the_english_is_that_of_the_approved_pictures() {
    let said = |computer: &str| {
        let all = sentences(computer, PHONE, Language::English);
        all.iter().map(|(_, one)| text(one)).collect::<Vec<_>>()
    };
    let studio = said("studio");
    assert_eq!(
        studio[..4],
        [
            "studio asks once about this phone",
            "Answer here, then say yes to this phone on studio. After that, your answer counts.",
            "This phone can’t approve on studio",
            "studio doesn’t accept answers from this phone. Approve or undo this change on studio itself.",
        ]
    );
    assert_eq!(
        said("home-pc")[4..8],
        [
            "Confirm this on home-pc",
            "home-pc hasn’t allowed approvals from this phone yet, so a yes from here doesn’t count.",
            "Confirm this on home-pc",
            "home-pc doesn’t accept approvals from this phone, so a yes from here doesn’t count.",
        ]
    );
    assert_eq!(
        studio[8..],
        [
            "studio doesn’t accept approvals from this phone",
            "Confirm changes to settings and “Verify it’s you” on studio itself. If you ask again, studio asks once more after the next approval from this phone.",
            "This phone on studio",
            "Ask again",
            "That didn’t work. Nothing has changed on studio.",
            "It isn’t known whether this worked.",
        ]
    );
}

/// The page of a recorded change in both states, and the other sentences. Whoever changes one reads the difference there.
#[test]
fn the_pages_in_every_language() {
    let root = manifest().join("tests/pages/key-standing");
    let bless = std::env::var_os("BLESS_KEY_STANDING").is_some();
    for language in Language::ALL {
        let app = App { language, ..APP };
        let mut out = String::new();
        for (name, note, standing) in NOTES {
            let mut phone = changed_settings();
            let before = page(&phone.core.reading().unwrap(), &app);
            assert_eq!(before.key_note, None);
            told(&mut phone, standing);
            let reading = phone.core.reading().unwrap();
            let shown = page(&reading, &app);
            let expected = standing::settings(note, "studio", PHONE, language);
            assert_eq!(shown.key_note, Some(expected));
            let signed = shown.signed.as_ref().unwrap();
            let has_buttons = note == Note::Waits;
            assert_eq!(signed.yes.is_some(), has_buttons);
            assert_eq!(shown.options.is_empty(), !has_buttons);
            assert_eq!(signed.no_yes, []);
            // What the no does goes with the no.
            let settings = signed.settings.as_ref().unwrap();
            assert_eq!(settings.no_note.is_some(), has_buttons);
            assert_eq!(shown.state, None);
            let body = snapshot::write_in(reading.page(), &shown, Some(language));
            writeln!(out, "=== changed settings, {name} ===\n{body}").unwrap();
        }
        writeln!(out, "=== every sentence ===").unwrap();
        for (name, sentence) in sentences("studio", PHONE, language) {
            assert_eq!(sentence.language, language);
            writeln!(out, "{name}: {}", text(&sentence)).unwrap();
        }
        writeln!(out, "\n=== a computer without a name ===").unwrap();
        for (name, sentence) in sentences("", PHONE, language) {
            writeln!(out, "{name}: {}", text(&sentence)).unwrap();
        }
        let path = root.join(format!("{}.txt", language.tag()));
        if bless {
            fs::create_dir_all(&root).unwrap();
            fs::write(&path, &out).unwrap();
        }
        let before = fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(before, out, "{}", path.display());
    }
}

/// A name stands in its own piece wherever it's said, and nothing around it depends on how long it is.
#[test]
fn a_long_name_changes_nothing_else() {
    let long = "The computer in the old greenhouse behind the orchard, second table";
    for language in Language::ALL {
        for device in [PHONE, Device::IPhone, Device::IPad, Device::Computer] {
            let short = sentences("studio", device, language);
            let whole = sentences(long, device, language);
            for ((name, short), (_, whole)) in short.iter().zip(&whole) {
                assert_eq!(text(short).replace("studio", long), text(whole), "{name}");
                let names = |one: &Sentence| {
                    let is_name = |piece: &&Piece| matches!(piece, Piece::Name { .. });
                    one.pieces.iter().filter(is_name).count()
                };
                let has_none = matches!(*name, "Button" | "End unknown");
                assert_eq!(names(whole) == 0, has_none, "{language:?} {name}");
            }
        }
    }
}

/// Until its owner has said yes, a computer may still count this phone. After a no nothing may sound as if somebody only had to wait.
#[test]
fn the_two_states_never_say_the_same_reason() {
    for language in Language::ALL {
        let why = |note| standing::verify(note, "studio", PHONE, language);
        assert_eq!(why(Note::Waits).title, why(Note::NotListed).title);
        assert_ne!(why(Note::Waits).line, why(Note::NotListed).line);
    }
}
