//! What became of a change: what is so now, on which computer, and what the person can do. Each part of a sentence stands there only
//! in the cases in which it's true.

mod folders;
mod unknown;

use permission_words::{CheckBy, Device, Language, history, permissions};
use phone_history as h;
use phone_permissions::{
    AllowedOn, AllowedState, Asking, Effect, Elsewhere, HolderKey, HolderRow, Kept, NotHere,
    NotRevoked, Note, PlaceState, RemovalOn, RemovalState, Row, Seen, Sheet, SheetPart, SheetState,
    SignedChange, SignedState, StoppedBy, Waiting, WhichComputer,
};
use sentences::text;
use serde_json::json;

use super::{NOW, app, app_lines, computer, place, plain, recordings::p};

const DEVICES: [(Device, &str); 4] = [
    (Device::AndroidPhone, "This phone"),
    (Device::IPhone, "This iPhone"),
    (Device::IPad, "This iPad"),
    (Device::Computer, "This computer"),
];

fn lines_in(row: &Row, language: Language) -> Vec<String> {
    let app = app(language, Device::IPhone, CheckBy::FaceId);
    let around = permissions::Around {
        app: &app,
        several_computers: true,
        now: NOW,
    };
    app_lines(&permissions::row(row, &around))
        .map(text)
        .collect()
}

fn lines(row: &Row) -> Vec<String> {
    lines_in(row, Language::English)
}

fn says(row: &Row, line: &str) -> bool {
    lines(row).iter().any(|one| one == line)
}

fn named(name: &str) -> WhichComputer {
    WhichComputer {
        paired: None,
        name: Some(name.into()),
        short_id: "ef5".into(),
    }
}

fn gone(stopping: bool) -> PlaceState {
    PlaceState::Revoked {
        stopping,
        why: None,
    }
}

#[test]
fn an_unconfirmed_removal_says_where_to_go_while_something_is_left() {
    use AllowedState as A;
    let row = |effect, states: &[AllowedState]| {
        let on = states.iter().map(|state| AllowedOn {
            computer: named("shed"),
            state: *state,
        });
        let kept = PlaceState::Kept(Kept::Failed { on: on.collect() });
        lines(&plain(effect, vec![place(2, kept)]))
    };
    for (effect, done, to_do) in [
        (
            Effect::Allowed,
            "Revoked on loft. It couldn’t be confirmed elsewhere.",
            " Revoke it on any computer below where it’s still active.",
        ),
        (
            Effect::Refused,
            "Removed on loft. It couldn’t be confirmed elsewhere.",
            " Remove it on any computer below where it’s still active.",
        ),
    ] {
        for left in [
            A::Active,
            A::Queued,
            A::Pending,
            A::NotConfirmed,
            A::Refused,
            A::Other,
        ] {
            let lines = row(effect, &[A::Removed, left]);
            let at = lines
                .iter()
                .position(|one| *one == format!("{done}{to_do}"));
            let below = &lines[at.expect("what to do") + 1..];
            assert_eq!(below.len(), 2, "the computers stand below: {lines:?}");
            assert!(below.iter().all(|one| one.starts_with("shed: ")));
        }
        for over in [A::Removed, A::Expired, A::Replaced] {
            assert!(row(effect, &[over]).contains(&done.to_owned()));
        }
        assert!(row(effect, &[]).contains(&done.to_owned()), "nothing below");
    }
    assert!(row(Effect::Allowed, &[A::Active]).contains(&"shed: Active".to_owned()));
}

