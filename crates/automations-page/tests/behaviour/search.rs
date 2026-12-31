//! What a search finds, in which order, and what it shows of it.

use automations_page::*;
use chrono::Utc;

fn on(name: &str) -> Automation {
    Automation::new(name, name, "studio", Stands::On)
}

fn found(list: &[Automation], typed: &str) -> Found {
    let asked = Asked {
        typed: typed.into(),
        ..Asked::default()
    };
    match Automations::new(list.to_vec()).page(&asked, 0, &Utc) {
        Shown::Found(found) => found,
        Shown::Page(_) => panic!("something was typed"),
    }
}

fn names(list: &[Automation], typed: &str) -> Vec<String> {
    let rows = found(list, typed).rows.into_iter();
    rows.map(|row| row.key.to_string()).collect()
}

#[test]
fn a_name_is_found_without_its_accents_and_capitals() {
    let list = ["Zoë’s plants", "İpek'i ara", "Işık", "Straße", "Mañana"].map(on);
    for (typed, name) in [
        ("zoe", "Zoë’s plants"),
        ("ZOË'S", "Zoë’s plants"),
        ("ipek", "İpek'i ara"),
        ("İPEK’İ", "İpek'i ara"),
        ("ışık", "Işık"),
        ("isik", "Işık"),
        ("IŞIK", "Işık"),
        ("strasse", "Straße"),
        ("manana", "Mañana"),
    ] {
        assert_eq!(names(&list, typed), [name], "{typed}");
    }
}

#[test]
fn the_beginning_of_a_name_comes_first_then_that_of_a_word_then_the_rest() {
    let mut list = [
        "Hotmail", "New mail", "Mail", "A mail", "Mailbox", "Postbox",
    ]
    .map(on)
    .to_vec();
    list[5].purpose = Some("Looks for mail.".into());
    let order = [
        "Mail", "Mailbox", "A mail", "New mail", "Hotmail", "Postbox",
    ];
    assert_eq!(names(&list, " MAIL "), order);
    // Several words: together at the beginning first. Each has to be there, in any order.
    let list = [
        "Server on the web",
        "Web server",
        "The web server",
        "Cobweb server",
        "Web",
    ]
    .map(on);
    let order = [
        "Web server",
        "Server on the web",
        "The web server",
        "Cobweb server",
    ];
    assert_eq!(names(&list, "web server"), order);
    assert_eq!(names(&list, "cobweb"), ["Cobweb server"]);
}

#[test]
fn a_row_shows_the_text_that_has_the_word() {
    let mut its = Automation {
        kind: Some(Kind {
            id: "watch".into(),
            title: Some("Watching".into()),
            line: None,
        }),
        line: Some("Wakes the owner".into()),
        purpose: Some("Wakes the owner when a program works too hard.".into()),
        fonso: Some(Fonso {
            id: "f1".into(),
            name: Some("Cedar".into()),
            workspace: None,
        }),
        values: vec!["https://example.com/up".into(), "five minutes".into()],
        ..on("Web server")
    };
    let says =
        |its: &Automation, typed: &str| found(std::slice::from_ref(its), typed).rows.remove(0).says;
    let usual = Some(FoundSays::Kind("Watching".into()));
    assert_eq!(says(&its, "web"), usual);
    assert_eq!(says(&its, "watching"), usual);
    assert_eq!(
        says(&its, "owner"),
        Some(FoundSays::Line("Wakes the owner".into()))
    );
    let purpose = its.purpose.clone().unwrap();
    assert_eq!(says(&its, "hard"), Some(FoundSays::Line(purpose.clone())));
    assert_eq!(says(&its, "cedar"), Some(FoundSays::Fonso("Cedar".into())));
    assert_eq!(
        says(&its, "web minutes"),
        Some(FoundSays::Value("five minutes".into()))
    );
    // Of two texts the one that has more of what the name lacks.
    assert_eq!(
        says(&its, "server owner program"),
        Some(FoundSays::Line(purpose.clone()))
    );
    // Without a kind the short line is the usual one, and without that the purpose.
    its.kind = None;
    assert_eq!(
        says(&its, "web"),
        Some(FoundSays::Line("Wakes the owner".into()))
    );
    its.line = Some(" ".into());
    assert_eq!(says(&its, "web"), Some(FoundSays::Line(purpose)));
    its.purpose = None;
    assert_eq!(says(&its, "web"), None);
}

#[test]
fn everything_can_be_found_whatever_state_it_is_in() {
    let states = [
        Stands::On,
        Stands::Paused,
        Stands::Off(Need::Key),
        Stands::Unknown,
    ];
    let mut list: Vec<_> = (states.iter())
        .map(|stands| Automation {
            stands: *stands,
            ..on(&format!("mail {stands:?}"))
        })
        .collect();
    list.push(Automation {
        held_by_review: true,
        stands: Stands::Off(Need::StoppedByMove),
        ..on("mail held")
    });
    list.push(on("something else"));
    let found = found(&list, "mail");
    let paused: Vec<_> = found
        .rows
        .iter()
        .filter(|row| row.is_paused)
        .map(|row| &*row.key)
        .collect();
    assert_eq!((found.rows.len(), paused), (5, vec!["mail Paused"]));
    assert_eq!(
        found.left_out,
        LeftOut {
            search: 1,
            ..LeftOut::default()
        }
    );
}

#[test]
fn words_narrow_the_other_pages_too_and_nothing_typed_is_no_search() {
    let kind = Some(Kind {
        id: "watch".into(),
        title: None,
        line: None,
    });
    let list = vec![
        Automation {
            kind: kind.clone(),
            ..on("web")
        },
        Automation {
            kind: kind.clone(),
            ..on("mail")
        },
        Automation {
            kind,
            stands: Stands::Paused,
            ..on("old mail")
        },
    ];
    let all = Automations::new(list);
    let asked = Asked {
        typed: "mail".into(),
        ..Asked::default()
    };
    let page = all.kind_page("watch", &asked, 0, &Utc).unwrap();
    assert_eq!(
        (page.others, page.left_out.search),
        (Others::ByName(vec!["mail".into()]), 1)
    );
    assert_eq!(all.paused_page(&asked).paused, ["old mail".into()]);
    for nothing in ["", "  \n", "\u{200b}", "\u{301}"] {
        let asked = Asked {
            typed: nothing.into(),
            ..Asked::default()
        };
        assert!(
            matches!(all.page(&asked, 0, &Utc), Shown::Page(_)),
            "{nothing:?}"
        );
    }
    // Somebody pastes a whole letter.
    let asked = Asked {
        typed: "mail ".repeat(100_000).into(),
        ..Asked::default()
    };
    assert!(matches!(all.page(&asked, 0, &Utc), Shown::Found(found) if found.rows.len() == 2));
}
