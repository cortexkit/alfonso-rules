//! One test for each place where this crate goes another way than the iPhone, and one for each promise of Entorhinal, the
//! service that knows the places, that this crate relies on.

use phone_merge::Location;

use crate::support::*;

fn elsewhere_named(name: &str, not_paired: bool) -> Location {
    Location::Elsewhere {
        name: Some(name.to_owned()),
        not_paired,
    }
}

/// A sure answer with a higher number always ends an older claim.
#[test]
fn a_higher_elsewhere_ends_the_claim_of_a_silent_computer() {
    let mut phone = Phone::new([
        computer("studio")
            .names(1, &["ada"])
            .runs([running("ada", "ses_old")])
            .at([here("ada", 3)])
            .silent(10),
        computer("home-pc")
            .names(1, &["ada"])
            .at([elsewhere("ada", 3)]),
    ]);
    assert_eq!(phone.place("ada"), "studio");
    phone.hears("home-pc", |home_pc| {
        home_pc.at([on_box("ada", 4, "box-far-away", "Workshop machine")])
    });
    assert_eq!(
        phone.fonso("ada").location,
        elsewhere_named("Workshop machine", true)
    );
    assert_eq!(phone.fonso("ada").run, None);
}

#[test]
fn after_a_cold_start_another_computer_places_a_fonso_on_a_silent_one() {
    let phone = Phone::new([
        computer("studio").silent(10),
        computer("home-pc")
            .names(1, &["ada"])
            .runs([running("ada", "ses_old")])
            .at([on("ada", 3, "studio")]),
    ]);
    assert_eq!(phone.place("ada"), "studio");
    assert_eq!(phone.fonso("ada").silent_since, Some(10));
    assert_eq!(
        phone.fonso("ada").run,
        None,
        "home-pc said what a Fonso on studio does"
    );
}

/// A computer is asked about places also when it's the only one.
#[test]
fn one_computer_alone_is_asked_about_places_too() {
    let mut phone = Phone::new([computer("studio").names(1, &["ada", "bo"])]);
    assert_eq!(
        (phone.place("ada"), phone.place("bo")),
        ("studio".to_owned(), "studio".to_owned())
    );
    phone.hears("studio", |studio| {
        studio.at([
            on_box("ada", 2, "box-far-away", "Workshop machine"),
            unclaimed("bo"),
        ])
    });
    assert_eq!(
        phone.fonso("ada").location,
        elsewhere_named("Workshop machine", true)
    );
    assert_eq!(
        phone.place("bo"),
        "studio",
        "it hasn't said yet what runs on it"
    );
    phone.hears("studio", |studio| {
        studio.runs([stopped("ada"), stopped("bo")])
    });
    assert_eq!(
        phone.place("bo"),
        "studio",
        "it has stopped, and its page and its chat are still read from there"
    );
    assert_eq!(
        phone.fonso("bo").run.as_ref().map(|run| run.running),
        Some(false)
    );
    // Just after its start it may say "elsewhere" about a Fonso that it has, or about one that has left.
    phone.hears("studio", |studio| studio.at([stale(elsewhere("bo", 2))]));
    assert_eq!(phone.place("bo"), "?");
}

/// "Elsewhere" is shown with its name.
#[test]
fn elsewhere_says_only_what_is_certain() {
    let seen_by = |second: AComputer, place: APlace| {
        let list = merged([computer("studio").names(1, &["ada"]).at([place]), second]);
        fonso_in(&list, "ada").location.clone()
    };
    let far = || on_box("ada", 2, "box-far-away", "Workshop machine");
    assert_eq!(
        seen_by(computer("home-pc"), far()),
        elsewhere_named("Workshop machine", true)
    );

    let mut nameless = computer("home-pc");
    nameless.box_id = None;
    assert_eq!(
        seen_by(nameless, far()),
        elsewhere_named("Workshop machine", false),
        "that may be home-pc"
    );

    let without_box = APlace {
        holder_box: None,
        ..far()
    };
    assert_eq!(
        seen_by(computer("home-pc"), without_box),
        elsewhere_named("Workshop machine", false)
    );
}

/// It contradicts itself, so nobody can say where the Fonso is. What another computer says still counts.
#[test]
fn a_computer_that_names_itself_in_an_elsewhere_says_nothing() {
    let itself = || {
        computer("home-pc")
            .names(1, &["ada"])
            .at([on("ada", 3, "home-pc")])
    };
    let list = merged([computer("studio").names(1, &["ada"]), itself()]);
    assert_eq!(fonso_in(&list, "ada").location, Location::Unknown);
    let list = merged([
        computer("studio").names(1, &["ada"]).at([here("ada", 2)]),
        itself(),
    ]);
    assert_eq!(
        fonso_in(&list, "ada").location,
        Location::On("studio".into())
    );
}

