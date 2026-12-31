//! Single rules, each with the smallest list that shows it.

use automations_page::*;
use chrono::Utc;

use crate::zones::{DAY, HOUR, utc};

fn now() -> i64 {
    utc(2026, 12, 31, 9, 41)
}

fn on(key: &str) -> Automation {
    Automation::new(key, key, "studio", Stands::On)
}

fn of_kind(id: &str, its: Automation) -> Automation {
    Automation {
        kind: Some(Kind {
            id: id.into(),
            title: None,
            line: None,
        }),
        ..its
    }
}

fn page(list: &[Automation]) -> Page {
    let all = Automations::new(list.to_vec());
    let Shown::Page(page) = all.page(&Asked::default(), now(), &Utc) else {
        panic!("nothing was typed")
    };
    page
}

fn kind_page(list: &[Automation], id: &str) -> KindPage {
    let all = Automations::new(list.to_vec());
    all.kind_page(id, &Asked::default(), now(), &Utc).unwrap()
}

fn named(titles: &[(&str, Option<&str>)]) -> Vec<Automation> {
    (titles.iter())
        .map(|(key, title)| {
            let mut its = of_kind("cortexkit--check-mail", on(key));
            its.kind.as_mut().unwrap().title = title.map(Into::into);
            its
        })
        .collect()
}

fn title(list: &[Automation]) -> String {
    let RunRow::Kind { title, .. } = &page(list).running[0] else {
        panic!("several of a kind")
    };
    title.as_str().to_owned()
}

#[test]
fn a_kind_has_one_name_even_when_its_computers_disagree() {
    // The most frequent counts.
    assert_eq!(
        title(&named(&[
            ("1", Some("Alpha")),
            ("2", Some("Zeta")),
            ("3", Some("Zeta"))
        ])),
        "Zeta"
    );
    // Between equals the first by name, whatever its capitals and accents are.
    assert_eq!(
        title(&named(&[
            ("1", Some("beta")),
            ("2", Some("Älpha")),
            ("3", Some("Zeta"))
        ])),
        "Älpha"
    );
    // One that sends no name has no say.
    assert_eq!(
        title(&named(&[("1", None), ("2", None), ("3", Some("Mail"))])),
        "Mail"
    );
    // Nobody has one, or only one that can't be seen.
    assert_eq!(
        title(&named(&[("1", None), ("2", Some(" \u{200b}"))])),
        "Check mail"
    );
}

#[test]
fn a_kind_says_its_line_and_else_a_purpose_that_most_have() {
    let with = |purposes: &[&str], line: Option<&str>| -> Vec<Automation> {
        (purposes.iter().enumerate())
            .map(|(key, purpose)| {
                let mut its = of_kind("watch", on(&key.to_string()));
                its.purpose = Some((*purpose).into());
                its.kind.as_mut().unwrap().line = line.map(Into::into);
                its
            })
            .collect()
    };
    let says = |list: &[Automation]| match page(list).running.remove(0) {
        RunRow::Kind { says, .. } => says,
        RunRow::One { .. } => panic!("several of a kind"),
    };
    let line = |text: &str| Some(KindSays::Line(text.into()));
    let most = with(
        &["Wakes the owner.", "Wakes the owner.", "Watches mail."],
        Some("Watches"),
    );
    assert_eq!(says(&most), line("Watches"));
    assert_eq!(
        kind_page(&most, "watch").about,
        Some(About::Purpose("Wakes the owner.".into()))
    );
    // Half of them isn't more than half: one purpose would be wrong for the other.
    let half = with(&["Watches the web.", "Watches mail."], Some("Watches"));
    assert_eq!(
        kind_page(&half, "watch").about,
        Some(About::Line("Watches".into()))
    );
    let silent = with(&["Watches the web.", "Watches mail."], None);
    assert_eq!(
        (says(&silent), kind_page(&silent, "watch").about),
        (None, None)
    );
    let same = with(&["Wakes the owner."; 2], None);
    assert_eq!(says(&same), line("Wakes the owner."));
}

