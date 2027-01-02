//! What is written to the disk between two starts.

use phone_merge::{Memory, SavedHolder, SavedMemory, SavedQuestionsRead, SavedRoom};

use crate::support::*;

#[test]
fn the_memory_becomes_plain_values_and_back() {
    let phone = Phone::new([
        computer("studio")
            .names(1, &["ada", "bo"])
            .at([here("ada", 3), on("bo", 2, "home-pc")])
            .asks([]),
        computer("home-pc").rooms([room("ops", 1, None)]),
    ]);
    let saved = phone.memory.saved();
    let holder = |fonso: &str, computer: &str, epoch| SavedHolder {
        fonso: fonso.to_owned(),
        computer: computer.to_owned(),
        epoch,
    };
    let expected = SavedMemory {
        holders: vec![holder("ada", "studio", 3), holder("bo", "home-pc", 2)],
        rests: vec![],
        questions_read: vec![SavedQuestionsRead {
            fonso: "ada".to_owned(),
            epoch: 3,
        }],
        rooms: vec![SavedRoom {
            room: "ops".to_owned(),
            computer: "home-pc".to_owned(),
        }],
    };
    assert_eq!(saved, expected);
    assert_eq!(Memory::<Texts>::from_saved(saved).saved(), expected);
}

#[test]
fn questions_are_never_among_what_is_saved() {
    let phone = Phone::new([computer("studio")
        .names(1, &["ada"])
        .asks([ask("secret-question", "ada")])]);
    assert_eq!(phone.memory.saved(), SavedMemory::default());
    assert!(!format!("{:?}", phone.memory.saved()).contains("secret"));
}

#[test]
fn a_fonso_that_no_directory_lists_any_more_is_forgotten() {
    let mut phone = Phone::new([
        computer("studio")
            .names(1, &["ada"])
            .at([here("ada", 3)])
            .asks([]),
        computer("home-pc").names(1, &["ada"]),
    ]);
    phone.hears("home-pc", |mut home_pc| {
        home_pc.directory = None;
        home_pc
    });
    phone.hears("studio", |studio| studio.names(2, &[]).at([]));
    assert_eq!(
        phone.memory.saved().holders.len(),
        1,
        "home-pc may still list it"
    );
    phone
        .hears("home-pc", |home_pc| home_pc.names(2, &[]))
        .hears("studio", |studio| studio.asks([]));
    assert_eq!(phone.memory.saved(), SavedMemory::default());
}

#[test]
fn an_unpaired_computer_leaves_nothing_behind() {
    let mut phone = Phone::new([
        computer("studio").names(1, &["ada"]).at([here("ada", 3)]),
        computer("home-pc")
            .names(2, &["ada", "bo"])
            .runs([running("bo", "ses")])
            .at([on("ada", 3, "studio"), here("bo", 1)])
            .asks([ask("q", "bo")])
            .approvals([card("el_1", "bo")])
            .rooms([room("ops", 1, None)])
            .silent(5),
    ]);
    phone.unpairs("home-pc");
    assert_eq!(phone.list.fonsos.len(), 1);
    assert_eq!(phone.list.fonsos[0].name, "ada by studio");
    assert!(
        phone.list.questions.is_empty()
            && phone.list.approvals.is_empty()
            && phone.list.rooms.is_empty()
    );
    assert!(phone.list.bell.silent.is_empty());
    assert!(!format!("{:?}", phone.memory).contains("home-pc"));
}
