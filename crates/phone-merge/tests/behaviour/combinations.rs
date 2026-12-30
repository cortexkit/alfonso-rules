//! Cases in which several things happen at once.

use phone_merge::{Location, NameRow};

use crate::support::*;

#[test]
fn a_move_while_the_old_computer_is_silent_and_the_new_one_has_just_started() {
    let mut phone = Phone::new([
        computer("old")
            .names(1, &["ada"])
            .runs([running("ada", "ses_old")])
            .at([here("ada", 2)])
            .silent(5),
        computer("new").names(1, &["ada"]).at([on("ada", 2, "old")]),
    ]);
    // The new one has claimed the Fonso and was started again before this phone heard of it.
    phone.hears("new", |new| new.at([stale(unclaimed("ada"))]));
    assert_eq!(phone.place("ada"), "old");
    phone.hears("new", |new| new.at([stale(here("ada", 3))]));
    assert_eq!(
        phone.place("ada"),
        "old",
        "nobody has ever confirmed the new one"
    );
    phone.hears("new", |new| new.at([here("ada", 3)]));
    assert_eq!(phone.place("ada"), "new");
    // Now it has been confirmed, and the next start changes nothing.
    phone.hears("new", |new| new.at([stale(unclaimed("ada"))]));
    assert_eq!(
        phone.place("ada"),
        "new",
        "the silent old one got the Fonso back"
    );
    phone.hears("new", |new| new.at([stale(here("ada", 3))]));
    assert_eq!(phone.place("ada"), "new");
}

#[test]
fn a_started_computer_doesnt_send_its_unmoved_fonsos_away() {
    let mut phone = Phone::new([
        computer("studio")
            .names(1, &["ada"])
            .runs([running("ada", "ses")])
            .at([unclaimed("ada")]),
        computer("home-pc").runs([]).at([unclaimed("ada")]),
    ]);
    phone.hears("studio", |studio| studio.at([stale(unclaimed("ada"))]));
    assert_eq!(phone.place("ada"), "studio");
}

#[test]
fn the_old_computer_is_unpaired_in_the_middle_of_a_move() {
    let mut phone = Phone::new([
        computer("old")
            .names(1, &["ada"])
            .at([here("ada", 2)])
            .asks([ask("q", "ada")]),
        computer("new")
            .names(1, &["ada"])
            .at([on("ada", 2, "old")])
            .asks([]),
    ]);
    phone.unpairs("old");
    let old = Location::Elsewhere {
        name: Some("old".to_owned()),
        not_paired: true,
    };
    assert_eq!(
        phone.fonso("ada").location,
        old,
        "it's still there, only this phone can't reach it any more"
    );
    assert!(phone.questions().is_empty());
    phone.hears("new", |new| {
        new.at([here("ada", 3)]).asks([ask("q", "ada")])
    });
    assert_eq!(phone.place("ada"), "new");
    assert_eq!(phone.questions(), ["q"]);
}

#[test]
fn the_new_computer_is_unpaired_in_the_middle_of_a_move() {
    let mut phone = Phone::new([
        computer("old")
            .names(1, &["ada"])
            .at([here("ada", 2)])
            .asks([ask("q", "ada")]),
        computer("new")
            .names(1, &["ada"])
            .at([on("ada", 2, "old")])
            .asks([]),
    ]);
    phone.hears("new", |new| new.at([here("ada", 3)]));
    phone.hears("old", |old| old.at([on("ada", 3, "new")]).asks([]));
    assert!(
        !phone.question("q").listed,
        "it's in neither list, and stays until new's is read"
    );
    phone.unpairs("new");
    let new = Location::Elsewhere {
        name: Some("new".to_owned()),
        not_paired: true,
    };
    assert_eq!(phone.fonso("ada").location, new);
    assert!(
        phone.questions().is_empty(),
        "no computer will ever list it to this phone"
    );
}

