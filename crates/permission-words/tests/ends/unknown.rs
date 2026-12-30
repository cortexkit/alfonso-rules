//! What surely didn't happen, what nobody knows, and which Fonso nobody can name.

use approval_words::outside;
use permission_words::{CheckBy, Device, Language, history, permissions};
use phone_history as h;
use phone_permissions::{
    Asking, Effect, HolderKey, Note, PlaceState, Row, Seen, SignedChange, SignedState, StoppedBy,
    Waiting,
};
use sentences::text;
use serde_json::json;

use super::{
    super::{
        NOW, app, computer, place, plain,
        recordings::{h as histories, p},
    },
    DEVICES, deletion, lift, lines, lines_in, says,
};

const COUNTS: &str = "It still counts on ";

#[test]
fn a_computer_that_was_not_reached_has_revoked_nothing() {
    const NOTHING: &str = "studio couldn’t be reached, so nothing was revoked there.";
    let with_button = |all: &p::Permissions| {
        let row = p::only(all);
        let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
        let around = permissions::Around {
            app: &app,
            several_computers: true,
            now: NOW,
        };
        let says = permissions::row(&row, &around);
        let is_revoke = |one: &permissions::Button| one.command == permissions::Command::Revoke;
        assert!(
            says.buttons.iter().any(is_revoke),
            "it can be tried from here"
        );
        lines(&row)
    };
    let pressed = |answers: bool| {
        let mut all = p::one_with(&[p::row("a")]);
        let row = p::only(&all).key;
        for ask in all.press(&row) {
            let came = p::vault("v1", &[p::row("a")]);
            let came = if answers {
                p::Came::Answer(&came)
            } else {
                p::Came::NoAnswer
            };
            let _ = all.heard(ask.id, came, NOW);
        }
        all
    };
    // It was away before the question, and it went away after the yes.
    let before = with_button(&pressed(false));
    assert!(before.contains(&NOTHING.to_owned()), "{before:?}");
    let sent = |end: p::End<'_>| {
        let mut all = pressed(true);
        let asked = p::question(&all);
        let call = all.confirm(asked.id, &asked.choices[0]).remove(0);
        let _ = all.ended(call.id, end);
        all
    };
    let mut all = sent(p::End::NotSent);
    let after = with_button(&all);
    assert!(after.contains(&NOTHING.to_owned()), "{after:?}");
    for line in before.iter().chain(&after) {
        assert!(
            !line.contains("Try again") && !line.contains("yet"),
            "{line}"
        );
    }
    // The next list has the permission as ever, and there's nothing more to say about the tap.
    p::hears(&mut all, 0, &p::vault("v1", &[p::row("a")]), NOW);
    assert!(!says(&p::only(&all), NOTHING));

    // Nobody may say so after a revoke that perhaps arrived, not even when the next press reaches nobody.
    let mut all = sent(p::End::NotKnown);
    assert!(!says(&p::only(&all), NOTHING));
    let row = p::only(&all).key;
    for ask in all.press(&row) {
        let _ = all.heard(ask.id, p::Came::NoAnswer, NOW);
    }
    assert!(!says(&p::only(&all), NOTHING));
    assert!(with_button(&all).contains(
        &"studio: It isn’t known whether this was revoked. It may still be allowed.".to_owned()
    ));
}