#[test]
fn a_no_on_an_unpaired_computer_says_to_change_it_there() {
    let line = |effect, state, why| {
        let mut row = plain(effect, vec![place(2, PlaceState::Allowed)]);
        row.elsewhere.push(Elsewhere {
            computer: named("shed"),
            state,
            why,
        });
        lines(&row).into_iter().find(|one| one.contains("shed: "))
    };
    let refused = line(Effect::Refused, AllowedState::Active, NotHere::NotPaired);
    let refused = refused.expect("the line of the other computer");
    assert!(refused.contains("isn’t paired with this iPhone. Change it there."));
    assert!(refused.contains("shed: Also not allowed"), "{refused}");
    for (effect, state, why) in [
        (Effect::Allowed, AllowedState::Active, NotHere::NotPaired),
        (Effect::Refused, AllowedState::Pending, NotHere::NotPaired),
        (Effect::Refused, AllowedState::Active, NotHere::NotRead),
        (Effect::Refused, AllowedState::Active, NotHere::NotKnown),
        (
            Effect::Refused,
            AllowedState::NotConfirmed,
            NotHere::NotThereYet,
        ),
    ] {
        let line = line(effect, state, why).expect("a line");
        assert!(!line.contains("Change it there."), "{line}");
    }
}

#[test]
fn a_refused_revoke_says_that_it_is_still_allowed_only_when_that_is_certain() {
    const ALLOWED: &str = "Couldn’t revoke this. It’s still allowed.";
    const NO_MORE: &str = "Couldn’t revoke this.";
    let refused = || PlaceState::NotRevoked(NotRevoked::Refused { code: None }, None);
    let row = |effect, change: &dyn Fn(&mut Row)| {
        let mut row = plain(effect, vec![place(2, refused())]);
        change(&mut row);
        lines(&row)
            .into_iter()
            .map(|line| line.trim_start_matches("loft: ").to_owned())
            .filter(|line| line.contains("revoke") || line.contains("still allowed"))
            .collect::<Vec<_>>()
    };
    assert_eq!(row(Effect::Allowed, &|_| {}), [ALLOWED]);
    assert_eq!(
        row(Effect::Allowed, &|row| row.ends.at = Some(NOW + 1)),
        [ALLOWED]
    );
    for change in [
        &|row: &mut Row| row.places[0].stopped_by = Some(StoppedBy::Another),
        &|row: &mut Row| row.places[0].waiting = Some(Waiting::NeedsCheck),
        &|row: &mut Row| row.places[0].seen = Seen::NotSince(Some(NOW)),
        &|row: &mut Row| row.ends.over = true,
        &|row: &mut Row| row.ends.at = Some(NOW),
    ] as [&dyn Fn(&mut Row); 5]
    {
        assert_eq!(row(Effect::Allowed, change), [NO_MORE]);
    }
    assert_eq!(row(Effect::Unknown, &|_| {}), [NO_MORE]);

    // Nobody knows it either when the revoke is on its way or its answer was lost.
    for state in [
        PlaceState::NotKnown,
        PlaceState::NotReached,
        PlaceState::Pending {
            since: None,
            message: None,
            why: None,
        },
    ] {
        let lines = lines(&plain(Effect::Allowed, vec![place(2, state)]));
        assert!(lines.iter().all(|line| !line.contains("still allowed")));
    }
}

#[test]
fn a_signature_that_never_arrived_has_changed_nothing() {
    for (effect, change) in [
        (Effect::Refused, SignedChange::AllowAgain),
        (Effect::Allowed, SignedChange::Confirm),
    ] {
        let row = |state| plain(effect, vec![place(2, PlaceState::Signed { change, state })]);
        assert!(says(
            &row(SignedState::NotReached),
            "loft couldn’t be reached. Nothing was changed."
        ));
        for state in [
            SignedState::UnderWay,
            SignedState::Unsure,
            SignedState::Telling,
            SignedState::NotKnown,
        ] {
            let lines = lines(&row(state));
            assert!(lines.iter().all(|line| !line.contains("Nothing was")));
        }
    }
}

