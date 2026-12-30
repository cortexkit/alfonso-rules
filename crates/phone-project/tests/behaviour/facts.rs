//! What the page shows of the project, and what it says when something can't be read.

use crate::support::*;

fn asked(todo: &Todo) -> Vec<(&'static str, &str)> {
    let asks = todo.asks.iter();
    asks.map(|ask| (ask.operation, &*ask.params)).collect()
}

fn ask_for<'a>(todo: &'a Todo, operation: &str) -> &'a Ask {
    let mut asks = todo.asks.iter();
    asks.find(|ask| ask.operation == operation)
        .expect("it asks for this")
}

#[test]
fn an_open_page_asks_for_everything_at_once() {
    let mut page = Project::new(PROJECT, "studio");
    let all = r#"{"project_id":"pj-atlas"}"#;
    let todo = page.read();
    assert_eq!(
        asked(&todo),
        [
            ("enumerate", "{}"),
            ("project.kinds", "{}"),
            ("catalog.installed", "{}"),
            ("project.get_domain", all),
            ("project.get_pack", all),
        ]
    );
    let shown = page.page();
    assert_eq!(&*shown.computer, "studio");
    assert_eq!(
        (shown.folders, shown.members, shown.kind, shown.pack),
        (Fact::Reading, Fact::Reading, Fact::Reading, Fact::Reading)
    );
    assert_eq!((shown.kinds, shown.packs, shown.step), (None, None, None));
    // Nobody can say yet what the computer offers.
    assert!(!shown.only_at_the_computer && !shown.is_gone);
}

#[test]
fn a_page_has_everything_that_the_computer_says() {
    let mut phone = Phone::with(Some(MAPS), Some(ALL_PACK));
    phone.page.set_members(Some(vec![
        Member {
            id: "neri".into(),
            name: "Neri".into(),
            leads: false,
        },
        Member {
            id: "mira".into(),
            name: "Mira".into(),
            leads: true,
        },
    ]));
    let page = phone.page.page();
    assert_eq!(page.name.as_deref(), Some("Atlas"));
    let folders = Folders {
        paths: vec!["/work/atlas".into()],
        never_has_any: false,
    };
    assert_eq!(page.folders, Fact::Is { value: folders });
    let Fact::Is { value: members } = page.members else {
        panic!("they are known");
    };
    let names: Vec<&str> = members.iter().map(|member| &*member.name).collect();
    assert_eq!(names, ["Mira", "Neri"]);
    let maps = Kind {
        id: MAPS.into(),
        title: Some("Maps".into()),
        summary: None,
    };
    assert_eq!(page.kind, Fact::Is { value: Some(maps) });
    let all = Pack {
        id: pack_id(ALL_PACK, "1.0.0"),
        title: None,
        publisher: Some("@example".into()),
        mark: Mark::NotCertified,
    };
    let status = PackStatus::Ready;
    assert_eq!(
        page.pack,
        Fact::Is {
            value: PackNow::Chosen { pack: all, status }
        }
    );
}

/// While nobody has chosen a pack, the page says which one looks after the project all the same, and why.
#[test]
fn a_project_without_a_pack_of_its_own_shows_the_default() {
    let default = |kind| {
        let phone = Phone::with(kind, None);
        let Fact::Is {
            value: PackNow::Default(Fact::Is { value: default }),
        } = phone.page.page().pack
        else {
            panic!("it follows the default");
        };
        match default {
            DefaultPack::Pack { pack, from } => Some((pack.id.name.to_string(), from)),
            DefaultPack::Nothing => None,
        }
    };
    assert_eq!(
        default(Some(MAPS)),
        Some((MAPS_PACK.into(), Origin::KindDefault))
    );
    assert_eq!(default(None), Some((BUILT_IN.into(), Origin::BuiltIn)));
    assert_eq!(default(Some(SEA)), None);

    let mut phone = Phone::with(None, None);
    phone.computer.counts = false;
    phone.reads();
    let unknown = Fact::CantRead { last: None };
    assert_eq!(
        phone.page.page().pack,
        Fact::Is {
            value: PackNow::Default(unknown)
        }
    );
}

