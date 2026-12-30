use super::{Page, called, computer};
use permission_words::folders as words;
use phone_folders as f;

pub(crate) fn folders(page: &mut Page) {
    use f::{NotNow as N, SheetState as S, State, Trouble};
    let computer = computer(0);
    let mut around = words::Around {
        language: page.language,
        computer: called("studio").map(|_| &*computer),
        is_starting: false,
    };
    let mut row = f::Row {
        causes: None,
        key: "folder".into(),
        name: [f::Part::Words("Garden".into())].into(),
        path: phone_approval::path_steps("/example/garden").into(),
        state: State::Approved,
        why: None,
    };
    for (case, state) in [
        ("Approved", State::Approved),
        ("Available to approve", State::ToApprove),
        ("Waiting", State::Waiting),
        ("Checking", State::Reading),
        ("Cannot verify the folder", State::CannotVerify),
        ("Computer away", State::NotNow(N::Away)),
        ("Approval isn't offered", State::NotNow(N::NotOffered)),
        ("The folder wasn't read", State::NotNow(N::NotRead)),
    ] {
        page.case(&format!("Project folder · {case}"));
        row.state = state;
        page.folder(words::row(&row, f::Kind::Project, &around));
    }
    for (case, state) in [
        ("It can be approved again", State::ToApprove),
        ("Computer away", State::NotNow(N::Away)),
        ("Approval isn't offered", State::NotNow(N::NotOffered)),
        ("The folder wasn't read", State::NotNow(N::NotRead)),
    ] {
        page.case(&format!("The approval was not confirmed · {case}"));
        row.state = state;
        row.why = Some(f::Why::NotConfirmed);
        page.folder(words::row(&row, f::Kind::Project, &around));
    }
    for (case, why) in [
        ("Changed", f::Why::Changed),
        ("Declined", f::Why::Declined),
        ("No identity check", f::Why::NoCheck),
        ("Refused on the computer", f::Why::Refused),
        ("Didn't reach the computer", f::Why::NotSent),
        ("Not confirmed", f::Why::NotConfirmed),
    ] {
        let name = row.name.clone();
        let path = row.path.clone();
        page.case(&format!("Folder disappeared from the list · {case}"));
        page.folder(words::tapped(
            &f::Tapped {
                causes: None,
                kind: f::Kind::Workspace,
                name,
                path,
                state: f::TappedState::Ended(why),
            },
            &around,
        ));
    }
    for (case, state) in [
        ("Waiting for confirmation", f::TappedState::Waiting),
        ("Checking", f::TappedState::Reading),
    ] {
        page.case(&format!("Folder has no row · {case}"));
        page.folder(words::tapped(
            &f::Tapped {
                causes: None,
                kind: f::Kind::Project,
                name: row.name.clone(),
                path: row.path.clone(),
                state,
            },
            &around,
        ));
    }
    for (case, state) in [
        ("Reading", S::Reading),
        ("Ready to approve", S::Ready),
        ("Not read", S::NotRead),
        ("Away", S::Away),
        ("Not offered", S::NotOffered),
        ("Changed", S::Changed),
        ("Cannot verify", S::CannotVerify),
    ] {
        page.case(&format!("Workspace approval sheet · {case}"));
        let says = words::sheet(
            &f::Sheet {
                id: f::SheetId(1),
                kind: f::Kind::Workspace,
                name: row.name.clone(),
                path: row.path.clone(),
                state,
            },
            &around,
        );
        page.words(says.title);
        page.words(says.warning);
        page.maybe(says.status);
        page.maybe(says.approve);
    }
    let mut list = f::Page {
        causes: None,
        computer: computer.key.clone(),
        workspaces: vec![],
        projects: vec![],
        nothing: false,
        is_reading: true,
        trouble: None,
        unreadable: 0,
        tapped: vec![],
        was_changed: false,
        sheet: None,
    };
    page.case("Folder page · reading the list");
    let says = words::page(&list, &around);
    page.words(says.title);
    page.words(says.warning);
    page.words(says.workspaces);
    page.words(says.projects);
    for line in says.notes.lines {
        page.words(line);
    }
    list.is_reading = false;
    for (case, trouble) in [
        ("Away", Trouble::Away),
        ("Not offered", Trouble::NotOffered),
        ("No reply", Trouble::NoAnswer),
        ("Refused", Trouble::Refused),
        ("Unreadable", Trouble::Unreadable),
    ] {
        page.case(&format!("Folder page · {case}"));
        list.trouble = Some(trouble);
        let says = words::notes(&list, &around);
        for line in says.lines {
            page.words(line);
        }
        page.maybe(says.retry);
    }
    page.case("Folder page · no reply, with the folders from the last list");
    list.trouble = Some(Trouble::NoAnswer);
    list.projects = vec![row];
    for line in words::notes(&list, &around).lines {
        page.words(line);
    }
    list.projects.clear();
    page.case("Folder page · no reply, and the last list had no folders");
    list.nothing = true;
    for line in words::notes(&list, &around).lines {
        page.words(line);
    }
    list.nothing = false;
    page.case("The computer is starting and might still offer approval");
    list.trouble = Some(Trouble::NotOffered);
    around.is_starting = true;
    let says = words::notes(&list, &around);
    assert!(says.lines.is_empty() && says.retry.is_none());
    around.is_starting = false;
    list.trouble = None;
    list.nothing = true;
    list.was_changed = true;
    for unreadable in [0, 1, 3] {
        page.case(&format!("Folder page · {unreadable} unreadable"));
        list.unreadable = unreadable;
        for line in words::notes(&list, &around).lines {
            page.words(line);
        }
    }
}
