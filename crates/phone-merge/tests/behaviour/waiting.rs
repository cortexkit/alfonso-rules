//! Questions, approvals, badges and what the bell may say.

use phone_merge::{Approval, Badge};

use crate::support::*;

fn badge(waiting: u32, stopping: u32) -> Badge {
    Badge {
        waiting,
        stopping,
        exact: true,
    }
}

#[test]
fn at_the_same_revision_the_copy_of_the_fonsos_computer_counts() {
    let copy = |words: &str| AQuestion {
        carry: words.to_owned(),
        ..ask("q", "ada")
    };
    let studio = computer("studio")
        .names(1, &["ada"])
        .at([on("ada", 2, "home-pc")])
        .asks([copy("studio's")]);
    let home_pc = computer("home-pc")
        .at([here("ada", 2)])
        .asks([copy("home-pc's")]);
    let mut phone = Phone::new([studio, home_pc]);
    assert_eq!(phone.question("q").computer, "home-pc".into());
    assert_eq!(phone.question("q").carry, "home-pc's");

    // Without a known place, the computer that was paired first.
    phone
        .hears("home-pc", |home_pc| home_pc.at([]))
        .hears("studio", |studio| studio.at([]));
    assert_eq!(phone.question("q").computer, "studio".into());
}

#[test]
fn a_badge_counts_everything_that_waits_from_all_computers() {
    let mut worker = ask("from-a-worker", "worker-1");
    worker.head = Some("ada".into());
    let unreadable = AQuestion {
        readable: false,
        ..ask("unreadable", "ada")
    };
    let phone = Phone::new([
        computer("studio")
            .names(1, &["ada", "bo"])
            .at([here("ada", 1), here("bo", 1)])
            .asks([
                ask("own", "ada"),
                worker,
                unreadable,
                ask("nobody's", "stranger"),
            ])
            .approvals([Approval {
                stops: true,
                ..card("el_1", "ada")
            }]),
        computer("home-pc")
            .asks([])
            .approvals([card("el_1", "ada"), card("el_2", "stranger")]),
    ]);
    assert_eq!(phone.badge("ada"), badge(5, 1));
    assert_eq!(phone.badge("bo"), badge(0, 0));
    assert_eq!(phone.question("from-a-worker").fonso, Some("ada".into()));
    assert_eq!(
        phone.question("nobody's").fonso,
        None,
        "it counts nowhere, but it's in the list"
    );
    assert_eq!(phone.list.questions.len(), 4);
}

#[test]
fn what_is_kept_for_later_or_has_ended_is_listed_and_counts_nowhere() {
    let kept = AQuestion {
        counts: false,
        stops: true,
        ..ask("kept", "ada")
    };
    let ended = Approval {
        counts: false,
        stops: true,
        ..card("ended", "ada")
    };
    let phone = Phone::new([computer("studio")
        .names(1, &["ada"])
        .at([here("ada", 1)])
        .asks([kept, ask("open", "ada")])
        .approvals([ended])]);
    assert_eq!(phone.badge("ada"), badge(1, 0));
    assert_eq!(phone.questions(), ["kept", "open"]);
    assert!(!phone.question("kept").counts);
    assert_eq!(phone.list.approvals.len(), 1);
    let need = &phone.list.dock_view(|_| true).needs[0];
    assert_eq!(
        (need.stopping, need.others),
        (0, 1),
        "nor does it raise its Fonso in the dock"
    );
}

/// Somebody has to look at it on the computer, so it waits like any other. Nobody knows whether the Fonso stands still for it.
#[test]
fn what_this_version_cant_read_waits_once_and_stops_nothing() {
    let unreadable_card = Approval {
        readable: false,
        ..card("el_1", "ada")
    };
    let unreadable_question = AQuestion {
        readable: false,
        ..ask("q", "ada")
    };
    let counted = ARun {
        pending_ask_count: Some(1),
        ..running("ada", "ses")
    };
    let mut phone = Phone::new([computer("studio")
        .names(1, &["ada"])
        .runs([counted])
        .asks([unreadable_question.clone()])
        .approvals([])]);
    // The list was read before anybody knew where the Fonso is, so the computer's own count still stands beside it.
    phone.hears("studio", |studio| studio.at([here("ada", 1)]));
    assert_eq!(phone.badge("ada"), badge(1, 0));
    phone.hears("studio", |studio| studio.asks([unreadable_question]));
    assert_eq!(phone.badge("ada"), badge(1, 0));

    phone.hears("studio", |studio| {
        studio.asks([]).approvals([unreadable_card])
    });
    assert_eq!(phone.badge("ada"), badge(1, 0));
    assert!(!phone.list.approvals[0].readable);
}

/// The computer counts what the person has kept for later, too. Its number only stands in until the list itself is there.
#[test]
fn the_list_puts_an_end_to_the_number_that_the_computer_counts() {
    let counted = ARun {
        pending_ask_count: Some(3),
        ..running("ada", "ses")
    };
    let mut phone = Phone::new([computer("studio")
        .names(1, &["ada"])
        .at([here("ada", 1)])
        .runs([counted])
        .approvals([])]);
    assert_eq!(phone.badge("ada"), badge(3, 0));
    let kept = AQuestion {
        counts: false,
        ..ask("kept", "ada")
    };
    phone.hears("studio", |studio| studio.asks([kept]));
    assert_eq!(phone.questions(), ["kept"]);
    assert_eq!(phone.badge("ada"), badge(0, 0));
    assert_eq!(phone.list.dock_view(|_| true).needs[0].others, 0);
}

