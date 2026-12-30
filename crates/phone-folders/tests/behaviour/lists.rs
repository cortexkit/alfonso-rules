//! Which folders are offered, and what stands at the others.

use phone_folders::*;
use serde_json::{Value, json};

use crate::support::*;

/// The state of each row, workspaces first.
fn states(list: &Value) -> Vec<State> {
    let page = Phone::with(list).page();
    let rows = page.workspaces.iter().chain(&page.projects);
    rows.map(|row| row.state).collect()
}

const UNCLEAR: State = State::CannotVerify;

#[test]
fn a_folder_that_its_computer_does_not_know_for_certain_is_never_offered() {
    let with = |change: fn(&mut Value)| {
        for state in ["approved", "unapproved"] {
            let mut list = garden(1, state);
            change(&mut list["result"]["projects"][0]);
            assert_eq!(states(&list), [UNCLEAR], "{list}");
        }
    };
    with(|it| it["rootRecords"][0]["identity"] = json!("unverifiable"));
    with(|it| it["rootRecords"][0]["registrationEpoch"] = Value::Null);
    with(|it| it["rootRecords"][0]["registrationEpoch"] = json!("12"));
    with(|it| it["rootRecords"][0]["approval"]["state"] = json!("pending"));
    with(|it| it["rootRecords"][0]["approval"] = json!("approved"));
    with(|it| it["rootRecords"] = json!([]));
    with(|it| it["rootRecords"] = json!("none"));
    with(|it| it["rootRecords"][0]["root"] = json!("/work/other"));
    with(|it| it["projectId"] = json!(" "));
    with(|it| {
        let record = it["rootRecords"][0].clone();
        it["rootRecords"].as_array_mut().unwrap().push(record);
    });

    let with = |change: fn(&mut Value)| {
        for state in ["approved", "unapproved"] {
            let mut list = list(vec![workspace("wk", "Home", "/w", "f1", state)], vec![]);
            change(&mut list["result"]["workspaces"][0]);
            assert_eq!(states(&list), [UNCLEAR], "{list}");
        }
    };
    with(|it| it["fileId"] = json!(""));
    with(|it| it["workspaceId"] = Value::Null);
    with(|it| it["approval"] = Value::Null);
}

/// A yes could go to the folder that the person didn't mean.
#[test]
fn two_folders_that_nobody_can_tell_apart_are_not_offered() {
    let two = |one: &str, other: &str| {
        let of = |id: &str, path: &str, number| {
            project(id, "Garden", vec![record(path, number, "unapproved")])
        };
        let all = vec![of("a", one, 1), of("b", other, 2), of("c", "/clear", 3)];
        states(&list(vec![], all))
    };
    let clear = State::ToApprove;
    assert_eq!(two("/work/a", "/work/a"), [UNCLEAR, UNCLEAR, clear]);
    // "é" as one character and as two.
    assert_eq!(two("/caf\u{e9}", "/cafe\u{301}"), [UNCLEAR, UNCLEAR, clear]);
    assert_eq!(two("/caf\u{e9}", "/cafe"), [clear, clear, clear]);

    // Two entries with the same id.
    let of =
        |path: &str, number| project("same", "Garden", vec![record(path, number, "unapproved")]);
    let all = vec![of("/a", 1), of("/b", 2)];
    assert_eq!(states(&list(vec![], all)), [UNCLEAR, UNCLEAR]);

    // A workspace and a project in the same folder are two different approvals.
    let all = list(
        vec![workspace("wk", "Home", "/work/a", "f1", "unapproved")],
        vec![project(
            "a",
            "Garden",
            vec![record("/work/a", 1, "approved")],
        )],
    );
    assert_eq!(states(&all), [clear, State::Approved]);
}

/// The second entry of a folder can hide in one that has no id. What the computer says is approved stays approved.
#[test]
fn an_entry_without_an_id_keeps_its_neighbours_from_being_offered() {
    let mut nameless = project("x", "X", vec![record("/x", 9, "unapproved")]);
    nameless["projectId"] = Value::Null;
    let records = vec![record("/a", 1, "unapproved"), record("/b", 2, "approved")];
    let home = workspace("wk", "Home", "/w", "f1", "unapproved");
    let all = list(vec![home], vec![project("a", "A", records), nameless]);
    let page = Phone::with(&all).page();
    assert_eq!(
        states(&all),
        [State::ToApprove, UNCLEAR, State::Approved, UNCLEAR]
    );
    assert_eq!(page.unreadable, 1);
}