#[test]
fn unpairing_doesnt_wake_an_older_unsure_claim() {
    let mut phone = Phone::new([
        computer("studio").names(1, &["ada"]).at([here("ada", 3)]),
        computer("home-pc")
            .names(1, &["ada"])
            .at([on("ada", 3, "studio")]),
    ]);
    phone.hears("home-pc", |home_pc| home_pc.at([here("ada", 4)]));
    phone.hears("studio", |studio| studio.at([stale(unclaimed("ada"))]));
    assert_eq!(phone.memory.saved().holders.len(), 2);
    phone.unpairs("home-pc");
    assert_eq!(
        phone.memory.saved().holders,
        [],
        "studio is known to have lost the Fonso"
    );
    phone.hears("studio", |studio| studio.at([stale(here("ada", 3))]));
    assert_eq!(phone.place("ada"), "?");
}

/// The computer itself was sure that the Fonso has left. What it says in the first moments after its next start, from an old record,
/// doesn't bring the Fonso back.
#[test]
fn a_sure_goodbye_outlasts_an_unsure_here_at_the_same_move() {
    let mut phone = Phone::new([
        computer("studio")
            .names(1, &["ada"])
            .at([here("ada", 1)])
            .runs([running("ada", "old session")]),
        computer("home-pc").names(1, &["ada"]).at([]),
    ]);
    assert_eq!(phone.place("ada"), "studio");
    phone.hears("studio", |studio| {
        studio.at([on_box("ada", 1, "box-of-a-stranger", "attic")])
    });
    assert_eq!(phone.place("ada"), "elsewhere");
    phone.hears("studio", |studio| studio.at([stale(here("ada", 1))]));
    assert_ne!(phone.place("ada"), "studio");
    assert_eq!(session_in(&phone.list, "ada"), None);
}

/// What a silent computer said last still counts when the one that knew better is unpaired. So the Fonso stands on the
/// old computer again until that one answers. Its old question doesn't come back.
#[test]
fn unpairing_the_new_computer_while_the_old_one_is_silent() {
    let mut phone = Phone::new([
        computer("old")
            .names(1, &["ada"])
            .at([here("ada", 2)])
            .asks([ask("q", "ada")])
            .silent(5),
        computer("new")
            .names(1, &["ada"])
            .at([here("ada", 3)])
            .asks([]),
    ]);
    assert_eq!(phone.place("ada"), "new");
    assert!(phone.questions().is_empty());
    phone.unpairs("new");
    assert_eq!(phone.place("ada"), "old");
    assert_eq!(phone.fonso("ada").silent_since, Some(5));
    assert!(
        phone.questions().is_empty(),
        "a question that was answered long ago came back"
    );
}

/// A computer that was restored from another one's backup has the same box id.
#[test]
fn two_computers_with_one_box_id() {
    let twin = |key: &str| {
        let mut twin = computer(key).names(1, &["ada"]);
        twin.box_id = Some("box-shared".into());
        twin
    };
    let third = || {
        computer("third")
            .names(1, &["ada"])
            .at([on_box("ada", 3, "box-shared", "Studio")])
    };

    let mut phone = Phone::new([twin("studio"), twin("restored"), third()]);
    let one_of_them = Location::Elsewhere {
        name: Some("Studio".to_owned()),
        not_paired: false,
    };
    assert_eq!(
        phone.fonso("ada").location,
        one_of_them,
        "it can't be said which one, and not that neither is paired"
    );
    phone.hears("restored", |restored| restored.at([here("ada", 3)]));
    assert_eq!(
        phone.place("ada"),
        "restored",
        "the third one's answer agrees with that"
    );
    phone.hears("studio", |studio| studio.at([here("ada", 3)]));
    assert_eq!(phone.place("ada"), "?", "both say that they have it");
    phone.hears("studio", |studio| studio.at([here("ada", 4)]));
    assert_eq!(phone.place("ada"), "studio");
}