#[test]
fn only_stands_there_when_the_rules_say_so() {
    let states = [
        (PlaceState::Kept(Kept::Here), ""),
        (gone(false), ""),
        (gone(true), " Stopping work that was using it."),
    ];
    for (state, more) in states {
        for effect in [Effect::Allowed, Effect::Refused, Effect::Unknown] {
            let verb = if effect == Effect::Allowed {
                "Revoked"
            } else {
                "Removed"
            };
            let more = if effect == Effect::Allowed { more } else { "" };
            let places = vec![place(2, state.clone()), place(3, PlaceState::Allowed)];
            let mut row = plain(effect, places);
            assert!(says(&row, &format!("{verb} on loft.{more}")));
            row.removed_only_on = Some(computer(2).key.clone());
            assert!(says(&row, &format!("{verb} on loft only.{more}")));
        }
    }
    // The record names all computers, so "only" would contradict it.
    let done = Kept::Everywhere {
        on: [RemovalOn {
            computer: named("loft"),
            state: RemovalState::Removed,
        }]
        .into(),
    };
    let row = plain(Effect::Allowed, vec![place(2, PlaceState::Kept(done))]);
    assert!(lines(&row).iter().all(|line| !line.contains("only")));
}

/// From the answers of the computers to the words.
#[test]
fn a_revoke_on_one_computer_says_only_and_one_for_all_does_not() {
    let live = p::shared("a", &["applied", "applied"]);
    let here = p::with(live.clone(), json!({"revoke": {"scope": "this_computer"}}));
    let two = |one: &serde_json::Value, other: &serde_json::Value| {
        let mut all = p::paired(2);
        for (at, row) in [one, other].into_iter().enumerate() {
            p::hears(
                &mut all,
                at,
                &p::vault("v1", std::slice::from_ref(row)),
                NOW,
            );
        }
        all
    };
    assert!(says(
        &p::only(&two(&here, &live)),
        "Revoked on studio only."
    ));
    let both = p::only(&two(&here, &here));
    assert!(says(&both, "Revoked on studio.") && says(&both, "Revoked on mbp."));

    // One call for all computers: its answer proves nothing about the other one yet, neither that it's gone nor that it's there.
    let mut offered = live.clone();
    offered["fleet"]["revoke_all"] = true.into();
    let mut all = two(&offered, &offered);
    let row = p::only(&all).key;
    for ask in all.press(&row) {
        let _ = all.heard(ask.id, p::Came::Answer(&p::unchanged("v1")), NOW);
    }
    let asked = p::question(&all);
    let call = all.confirm(asked.id, &p::Choice::Everywhere).remove(0);
    let reply = json!({"results": [{"module": "vault", "id": "a", "outcome": "revoked"}]});
    let _ = all.ended(call.id, p::End::Answer(reply.to_string().as_bytes()));
    let row = p::only(&all);
    assert!(says(&row, "Revoked on studio."), "{:?}", lines(&row));
    assert!(
        lines(&row)
            .iter()
            .all(|line| !line.contains("all computers"))
    );
}

#[test]
fn all_computers_needs_the_word_of_each_and_more_than_one() {
    const ALL: &str = "Revoked on all computers.";
    let revoked = |places| {
        let mut row = plain(Effect::Allowed, places);
        row.revoked = true;
        row
    };
    let record = |names: &[&str]| {
        let on = names.iter().map(|name| RemovalOn {
            computer: named(name),
            state: RemovalState::Removed,
        });
        PlaceState::Kept(Kept::Everywhere { on: on.collect() })
    };
    let two = || vec![place(2, gone(false)), place(3, gone(false))];
    assert!(says(&revoked(two()), ALL));
    let recorded = revoked(vec![place(2, record(&["loft", "shed"]))]);
    assert_eq!(lines(&recorded), [ALL, "loft: Revoked", "shed: Revoked"]);
    let stopping = revoked(vec![place(2, gone(true)), place(3, gone(false))]);
    assert_eq!(
        lines(&stopping),
        [format!("{ALL} Stopping work that was using it.")]
    );
    let mut refusal = revoked(two());
    refusal.effect = Effect::Refused;
    assert_eq!(lines(&refusal), ["Removed on all computers."]);

    // Only one computer is known to have had it.
    for state in [gone(false), record(&["loft"])] {
        let row = revoked(vec![place(2, state)]);
        assert!(says(&row, "Revoked") && !says(&row, ALL));
    }
    let mut unproven = revoked(two());
    unproven.revoked = false;
    let mut old = revoked(two());
    old.places[1].seen = Seen::NotSince(None);
    let mut elsewhere = revoked(two());
    elsewhere.elsewhere.push(Elsewhere {
        computer: named("den"),
        state: AllowedState::NotConfirmed,
        why: NotHere::NotRead,
    });
    let here = revoked(vec![
        place(2, PlaceState::Kept(Kept::Here)),
        place(3, gone(false)),
    ]);
    for row in [unproven, old, elsewhere, here] {
        let lines = lines(&row);
        assert!(lines.iter().all(|line| !line.contains("all computers")));
    }
}

