//! The iPhone's cases for places, `AgentFleetMergeTests.swift`, under the same names and in the same order, so that both
//! apps can be compared line by line. Where the result differs, the case says so.
//!
//! On the iPhone, the answer `held_elsewhere` in these cases has no box id, and neither has any computer. Here the
//! computers have one.

use phone_merge::{Location, PlaceStatus};

use crate::support::*;

#[test]
fn one_computer_holds_every_agent_it_lists() {
    let list = merged([computer("studio")
        .names(0, &["ada", "lin", "sam"])
        .runs([running("ada", "ses_ada"), stopped("lin")])]);
    let ids: Vec<_> = list.fonsos.iter().map(|row| row.fonso.as_str()).collect();
    assert_eq!(ids, ["ada", "lin", "sam"]);
    let runs: Vec<_> = list
        .fonsos
        .iter()
        .map(|row| row.run.as_ref().map(|run| run.running))
        .collect();
    assert_eq!(runs, [Some(true), Some(false), None]);
    assert_eq!(session_in(&list, "ada"), Some("ses_ada"));
    for fonso in ["ada", "lin", "sam"] {
        assert_eq!(place_in(&list, fonso), "studio");
    }
}

#[test]
fn the_newest_directory_names_the_agent() {
    let older = || computer("studio").names(4, &["ada"]);
    let newer = || computer("home-pc").names(9, &["ada"]);
    for list in [merged([older(), newer()]), merged([newer(), older()])] {
        assert_eq!(list.fonsos[0].name, "ada by home-pc");
        assert_eq!(
            list.fonsos[0].name_from,
            "home-pc".into(),
            "the picture is read where the name comes from"
        );
        assert_eq!(list.fonsos.len(), 1);
    }
}

#[test]
fn every_agent_any_computer_knows_is_listed() {
    let ids = |computers: [AComputer; 2]| -> Vec<String> {
        merged(computers)
            .fonsos
            .iter()
            .map(|row| row.fonso.to_string())
            .collect()
    };
    let older = || computer("studio").names(1, &["ada", "kim"]);
    let newer = computer("home-pc").names(2, &["lin", "ada"]);
    assert_eq!(ids([older(), newer]), ["lin", "ada", "kim"]);
    assert_eq!(
        ids([computer("home-pc"), older()]),
        ["ada", "kim"],
        "an unread computer hid the other's Fonsos"
    );
}

#[test]
fn residence_comes_only_from_the_holder() {
    let before = computer("studio")
        .names(3, &["ada"])
        .runs([running("ada", "ses_before")])
        .at([elsewhere("ada", 2)]);
    let after = computer("home-pc")
        .names(3, &["ada"])
        .runs([running("ada", "ses_after")])
        .at([here("ada", 2)]);
    let list = merged([before, after]);
    assert_eq!(session_in(&list, "ada"), Some("ses_after"));
    assert_eq!(place_in(&list, "ada"), "home-pc");
}

#[test]
fn a_move_is_won_by_the_higher_epoch() {
    let old = || {
        computer("studio")
            .names(3, &["ada"])
            .runs([running("ada", "ses_old")])
            .at([here("ada", 4)])
    };
    let new = || {
        computer("home-pc")
            .names(3, &["ada"])
            .runs([running("ada", "ses_new")])
            .at([here("ada", 5)])
    };
    for list in [merged([new(), old()]), merged([old(), new()])] {
        assert_eq!(session_in(&list, "ada"), Some("ses_new"));
        assert_eq!(place_in(&list, "ada"), "home-pc");
    }
}