#[test]
fn a_lost_revoke_may_still_be_allowed_unless_something_else_stops_it() {
    const MAY: &str = "loft: It isn’t known whether this was revoked. It may still be allowed.";
    const ONLY: &str = "loft: It isn’t known whether this was revoked.";
    let row = |effect, change: &dyn Fn(&mut Row)| {
        let mut row = plain(effect, vec![place(2, PlaceState::NotKnown)]);
        change(&mut row);
        let mut lines = lines(&row);
        assert!(lines.iter().all(|line| !line.contains(COUNTS)), "{lines:?}");
        lines.retain(|line| line.contains("isn’t known"));
        lines
    };
    let old = |row: &mut Row| row.places[0].seen = Seen::NotSince(Some(NOW));
    let stopped = |row: &mut Row| row.places[0].stopped_by = Some(StoppedBy::Another);
    let waits = |row: &mut Row| row.places[0].waiting = Some(Waiting::NeedsCheck);
    for effect in [Effect::Allowed, Effect::Unknown] {
        assert_eq!(row(effect, &|_| {}), [MAY]);
        assert_eq!(row(effect, &|row| row.ends.at = Some(NOW + 1)), [MAY]);
        assert_eq!(row(effect, &old), [MAY]);
        // An old list doesn't prove that it's still stopped.
        assert_eq!(row(effect, &|row| (old(row), stopped(row)).0), [MAY]);
        assert_eq!(row(effect, &stopped), [ONLY]);
        assert_eq!(row(effect, &waits), [ONLY]);
        assert_eq!(row(effect, &|row| row.ends.over = true), [ONLY]);
        assert_eq!(row(effect, &|row| row.ends.at = Some(NOW)), [ONLY]);
    }
    // While it's on its way, it surely counts.
    let sending = PlaceState::Revoking {
        asks_the_person: false,
    };
    let lines = lines(&plain(Effect::Allowed, vec![place(2, sending)]));
    assert!(lines.iter().any(|line| line.contains(COUNTS)));
    assert!(lines.iter().all(|line| !line.contains("isn’t known")));
}

#[test]
fn a_lost_lift_may_have_been_done_already() {
    let row = plain(Effect::Refused, vec![place(2, PlaceState::NotKnown)]);
    assert!(says(
        &row,
        "loft: It isn’t known whether this is allowed again. It may be allowed already. The list will show it."
    ));
    assert!(lines(&row).iter().all(|line| !line.contains(COUNTS)));
}

#[test]
fn a_lost_signature_is_not_sent_again_and_an_unsure_one_is() {
    const LOST: &str =
        "loft: It isn’t known whether this has arrived. Alfonso won’t send it again by itself.";
    for (effect, change) in [
        (Effect::Refused, SignedChange::AllowAgain),
        (Effect::Allowed, SignedChange::Confirm),
    ] {
        let row = |state| plain(effect, vec![place(2, PlaceState::Signed { change, state })]);
        let lost = row(SignedState::NotKnown);
        assert!(says(&lost, LOST));
        assert!(lines(&lost).iter().all(|line| !line.contains(COUNTS)));
        for state in [
            SignedState::UnderWay,
            SignedState::Unsure,
            SignedState::Telling,
            SignedState::Refused,
            SignedState::NotReached,
        ] {
            assert!(
                lines(&row(state))
                    .iter()
                    .all(|one| !one.contains("again by itself"))
            );
        }
        let unsure = lines(&row(SignedState::Unsure));
        assert!(
            unsure
                .iter()
                .any(|one| one.ends_with("Alfonso keeps trying."))
        );
        assert_eq!(
            unsure.iter().any(|one| one.contains(COUNTS)),
            change == SignedChange::AllowAgain
        );
    }
}

#[test]
fn an_unread_service_says_missing_or_out_of_date_by_what_stands_on_the_page() {
    const MISSING: &str =
        "Couldn’t read what Credential Vault allows on studio, so it may be missing here.";
    const OLDER: &str = "Couldn’t read what Credential Vault allows on studio, so what’s shown of it here may be out of date.";
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let unread = |version| {
        let vault = json!({"module": "vault", "status": "unsupported"});
        p::answer(version, &[vault])
    };
    let notes = |all: &p::Permissions, holder: &str| {
        let holder = HolderKey::Fonso(holder.into());
        let first = permissions::page(&all.page(), &app).notes;
        let second = permissions::holder_notes(&all.holder(&holder, NOW), &app);
        let title = |notes: Vec<permissions::NoteSays>| {
            assert_eq!(notes.len(), 1);
            text(&notes[0].title)
        };
        [title(first), title(second)]
    };
    let mut never = p::paired(1);
    p::hears(&mut never, 0, &unread("v1"), NOW);
    assert_eq!(notes(&never, "ada"), [MISSING, MISSING]);

    let mut all = p::one_with(&[p::row("a")]);
    p::hears(&mut all, 0, &unread("v2"), NOW);
    assert_eq!(notes(&all, "ada"), [OLDER, OLDER]);
    assert_eq!(notes(&all, "bo"), [OLDER, MISSING], "the row is Ada's");

    // The question about that row finds no newer one. Nothing is listed there, so nothing can be missing.
    let row = p::only(&all).key;
    assert!(all.press(&row).is_empty(), "it can't be pressed");
    let named = all.press_id(&p::key(0), "vault", "a");
    for ask in named {
        let _ = all.heard(ask.id, p::Came::Answer(&unread("v2")), NOW);
    }
    let asking = all.asking().expect("the place of the question");
    assert!(matches!(asking, Asking::CantRead { .. }), "{asking:?}");
    let status = permissions::asking(asking, &app).status;
    let bare = "Couldn’t read what Credential Vault allows on studio.";
    assert_eq!(status.as_ref().map(text).as_deref(), Some(bare));
}