#[test]
fn three_computers_of_which_two_agree() {
    let trio = |a: APlace, b: APlace, c: APlace| {
        let list = merged([
            computer("a").names(1, &["ada"]).at([a]),
            computer("b").at([b]),
            computer("c").at([c]),
        ]);
        place_in(&list, "ada")
    };
    assert_eq!(
        trio(here("ada", 3), on("ada", 3, "a"), on("ada", 3, "a")),
        "a"
    );
    assert_eq!(
        trio(here("ada", 3), on("ada", 3, "a"), here("ada", 3)),
        "?",
        "two against one isn't a rule"
    );
    assert_eq!(
        trio(here("ada", 3), on("ada", 3, "a"), here("ada", 4)),
        "c",
        "the later move counts, not the majority"
    );
    assert_eq!(
        trio(on("ada", 3, "c"), on("ada", 3, "c"), here("ada", 2)),
        "c",
        "c hasn't noticed the last move yet"
    );
    assert_eq!(
        trio(on("ada", 3, "b"), on("ada", 3, "a"), unclaimed("ada")),
        "?"
    );
    assert_eq!(
        trio(on("ada", 3, "c"), on("ada", 3, "c"), elsewhere("ada", 3)),
        "?",
        "c itself says that it doesn't"
    );
    assert_eq!(
        trio(archived("ada", 3), on("ada", 2, "c"), here("ada", 2)),
        "archive"
    );
    assert_eq!(
        trio(archived("ada", 3), on("ada", 3, "c"), here("ada", 2)),
        "?"
    );
}

/// The Fonso has moved on twice, and the first computer has been silent since before the first move.
#[test]
fn a_question_of_a_silent_computer_after_two_moves() {
    let start = |q_on_second: &[AQuestion]| {
        let mut phone = Phone::new([
            computer("first")
                .names(1, &["ada"])
                .at([here("ada", 1)])
                .asks([ask("q", "ada")])
                .silent(5),
            computer("second")
                .names(1, &["ada"])
                .at([here("ada", 2)])
                .asks(q_on_second.to_vec()),
            computer("third")
                .names(1, &["ada"])
                .at([on("ada", 2, "second")])
                .asks([]),
        ]);
        phone.hears("third", |third| third.at([here("ada", 3)]));
        phone.hears("second", |second| {
            second.at([on("ada", 3, "third")]).asks([])
        });
        phone
    };
    // It was answered on the second one. The third one's list isn't read yet, and that doesn't bring it back.
    let answered = start(&[]);
    assert_eq!(answered.place("ada"), "third");
    assert!(answered.questions().is_empty());

    // It's still open and on its way to the third one. The first one's old copy neither shows it nor hides it.
    let mut open = start(&[AQuestion {
        carry: "second's".to_owned(),
        ..ask("q", "ada")
    }]);
    assert_eq!(open.questions(), ["q"]);
    assert!(!open.question("q").listed);
    assert_eq!(open.question("q").carry, "second's");
    open.hears("third", |third| third.asks([ask("q", "ada")]));
    assert!(open.question("q").listed);
    open.hears("third", |third| third.asks([]));
    assert!(open.questions().is_empty());
}

#[test]
fn a_question_that_was_asked_after_the_fonso_came_back() {
    let mut phone = Phone::new([
        computer("old")
            .names(1, &["ada"])
            .at([here("ada", 1)])
            .asks([]),
        computer("new")
            .names(1, &["ada"])
            .at([here("ada", 2)])
            .asks([]),
    ]);
    phone.hears("old", |old| {
        old.at([here("ada", 3)]).asks([ask("later", "ada")])
    });
    phone.hears("old", |old| old.silent(5));
    assert_eq!(
        phone.questions(),
        ["later"],
        "it was hidden as if it were left over from before the move"
    );
}

#[test]
fn an_answered_question_goes_at_once_while_a_move_hangs() {
    let moving = APlace {
        carry: "moving: waiting_for_target".to_owned(),
        ..here("ada", 2)
    };
    let mut phone = Phone::new([
        computer("old")
            .names(1, &["ada"])
            .at([moving])
            .asks([ask("q", "ada")]),
        computer("new")
            .names(1, &["ada"])
            .at([on("ada", 2, "old")])
            .asks([]),
    ]);
    assert_eq!(
        phone.fonso("ada").place.as_deref(),
        Some("moving: waiting_for_target")
    );
    phone.hears("old", |old| old.asks([]));
    assert!(phone.questions().is_empty());
}