/// Two of the four results differ from the iPhone's, which has "unknown" for all: here "elsewhere" is a statement, too.
#[test]
fn without_a_claim_the_location_is_unknown() {
    let list = |first: APlace, second: Option<APlace>| {
        let studio = computer("studio")
            .names(1, &["ada"])
            .runs([running("ada", "ses_a")])
            .at([first]);
        let mut home_pc = computer("home-pc")
            .names(1, &["ada"])
            .runs([running("ada", "ses_b")]);
        home_pc.places = second.map(|place| vec![place]);
        merged([studio, home_pc])
    };
    // iPhone: unknown. Studio is sure that another computer has it.
    let one_says_elsewhere = list(elsewhere("ada", 1), Some(unclaimed("ada")));
    assert_eq!(place_in(&one_says_elsewhere, "ada"), "elsewhere");
    // iPhone: unknown. Only home-pc's word counts, and it says that the Fonso isn't there; studio's own word is unsure.
    let only_a_stale_claim = list(stale(here("ada", 3)), Some(elsewhere("ada", 3)));
    assert_eq!(place_in(&only_a_stale_claim, "ada"), "elsewhere");
    let two_claims_at_one_epoch = list(here("ada", 3), Some(here("ada", 3)));
    assert_eq!(place_in(&two_claims_at_one_epoch, "ada"), "?");
    // iPhone: unknown. It's elsewhere, and that may be home-pc.
    let the_claimant_was_never_read = list(elsewhere("ada", 2), None);
    let location = fonso_in(&the_claimant_was_never_read, "ada")
        .location
        .clone();
    assert_eq!(
        location,
        Location::Elsewhere {
            name: None,
            not_paired: false
        }
    );

    for list in [
        one_says_elsewhere,
        only_a_stale_claim,
        two_claims_at_one_epoch,
        the_claimant_was_never_read,
    ] {
        assert_eq!(
            session_in(&list, "ada"),
            None,
            "a computer that doesn't have the Fonso said what it does"
        );
    }
}

#[test]
fn a_never_moved_agent_runs_where_its_core_runs_it() {
    let list = merged([
        computer("studio")
            .names(1, &["ada"])
            .runs([stopped("ada")])
            .at([unclaimed("ada")]),
        computer("home-pc")
            .names(1, &["ada"])
            .runs([running("ada", "ses_b")])
            .at([unclaimed("ada")]),
    ]);
    assert_eq!(place_in(&list, "ada"), "home-pc");
    assert_eq!(session_in(&list, "ada"), Some("ses_b"));
}

#[test]
fn a_never_moved_agent_running_on_two_computers_is_unknown() {
    let read = |key: &str| {
        computer(key)
            .names(1, &["ada"])
            .runs([running("ada", key)])
            .at([unclaimed("ada")])
    };
    let list = merged([read("studio"), read("home-pc")]);
    assert_eq!(place_in(&list, "ada"), "?");
    assert_eq!(session_in(&list, "ada"), None);
}

#[test]
fn a_never_moved_agent_that_no_computer_runs_is_not_running() {
    let places = || [unclaimed("ada"), unclaimed("bo")];
    let list = merged([
        computer("studio")
            .names(2, &["ada", "bo"])
            .runs([stopped("ada")])
            .at(places()),
        computer("home-pc")
            .names(1, &["ada", "bo"])
            .runs([])
            .at(places()),
    ]);
    assert_eq!(place_in(&list, "ada"), "not running");
    assert_eq!(place_in(&list, "bo"), "?");
}

#[test]
fn a_claim_at_epoch_zero_does_not_hold_the_agent() {
    let list = merged([
        computer("studio")
            .names(1, &["ada"])
            .runs([stopped("ada")])
            .at([unclaimed("ada")]),
        computer("home-pc")
            .names(1, &["ada"])
            .runs([running("ada", "ses_b")])
            .at([here("ada", 0)]),
    ]);
    assert_eq!(place_in(&list, "ada"), "?");
}

/// The iPhone reads a recorded answer here; these are its values. The second result differs: "unknown" there, and here
/// the name that the answer gives. Whether it's a computer of this phone can't be said, because the second one's box id
/// isn't known yet.
#[test]
fn entorhinals_location_sample_merges_by_its_claims() {
    let mut second = computer("home-pc");
    second.box_id = None;
    let list = merged([
        computer("studio")
            .names(0, &["fonso-40", "fonso-41"])
            .runs([running("fonso-40", "ses_here")])
            .at([
                here("fonso-40", 1),
                on_box(
                    "fonso-41",
                    1,
                    "0123456789abcdef0123456789abcdef",
                    "Workshop machine",
                ),
            ]),
        second,
    ]);
    assert_eq!(place_in(&list, "fonso-40"), "studio");
    let workshop = Location::Elsewhere {
        name: Some("Workshop machine".to_owned()),
        not_paired: false,
    };
    assert_eq!(fonso_in(&list, "fonso-41").location, workshop);
}

/// Studio makes a claim, and home-pc says at the same epoch that another one has the Fonso.
fn claim(claim: APlace) -> [AComputer; 2] {
    let epoch = claim.epoch;
    [
        computer("studio")
            .names(0, &["ada"])
            .runs([running("ada", "ses_a")])
            .at([claim]),
        computer("home-pc")
            .names(0, &["ada"])
            .runs([running("ada", "ses_b")])
            .at([elsewhere("ada", epoch)]),
    ]
}