#[test]
fn a_path_with_signs_that_nobody_sees_shows_them_and_is_not_offered() {
    for (sent, shown, state) in [
        ("/work/a\u{202e}b", r"/work/a[\u202e]b", UNCLEAR),
        ("/work/\u{a0}", r"/work/[\u00a0]", UNCLEAR),
        ("/work/\u{fffd}", r"/work/[\ufffd]", UNCLEAR),
        // A space at the edge can be seen here, so there's nothing to hide.
        ("/work/garden ", "/work/garden[␠]", State::ToApprove),
        (
            r"C:\Users\zoe\garden",
            r"C:\Users\zoe\garden",
            State::ToApprove,
        ),
    ] {
        let records = vec![record(sent, 1, "unapproved")];
        let phone = Phone::with(&list(vec![], vec![project("a", "A\u{200b}", records)]));
        let row = phone.row();
        assert_eq!((path(&row.path), row.state), (shown.to_owned(), state));
        assert_eq!(words(&row.name), r"A[\u200b]");
    }
}

#[test]
fn only_a_whole_list_says_that_there_is_nothing() {
    let nothing = |list: &Value| Phone::with(list).page().nothing;
    let rootless =
        json!({"projectId": "a", "name": "A", "rootless": true, "roots": [], "rootRecords": []});
    let home = json!({"workspaceId": "wk", "name": "Home", "root": null});
    assert!(nothing(&list(vec![], vec![])));
    assert!(nothing(&list(vec![home.clone()], vec![rootless])));
    assert!(!nothing(&list(vec![home], vec![json!({"projectId": "a"})])));
    assert!(!nothing(&list(vec![json!({"workspaceId": "wk"})], vec![])));
    assert!(!nothing(&list(vec![json!(7)], vec![])));
}

#[test]
fn what_is_no_list_is_not_an_empty_one() {
    for answer in [
        json!({}),
        json!([]),
        json!({"result": null}),
        json!({"result": {"projects": []}}),
        json!({"projects": {}, "workspaces": []}),
    ] {
        let page = Phone::with(&answer).page();
        assert_eq!(page.trouble, Some(Trouble::Unreadable), "{answer}");
        assert!(!page.nothing);
    }
    // The rows of the last list stay.
    let mut phone = Phone::with(&garden(1, "approved"));
    phone.event(Event::Look);
    phone.hears_nothing();
    assert_eq!(phone.row().state, State::Approved);
    assert_eq!(phone.page().trouble, Some(Trouble::NoAnswer));
}

#[test]
fn an_older_list_never_takes_the_place_of_a_newer_one() {
    let mut phone = Phone::with(&garden(1, "unapproved"));
    phone.event(Event::Look);
    phone.event(Event::Look);
    let old = phone.asks.remove(0);
    phone.hears(&garden(1, "unapproved"));
    let approved = garden(1, "approved").to_string();
    phone.event(Event::Heard(old, Came::Answer(approved.as_bytes())));
    assert_eq!(phone.row().state, State::ToApprove);
}

#[test]
fn a_page_begins_empty_and_is_read_again_in_each_session() {
    let mut phone = Phone::with(&garden(1, "approved"));
    phone.session(None);
    assert_eq!(phone.page().trouble, Some(Trouble::Away));
    phone.session(Some(session(2)));
    phone.hears(&garden(1, "unapproved"));
    assert_eq!(phone.row().state, State::ToApprove);
    // The same session once more is nothing new.
    phone.session(Some(session(2)));
    assert!(phone.asks.is_empty());

    phone.event(Event::Close);
    assert_eq!(phone.folders.page(), None);
    phone.event(Event::Open(studio()));
    let page = phone.page();
    assert!(page.projects.is_empty() && page.is_reading && !page.nothing);

    // A computer without a session is asked as soon as it has one, and an old one isn't asked at all.
    let mut phone = Phone::before();
    phone.session(None);
    phone.event(Event::Open(studio()));
    assert!(phone.asks.is_empty());
    let old = Session {
        lists: false,
        ..session(1)
    };
    phone.session(Some(old));
    assert_eq!(phone.page().trouble, Some(Trouble::NotOffered));
    phone.session(Some(session(1)));
    assert_eq!(phone.asks.len(), 1);
}