/// Another device changes the kind. What the page knew about the default was about the kind before.
#[test]
fn another_kind_brings_another_default() {
    let mut phone = Phone::with(Some(MAPS), None);
    phone.computer.becomes(stand(None, None));
    let todo = phone.page.read();
    let kind = ask_for(&todo, "project.get_domain").clone();
    let next = phone.answers(&kind);
    assert_eq!(
        asked(&next),
        [(
            "project.pack_change_preview",
            r#"{"project_id":"pj-atlas"}"#
        )]
    );
    let shown = phone.page.page();
    assert_eq!(
        shown.pack,
        Fact::Is {
            value: PackNow::Default(Fact::Reading)
        }
    );
    phone.settles(next);
    let Fact::Is {
        value:
            PackNow::Default(Fact::Is {
                value: DefaultPack::Pack { from, .. },
            }),
    } = phone.page.page().pack
    else {
        panic!("it's known");
    };
    assert_eq!(from, Origin::BuiltIn);
}

#[test]
fn one_thing_that_cannot_be_read_takes_nothing_from_the_others() {
    let operations = [
        "enumerate",
        "project.kinds",
        "catalog.installed",
        "project.get_domain",
        "project.get_pack",
        "project.pack_change_preview",
    ];
    for broken in operations {
        for bad in [
            Came::NoAnswer,
            Came::Refused("internal_error"),
            Came::Answer(b"{}"),
        ] {
            let mut phone = Phone::with(Some(MAPS), None);
            let good = phone.page.page();
            phone.page = Project::new(PROJECT, "studio");
            phone.page.set_offers(ALL);
            let mut asks = phone.page.read().asks;
            while let Some(ask) = asks.pop() {
                let todo = if ask.operation == broken {
                    phone.page.heard(ask.id, bad)
                } else {
                    phone.answers(&ask)
                };
                assert_eq!(
                    todo.unexpected.is_some(),
                    ask.operation == broken && matches!(bad, Came::Answer(_))
                );
                asks.extend(todo.asks);
            }
            let page = phone.page.page();
            let cant = |is_it: bool| assert!(is_it, "{broken} {bad:?}: {page:?}");
            match broken {
                "enumerate" => cant(page.folders == Fact::CantRead { last: None }),
                "project.get_domain" => cant(page.kind == Fact::CantRead { last: None }),
                "project.get_pack" => cant(page.pack == Fact::CantRead { last: None }),
                "project.pack_change_preview" => cant(
                    page.pack
                        == Fact::Is {
                            value: PackNow::Default(Fact::CantRead { last: None }),
                        },
                ),
                _ => {}
            }
            if broken != "enumerate" {
                assert_eq!(page.folders, good.folders);
            }
            // What changes the lists or what a change is compared with takes the choices away.
            let both = !matches!(broken, "project.get_domain" | "project.get_pack");
            assert_eq!(page.kinds.is_some(), both && broken != "project.kinds");
            let others = both && broken != "catalog.installed";
            assert_eq!(page.packs.is_some(), others);
        }
    }
}

/// What the computer said before stays on the page, and the page says that it's old.
#[test]
fn a_silent_computer_leaves_its_last_word() {
    let mut phone = Phone::with(Some(MAPS), Some(ALL_PACK));
    let before = phone.page.page();
    for ask in phone.page.read().asks {
        let _ = phone.page.heard(ask.id, Came::NoAnswer);
    }
    let page = phone.page.page();
    let Fact::Is { value: kind } = before.kind else {
        panic!("it was known");
    };
    assert_eq!(page.kind, Fact::CantRead { last: Some(kind) });
    assert!(matches!(page.pack, Fact::CantRead { last: Some(_) }));
    assert_eq!((page.kinds, page.packs), (None, None));
    phone.reads();
    assert!(phone.page.page().kinds.is_some());
}

