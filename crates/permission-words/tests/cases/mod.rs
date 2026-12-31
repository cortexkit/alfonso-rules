mod changes;
mod folders;
mod history;

pub(super) use changes::changes;
pub(super) use folders::folders;
pub(crate) use history::draw_answer;
pub(super) use history::history;

use super::{NOW, Page, app, called, computer, place, plain};
use permission_words::{CheckBy, Device, permissions as words};
use phone_permissions as p;
use std::sync::Arc;

fn outside(name: Option<&str>, paired: bool) -> p::WhichComputer {
    p::WhichComputer {
        name: name.and_then(called).map(Into::into),
        paired: paired.then(|| computer(1)),
        short_id: "ef5".into(),
    }
}

/// A service of this name, or one that neither the computer nor this version of the app has a name for.
fn service(id: &str, name: &str) -> Arc<p::Module> {
    let (id, name) = match called(name) {
        Some(name) => (id, name),
        None => ("newer-service", "newer-service"),
    };
    Arc::new(p::Module {
        id: id.into(),
        name: name.into(),
    })
}

pub(super) fn permissions(page: &mut Page) {
    use p::{
        AllowedState as A, Effect, Kept, NotRevoked as N, PlaceState as S, RemovalState as R,
        SignedChange::{AllowAgain, Confirm},
        SignedState as Signed,
    };
    let app = app(page.language, Device::IPhone, CheckBy::FaceId);
    let around = words::Around {
        app: &app,
        several_computers: true,
        now: NOW,
    };
    let cleared = |computer| p::RemovalOn {
        computer,
        state: R::Removed,
    };
    let states = [
        ("In force", S::Allowed),
        (
            "Checking the person",
            S::Revoking {
                asks_the_person: true,
            },
        ),
        (
            "Sending a change",
            S::Revoking {
                asks_the_person: false,
            },
        ),
        (
            "Revoked here, still on the other computer",
            S::Revoked {
                stopping: false,
                why: None,
            },
        ),
        (
            "Revoked here and stopping work",
            S::Revoked {
                stopping: true,
                why: None,
            },
        ),
        (
            "Waiting for the change",
            S::Pending {
                since: Some(NOW),
                message: p::TheirWords::of("Waiting for the sign-in to close.", 100),
                why: None,
            },
        ),
        ("Nobody knows if the change arrived", S::NotKnown),
        ("The change couldn't reach the computer", S::NotReached),
        (
            "Identity check did not finish",
            S::NotRevoked(N::NotVerified, None),
        ),
        ("The row changed", S::NotRevoked(N::RowChanged, None)),
        (
            "The service is temporarily unavailable",
            S::NotRevoked(N::Unavailable, None),
        ),
        (
            "The computer refused",
            S::NotRevoked(N::Refused { code: None }, None),
        ),
        ("A kept removal is known only here", S::Kept(Kept::Here)),
        ("A kept removal cannot be read", S::Kept(Kept::Unreadable)),
        (
            "The kept removal is still going on",
            S::Kept(Kept::Removing {
                on: [
                    cleared(outside(Some("studio"), true)),
                    p::RemovalOn {
                        computer: outside(None, false),
                        state: R::NotConfirmed,
                    },
                    p::RemovalOn {
                        computer: outside(Some("loft"), false),
                        state: R::Pending,
                    },
                    p::RemovalOn {
                        computer: outside(Some("den"), false),
                        state: R::Queued,
                    },
                    p::RemovalOn {
                        computer: outside(Some("workshop"), false),
                        state: R::Other,
                    },
                ]
                .into(),
            }),
        ),
        (
            "The kept removal finished",
            S::Kept(Kept::Everywhere {
                on: [cleared(outside(Some("loft"), false))].into(),
            }),
        ),
        (
            "The kept removal couldn't be confirmed everywhere",
            S::Kept(Kept::Failed {
                on: [
                    A::Active,
                    A::Removed,
                    A::Expired,
                    A::Replaced,
                    A::Queued,
                    A::Pending,
                    A::NotConfirmed,
                    A::Refused,
                    A::Other,
                ]
                .map(|state| p::AllowedOn {
                    computer: outside(Some("loft"), false),
                    state,
                })
                .into(),
            }),
        ),
    ];
    for (group, effect) in [
        ("Permission", Effect::Allowed),
        ("Refusal", Effect::Refused),
        ("Unknown effect", Effect::Unknown),
    ] {
        for (case, state) in states.iter().cloned() {
            page.case(&format!("{group} · {case}"));
            page.row(words::row(
                &plain(effect, vec![place(0, state), place(1, S::Allowed)]),
                &around,
            ));
        }
        page.case(&format!("{group} · every computer confirms removal"));
        let mut row = plain(
            effect,
            vec![
                place(
                    0,
                    S::Revoked {
                        stopping: false,
                        why: None,
                    },
                ),
                place(
                    1,
                    S::Revoked {
                        stopping: false,
                        why: None,
                    },
                ),
            ],
        );
        row.revoked = true;
        page.row(words::row(&row, &around));
        page.case(&format!(
            "{group} · removed only here, and still on the other"
        ));
        for state in [
            S::Kept(Kept::Here),
            S::Revoked {
                stopping: true,
                why: None,
            },
        ] {
            let mut row = plain(effect, vec![place(2, state), place(3, S::Allowed)]);
            row.removed_only_on = Some(computer(2).key.clone());
            page.row(words::row(&row, &around));
        }
        page.case(&format!(
            "{group} · the only computer that had it has removed it"
        ));
        let gone = |stopping| S::Revoked {
            stopping,
            why: None,
        };
        let mut row = plain(effect, vec![place(2, gone(false))]);
        row.revoked = true;
        page.row(words::row(&row, &around));
        page.case(&format!(
            "{group} · the record names every computer as done"
        ));
        let both = [Some("loft"), Some("shed")].map(|name| cleared(outside(name, false)));
        let mut row = plain(
            effect,
            vec![place(2, S::Kept(Kept::Everywhere { on: both.into() }))],
        );
        row.revoked = true;
        page.row(words::row(&row, &around));
        page.case(&format!("{group} · gone everywhere while work is stopping"));
        let mut row = plain(effect, vec![place(2, gone(true)), place(3, gone(false))]);
        row.revoked = true;
        page.row(words::row(&row, &around));
        page.case(&format!("{group} · unconfirmed, but over on each computer"));
        let over = [A::Removed, A::Expired].map(|state| p::AllowedOn {
            computer: outside(Some("shed"), false),
            state,
        });
        page.row(words::row(
            &plain(
                effect,
                vec![place(2, S::Kept(Kept::Failed { on: over.into() }))],
            ),
            &around,
        ));
        page.case(&format!("{group} · refused while something else stops it"));
        let mut row = plain(
            effect,
            vec![place(2, S::NotRevoked(N::Refused { code: None }, None))],
        );
        row.places[0].stopped_by = Some(p::StoppedBy::Another);
        page.row(words::row(&row, &around));
    }
    for (effect, change) in [(Effect::Allowed, Confirm), (Effect::Refused, AllowAgain)] {
        for (case, state) in [
            ("On its way", Signed::UnderWay),
            ("The reply was lost", Signed::Unsure),
            ("The computer has it", Signed::Telling),
            ("The computer refused", Signed::Refused),
            ("It never reached the computer", Signed::NotReached),
            ("It isn't known if it arrived", Signed::NotKnown),
        ] {
            page.case(&format!("Signed {change:?} · {case}"));
            page.row(words::row(
                &plain(effect, vec![place(0, S::Signed { change, state })]),
                &around,
            ));
        }
    }
    for number in 1..=3 {
        page.case(&format!(
            "Permission on {number} computer(s), with limits and an end"
        ));
        let mut row = plain(
            Effect::Allowed,
            (0..number).map(|i| place(i, S::Allowed)).collect(),
        );
        row.everywhere = true;
        row.broad = true;
        row.through_worker = true;
        row.methods = [Arc::from("GET"), Arc::from("HEAD")].into();
        row.ends = p::Ends {
            at: Some(NOW + 1_000),
            with: [
                None,
                Some(p::EndsWith::Worker),
                Some(p::EndsWith::FlowVersion),
            ][number - 1],
            over: false,
        };
        row.offer = p::Offer::Revoke;
        page.row(words::row(&row, &around));
    }
    page.case("A refusal and a silent computer, with others outside the list");
    let mut row = plain(
        Effect::Refused,
        vec![place(0, S::Allowed), place(2, S::Allowed)],
    );
    row.places[0].seen = p::Seen::NotSince(Some(NOW - 1));
    row.places[1].seen = p::Seen::NotSince(None);
    row.ends.with = Some(p::EndsWith::Itself);
    row.offer = p::Offer::AllowAgain;
    row.elsewhere = [
        (p::NotHere::NotPaired, outside(None, false)),
        (p::NotHere::NotRead, outside(Some("studio"), true)),
        (p::NotHere::NotKnown, outside(Some("island"), false)),
        (p::NotHere::NotThereYet, outside(Some("studio"), true)),
    ]
    .into_iter()
    .map(|(why, computer)| p::Elsewhere {
        computer,
        why,
        state: A::Active,
    })
    .collect();
    page.row(words::row(&row, &around));

    page.case("A permission with a refusal in the way, and a warning from a computer");
    let mut row = plain(
        Effect::Allowed,
        vec![
            place(0, S::Allowed),
            place(1, S::Allowed),
            place(2, S::Allowed),
        ],
    );
    row.places[0].stopped_by = Some(p::StoppedBy::Refusal(p::OtherRow {
        row: "other-row".into(),
        holder: p::HolderKey::AnyFonso,
        mail: None,
        words: p::TheirWords::of("Don't send to “press”", 100).unwrap(),
        names_actions: false,
    }));
    row.places[1].stopped_by = Some(p::StoppedBy::Another);
    row.places[2].problem = p::TheirWords::of("The sign-in needs renewed access.", 100);
    row.places[2].waiting = Some(p::Waiting::Other);
    row.counts = false;
    row.offer = p::Offer::OnComputer;
    row.fonso_is_on = Some(computer(3));
    page.row(words::row(&row, &around));
    page.case("A permission the person can confirm");
    let mut row = plain(Effect::Allowed, vec![place(1, S::Allowed)]);
    row.places[0].waiting = Some(p::Waiting::NeedsCheck);
    row.places[0].can_confirm = true;
    page.row(words::row(&row, &around));

    for (label, key) in [
        ("Fonso", p::HolderKey::Fonso("example".into())),
        (
            "Fonso and workers",
            p::HolderKey::FonsoAndWorkers("example".into()),
        ),
        ("Any Fonso", p::HolderKey::AnyFonso),
        ("Project", p::HolderKey::Project("/example".into())),
        ("Services", p::HolderKey::Modules),
        (
            "Installed plugin",
            p::HolderKey::Installed("example-plugin".into()),
        ),
        ("Programs", p::HolderKey::Programs),
        ("Automations", p::HolderKey::Flows),
        ("The person", p::HolderKey::Yours),
        ("Others", p::HolderKey::Others),
    ] {
        for name in [called("Cedar").map(Into::into), None] {
            page.case(&format!("Who has permissions · {label}"));
            let shown = words::holder(
                &p::HolderRow {
                    key: key.clone(),
                    name,
                    needs_id: true,
                    count: 3,
                },
                page.language,
            );
            page.words(shown.title);
            page.maybe(shown.identity);
            page.maybe(shown.note);
            page.words(shown.count);
        }
    }

    page.case("Checked just now, minutes, hours, one day, several days");
    for age in [0, 5 * 60_000, 9 * 3_600_000, 86_400_000, 3 * 86_400_000] {
        page.words(words::checked(NOW - age, NOW, page.language).words);
    }
    page.case("Permissions restored from a backup");
    let (line, button) = words::went_back(
        &p::WentBackNotice {
            computer: computer(0),
            to_ms: NOW - 99_000,
            noticed_at_ms: NOW,
            can_dismiss: true,
        },
        page.language,
    );
    page.words(line);
    page.maybe(button);
    page.case("One computer's service has something to say after a change");
    let (name, title, body, _) = words::said(
        &p::Said {
            id: 3,
            computer: computer(0),
            module: service("vault", "Credential Vault"),
            subject: p::TheirWords::of("Saved key", 50).unwrap(),
            message: p::TheirWords::of("Some work is stopping.", 50).unwrap(),
            why: None,
        },
        page.language,
    );
    page.words(name);
    page.reading(title);
    page.reading(body);
    page.case("What the permissions list doesn't know");
    let module = service("plexus", "Service Connections");
    for one in words::notes(
        &[
            p::Note::NotYetRead {
                computer: computer(0),
                since: None,
            },
            p::Note::NotYetRead {
                computer: computer(0),
                since: Some(NOW),
            },
            p::Note::Silent {
                computer: computer(1),
                since: Some(NOW),
                why: None,
            },
            p::Note::Silent {
                computer: computer(0),
                since: None,
                why: None,
            },
            p::Note::Silent {
                computer: computer(2),
                since: None,
                why: None,
            },
            p::Note::Silent {
                computer: computer(3),
                since: None,
                why: None,
            },
            p::Note::NotAllowed {
                computer: computer(0),
                why: None,
            },
            p::Note::StillStarting {
                computer: computer(2),
                takes_long: false,
            },
            p::Note::StillStarting {
                computer: computer(0),
                takes_long: true,
            },
            p::Note::ModuleOff {
                computer: computer(1),
                module: module.clone(),
                read_at: Some(NOW),
                why: None,
            },
            p::Note::ModuleUnread {
                computer: computer(0),
                module: module.clone(),
                has_older_rows: false,
                why: None,
            },
            p::Note::ModuleUnread {
                computer: computer(1),
                module: module.clone(),
                has_older_rows: true,
                why: None,
            },
            p::Note::NotKept {
                computer: computer(1),
                module: module.clone(),
                count: 1,
            },
            p::Note::ModuleIncomplete {
                computer: computer(0),
                module: module.clone(),
            },
            p::Note::RowsUnreadable {
                computer: computer(2),
                module,
                count: 2,
            },
        ],
        &app,
    ) {
        page.heading(one);
    }
    let nameless = Arc::new(p::ComputerName {
        key: "computer-9".into(),
        name: "".into(),
        mark: None,
    });
    for (label, computers) in [
        ("One computer", vec![computer(2)]),
        ("A computer without a name", vec![nameless]),
        ("Two computers", vec![computer(2), computer(3)]),
    ] {
        for takes_long in [false, true] {
            let notes: Arc<[p::Note]> = (computers.iter())
                .map(|computer| p::Note::StillStarting {
                    computer: computer.clone(),
                    takes_long,
                })
                .collect();
            let time = if takes_long { ", for long" } else { "" };
            page.case(&format!("{label} still starting{time} · the empty list"));
            let says = words::page(
                &p::Page {
                    holders: Vec::new(),
                    nothing: false,
                    checked_at: Some(NOW),
                    notes: notes.clone(),
                    said: Vec::new(),
                    went_back: Vec::new(),
                },
                &app,
            );
            page.maybe(says.empty);
            for one in says.notes {
                page.heading(one);
            }
            page.case(&format!(
                "{label} still starting{time} · a Fonso without permissions"
            ));
            let its = empty_page(notes);
            page.maybe(words::empty_holder(&its, page.language));
            for one in words::holder_notes(&its, &app) {
                page.heading(one);
            }
        }
    }
}

/// The page of a Fonso that has nothing on the list.
pub(super) fn empty_page(notes: Arc<[p::Note]>) -> p::HolderPage {
    p::HolderPage {
        holder: p::HolderRow {
            key: p::HolderKey::Fonso("example".into()),
            name: called("Cedar").map(Into::into),
            needs_id: false,
            count: 0,
        },
        rows: Vec::new(),
        checked_at: Some(NOW),
        notes,
        said: Vec::new(),
        changes_at: None,
        confirm_all: Vec::new(),
    }
}
