//! Whether a folder is approved after an approval, or that nobody knows it, and on which computer.

use permission_words::{Language, folders};
use phone_folders::{
    End, Kind, NotNow, Session, SheetState, State, Tapped, TappedState, Trouble, Why,
};
use sentences::text;

use super::super::{computer, recordings::f};

const NOT_KNOWN: &str = "It isn’t known whether the folder is approved on loft.";
const NOT_APPROVED: &str = "The folder isn’t approved on loft.";

fn around<T>(language: Language, look: impl FnOnce(&folders::Around<'_>) -> T) -> T {
    look(&folders::Around {
        language,
        computer: Some(&computer(2)),
        is_starting: false,
    })
}

/// The status and the reason on the only row.
fn row(phone: &f::Phone, language: Language) -> (Option<String>, Option<String>) {
    let says = around(language, |around| {
        folders::row(&phone.row(), Kind::Project, around)
    });
    (says.status.as_ref().map(text), says.why.as_ref().map(text))
}

fn why(phone: &f::Phone) -> Option<String> {
    row(phone, Language::English).1
}

fn notes(phone: &f::Phone, language: Language) -> Vec<String> {
    let says = around(language, |around| folders::notes(&phone.page(), around));
    says.lines.iter().map(text).collect()
}

fn sheet(phone: &f::Phone, language: Language) -> Option<String> {
    let says = around(language, |around| folders::sheet(&phone.sheet(), around));
    says.status.as_ref().map(text)
}

fn waiting() -> serde_json::Value {
    f::garden(1, "unapproved")
}

/// The approval has ended so, and its list isn't read yet.
fn ended(end: End<'_>) -> f::Phone {
    let mut phone = f::Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.ends(&call, end);
    phone
}

#[test]
fn a_refused_approval_says_that_the_folder_was_not_approved() {
    for (code, expected) in [
        (
            "operator_presence_unavailable",
            "loft couldn’t ask you to confirm it, so the folder wasn’t approved there.",
        ),
        (
            "operator_confirmation_busy",
            "loft couldn’t ask you to confirm it, so the folder wasn’t approved there.",
        ),
        (
            "a_code_of_tomorrow",
            "loft refused it, so the folder wasn’t approved there.",
        ),
    ] {
        let mut phone = ended(End::Refused(code, None));
        phone.hears(&waiting());
        assert_eq!(phone.row().state, State::ToApprove);
        assert_eq!(why(&phone).as_deref(), Some(expected));

        // It holds as well while no list can be read, and nobody says then that it isn't known.
        let mut phone = ended(End::Refused(code, None));
        phone.hears_nothing();
        let (status, why) = row(&phone, Language::English);
        assert_eq!(
            status.as_deref(),
            Some("Couldn’t read the folders on loft.")
        );
        assert_eq!(why.as_deref(), Some(expected));

        // It's approved after all, such as on another device.
        phone.event(phone_folders::Event::Look);
        phone.hears(&f::garden(1, "approved"));
        assert_eq!(why_and_status(&phone), (Some("Approved".into()), None));
    }
}

fn why_and_status(phone: &f::Phone) -> (Option<String>, Option<String>) {
    row(phone, Language::English)
}

#[test]
fn a_lost_answer_says_that_nobody_knows_until_a_list_does() {
    let done = serde_json::json!({
        "canonicalRoot": "/work/garden", "registrationEpoch": f::epoch(1),
    })
    .to_string();
    for end in [End::NotKnown, End::Answer(done.as_bytes())] {
        let mut phone = ended(end);
        assert_eq!(why(&phone), None, "the list is being read");
        phone.hears_nothing();
        assert_eq!(phone.row().state, State::NotNow(NotNow::NotRead));
        assert_eq!(why(&phone).as_deref(), Some(NOT_KNOWN));
        phone.session(None);
        assert_eq!(phone.row().state, State::NotNow(NotNow::Away));
        assert_eq!(why(&phone).as_deref(), Some(NOT_KNOWN));
    }
    let mut phone = ended(End::NotKnown);
    phone.hears(&waiting());
    assert_eq!(phone.row().why, Some(Why::NotConfirmed));
    assert_eq!(phone.row().state, State::ToApprove);
    assert_eq!(why(&phone).as_deref(), Some(NOT_APPROVED));
    phone.session(Some(Session {
        approves_projects: false,
        ..f::session(1)
    }));
    assert_eq!(phone.row().state, State::NotNow(NotNow::NotOffered));
    assert_eq!(why(&phone).as_deref(), Some(NOT_APPROVED));

    // The folder isn't on the list any more, so no list says how it stands.
    let tapped = Tapped {
        kind: Kind::Project,
        name: phone.row().name,
        path: phone.row().path,
        state: TappedState::Ended(Why::NotConfirmed),
        causes: None,
    };
    let says = around(Language::English, |around| folders::tapped(&tapped, around));
    assert_eq!(says.status.as_ref().map(text).as_deref(), Some(NOT_KNOWN));
}

#[test]
fn a_folder_that_cannot_be_verified_may_be_approved() {
    const EXPECTED: &str =
        "Can’t verify this folder, so it isn’t known whether it’s approved on loft.";
    // The same folder stands there twice. One of the two calls it approved.
    let records = |state| vec![f::record("/work/garden", 1, state)];
    let twice = f::list(
        vec![],
        vec![
            f::project("a", "Garden", records("approved")),
            f::project("a", "Garden", records("unapproved")),
        ],
    );
    let page = f::Phone::with(&twice).page();
    assert_eq!(page.projects.len(), 2);
    for one in &page.projects {
        assert_eq!(one.state, State::CannotVerify);
        let says = around(Language::English, |around| {
            folders::row(one, Kind::Project, around)
        });
        assert_eq!(says.status.as_ref().map(text).as_deref(), Some(EXPECTED));
        assert_eq!(says.why, None);
    }
    let mut phone = f::Phone::with(&waiting());
    phone.press();
    phone.hears(&twice);
    assert_eq!(phone.sheet().state, SheetState::CannotVerify);
    assert_eq!(sheet(&phone, Language::English).as_deref(), Some(EXPECTED));
}

#[test]
fn an_unread_list_says_what_that_means_where_it_stands() {
    const ANY: &str =
        "Couldn’t read the folders on loft, so it isn’t known which ones are approved.";
    const OLDER: &str =
        "Couldn’t read the folders on loft, so what’s shown here may be out of date.";
    const THIS: &str =
        "Couldn’t read the folders on loft, so it isn’t known whether this one is approved now.";
    let mut phone = f::Phone::before();
    phone.event(phone_folders::Event::Open(f::studio()));
    phone.hears_nothing();
    assert_eq!(phone.page().trouble, Some(Trouble::NoAnswer));
    assert_eq!(notes(&phone, Language::English), [ANY]);

    let nothing = f::list(vec![], vec![]);
    let gap = f::list(vec![], vec![serde_json::Value::Null]);
    for (last, more) in [
        (waiting(), 0),
        (f::garden(1, "approved"), 0),
        (nothing, 1),
        (gap, 1),
    ] {
        let mut phone = f::Phone::with(&last);
        assert_eq!(notes(&phone, Language::English).len(), more);
        phone.event(phone_folders::Event::Look);
        phone.hears_nothing();
        let lines = notes(&phone, Language::English);
        assert_eq!((lines[0].as_str(), lines.len()), (OLDER, 1 + more));
    }

    let mut phone = f::Phone::with(&waiting());
    phone.press();
    phone.hears_nothing();
    assert_eq!(phone.sheet().state, SheetState::NotRead);
    assert_eq!(sheet(&phone, Language::English).as_deref(), Some(THIS));
    phone.event(phone_folders::Event::Look);
    phone.hears(&waiting());
    assert_eq!(sheet(&phone, Language::English), None, "it can be approved");
}

/// Each case has words of its own in every language, and each names the computer.
#[test]
fn every_language_keeps_the_ends_of_an_approval_apart() {
    for language in Language::ALL {
        let mut all = Vec::new();
        for code in ["operator_presence_unavailable", "a_code_of_tomorrow"] {
            let mut phone = ended(End::Refused(code, None));
            phone.hears(&waiting());
            all.extend(row(&phone, language).1);
        }
        let mut phone = ended(End::NotKnown);
        phone.hears_nothing();
        let (status, why) = row(&phone, language);
        all.extend(status.into_iter().chain(why));
        all.extend(notes(&phone, language));
        phone.event(phone_folders::Event::Look);
        phone.hears(&waiting());
        all.extend(row(&phone, language).1);
        phone.press();
        phone.hears_nothing();
        all.extend(sheet(&phone, language));
        phone.event(phone_folders::Event::Look);
        phone.hears(&f::list(vec![], vec![serde_json::Value::Null]));
        all.extend(sheet(&phone, language));
        let mut phone = f::Phone::before();
        phone.event(phone_folders::Event::Open(f::studio()));
        phone.hears_nothing();
        all.extend(notes(&phone, language));
        assert_eq!(all.len(), 9, "{all:#?}");
        for (at, line) in all.iter().enumerate() {
            assert!(line.contains("loft"), "{line}");
            assert!(!all[..at].contains(line), "{line}");
        }
    }
}