#[test]
fn an_older_answer_that_comes_later_says_nothing() {
    let mut phone = Phone::with(Some(MAPS), None);
    let older = phone.page.read();
    phone.computer.becomes(stand(Some(SEA), Some(ALL_PACK)));
    let new = phone.page.page();
    let newer = phone.page.read();
    phone.settles(newer);
    let now = phone.page.page();
    assert_ne!(now, new);
    phone.computer.becomes(stand(Some(MAPS), None));
    phone.settles(older);
    assert_eq!(phone.page.page().kind, now.kind);
    assert_eq!(phone.page.page().pack, now.pack);
}

#[test]
fn a_project_that_is_gone_is_said_and_nothing_can_be_changed() {
    let mut phone = Phone::with(Some(MAPS), None);
    let todo = phone.page.read();
    let kind = ask_for(&todo, "project.get_domain");
    let _ = phone.page.heard(kind.id, Came::Refused("project_unknown"));
    let page = phone.page.page();
    assert!(page.is_gone);
    assert_eq!(page.kind, Fact::CantRead { last: None });
    assert_eq!((page.kinds, page.packs), (None, None));

    // A list without it says the same.
    let mut phone = Phone::with(Some(MAPS), None);
    let todo = phone.page.read();
    let list = ask_for(&todo, "enumerate");
    let _ = (phone.page).heard(list.id, Came::Answer(br#"{"projects": []}"#));
    assert!(phone.page.page().is_gone);
    // It's there again.
    phone.reads();
    assert!(!phone.page.page().is_gone);
}

#[test]
fn a_computer_that_offers_no_change_is_said() {
    let mut phone = Phone::with(Some(MAPS), None);
    assert!(!phone.page.page().only_at_the_computer);
    phone.page.set_offers(Offers::of(|_| false));
    let page = phone.page.page();
    assert!(page.only_at_the_computer);
    assert_eq!((page.kinds, page.packs), (None, None));
    assert_eq!(phone.page.choose(&kind(SEA)), Todo::default());

    phone
        .page
        .set_offers(Offers::of(|operation| operation == "project.set_domain"));
    let page = phone.page.page();
    assert!(page.kinds.is_some() && page.packs.is_none() && !page.only_at_the_computer);
}

/// How a chosen pack stands. "Ready" needs every word of it.
#[test]
fn a_pack_is_only_ready_when_the_computer_says_all_of_it() {
    let status = |more: Value| {
        let mut answer = json!({
            "project_id": PROJECT, "state": "set", "pack": {"name": ALL_PACK, "version": "1.0.0"},
        });
        for (name, value) in more.as_object().expect("an object") {
            answer[name] = value.clone();
        }
        let mut page = Project::new(PROJECT, "studio");
        let todo = page.read();
        let ask = ask_for(&todo, "project.get_pack").id;
        let _ = hears(&mut page, ask, &Ok(answer));
        match page.page().pack {
            Fact::Is {
                value: PackNow::Chosen { status, .. },
            } => status,
            other => panic!("it's chosen: {other:?}"),
        }
    };
    let good = json!({"blocked": false, "state": "available"});
    assert_eq!(
        status(json!({"local": true, "status": good})),
        PackStatus::Ready
    );
    assert_eq!(
        status(json!({"local": false, "status": good})),
        PackStatus::NotHere
    );
    assert_eq!(
        status(json!({"local": true, "status": null})),
        PackStatus::NotKnown
    );
    assert_eq!(status(json!({"status": good})), PackStatus::NotKnown);
    let revoked = json!({"blocked": true, "state": "revoked"});
    assert_eq!(
        status(json!({"local": true, "status": revoked})),
        PackStatus::Blocked
    );
    let new = json!({"blocked": false, "state": "a new word"});
    assert_eq!(
        status(json!({"local": true, "status": new})),
        PackStatus::NotKnown
    );
}