#[test]
fn two_of_a_kind_that_need_the_person_stand_singly_and_three_are_one_row() {
    let mut list: Vec<_> = (0..24)
        .map(|key| of_kind("watch", on(&format!("{key:02}"))))
        .collect();
    for its in &mut list[..2] {
        its.last_run = Some(LastRun {
            at: now() - HOUR,
            failed: true,
        });
    }
    let one = |key: &str| NeedRow::One {
        key: key.into(),
        need: Need::RunFailed,
    };
    assert_eq!(page(&list).needs, [one("00"), one("01")]);
    list[2].needs = Some(Need::RunFailed);
    let several = |need, count, of| NeedRow::Several {
        kind: "watch".into(),
        title: "Watch".into(),
        need,
        count,
        of,
    };
    assert_eq!(page(&list).needs, [several(Need::RunFailed, 3, Some(24))]);
    // The count under RUNNING is the whole.
    assert!(matches!(
        page(&list).running[..],
        [RunRow::Kind { count: 24, .. }]
    ));
    // One of them is off, so 24 isn't the whole of these four.
    list.push(of_kind(
        "watch",
        Automation::new("off", "off", "studio", Stands::Off(Need::RunFailed)),
    ));
    assert_eq!(page(&list).needs, [several(Need::RunFailed, 4, None)]);
    // Another reason is another row.
    for its in &mut list[10..13] {
        its.needs = Some(Need::UpdateApproval);
    }
    assert_eq!(
        page(&list).needs,
        [
            several(Need::UpdateApproval, 3, Some(24)),
            several(Need::RunFailed, 4, None)
        ]
    );
}

#[test]
fn an_unknown_state_is_never_hidden_in_a_number() {
    let unknown = |key: &str| {
        of_kind(
            "watch",
            Automation::new(key, key, "studio", Stands::Unknown),
        )
    };
    let mut list = vec![
        of_kind("watch", on("a")),
        of_kind("watch", on("b")),
        unknown("c"),
        unknown("d"),
    ];
    let shown = page(&list);
    assert!(matches!(&shown.running[..], [
        RunRow::Kind { count: 2, .. },
        RunRow::One { key: c },
        RunRow::One { key: d },
    ] if &**c == "c" && &**d == "d"));
    assert!(shown.needs.is_empty());
    for its in &mut list {
        its.needs = Some(Need::Key);
    }
    // Two in a known state and two in an unknown one: nothing is folded.
    assert_eq!(page(&list).needs.len(), 4);
    assert_eq!(kind_page(&list[2..], "watch").needs.len(), 2);
}

#[test]
fn a_paused_one_and_one_that_a_review_holds_need_nobody() {
    let failed = Some(LastRun {
        at: now() - DAY,
        failed: true,
    });
    let list = [
        Automation {
            last_run: failed,
            stands: Stands::Paused,
            needs: Some(Need::Key),
            ..on("paused")
        },
        Automation {
            held_by_review: true,
            stands: Stands::Off(Need::StoppedByMove),
            ..on("held")
        },
        Automation {
            held_by_review: true,
            last_run: failed,
            ..on("held and on")
        },
    ];
    let page = page(&list);
    assert!(page.needs.is_empty());
    assert_eq!(
        page.running,
        [RunRow::One {
            key: "held and on".into()
        }]
    );
    assert_eq!(
        (page.paused, page.left_out.review, page.is_empty),
        (1, 1, false)
    );
}

#[test]
fn an_empty_page_says_whether_there_is_nothing_at_all() {
    let nothing = page(&[]);
    assert_eq!(
        nothing,
        Page {
            is_empty: true,
            ..Page::default()
        }
    );
    let all = Automations::new(vec![on("a")]);
    let asked = Asked {
        fonsos: vec!["maple".into()],
        ..Asked::default()
    };
    let Shown::Page(hidden) = all.page(&asked, now(), &Utc) else {
        panic!("nothing was typed")
    };
    let left_out = LeftOut {
        filter: 1,
        ..LeftOut::default()
    };
    assert_eq!(
        hidden,
        Page {
            left_out,
            ..Page::default()
        }
    );
}

#[test]
fn what_is_late_stands_first_under_today() {
    let at = |key: &str, at: i64| Automation {
        next_run_at: Some(at),
        runs_once: true,
        ..of_kind("remind", on(key))
    };
    let mut list = vec![
        at("tomorrow", now() + DAY),
        at("tonight", now() + 8 * HOUR),
        at("three days late", now() - 3 * DAY),
        at("next year", now() + 400 * DAY),
        at("an hour late", now() - HOUR),
        // At the same time the name decides.
        at("evening", now() + 8 * HOUR),
    ];
    let keys = |due: &[Due]| {
        due.iter()
            .map(|due| due.key.to_string())
            .collect::<Vec<_>>()
    };
    let Others::ByDay {
        today,
        tomorrow,
        later,
    } = kind_page(&list, "remind").others
    else {
        panic!("each runs a single time")
    };
    assert_eq!(
        keys(&today),
        ["three days late", "an hour late", "evening", "tonight"]
    );
    assert_eq!(
        (keys(&tomorrow), keys(&later)),
        (vec!["tomorrow".to_owned()], vec!["next year".to_owned()])
    );
    // One without a time has no day, so all of them stand by name.
    list[0].next_run_at = None;
    assert!(matches!(kind_page(&list, "remind").others, Others::ByName(keys) if keys.len() == 6));
}
