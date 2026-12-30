use phone_folders::*;
use serde_json::{Value, json};

use crate::support::*;

#[test]
fn canonically_equivalent_roots_are_not_offered_in_each_kind() {
    let composed = "/work/café";
    let decomposed = "/work/cafe\u{301}";
    let inventory = list(
        vec![
            workspace("first", "First", composed, "file-one", "unapproved"),
            workspace("second", "Second", decomposed, "file-two", "unapproved"),
        ],
        vec![project(
            "garden",
            "Garden",
            vec![
                record(composed, 1, "unapproved"),
                record(decomposed, 2, "unapproved"),
            ],
        )],
    );
    let mut phone = Phone::with(&inventory);
    let page = phone.page();
    for rows in [page.projects, page.workspaces] {
        assert_eq!(rows.len(), 2);
        assert_ne!(rows[0].key, rows[1].key);
        for row in rows {
            assert_eq!(row.state, State::CannotVerify);
            phone.event(Event::Press(row.key));
            assert_eq!(phone.page().sheet, None);
        }
    }
    assert!(phone.asks.is_empty() && phone.calls.is_empty());
}

#[test]
fn rootless_workspace_still_counts_as_a_duplicate_owner() {
    let visible = workspace("shared", "Visible", "/work", "file-one", "unapproved");
    let rootless = json!({"workspaceId": "shared", "name": "Rootless", "root": null});
    let inventory = list(vec![visible, rootless], vec![]);
    let mut phone = Phone::with(&inventory);
    assert_eq!(phone.row().state, State::CannotVerify);
    phone.press();
    assert_eq!(phone.page().sheet, None);
    assert!(phone.asks.is_empty() && phone.calls.is_empty());
}

#[test]
fn project_and_workspace_at_one_path_keep_their_own_targets() {
    let path = "/work/garden";
    let inventory = list(
        vec![workspace(
            "garden",
            "Workspace",
            path,
            "file-one",
            "unapproved",
        )],
        vec![project(
            "garden",
            "Project",
            vec![record(path, 1, "unapproved")],
        )],
    );
    let mut phone = Phone::with(&inventory);
    let page = phone.page();
    let [project] = page.projects.as_slice() else {
        panic!("one project")
    };
    let [workspace] = page.workspaces.as_slice() else {
        panic!("one workspace")
    };
    assert_ne!(project.key, workspace.key);
    for (row, kind, expected) in [
        (
            project,
            Kind::Project,
            json!({"root": path, "expected_registration_epoch": epoch(1)}),
        ),
        (
            workspace,
            Kind::Workspace,
            json!({"workspaceId": "garden", "expected_file_id": "file-one", "expected_root": path}),
        ),
    ] {
        assert_eq!(row.state, State::ToApprove);
        phone.event(Event::Press(row.key.clone()));
        phone.hears(&inventory);
        let sheet = phone.sheet();
        assert_eq!((sheet.state, sheet.kind), (SheetState::Ready, kind));
        phone.event(Event::Approve(sheet.id));
        let call = phone.calls.pop().expect("approval for the selected kind");
        assert_eq!((call.computer, call.kind), (studio(), kind));
        assert_eq!(
            serde_json::from_str::<Value>(&call.params).unwrap(),
            expected
        );
        assert!(phone.calls.is_empty());
    }
}

#[test]
fn late_old_folder_end_does_not_change_the_replacement_tap() {
    let original = garden(1, "unapproved");
    let replacement = garden(2, "unapproved");
    let mut phone = Phone::with(&original);
    let old = phone.approves(&original);
    phone.event(Event::Look);
    phone.hears(&replacement);
    assert_eq!(phone.row().state, State::ToApprove);
    let new = phone.approves(&replacement);
    assert_ne!(old.id, new.id);
    assert_ne!(old.params, new.params);
    assert_eq!(phone.row().state, State::Waiting);

    phone.ends(&old, End::Refused("operator_approval_stale", None));
    phone.hears(&replacement);
    assert_eq!((phone.row().state, phone.row().why), (State::Waiting, None));
    assert_eq!(
        phone.page().tapped[0].state,
        TappedState::Ended(Why::Changed)
    );
    phone.press();
    assert_eq!(phone.page().sheet, None);
    assert!(phone.asks.is_empty() && phone.calls.is_empty());

    phone.ends(&new, End::NotKnown);
    phone.hears(&garden(2, "approved"));
    assert_eq!(phone.row().state, State::Approved);
}

#[test]
fn unverified_replacements_do_not_prove_a_folder_attempt_obsolete() {
    let original = garden(1, "unapproved");
    let mut unbound = garden(2, "unapproved");
    unbound["result"]["projects"][0]["rootRecords"][0]["identity"] = json!("unbound");
    let unknown = garden(2, "future-state");
    let duplicate = list(
        vec![],
        vec![
            project(
                "garden",
                "Garden",
                vec![record("/work/garden", 2, "unapproved")],
            ),
            project(
                "other",
                "Other",
                vec![record("/work/garden", 3, "unapproved")],
            ),
        ],
    );
    for inventory in [unbound, unknown, duplicate] {
        let mut phone = Phone::with(&original);
        let attempted = phone.approves(&original);
        phone.ends(&attempted, End::NotKnown);
        phone.hears(&inventory);

        let page = phone.page();
        let [tap] = &page.tapped[..] else {
            panic!("the original attempt remains visible")
        };
        assert_eq!(tap.state, TappedState::Ended(Why::NotConfirmed));
        assert!(!page.projects.is_empty());
        for row in page.projects {
            assert_eq!(row.state, State::CannotVerify);
            phone.event(Event::Press(row.key));
            assert_eq!(phone.page().sheet, None);
        }
        assert!(phone.asks.is_empty() && phone.calls.is_empty());
    }
}
