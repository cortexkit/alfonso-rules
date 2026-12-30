//! What stays for the next start.

use phone_merge::Now;

use crate::support::*;

fn started(kept: &[u8]) -> Permissions {
    let mut all = paired(1);
    assert!(all.restore(&key(0), kept));
    all
}

#[test]
fn the_last_list_is_there_at_once_and_asks_only_for_what_has_changed() {
    let kept_row = with(
        shared("k", &["removed", "applied"]),
        json!({"revoke": {"scope": "this_computer"}}),
    );
    let rows = [
        with(
            row("a"),
            json!({"expires_at_ms": 9, "methods": ["GET"], "group": "danger"}),
        ),
        held_by("b", json!({"kind": "project", "project_root": "/work/app"})),
        held_by("c", json!({"kind": "tomorrow", "label": "Someone"})),
        with(row("d"), json!({"revoke_pending": {}})),
        with(
            shared("e", &["applied"; 2]),
            json!({"stopped_by": "i", "removal_note": "Mind this."}),
        ),
        with(row("i"), json!({"effect": "deny"})),
        held_by(
            "j",
            json!({"kind": "installed_module", "module_id": "key-guard", "label": "Key Guard"}),
        ),
        with(
            row("l"),
            json!({"problem": {"reason": "not_answering", "text": "It doesn't answer."}}),
        ),
        kept_row,
        json!(1),
    ];
    let mut all = one_with(&rows);
    let off = json!({"module": "vault", "status": "ok", "grants": [rows[0], rows[1], rows[2], rows[4], rows[5]], "incomplete": true});
    let ask = all.ask(&key(0)).unwrap();
    all.heard_at(
        ask.id,
        Came::Answer(&answer("v2", &[off])),
        Now {
            steady: 2 * HOUR,
            real: NOW + HOUR,
        },
    );
    assert_eq!(all.page().checked_at, Some(2 * HOUR));
    let before = all_rows(&all);
    assert!(before.iter().any(|row| row.places[0].stopped_by.is_some()));
    assert_eq!(before.len(), 9, "some of them from the answer before");

    let mut later = started(&all.to_keep(&key(0)).unwrap());
    assert_eq!(all_rows(&later), before);
    let page = later.page();
    assert!(matches!(page.notes[0], Note::NotYetRead { since: Some(at), .. } if at == NOW + HOUR));
    assert_eq!(page.notes[1..], all.page().notes[..]);
    assert_eq!(
        page.checked_at, None,
        "no age for a reading from the previous run"
    );
    assert_eq!(
        later.holder(&HolderKey::Yours, NOW + HOUR).checked_at,
        Some(NOW + HOUR)
    );
    assert_eq!(later.search("someone", NOW).len(), 1);
    assert!(
        later
            .ask(&key(0))
            .unwrap()
            .params
            .contains(r#""since_version":"v2""#)
    );
    let ask = later.ask(&key(0)).unwrap();
    later.heard_at(
        ask.id,
        Came::Answer(&unchanged("v2")),
        Now {
            steady: MINUTE,
            real: NOW + 2 * HOUR,
        },
    );
    assert_eq!(later.page().checked_at, Some(MINUTE));
    assert_eq!(later.page().notes, all.page().notes);
}

#[test]
fn an_empty_list_from_the_disk_does_not_say_that_nothing_is_allowed() {
    let mut later = started(&one_with(&[]).to_keep(&key(0)).unwrap());
    assert!(!later.page().nothing);
    hears(&mut later, 0, &unchanged("v1"), NOW);
    assert!(later.page().nothing);
}

#[test]
fn rows_with_mail_addresses_are_not_kept_and_that_is_said() {
    let private = [
        with(row("scope"), json!({"scope": "email_send"})),
        with(row("reply"), json!({"scope": "email_reply"})),
        with(
            row("label"),
            json!({"scope_label": "Reply from billing@post.test without asking"}),
        ),
        with(
            row("subject"),
            json!({"subject_label": "Bo.B+x@post.test."}),
        ),
        held_by(
            "holder",
            json!({"kind": "tomorrow", "label": "bo@post.test"}),
        ),
        with(
            row("note"),
            json!({"removal_note": "bo@post.test hears nothing."}),
        ),
        held_by(
            "module",
            json!({"kind": "installed_module", "module_id": "m", "label": "bo@post.test"}),
        ),
    ];
    let public = with(
        row("ssh"),
        json!({"scope_label": "sign logins to alice@127.0.0.1"}),
    );
    let mut rows = private.to_vec();
    rows.push(public);
    let all = one_with(&rows);
    let kept = all.to_keep(&key(0)).unwrap();
    let text = String::from_utf8(kept.clone()).unwrap();
    assert!(!text.contains("post.test"), "{text}");

    let mut later = started(&kept);
    assert_eq!(subjects(&later), ["key ssh"]);
    let has_note = |all: &Permissions| {
        all.page()
            .notes
            .iter()
            .any(|note| matches!(note, Note::NotKept { count: 7, .. }))
    };
    assert!(has_note(&later));
    // The computer would say that nothing has changed.
    assert!(!later.ask(&key(0)).unwrap().params.contains("since_version"));
    // It's still true if the app ends again before the computer has answered.
    assert!(has_note(&started(&later.to_keep(&key(0)).unwrap())));
    hears(&mut later, 0, &vault("v1", &rows), NOW);
    assert!(!has_note(&later));
    assert_eq!(all_rows(&later).len(), 8);
}

#[test]
fn after_a_change_of_the_reader_the_whole_list_is_asked_for() {
    let kept = one_with(&[row("a")]).to_keep(&key(0)).unwrap();
    let kept: Value = serde_json::from_slice(&kept).unwrap();
    for change in [json!({"reader": 0}), json!({"features": ["email-scope"]})] {
        let mut later = started(with(kept.clone(), change).to_string().as_bytes());
        assert_eq!(subjects(&later), ["key a"]);
        assert!(!later.ask(&key(0)).unwrap().params.contains("since_version"));
    }
}

#[test]
fn what_cannot_be_read_is_no_list() {
    let kept = one_with(&[row("a")]).to_keep(&key(0)).unwrap();
    let other_format =
        with(serde_json::from_slice(&kept).unwrap(), json!({"format": 1})).to_string();
    for bytes in [
        &b""[..],
        b"{}",
        b"null",
        &kept[..kept.len() - 1],
        other_format.as_bytes(),
    ] {
        let mut all = paired(1);
        assert!(!all.restore(&key(0), bytes));
        assert!(matches!(
            all.page().notes[..],
            [Note::NotYetRead { since: None, .. }]
        ));
        assert_eq!(all.to_keep(&key(0)), None);
    }
    let mut all = one_with(&[row("b")]);
    assert!(
        !all.restore(&key(0), &kept),
        "an old list never replaces a new one"
    );
    assert!(!all.restore(&key(2), &kept));
    assert_eq!(subjects(&all), ["key b"]);
}

#[test]
fn only_a_new_list_has_to_be_written() {
    let mut all = paired(1);
    let list = vault("v1", &[row("a")]);
    assert!(hears(&mut all, 0, &list, NOW).list_changed);
    assert!(!hears(&mut all, 0, &list, NOW + 1).list_changed);
    assert!(!hears(&mut all, 0, &unchanged("v1"), NOW + 2).list_changed);
    assert!(hears(&mut all, 0, &vault("v2", &[row("a")]), NOW + 3).list_changed);
}