#[test]
fn two_different_elsewheres_with_the_same_number_are_unknown() {
    let list = merged([
        computer("studio")
            .names(1, &["ada"])
            .at([on_box("ada", 2, "box-one", "One")]),
        computer("home-pc").at([on_box("ada", 2, "box-two", "Two")]),
    ]);
    assert_eq!(place_in(&list, "ada"), "?");
}

/// Among computers that share their Fonsos, the number of a Fonso only rises.
#[test]
fn the_memory_on_the_disk_keeps_the_fonso_when_its_computer_isnt_sure_after_a_start() {
    let mut phone = Phone::new([
        computer("studio").names(1, &["ada"]).at([here("ada", 3)]),
        computer("home-pc")
            .names(1, &["ada"])
            .at([on("ada", 3, "studio")]),
    ]);
    phone.known.computers[0].places = None;
    phone.known.computers[1].places = None;
    phone.starts_again();
    assert_eq!(phone.place("ada"), "studio", "before any answer");
    phone.hears("studio", |studio| studio.at([stale(unclaimed("ada"))]));
    assert_eq!(
        phone.place("ada"),
        "studio",
        "studio has only just started and hasn't looked yet"
    );
    phone.hears("studio", |studio| studio.at([stale(here("ada", 3))]));
    assert_eq!(phone.place("ada"), "studio");
    phone.hears("studio", |studio| studio.at([stale(here("ada", 2))]));
    assert_eq!(
        phone.place("ada"),
        "?",
        "an unsure answer counts only at the remembered number or a higher one"
    );
    phone.hears("studio", |studio| studio.at([here("ada", 2)]));
    assert_eq!(phone.place("ada"), "studio", "a sure one always counts");
}

#[test]
fn an_archived_fonso_has_a_place_of_its_own() {
    let mut phone = Phone::new([
        computer("studio")
            .names(1, &["ada"])
            .runs([running("ada", "ses_old")])
            .at([here("ada", 3)])
            .silent(10),
        computer("home-pc").names(1, &["ada"]).at([APlace {
            carry: "archive 7".to_owned(),
            ..archived("ada", 4)
        }]),
    ]);
    assert_eq!(phone.place("ada"), "archive");
    assert_eq!(
        phone.fonso("ada").place.as_deref(),
        Some("archive 7"),
        "it can be brought back from there"
    );
    assert_eq!(phone.fonso("ada").run, None);
    assert!(phone.list.dock_view(|_| true).needs.is_empty());
    // Brought back on home-pc.
    phone.hears("home-pc", |home_pc| home_pc.at([here("ada", 5)]));
    assert_eq!(phone.place("ada"), "home-pc");
}

#[test]
fn a_word_that_this_version_doesnt_know_makes_the_place_unknown() {
    let studio = || computer("studio").names(1, &["ada"]).at([here("ada", 3)]);
    assert_eq!(
        place_in(
            &merged([studio(), computer("home-pc").at([other_word("ada", 4)])]),
            "ada"
        ),
        "?"
    );
    assert_eq!(
        place_in(
            &merged([studio(), computer("home-pc").at([other_word("ada", 2)])]),
            "ada"
        ),
        "studio"
    );
    assert_eq!(
        place_in(
            &merged([
                studio(),
                computer("home-pc").at([stale(other_word("ada", 4))])
            ]),
            "ada"
        ),
        "studio"
    );
}

/// The iPhone would take what runs on home-pc, or say that it isn't running.
#[test]
fn not_read_yet_isnt_none() {
    let studio = || {
        computer("studio")
            .names(1, &["ada"])
            .runs([stopped("ada")])
            .at([unclaimed("ada")])
    };
    assert_eq!(
        place_in(&merged([studio(), computer("home-pc")]), "ada"),
        "?",
        "home-pc may run it"
    );
    assert_eq!(
        place_in(&merged([studio(), computer("home-pc").runs([])]), "ada"),
        "?",
        "home-pc may have it, and only hasn't started it"
    );
    assert_eq!(
        place_in(
            &merged([studio(), computer("home-pc").runs([]).at([])]),
            "ada"
        ),
        "not running"
    );
    // Nobody has answered about places: that it never moved can't be said.
    let runs = computer("home-pc")
        .names(1, &["ada"])
        .runs([running("ada", "ses_b")]);
    assert_eq!(place_in(&merged([computer("studio"), runs]), "ada"), "?");
}