#[test]
fn a_badge_never_says_none_before_the_questions_are_read() {
    let studio = |count| {
        let run = ARun {
            pending_ask_count: count,
            ..running("ada", "ses")
        };
        computer("studio")
            .names(1, &["ada"])
            .at([here("ada", 1)])
            .runs([run])
            .approvals([])
    };
    let badge_with = |count| Phone::new([studio(count)]).badge("ada");
    assert_eq!(
        badge_with(Some(2)),
        badge(2, 0),
        "the number that the computer counts stands in"
    );
    assert_eq!(badge_with(Some(0)), badge(0, 0));
    assert_eq!(
        badge_with(None),
        Badge {
            waiting: 0,
            stopping: 0,
            exact: false
        }
    );

    let read = Phone::new([studio(Some(2)).asks([ask("q", "ada")])]);
    assert_eq!(
        read.badge("ada"),
        badge(1, 0),
        "once the questions are read, they count"
    );

    let mut without_approvals = studio(None).asks([]);
    without_approvals.approvals = None;
    assert!(!Phone::new([without_approvals]).badge("ada").exact);
}

#[test]
fn the_bell_says_that_nothing_waits_only_when_everybody_has_said_so() {
    let quiet = |key: &str| computer(key).asks([]).approvals([]);
    let may_say = |computers: Vec<AComputer>| Phone::new(computers).list.bell.nothing_waits;
    assert!(may_say(vec![quiet("studio"), quiet("home-pc")]));
    assert!(
        !may_say(vec![quiet("studio"), quiet("home-pc").silent(5)]),
        "a computer is silent"
    );
    assert!(
        !may_say(vec![quiet("studio"), computer("home-pc").asks([])]),
        "home-pc's approvals weren't read"
    );
    assert!(
        !may_say(vec![quiet("studio"), computer("home-pc").approvals([])]),
        "home-pc's questions weren't read"
    );
    assert!(
        !may_say(vec![
            quiet("studio"),
            quiet("home-pc").asks([ask("q", "stranger")])
        ]),
        "a question waits"
    );
    assert!(
        !may_say(vec![
            quiet("studio"),
            quiet("home-pc").approvals([card("el_1", "ada")])
        ]),
        "a card waits"
    );
    assert!(!may_say(vec![]), "nobody has said anything");
}

#[test]
fn questions_without_a_moment_come_last_and_the_order_is_always_the_same() {
    let at = |id: &str, asked_at| AQuestion {
        asked_at,
        ..ask(id, "ada")
    };
    let phone = Phone::new([
        computer("studio").asks([at("d", None), at("b", Some(5))]),
        computer("home-pc").asks([at("c", None), at("a", Some(5)), at("z", Some(1))]),
    ]);
    assert_eq!(phone.questions(), ["z", "a", "b", "c", "d"]);
}

#[test]
fn a_question_in_no_list_may_be_on_a_computer_that_was_not_read_since_a_move() {
    let studio = computer("studio")
        .names(1, &["ada", "bo"])
        .at([here("ada", 2), here("bo", 1)])
        .asks([]);
    let home_pc = computer("home-pc").at([on("ada", 2, "studio")]).asks([]);
    let mut phone = Phone::new([studio, home_pc]);
    assert!(!phone.list.questions_may_be_missing);

    // Ada has gone to home-pc, whoever says so first, and home-pc's list is from before.
    phone.hears("studio", |studio| {
        studio.at([on("ada", 3, "home-pc"), here("bo", 1)])
    });
    assert!(phone.list.questions_may_be_missing);
    phone.hears("home-pc", |home_pc| home_pc.at([here("ada", 3)]));
    assert!(phone.list.questions_may_be_missing);
    // A new list of the old computer says nothing about it.
    phone.hears("studio", |studio| studio.asks([]));
    assert!(phone.list.questions_may_be_missing);
    phone.hears("home-pc", |home_pc| home_pc.asks([]));
    assert!(!phone.list.questions_may_be_missing);
}

#[test]
fn a_question_in_no_list_may_be_anywhere_while_nobody_knows_where_its_fonso_is() {
    let studio = computer("studio").names(1, &["ada"]).at([]).asks([]);
    let mut phone = Phone::new([studio, computer("home-pc").at([])]);
    assert!(phone.list.questions_may_be_missing);
    phone.hears("home-pc", |home_pc| home_pc.asks([]));
    assert!(!phone.list.questions_may_be_missing);
}

#[test]
fn a_fonso_that_never_moved_is_read_with_its_computer() {
    let studio = computer("studio")
        .names(1, &["ada"])
        .runs([running("ada", "s")]);
    let mut phone = Phone::new([studio]);
    assert_eq!(phone.place("ada"), "studio");
    // Whether studio's own questions were read is known without this.
    assert!(!phone.list.questions_may_be_missing);
    phone.hears("studio", |studio| studio.asks([]));
    assert!(!phone.list.questions_may_be_missing);
}