/// The same, on a phone that has just seen studio confirm it at epoch `confirmed`.
fn after_confirming(confirmed: i64, then: [AComputer; 2]) -> Phone {
    let phone = Phone::new(claim(here("ada", confirmed)));
    assert_eq!(phone.place("ada"), "studio");
    Phone::with_memory(then, phone.memory)
}

#[test]
fn a_stale_directory_claim_keeps_its_last_confirmed_computer() {
    let phone = after_confirming(1, claim(stale(here("ada", 1))));
    assert_eq!(phone.place("ada"), "studio");
    assert_eq!(session_in(&phone.list, "ada"), Some("ses_a"));
    let still_stale = Phone::with_memory(claim(stale(here("ada", 1))), phone.memory);
    assert_eq!(still_stale.place("ada"), "studio");
}

#[test]
fn a_higher_fresh_claim_replaces_the_stale_holder() {
    let [studio, home_pc] = claim(stale(here("ada", 1)));
    let phone = after_confirming(1, [studio, home_pc.at([here("ada", 2)])]);
    assert_eq!(phone.place("ada"), "home-pc");
    assert_eq!(session_in(&phone.list, "ada"), Some("ses_b"));
}

/// The iPhone has "unknown" three times. Here "elsewhere" is a statement: when nobody has the Fonso and somebody says so
/// for sure, another computer has it. The word that no version knows leaves it unknown, as there.
#[test]
fn the_holders_fresh_contradiction_withdraws_its_claim() {
    let with = |status: PlaceStatus| APlace {
        status,
        ..here("ada", 1)
    };
    for (status, place) in [
        (PlaceStatus::HeldElsewhere, "elsewhere"),
        (PlaceStatus::Other, "?"),
        (PlaceStatus::Unclaimed, "elsewhere"),
    ] {
        let phone = after_confirming(1, claim(with(status)));
        assert_eq!(phone.place("ada"), place, "after {status:?}");
        assert_eq!(
            phone.memory.saved().holders,
            [],
            "{status:?} left the old claim in the memory"
        );
        assert_eq!(session_in(&phone.list, "ada"), None);
    }
}

#[test]
fn a_stale_and_fresh_claim_at_one_epoch_still_conflict() {
    let [studio, home_pc] = claim(stale(here("ada", 1)));
    let phone = after_confirming(1, [studio, home_pc.at([here("ada", 1)])]);
    assert_eq!(phone.place("ada"), "?");
    // The iPhone forgets both then. Here both stay in the memory, as each has had the Fonso for certain.
    assert_eq!(phone.memory.saved().holders.len(), 2);
}

/// The iPhone has "unknown". The claim doesn't count here either, but home-pc's "elsewhere" does.
#[test]
fn a_retained_claim_cannot_regress_its_confirmed_epoch() {
    let phone = after_confirming(2, claim(stale(here("ada", 1))));
    assert_eq!(phone.place("ada"), "elsewhere");
    // The iPhone forgets the claim at epoch 2. Here it stays, or a sure answer would be forgotten for an unsure one.
    assert_eq!(phone.memory.saved().holders[0].epoch, 2);
}

#[test]
fn a_retained_claim_may_advance_its_epoch() {
    let [studio, home_pc] = claim(stale(here("ada", 2)));
    let phone = after_confirming(1, [studio, home_pc.at([here("ada", 1)])]);
    assert_eq!(phone.place("ada"), "studio");
    let studios = phone
        .memory
        .saved()
        .holders
        .into_iter()
        .find(|holder| holder.computer == "studio");
    assert_eq!(studios.expect("studio is remembered").epoch, 2);
}

/// The last result is "unknown" on the iPhone. Studio's unsure claim doesn't count here either, but home-pc's
/// "elsewhere" does.
#[test]
fn a_residence_only_holder_does_not_confirm_a_stale_claim() {
    let [studio, home_pc] = claim(here("ada", 1));
    let running_only = [
        studio.at([unclaimed("ada")]),
        home_pc.at([unclaimed("ada")]).runs([]),
    ];
    let phone = Phone::new(running_only);
    assert_eq!(phone.place("ada"), "studio");
    assert_eq!(phone.memory.saved().holders, []);
    let phone = Phone::with_memory(claim(stale(here("ada", 1))), phone.memory);
    assert_eq!(phone.place("ada"), "elsewhere");
}
