//! The reason of a computer stands beside the words about the same thing, with the computer and the module that it's from. The words are
//! the same without it.

use std::sync::Arc;

use permission_words::{
    CheckBy, Device, Heading, Language, Reason, Why, history,
    permissions::{self, Line, RowSays},
};
use phone_history as h;
use phone_permissions::{
    Asking, Effect, Module, NotRevoked, Note, PlaceState, Said, Seen, TheirWords,
};
use serde_json::json;

use super::{NOW, app, computer, place, plain};

fn why(code: &str) -> Why {
    Why::of_value(&json!([{"code": code}])).unwrap()
}

fn module() -> Arc<Module> {
    Arc::new(Module {
        id: "plexus".into(),
        name: "Service Connections".into(),
    })
}

fn reason(code: &str, from: usize, module: Option<&str>) -> Reason {
    Reason {
        why: why(code),
        computer: computer(from),
        module: module.map(Into::into),
    }
}

/// Something that can have a reason, and the module that it's about.
type Case<'a, T> = (&'a dyn Fn(Option<Why>) -> T, Option<&'a str>);

/// The reasons of what is said with one, after a look that the words are the same without.
fn beside(mut with: Heading, without: Heading) -> Vec<Reason> {
    assert_eq!(without.reasons, []);
    let reasons = std::mem::take(&mut with.reasons);
    assert_eq!(with, without);
    reasons
}

#[test]
fn each_note_has_the_reason_of_what_it_is_about() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let silent = |why| Note::Silent {
        computer: computer(2),
        since: Some(NOW),
        why,
    };
    let not_allowed = |why| Note::NotAllowed {
        computer: computer(2),
        why,
    };
    let off = |why| Note::ModuleOff {
        computer: computer(2),
        module: module(),
        read_at: None,
        why,
    };
    let unread = |why| Note::ModuleUnread {
        computer: computer(2),
        module: module(),
        has_older_rows: false,
        why,
    };
    let notes: [Case<'_, Note>; 4] = [
        (&silent, None),
        (&not_allowed, None),
        (&off, Some("plexus")),
        (&unread, Some("plexus")),
    ];
    for (note, module) in notes {
        let says = |why| permissions::note(&note(why), &app);
        let reasons = beside(says(Some(why("a"))), says(None));
        assert_eq!(reasons, [reason("a", 2, module)]);
    }
}

/// One line names all computers that are silent, so it has the reason of each that gave one.
#[test]
fn computers_that_share_a_note_keep_their_own_reasons() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let notes = |with_reasons: bool| {
        let silent = |index: usize, code: Option<&str>| Note::Silent {
            computer: computer(index),
            since: None,
            why: code.filter(|_| with_reasons).map(why),
        };
        let quiet = Note::Silent {
            computer: computer(1),
            since: Some(NOW),
            why: with_reasons.then(|| why("quiet")),
        };
        let all = [
            silent(0, Some("a")),
            quiet,
            silent(2, None),
            silent(3, Some("b")),
        ];
        permissions::notes(&all, &app)
    };
    let reasons: Vec<Vec<Reason>> = (notes(true).into_iter().zip(notes(false)))
        .map(|(with, without)| beside(with, without))
        .collect();
    assert_eq!(
        reasons,
        [
            vec![reason("a", 0, None), reason("b", 3, None)],
            vec![reason("quiet", 1, None)]
        ]
    );
}

/// The lines without their reasons, and the reasons of each line that has some.
fn taken_apart(mut says: RowSays) -> (RowSays, Vec<Vec<Reason>>) {
    let take = |line: &mut Line| std::mem::take(&mut line.reasons);
    let reasons = says.lines.iter_mut().map(take);
    let reasons = reasons.filter(|reasons| !reasons.is_empty()).collect();
    (says, reasons)
}