#[test]
fn who_may_not_see_the_permissions_is_called_by_its_name() {
    let note = Note::NotAllowed {
        computer: computer(2),
        why: None,
    };
    let asking = Asking::NotAllowed {
        computer: computer(2),
        why: None,
    };
    for language in Language::ALL {
        let said = DEVICES.map(|(device, name)| {
            let app = app(language, device, CheckBy::ThenVerify);
            let line = text(&permissions::note(&note, &app).title);
            let status = permissions::asking(&asking, &app).status;
            assert_eq!(status.map(|one| text(&one)), Some(line.clone()));
            if language == Language::English {
                let expected = format!("{name} isn’t allowed to view permissions on loft.");
                assert_eq!(line, expected);
            }
            line
        });
        for (at, line) in said.iter().enumerate() {
            assert!(line.contains("loft") && !said[..at].contains(line));
        }
    }
}

#[test]
fn a_fonso_without_a_name_has_a_title_and_another_word_inside_a_sentence() {
    let titles = [
        (Language::English, "Unknown Fonso"),
        (Language::German, "Unbekannter Fonso"),
        (Language::Spanish, "Fonso desconocido"),
        (Language::French, "Fonso inconnu"),
        (Language::Turkish, "Bilinmeyen Fonso"),
        (Language::SimplifiedChinese, "未知 Fonso"),
    ];
    assert_eq!(titles.len(), Language::ALL.len());
    let title = |key, name: Option<&str>, language| {
        let holder = HolderRow {
            key,
            name: name.map(Into::into),
            needs_id: false,
            count: 1,
        };
        text(&permissions::holder(&holder, language).title)
    };
    let fonso = || HolderKey::Fonso("example".into());
    for (language, expected) in titles {
        for name in [None, Some(" ")] {
            assert_eq!(title(fonso(), name, language), expected);
        }
        assert_eq!(title(fonso(), Some("Cedar"), language), "Cedar");
    }
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let mut lift = lift(None);
    lift.holder_name = None;
    let whom = text(&permissions::sheet(&lift, None, &app).whom);
    assert_eq!(whom, "For: a Fonso");
}

fn deletion(state: h::Deleting, language: Language, device: Device) -> (String, Option<String>) {
    let says = history::deletion(
        &h::Deletion {
            computer: computer(2),
            state,
            is_over: false,
        },
        &app(language, device, CheckBy::ThenVerify),
    );
    (text(&says.title), says.text.map(|one| text(&one)))
}

#[test]
fn a_delete_names_its_computer_while_it_is_on_its_way() {
    for language in Language::ALL {
        let (title, _) = deletion(h::Deleting::Sending, language, Device::IPhone);
        assert!(title.contains("loft"), "{title}");
    }
    assert_eq!(
        deletion(h::Deleting::Sending, Language::English, Device::IPhone).0,
        "Deleting the history on loft…"
    );
}

#[test]
fn nothing_was_deleted_when_the_check_could_not_be_done() {
    const NOTHING: &str = "Nothing was deleted.";
    for (device, name) in DEVICES {
        for why in [
            h::NoCheck::NoScreenLock,
            h::NoCheck::NoFinger,
            h::NoCheck::NoSensor,
            h::NoCheck::KeyGone,
            h::NoCheck::Other,
        ] {
            let (title, reason) = deletion(h::Deleting::NoCheck(why), Language::English, device);
            assert_eq!(
                title,
                format!("{name} can’t check that it’s you right now. {NOTHING}")
            );
            assert!(reason.is_some(), "why it can't");
        }
    }
    for state in [
        h::Deleting::Verifying,
        h::Deleting::Sending,
        h::Deleting::Checking,
        h::Deleting::NotKnown,
        h::Deleting::Done,
    ] {
        let (title, _) = deletion(state, Language::English, Device::IPhone);
        assert!(!title.contains("deleted.") || title == "The history on loft was deleted.");
        assert!(!title.contains(NOTHING), "{title}");
    }
}