#[test]
fn every_language_keeps_the_three_forms_of_an_unread_service_apart() {
    let module = std::sync::Arc::new(phone_permissions::Module {
        id: "vault".into(),
        name: "Vault".into(),
    });
    let note = |has_older_rows| Note::ModuleUnread {
        computer: computer(2),
        module: module.clone(),
        has_older_rows,
        why: None,
    };
    for language in Language::ALL {
        let app = app(language, Device::IPhone, CheckBy::FaceId);
        let mut sheet = lift(None);
        sheet.not_known = vec![note(false)];
        let on_sheet = permissions::sheet(&sheet, None, &app).not_known;
        let asking = Asking::CantRead {
            computer: computer(2),
            module: module.clone(),
            why: None,
        };
        let all = [
            text(&permissions::note(&note(false), &app).title),
            text(&permissions::note(&note(true), &app).title),
            text(&on_sheet[0].title),
        ];
        assert!(all.iter().all(|one| one.contains("loft")), "{all:?}");
        assert!(all[0] != all[1] && all[0] != all[2] && all[1] != all[2]);
        let status = permissions::asking(&asking, &app).status;
        assert_eq!(status.as_ref().map(text), Some(all[2].clone()));
    }
}

#[test]
fn every_language_keeps_the_ends_of_a_revoke_apart() {
    for language in Language::ALL {
        let words = |state| {
            let lines = lines_in(&plain(Effect::Allowed, vec![place(2, state)]), language);
            let mut lines = lines.into_iter().filter(|line| line.contains("loft"));
            let line = lines.nth(1).expect("below the computer");
            assert_eq!(lines.next(), None, "one line says it");
            line
        };
        let mut stopped = plain(Effect::Allowed, vec![place(2, PlaceState::NotKnown)]);
        stopped.ends.over = true;
        let may = words(PlaceState::NotKnown);
        let only = lines_in(&stopped, language);
        let only = only
            .iter()
            .filter(|line| line.contains("loft"))
            .nth(1)
            .expect("the same without the end");
        assert!(may.len() > only.len() && may.starts_with(only.trim_end_matches('.')));
        assert_ne!(may, words(PlaceState::NotReached));
    }
}

#[test]
fn a_history_that_was_not_deleted_is_said_to_be_there_on_its_computer() {
    let refused = || h::Deleting::Refused {
        code: None,
        why: None,
    };
    let english = |state| deletion(state, Language::English, Device::IPhone).0;
    assert_eq!(
        english(h::Deleting::NotVerified),
        "The history on loft wasn’t deleted. Verifying it’s you didn’t complete."
    );
    assert_eq!(
        english(refused()),
        "loft refused it, so the history there wasn’t deleted."
    );
    for state in [
        h::Deleting::Verifying,
        h::Deleting::Sending,
        h::Deleting::Checking,
        h::Deleting::NotKnown,
        h::Deleting::Done,
    ] {
        assert!(!english(state).contains("wasn’t deleted"));
    }
    for language in Language::ALL {
        let not_verified = deletion(h::Deleting::NotVerified, language, Device::IPhone).0;
        let refused = deletion(refused(), language, Device::IPhone).0;
        assert!(not_verified.contains("loft") && refused.contains("loft"));
        assert_ne!(not_verified, refused);
    }
}