/// A page about one project shows its folders and never those of another one, also when both have a folder of the same name.
#[test]
fn a_page_of_one_project_has_only_its_own_folders() {
    let one = |id: &str, path: &str, number| {
        project(id, "Garden", vec![record(path, number, "unapproved")])
    };
    let mut torn = one("torn", "/torn", 5);
    torn["roots"].as_array_mut().unwrap().push(json!(5));
    let all = list(
        vec![workspace("mine", "Home", "/work", "f1", "unapproved")],
        vec![
            one("mine", "/work/mine", 1),
            one("other", "/work/other", 2),
            project("bare", "Bare", vec![]),
            one("twice", "/work/a", 3),
            one("twice", "/work/b", 4),
            torn,
        ],
    );
    let phone = Phone::with(&all);
    let paths = |id: &str| {
        let page = phone.folders.page_of(id).expect("a page is open");
        assert!(page.workspaces.is_empty());
        let paths: Vec<_> = page.projects.iter().map(|row| path(&row.path)).collect();
        (paths, page.nothing, page.trouble)
    };
    assert_eq!(paths("mine"), (vec!["/work/mine".into()], false, None));
    assert_eq!(paths("bare"), (vec![], true, None));
    let unknown = (vec![], false, Some(Trouble::Unreadable));
    assert_eq!(paths("gone"), unknown);
    assert_eq!(paths("twice"), unknown);
    let page = phone.folders.page_of("torn").unwrap();
    assert!(page.unreadable > 0 && !page.nothing);
    assert_eq!(phone.folders.page_of("mine").unwrap().unreadable, 0);
}

/// Before the first list nobody knows anything, and that is neither "no folder" nor a trouble.
#[test]
fn a_page_of_one_project_says_when_it_is_still_read() {
    let mut phone = Phone::before();
    assert_eq!(phone.folders.page_of("pj"), None);
    phone.event(Event::Open(studio()));
    let page = phone.folders.page_of("pj").unwrap();
    assert!(page.is_reading && !page.nothing && page.trouble.is_none() && page.projects.is_empty());
    phone.hears_nothing();
    let page = phone.folders.page_of("pj").unwrap();
    assert_eq!(
        (page.nothing, page.trouble),
        (false, Some(Trouble::NoAnswer))
    );
}

/// The person would say yes to a folder that this page isn't about.
#[test]
fn a_page_of_one_project_never_shows_the_sheet_of_another() {
    let one = |id: &str, number| {
        project(
            id,
            "Garden",
            vec![record(&format!("/work/{id}"), number, "unapproved")],
        )
    };
    let mut phone = Phone::with(&list(vec![], vec![one("a", 1), one("b", 2)]));
    let key = phone.folders.page_of("a").unwrap().projects[0].key.clone();
    phone.event(Event::Press(key));
    assert!(phone.folders.page_of("a").unwrap().sheet.is_some());
    assert_eq!(phone.folders.page_of("b").unwrap().sheet, None);
}

#[test]
fn a_ready_sheet_of_a_workspace_is_not_a_project_sheet_even_with_the_same_id_and_path() {
    let all = list(
        vec![workspace("a", "Garden", "/work", "f1", "unapproved")],
        vec![project(
            "a",
            "Garden",
            vec![record("/work", 1, "unapproved")],
        )],
    );
    let mut phone = Phone::with(&all);
    phone.event(Event::Press(phone.page().workspaces[0].key.clone()));
    phone.hears(&all);
    assert_eq!(phone.sheet().state, SheetState::Ready);
    assert_eq!(phone.folders.page_of("a").unwrap().sheet, None);
    let key = phone.folders.page_of("a").unwrap().projects[0].key.clone();
    phone.event(Event::Press(key));
    phone.hears(&all);
    let sheet = phone.sheet();
    assert_eq!(sheet.state, SheetState::Ready);
    assert_eq!(phone.folders.page_of("a").unwrap().sheet, Some(sheet));
}

/// What became of an approval belongs to the page of its project.
#[test]
fn an_approval_without_a_row_stands_on_the_page_of_its_project() {
    let before = garden(1, "unapproved");
    let id = before["result"]["projects"][0]["projectId"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut phone = Phone::with(&before);
    phone.approves(&before);
    phone.event(Event::Look);
    phone.hears(&list(vec![], vec![project("other", "Other", vec![])]));
    assert_eq!(phone.folders.page_of(&id).unwrap().tapped.len(), 1);
    assert!(phone.folders.page_of("other").unwrap().tapped.is_empty());
}