#[test]
fn what_became_of_a_revoke_has_its_reason_on_its_own_line() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let around = permissions::Around {
        app: &app,
        several_computers: true,
        now: NOW,
    };
    let refused = |why| PlaceState::NotRevoked(NotRevoked::Refused { code: None }, why);
    let pending = |why| PlaceState::Pending {
        since: None,
        message: None,
        why,
    };
    let revoked = |why| PlaceState::Revoked {
        stopping: false,
        why,
    };
    let states: [&dyn Fn(Option<Why>) -> PlaceState; 3] = [&refused, &pending, &revoked];
    let its = |code, from| reason(code, from, Some("vault"));
    for (index, state) in states.into_iter().enumerate() {
        // The row is over on both computers, or both say the same, so one line speaks about both.
        let says = |one: Option<&str>, other: Option<&str>| {
            let places = [(0, one), (2, other)];
            let places = places.map(|(at, code)| place(at, state(code.map(why))));
            let mut row = plain(Effect::Allowed, places.to_vec());
            row.revoked = index == 2;
            row.module = Arc::new(Module {
                id: "vault".into(),
                name: "Credential Vault".into(),
            });
            taken_apart(permissions::row(&row, &around))
        };
        let (words, none) = says(None, None);
        assert_eq!(none, Vec::<Vec<Reason>>::new());
        assert_eq!(
            says(Some("a"), Some("b")),
            (words.clone(), vec![vec![its("a", 0), its("b", 2)]])
        );
        assert_eq!(says(None, Some("b")), (words, vec![vec![its("b", 2)]]));

        // With an older list of one computer, each has a line of its own.
        let apart = |one: Option<&str>, other: Option<&str>| {
            let mut places = vec![
                place(0, state(one.map(why))),
                place(2, state(other.map(why))),
            ];
            places[1].seen = Seen::NotSince(Some(NOW));
            let mut row = plain(Effect::Allowed, places);
            row.module = Arc::new(Module {
                id: "vault".into(),
                name: "Credential Vault".into(),
            });
            taken_apart(permissions::row(&row, &around))
        };
        let (words, _) = apart(None, None);
        assert_eq!(
            apart(Some("a"), Some("b")),
            (words, vec![vec![its("a", 0)], vec![its("b", 2)]])
        );
    }
}

#[test]
fn a_sentence_of_a_module_has_the_reason_that_came_with_it() {
    let said = |why| {
        permissions::said(
            &Said {
                id: 1,
                computer: computer(2),
                module: module(),
                subject: TheirWords::of("Saved key", 50).unwrap(),
                message: TheirWords::of("One run is ending.", 50).unwrap(),
                why,
            },
            Language::English,
        )
    };
    let (with, without) = (said(Some(why("a"))), said(None));
    assert_eq!((with.0, with.1, with.2), (without.0, without.1, without.2));
    assert_eq!(
        (with.3, without.3),
        (Some(reason("a", 2, Some("plexus"))), None)
    );
}

#[test]
fn a_question_that_cannot_be_asked_has_its_reason() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let cant_sign = |why| Asking::CantSign {
        computer: computer(2),
        why,
    };
    let no_answer = |why| Asking::NoAnswer {
        computer: computer(2),
        why,
    };
    let not_allowed = |why| Asking::NotAllowed {
        computer: computer(2),
        why,
    };
    let cant_read = |why| Asking::CantRead {
        computer: computer(2),
        module: module(),
        why,
    };
    let all: [Case<'_, Asking>; 4] = [
        (&cant_sign, None),
        (&no_answer, None),
        (&not_allowed, None),
        (&cant_read, Some("plexus")),
    ];
    for (asking, module) in all {
        let says = |why| permissions::asking(&asking(why), &app);
        let (with, without) = (says(Some(why("a"))), says(None));
        assert_eq!(with.status, without.status);
        assert_eq!(with.reasons, [reason("a", 2, module)]);
        assert_eq!(without.reasons, []);
    }
}

#[test]
fn the_history_has_the_reasons_of_a_missing_list_and_of_a_refused_delete() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let missing = |why| {
        let note = h::Note {
            computer: computer(2),
            why: h::Missing::Refused { code: None, why },
            down_to: Some(NOW),
        };
        history::notes(&[note], app.language)
    };
    let (mut with, mut without) = (missing(Some(why("a"))), missing(None));
    assert_eq!((with.len(), without.len()), (2, 2));
    assert_eq!(with.pop(), without.pop(), "how to read it again");
    let reasons = beside(with.remove(0), without.remove(0));
    assert_eq!(reasons, [reason("a", 2, None)]);

    let deletion = |why| {
        let deletion = h::Deletion {
            computer: computer(2),
            state: h::Deleting::Refused { code: None, why },
            is_over: true,
        };
        history::deletion(&deletion, &app)
    };
    let reasons = beside(deletion(Some(why("a"))), deletion(None));
    assert_eq!(reasons, [reason("a", 2, None)]);
}