#[test]
fn a_device_without_a_sensor_is_not_told_to_approve_a_delete() {
    for language in Language::ALL {
        for (device, name) in DEVICES {
            let line = |why| {
                let (_, below) = deletion(h::Deleting::NoCheck(why), language, device);
                below.expect("why it can't")
            };
            let of_an_approval = |why| text(&outside::no_check(language, why, device));
            let delete = line(h::NoCheck::NoSensor);
            assert_ne!(delete, of_an_approval(h::NoCheck::NoSensor));
            if language == Language::English {
                assert_eq!(
                    delete,
                    format!(
                        "{name} can’t verify it’s you. It needs a fingerprint or your face for that and has no sensor for either. To delete, use another device."
                    )
                );
            }
            // These say what to do on this device, and that's the same for both.
            for why in [
                h::NoCheck::NoScreenLock,
                h::NoCheck::NoFinger,
                h::NoCheck::KeyGone,
                h::NoCheck::Other,
            ] {
                assert_eq!(line(why), of_an_approval(why));
            }
        }
    }
}

#[test]
fn a_fonso_without_a_name_is_unknown_where_it_stands_alone_in_the_history() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let mut list = histories::Phone::opened(1).page();
    list.choices.fonso = Some("nobody-knows".into());
    assert_eq!(text(&history::page(&list, &app).fonso), "Unknown Fonso");

    let nameless = || h::Named {
        id: "nobody-knows".into(),
        name: None,
    };
    let row = |what, who, for_whom, by| {
        let row = h::Row {
            key: "answer".into(),
            at: NOW,
            who,
            for_whom,
            what,
            asked: None,
            given: h::Given {
                effect: h::Effect::Allowed,
                answer: None,
            },
            by,
            computer: None,
            wording: None,
        };
        let says = history::row(&row, &app);
        (says.asker[0].clone(), text(&says.by))
    };
    let ours = |reading: permission_words::Reading| match reading.text {
        card_words::Text::Ours(paragraphs) => text(&paragraphs[0].lines[0]),
        card_words::Text::AsWritten => panic!("the app's own words"),
    };
    let request = || h::What::Request(h::Kind::from("command".to_owned()));
    let you = || h::By::You(h::Device::ThisPhone);
    let (asker, by) = row(
        request(),
        h::Who::Fonso(nameless()),
        vec![],
        h::By::Fonso(nameless()),
    );
    assert_eq!(
        (ours(asker), by),
        ("Unknown Fonso".into(), "by a Fonso".into())
    );
    let (asker, _) = row(
        request(),
        h::Who::Fonso(nameless()),
        vec![nameless()],
        you(),
    );
    assert_eq!(ours(asker), "Unknown Fonso · For a Fonso");
    let given = h::What::PermissionGiven;
    let (asker, _) = row(given.clone(), h::Who::NotNamed, vec![nameless()], you());
    assert_eq!(ours(asker), "Unknown Fonso");
    // Beside another one it's a part of a list.
    let named = h::Named {
        id: "cedar".into(),
        name: Some("Cedar".into()),
    };
    let (asker, _) = row(given, h::Who::NotNamed, vec![named, nameless()], you());
    assert_eq!(ours(asker), "Cedar and a Fonso");

    let mut answer = h::Answer {
        key: "answer".into(),
        at: NOW,
        computer: computer(2),
        who: h::Who::Fonso(nameless()),
        for_whom: vec![],
        what: request(),
        summary: None,
        title: None,
        prompt: vec![],
        target: None,
        facts: vec![],
        details: vec![],
        refused: vec![],
        picked: vec![],
        given: h::Given {
            effect: h::Effect::Allowed,
            answer: None,
        },
        by: h::By::Fonso(nameless()),
        is_verified: false,
        is_shortened: false,
        is_incomplete: false,
        permissions_of: vec![],
        wording: None,
    };
    let author = |answer: &h::Answer| text(&history::answer(answer, &app).from.1);
    assert_eq!(author(&answer), "Unknown Fonso");
    answer.by = h::By::Fonso(h::Named {
        id: "cedar".into(),
        name: Some("Cedar".into()),
    });
    assert_eq!(author(&answer), "Cedar");
}