#[test]
fn a_waiting_computer_is_named_before_what_it_is_waited_for() {
    let removing = Kept::Removing {
        on: [RemovalOn {
            computer: named("shed"),
            state: RemovalState::Queued,
        }]
        .into(),
    };
    let failed = Kept::Failed {
        on: [AllowedOn {
            computer: named("shed"),
            state: AllowedState::Queued,
        }]
        .into(),
    };
    for kept in [removing, failed] {
        let row = plain(Effect::Allowed, vec![place(2, PlaceState::Kept(kept))]);
        assert!(says(&row, "shed: Waits for the computer"));
    }
}

fn lift(computers: Option<Vec<phone_signed::Computer>>) -> Sheet {
    Sheet {
        id: phone_permissions::QuestionId(1),
        change: SignedChange::AllowAgain,
        computer: computer(2),
        holder: HolderKey::Fonso("example".into()),
        holder_name: Some("Cedar".into()),
        needs_id: false,
        parts: vec![SheetPart {
            lines: Vec::new(),
            computers,
            ends_at_ms: None,
        }],
        belongs_together: false,
        waiting: None,
        left_out: Vec::new(),
        asks_again: false,
        counts_again: Vec::new(),
        not_known: Vec::new(),
        state: SheetState::Ready,
    }
}

#[test]
fn a_no_that_goes_away_on_some_computers_names_all_of_them() {
    let on = |names: &[&str]| {
        let computers = names.iter().map(|name| phone_signed::Computer {
            machine_id: format!("machine-{name}"),
            short_id: "fed7".into(),
            name: Some((*name).to_owned()),
            named_by: "paired".into(),
            needs_id: *name == "loft",
        });
        lift(Some(computers.collect()))
    };
    let says = |sheet: &Sheet, language| {
        let app = app(language, Device::IPhone, CheckBy::FaceId);
        let says = permissions::sheet(sheet, None, &app);
        says.afterwards.iter().map(text).collect::<Vec<_>>()
    };
    let english = |sheet: &Sheet| says(sheet, Language::English);
    for (names, expected) in [
        (&["studio"][..], "This “no” goes away on studio."),
        (
            &["home-pc", "studio"],
            "This “no” goes away on home-pc and studio.",
        ),
        (
            &["home-pc", "studio", "loft", "den"],
            "This “no” goes away on home-pc, studio, loft · fed7 and den.",
        ),
    ] {
        assert_eq!(english(&on(names)), [expected]);
        for language in Language::ALL {
            let lines = says(&on(names), language);
            assert!(names.iter().all(|name| lines[0].contains(name)));
        }
    }
    assert_eq!(
        english(&lift(None)),
        ["This “no” goes away on all your computers."]
    );
    let mut confirm = on(&["studio"]);
    confirm.change = SignedChange::Confirm;
    assert!(english(&confirm).is_empty());
}

/// A choice of words must not be lost in a translation: each pair is different in every language.
#[test]
fn every_language_keeps_the_cases_apart() {
    let row = |state, only: bool, revoked| {
        let other = if revoked {
            gone(false)
        } else {
            PlaceState::Allowed
        };
        let mut row = plain(Effect::Allowed, vec![place(2, state), place(3, other)]);
        row.removed_only_on = only.then(|| computer(2).key.clone());
        row.revoked = revoked;
        row
    };
    for language in Language::ALL {
        let words = |row: &Row| lines_in(row, language);
        assert_ne!(
            words(&row(gone(false), false, false)),
            words(&row(gone(false), true, false))
        );
        let all: Vec<String> = words(&row(gone(false), false, true));
        assert_eq!(all.len(), 1);
        assert!(!all[0].contains("loft"));
    }
}
