//! From the tap on "Approve…" to what the list says in the end.

use phone_folders::*;
use serde_json::Value;

use crate::support::*;

fn waiting() -> Value {
    garden(1, "unapproved")
}

#[test]
fn a_list_refusal_never_speaks_for_a_newer_reading_or_a_folder() {
    let causes = Causes::of_detail(br#"{"causes":[{"code":"database_damaged"}]}"#).unwrap();
    let mut phone = Phone::with(&waiting());
    phone.event(Event::Look);
    phone.event(Event::Look);
    let old = phone.asks.remove(0);
    let latest = phone.asks.remove(0);
    let refused = Came::Refused("database_damaged", Some(&causes));
    phone.event(Event::Heard(latest, refused));
    assert_eq!(phone.page().trouble, Some(Trouble::Refused));
    assert_eq!(phone.page().causes.as_ref(), Some(&causes));
    assert_eq!(phone.row().causes, None);
    phone.event(Event::Look);
    phone.hears_nothing();
    phone.event(Event::Heard(old, refused));
    assert_eq!(phone.page().trouble, Some(Trouble::NoAnswer));
    assert_eq!(phone.page().causes, None);
}

#[test]
fn a_reason_stays_with_the_tapped_folder_even_if_its_path_is_reused() {
    let causes = Causes::of_json(r#"[{"code":"disk_full"}]"#).unwrap();
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.ends(&call, End::Refused("disk_full", Some(&causes)));
    assert_eq!(phone.row().causes, None, "still reading");
    phone.hears(&waiting());
    assert_eq!(phone.row().why, Some(Why::Refused));
    assert_eq!(phone.row().causes.as_ref(), Some(&causes));
    assert!(phone.page().causes.is_none());
    phone.event(Event::Look);
    phone.hears(&garden(2, "unapproved"));
    assert_eq!(phone.row().causes, None);
    assert_eq!(phone.page().tapped[0].causes, Some(causes));
}

/// What the computer says when it has approved the garden with this registration.
fn done(number: u32) -> String {
    let epoch = epoch(number);
    format!(
        r#"{{"result":{{"canonicalRoot":"/work/garden","generation":2,"noop":false,"registrationEpoch":"{epoch}"}}}}"#
    )
}

#[test]
fn approved_stands_there_only_when_the_list_says_so() {
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    assert_eq!(phone.row().state, State::Waiting);
    phone.ends(&call, End::Answer(done(1).as_bytes()));
    assert_eq!(phone.row().state, State::Reading);
    phone.hears(&garden(1, "approved"));
    assert_eq!(phone.row().state, State::Approved);
}

/// Neither an answer about another folder nor one about another registration says anything about this one.
#[test]
fn an_answer_about_another_folder_is_a_doubt() {
    let other = done(1).replace("garden", "forest");
    for answer in [done(2), other, "{}".into(), "broken".into()] {
        let mut phone = Phone::with(&waiting());
        let call = phone.approves(&waiting());
        phone.ends(&call, End::Answer(answer.as_bytes()));
        phone.hears(&waiting());
        let row = phone.row();
        assert_eq!(
            (row.state, row.why),
            (State::ToApprove, Some(Why::NotConfirmed))
        );
    }
}

#[test]
fn after_a_doubt_the_list_decides() {
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.ends(&call, End::NotKnown);
    phone.hears(&garden(1, "approved"));
    assert_eq!(
        (phone.row().state, phone.row().why),
        (State::Approved, None)
    );

    // The list may not have come yet with the approval. A later one can still bring it.
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.ends(&call, End::NotKnown);
    phone.hears(&waiting());
    assert_eq!(phone.row().why, Some(Why::NotConfirmed));
    phone.event(Event::Look);
    phone.hears(&garden(1, "approved"));
    assert_eq!(
        (phone.row().state, phone.row().why),
        (State::Approved, None)
    );
}

/// It was asked for before the approval was done, so it says nothing about it.
#[test]
fn a_list_from_before_the_end_settles_nothing() {
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.event(Event::Look);
    phone.ends(&call, End::NotKnown);
    phone.hears(&waiting());
    assert_eq!((phone.row().state, phone.row().why), (State::Reading, None));
    phone.hears(&garden(1, "approved"));
    assert_eq!(phone.row().state, State::Approved);
}

/// The person has read "/work/garden" and said yes to that folder, not to the one that has taken its place.
#[test]
fn a_folder_that_was_replaced_under_the_finger_is_not_approved() {
    // Between the row and the tap on it.
    let mut phone = Phone::with(&waiting());
    let old = phone.row().key;
    phone.event(Event::Look);
    phone.hears(&garden(2, "unapproved"));
    phone.event(Event::Press(old));
    assert!(phone.page().was_changed && phone.page().sheet.is_none());

    // Between the tap and the sheet's list.
    let mut phone = Phone::with(&waiting());
    phone.press();
    let sheet = phone.sheet();
    assert_eq!(sheet.state, SheetState::Reading);
    phone.event(Event::Approve(sheet.id));
    assert!(
        phone.calls.is_empty(),
        "nothing goes before the list is read"
    );
    phone.hears(&garden(2, "unapproved"));
    assert_eq!(phone.sheet().state, SheetState::Changed);
    phone.event(Event::Approve(phone.sheet().id));
    assert!(phone.calls.is_empty());

    // While the approval is on its way. The computer refuses it by its number.
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.ends(&call, End::Refused("operator_approval_stale", None));
    phone.hears(&garden(2, "unapproved"));
    let page = phone.page();
    assert_eq!(
        (phone.row().state, phone.row().why),
        (State::ToApprove, None)
    );
    let [tapped] = &page.tapped[..] else {
        panic!("the old folder has no row any more");
    };
    assert_eq!(path(&tapped.path), "/work/garden");
    assert_eq!(tapped.state, TappedState::Ended(Why::Changed));

    // The approval was done, and only then the folder was replaced.
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.ends(&call, End::Answer(done(1).as_bytes()));
    phone.hears(&garden(2, "unapproved"));
    assert_eq!(phone.row().state, State::ToApprove);
}

/// The request names a workspace's folder by its file, and a folder that was only moved keeps that. The sheet must not stay with the
/// old path, and the answer is about another one.
#[test]
fn a_workspace_folder_that_was_moved_is_another_one() {
    let at =
        |path: &str, state: &str| list(vec![workspace("wk", "Home", path, "f1", state)], vec![]);
    let mut phone = Phone::with(&at("/old", "unapproved"));
    phone.press();
    phone.hears(&at("/new", "unapproved"));
    assert_eq!(phone.sheet().state, SheetState::Changed);

    let mut phone = Phone::with(&at("/old", "unapproved"));
    let call = phone.approves(&at("/old", "unapproved"));
    assert_eq!(
        call.params,
        r#"{"workspaceId":"wk","expected_file_id":"f1","expected_root":"/old"}"#
    );
    // A computer that can't be told the path refuses it before it asks for the person. There only the answer says what was moved.
    phone.ends(&call, End::Refused("invalid_params", None));
    let call = phone.calls.pop().expect("the same yes without the path");
    assert_eq!(
        call.params,
        r#"{"workspaceId":"wk","expected_file_id":"f1"}"#
    );
    assert_eq!(phone.row().state, State::Waiting);
    let answer = r#"{"approval":{"state":"approved"},"root":"/new","workspaceId":"wk"}"#;
    phone.ends(&call, End::Answer(answer.as_bytes()));
    phone.hears(&at("/new", "approved"));
    let page = phone.page();
    assert_eq!(path(&page.tapped[0].path), "/old");
    assert_eq!(page.tapped[0].state, TappedState::Ended(Why::Changed));
}

/// The yes goes out a second time only without the path, and only for a workspace: what else a computer doesn't understand, it won't
/// understand the next time.
#[test]
fn an_approval_that_is_not_understood_has_an_end() {
    let of_a_workspace = list(
        vec![workspace("wk", "Home", "/home", "f1", "unapproved")],
        vec![],
    );
    for (list, calls) in [(&of_a_workspace, 2), (&waiting(), 1)] {
        let mut phone = Phone::with(list);
        let mut call = phone.approves(list);
        for _ in 1..calls {
            phone.ends(&call, End::Refused("invalid_params", None));
            call = phone.calls.pop().expect("it goes out again");
        }
        phone.ends(&call, End::Refused("invalid_params", None));
        assert_eq!(phone.calls, []);
        phone.hears(list);
        let row = phone.row();
        assert_eq!((row.state, row.why), (State::ToApprove, Some(Why::Refused)));
    }
}

/// Only a list that was read as a whole can say that a folder is gone.
#[test]
fn a_list_with_gaps_proves_nothing() {
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.ends(&call, End::NotKnown);
    let gap = list(vec![], vec![Value::Null]);
    phone.hears(&gap);
    let tapped = &phone.page().tapped[0];
    assert_eq!(tapped.state, TappedState::Ended(Why::NotConfirmed));

    let mut phone = Phone::with(&waiting());
    phone.press();
    phone.hears(&gap);
    assert_eq!(phone.sheet().state, SheetState::CannotVerify);
}

#[test]
fn a_sheet_with_other_words_is_another_question() {
    let mut phone = Phone::with(&waiting());
    phone.press();
    let before = phone.sheet().id;
    let named = |name: &str| {
        let records = vec![record("/work/garden", 1, "unapproved")];
        list(vec![], vec![project("pj-garden", name, records)])
    };
    phone.hears(&named("Vault"));
    phone.event(Event::Approve(before));
    assert!(phone.calls.is_empty());
    assert_eq!(words(&phone.sheet().name), "Vault");
    phone.event(Event::Approve(phone.sheet().id));
    assert_eq!(phone.calls.len(), 1);
    // A second tap on the same button finds no sheet.
    phone.event(Event::Approve(before));
    assert_eq!(phone.calls.len(), 1);
}

#[test]
fn somebody_else_approves_it_while_the_sheet_is_open() {
    let mut phone = Phone::with(&waiting());
    phone.press();
    phone.hears(&garden(1, "approved"));
    assert_eq!(
        (phone.page().sheet, phone.row().state),
        (None, State::Approved)
    );
}

#[test]
fn a_sheet_without_its_computer_waits() {
    let mut phone = Phone::with(&waiting());
    phone.press();
    phone.session(None);
    phone.hears_nothing();
    assert_eq!(phone.sheet().state, SheetState::Away);
    phone.session(Some(session(2)));
    assert_eq!(phone.sheet().state, SheetState::Reading);
    phone.hears_nothing();
    assert_eq!(phone.sheet().state, SheetState::NotRead);
    phone.event(Event::Look);
    phone.hears(&waiting());
    assert_eq!(phone.sheet().state, SheetState::Ready);
    phone.session(Some(Session {
        approves_projects: false,
        ..session(3)
    }));
    assert_eq!(phone.sheet().state, SheetState::NotOffered);
    phone.event(Event::Approve(phone.sheet().id));
    assert!(phone.calls.is_empty());
}

/// Each operation is offered by itself.
#[test]
fn an_older_computer_offers_nothing_to_tap() {
    let all = list(
        vec![workspace("wk", "Home", "/w", "f1", "unapproved")],
        vec![project("a", "A", vec![record("/a", 1, "unapproved")])],
    );
    let mut phone = Phone::with(&all);
    let states = |phone: &Phone| {
        let page = phone.page();
        (page.workspaces[0].state, page.projects[0].state)
    };
    phone.session(Some(Session {
        approves_projects: false,
        ..session(1)
    }));
    let not_offered = State::NotNow(NotNow::NotOffered);
    assert_eq!(states(&phone), (State::ToApprove, not_offered));
    phone.session(Some(Session {
        approves_workspaces: false,
        ..session(1)
    }));
    assert_eq!(states(&phone), (not_offered, State::ToApprove));
    phone.session(None);
    let away = State::NotNow(NotNow::Away);
    assert_eq!(states(&phone), (away, away));
}

/// The computer goes away while it asks for the check.
#[test]
fn a_computer_that_goes_away_during_the_check_is_read_when_it_is_back() {
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.session(None);
    assert_eq!(phone.row().state, State::Waiting);
    phone.ends(&call, End::NotKnown);
    assert!(phone.asks.is_empty());
    let row = phone.row();
    assert_eq!(
        (row.state, row.why),
        (State::NotNow(NotNow::Away), Some(Why::NotConfirmed))
    );
    phone.session(Some(session(2)));
    assert_eq!(phone.row().state, State::Reading);
    phone.hears_nothing();
    assert_eq!(phone.row().state, State::NotNow(NotNow::NotRead));
    phone.event(Event::Look);
    phone.hears(&garden(1, "approved"));
    assert_eq!(
        (phone.row().state, phone.row().why),
        (State::Approved, None)
    );
}

#[test]
fn an_approval_outlives_its_page_and_its_end_is_shown_once() {
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.event(Event::Close);
    phone.ends(&call, End::Refused("operator_declined", None));
    assert!(phone.asks.is_empty(), "nobody looks");
    phone.event(Event::Open(studio()));
    phone.hears(&waiting());
    assert_eq!(phone.row().why, Some(Why::Declined));
    phone.event(Event::Close);
    phone.event(Event::Open(studio()));
    phone.hears(&waiting());
    assert_eq!(phone.row().why, None);

    // The next tap takes it away, too.
    let call = phone.approves(&waiting());
    phone.ends(&call, End::NotSent);
    assert!(phone.asks.is_empty(), "nothing has happened there");
    assert_eq!(
        (phone.row().state, phone.row().why),
        (State::ToApprove, Some(Why::NotSent))
    );
    phone.press();
    assert_eq!(phone.row().why, None);
}

#[test]
fn what_each_refusal_means() {
    for (code, why) in [
        ("operator_approval_stale", Why::Changed),
        ("operator_declined", Why::Declined),
        ("operator_presence_unavailable", Why::NoCheck),
        ("operator_confirmation_busy", Why::NoCheck),
        ("a_code_of_tomorrow", Why::Refused),
    ] {
        let mut phone = Phone::with(&waiting());
        let call = phone.approves(&waiting());
        phone.ends(&call, End::Refused(code, None));
        phone.hears(&waiting());
        assert_eq!(phone.row().why, Some(why), "{code}");
    }
}

#[test]
fn a_computer_that_is_not_paired_any_more_takes_its_page_along() {
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    phone.event(Event::Computers(vec![]));
    assert_eq!(phone.folders.page(), None);
    phone.ends(&call, End::Answer(done(1).as_bytes()));
    assert!(phone.asks.is_empty());
}

/// Paths and names are private, and these types are what a log would print.
#[test]
fn nothing_private_in_a_log() {
    let mut phone = Phone::with(&waiting());
    let call = phone.approves(&waiting());
    let answer = done(1);
    let said = format!(
        "{call:?} {:?} {:?} {:?}",
        Came::Answer(answer.as_bytes()),
        End::Answer(answer.as_bytes()),
        phone.row().key
    );
    assert!(!said.contains("garden"), "{said}");
}