#[test]
fn approvals_stay_on_the_computer_that_asked() {
    let mut phone = Phone::new([
        computer("old")
            .names(1, &["ada"])
            .at([here("ada", 2)])
            .approvals([card("el_1", "ada")])
            .silent(5),
        computer("new")
            .names(1, &["ada"])
            .at([here("ada", 3)])
            .asks([])
            .approvals([card("el_1", "ada")]),
    ]);
    assert_eq!(
        phone.badge("ada").waiting,
        2,
        "two cards with one number are two"
    );
    phone.hears("new", |new| new.approvals([]));
    assert_eq!(phone.list.approvals.len(), 1);
    assert_eq!(phone.list.approvals[0].key, key("old", "el_1"));
    assert_eq!(phone.list.approvals[0].silent_since, Some(5));
}

#[test]
fn the_app_is_ended_in_the_middle_of_a_move() {
    let mut phone = Phone::new([
        computer("old")
            .names(1, &["ada"])
            .at([here("ada", 2)])
            .asks([ask("q", "ada")])
            .approvals([]),
        computer("new")
            .names(1, &["ada"])
            .at([here("ada", 3)])
            .asks([])
            .approvals([]),
    ]);
    phone.hears("old", |old| old.silent(5)).starts_again();
    assert_eq!(phone.place("ada"), "new");
    assert!(!phone.badge("ada").exact);
    // The old one answers with what it had, before it has learned of the move, and falls silent again.
    phone.hears("old", |mut old| {
        old.silent_since = None;
        old.asks([ask("q", "ada")])
    });
    phone.hears("old", |old| old.silent(9));
    assert!(
        phone.questions().is_empty(),
        "the memory of what was read is lost with the end of the app"
    );
    phone.hears("new", |new| new.asks([]).approvals([]));
    assert!(!phone.list.bell.nothing_waits, "one computer is silent");
}

/// Studio isn't sure of itself, and what is remembered about it must not depend on who answered first.
#[test]
fn an_unsure_later_claim_counts_in_any_order() {
    let memory = || {
        let studio = computer("studio").names(1, &["ada"]).at([here("ada", 3)]);
        Phone::new([studio, computer("home-pc").names(1, &["ada"])]).memory
    };
    let asked = || {
        [
            computer("studio").names(1, &["ada"]),
            computer("home-pc").names(1, &["ada"]),
        ]
    };
    let studio_says = |phone: &mut Phone| {
        phone.hears("studio", |studio| studio.at([stale(here("ada", 5))]));
    };
    let home_pc_says = |phone: &mut Phone| {
        phone.hears("home-pc", |home_pc| home_pc.at([here("ada", 4)]));
    };
    let mut studio_first = Phone::with_memory(asked(), memory());
    studio_says(&mut studio_first);
    home_pc_says(&mut studio_first);
    let mut home_pc_first = Phone::with_memory(asked(), memory());
    home_pc_says(&mut home_pc_first);
    assert_eq!(home_pc_first.place("ada"), "home-pc");
    studio_says(&mut home_pc_first);
    assert_eq!(studio_first.place("ada"), "studio");
    assert_eq!(home_pc_first.place("ada"), "studio");
}

/// Home-pc still speaks about an earlier move. That must not lower the bar for studio, which isn't sure of itself.
#[test]
fn an_old_word_of_another_computer_doesnt_lower_what_is_remembered() {
    let studio = computer("studio").names(1, &["ada"]).at([here("ada", 3)]);
    let mut phone = Phone::new([studio, computer("home-pc").at([on("ada", 1, "studio")])]);
    phone.hears("studio", |studio| studio.at([stale(here("ada", 2))]));
    assert_eq!(phone.memory.saved().holders[0].epoch, 3);
}

/// Its first row counts, as in every other answer.
#[test]
fn a_fonso_that_a_directory_names_twice_is_there_once() {
    let mut studio = computer("studio")
        .names(1, &["ada", "bo"])
        .at([here("ada", 1), here("bo", 1)]);
    let directory = studio.directory.as_mut().expect("it was just said");
    directory.rows.push(NameRow {
        fonso: "ada".into(),
        carry: "another name".to_owned(),
    });
    let list = merged([studio]);
    let names: Vec<_> = list.fonsos.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["ada by studio", "bo by studio"]);
    assert_eq!(list.dock_view(|_| true).needs.len(), 2);
}
