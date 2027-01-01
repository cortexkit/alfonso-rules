//! When there's a yes, and why not.

use phone_install::{
    Aspect, ChoiceKind, Content, End, Event, Failure, FlowUpdateWhy, NoYes, PackageKind, Refusal,
    State, Status, What, Wrong,
};

use crate::support::*;

fn no_yes(review: &Value) -> Option<NoYes> {
    Phone::with(review).page().no_yes
}

fn cto() -> Value {
    review("phone.json", "phone-prepare-cto")
}

fn plugin_update(name: &str) -> Value {
    review(
        &format!("plugin-update-{name}.json"),
        &format!("phone-plugin-update-{name}-prepare"),
    )
}

/// The places where a changed review contradicts itself.
fn contradictions(review: &Value) -> Vec<String> {
    let page = Phone::with(review).page();
    assert!(
        matches!(page.no_yes, Some(NoYes::NotClear { .. })),
        "{:?}",
        page.no_yes
    );
    let flaws = page.review.expect("a review").flaws.clone();
    let flaws = flaws
        .into_iter()
        .filter(|flaw| flaw.wrong == Wrong::Contradicts);
    flaws.map(|flaw| flaw.place).collect()
}

#[test]
fn two_places_that_say_different_things_take_the_yes_away() {
    let sha = json!("ab".repeat(32));
    let flow = "/sections/0/facts/0";
    let board = |changes: &[(&str, Value)]| {
        let mut review = review("sections.json", "phone-install-with-picks");
        for (place, value) in changes {
            *review
                .pointer_mut(place)
                .unwrap_or_else(|| panic!("{place}")) = value.clone();
        }
        review
    };
    for (what, review, place) in [
        (
            "another program",
            board(&[(&format!("{flow}/flow/source/sha256"), sha.clone())]),
            "sources",
        ),
        (
            "a version that isn't there",
            board(&[(&format!("{flow}/version"), json!("9.0.0"))]),
            "sections[0]",
        ),
        (
            "a choice for another package",
            board(&[("/picks/sections/0/package", json!("@example/other"))]),
            "picks.sections[0].package",
        ),
        (
            "a subject that is no package",
            board(&[("/packages/0/name", json!("@example/other"))]),
            "subject",
        ),
        (
            "a package of which nothing is said",
            board(&[("/sections", json!([])), ("/sources", json!([]))]),
            "sections",
        ),
    ] {
        let places = contradictions(&review);
        assert!(places.iter().any(|one| one == place), "{what}: {places:?}");
    }
}

/// "The same name twice": what is said about one could be meant for the other.
#[test]
fn a_package_that_is_there_twice_takes_the_yes_away() {
    let mut review = cto();
    let mut twin = review["packages"][1].clone();
    twin["publisher"]["fingerprint"] = json!("another-registry");
    review["packages"]
        .as_array_mut()
        .expect("a list")
        .push(twin);
    assert!(contradictions(&review).contains(&"packages".to_owned()));
}

/// An update that names something that is lost at one place, and says "keeps its access" at another.
#[test]
fn an_update_that_keeps_access_and_changes_it_is_refused() {
    for name in [
        "url",
        "connector-added",
        "sign-in-added",
        "sign-in-changed",
        "tools-changed",
        "action-rows",
    ] {
        let mut review = plugin_update(name);
        assert_eq!(
            review["sections"][0]["facts"][0]["update"]["keeps_access"],
            false
        );
        assert!(
            !matches!(no_yes(&review), Some(NoYes::NotClear { .. })),
            "{name}"
        );
        review["sections"][0]["facts"][0]["update"]["keeps_access"] = json!(true);
        let places = contradictions(&review);
        assert!(
            places.contains(&"sections[0].facts[0].update.keeps_access".to_owned()),
            "{name}: {places:?}"
        );
    }
    let mut review = review(
        "google-slack-google-gmail-scope-update.json",
        "phone-google-gmail-scope-update",
    );
    let its = "sections[0].facts[0].update.keeps_access";
    review["sections"][0]["facts"][0]["update"]["keeps_access"] = json!(true);
    assert!(contradictions(&review).contains(&its.to_owned()));

    // And nobody loses their access without a reason that stands there.
    let mut review = plugin_update("url");
    review["sections"][0]["facts"][0]["update"]["rows"] = json!([]);
    assert!(contradictions(&review).contains(&its.to_owned()));
}

/// A service with an address that isn't the one of its sign-in would send the person's sign-in somewhere else.
#[test]
fn a_sign_in_belongs_to_exactly_one_address() {
    let mut review = plugin_update("connector-added");
    let address = review["sections"][0]["facts"][0]["connector"]["url"].clone();
    let other = json!(format!("{}/", address.as_str().expect("an address")));
    review["sections"][0]["facts"][0]["needs"][0]["resource"] = other;
    let places = contradictions(&review);
    assert!(
        places.contains(&"sections[0].facts[0].needs".to_owned()),
        "{places:?}"
    );
}

#[test]
fn a_flow_update_needs_a_comparison_and_must_not_erase_saved_values() {
    let with = |access: Option<Value>| {
        let mut review = review("phone.json", "phone-prepare-board-tidy-update");
        let update = &mut review["sections"][0]["facts"][0]["flow"]["update"];
        match access {
            Some(access) => update["access"] = access,
            None => drop(update.as_object_mut().expect("an object").remove("access")),
        }
        no_yes(&review)
    };
    let for_a_computer = |why| {
        Some(NoYes::FlowUpdate {
            package: "@example/flow-board-tidy".to_owned(),
            why,
        })
    };
    assert_eq!(with(None), for_a_computer(FlowUpdateWhy::NotCompared));
    assert_eq!(
        with(Some(
            json!({"wider": false, "growth": [], "clears_values": false})
        )),
        None
    );
    assert_eq!(
        with(Some(
            json!({"wider": false, "growth": [], "clears_values": true})
        )),
        for_a_computer(FlowUpdateWhy::ErasesValues)
    );
    let growth = json!([{"kind": "root_write", "item": "/work"}, {"kind": "web_host_added", "item": "a.example"}]);
    assert_eq!(
        with(Some(
            json!({"wider": true, "growth": growth, "clears_values": false})
        )),
        Some(NoYes::AllowMoreAccess)
    );
    // "Nothing more" beside a list of more.
    assert_eq!(
        with(Some(
            json!({"wider": false, "growth": growth, "clears_values": false})
        )),
        Some(NoYes::NotClear { places: 1 })
    );
}

#[test]
fn a_character_that_nobody_can_see_takes_the_yes_away_where_it_gives_access() {
    let hidden = "Read\u{202e}er";
    for (file, case, place) in [
        (
            "phone.json",
            "phone-prepare-cto",
            "/sections/0/facts/0/flow/can_read/0",
        ),
        (
            "phone-key-provider.json",
            "phone-prepare-flow-watch",
            "/sections/0/facts/0/flow/extra/0/value",
        ),
        (
            "google-slack-google-gmail-first-install.json",
            "phone-google-gmail-first-install",
            "/sections/0/facts/0/connector/name",
        ),
        (
            "google-slack-google-gmail-first-install.json",
            "phone-google-gmail-first-install",
            "/picks/sections/0/options/0/id",
        ),
        (
            "plugin-update-action-rows.json",
            "phone-plugin-update-action-rows-prepare",
            "/sections/0/facts/0/update/rows/0/label",
        ),
    ] {
        let mut review = review(file, case);
        *review
            .pointer_mut(place)
            .unwrap_or_else(|| panic!("{place}")) = json!(hidden);
        let page = Phone::with(&review).page();
        assert!(
            matches!(page.no_yes, Some(NoYes::Hidden { .. })),
            "{place}: {:?}",
            page.no_yes
        );
        // It's shown, and shows what it is.
        let shown = format!("{:?}", page.review.expect("a review").sections);
        assert!(
            shown.contains("Read\\\\u202eer") || place.contains("picks"),
            "{shown}"
        );
    }

    // In the words of an author it's written as its code, and the yes stays.
    let mut review = review("plain-skill.json", "phone-prepare-skill");
    review["subject"]["title"] = json!("Hello\u{202e}olleh");
    review["packages"][0]["summary"] = json!("Says\u{200b}hello");
    let page = Phone::with(&review).page();
    assert_eq!(page.no_yes, None);
    let review = page.review.expect("a review");
    assert_eq!(review.subject.title.as_deref(), Some("Hello\\u202eolleh"));
    assert_eq!(
        crate::render::words(&review.packages[0].summary),
        "Says[\\u200b]hello"
    );

    // Two names that only look the same can't be told apart, so names have plain letters.
    let mut review = cto();
    review["packages"][1]["name"] = json!("@example/fl\u{43e}w-board-tidy");
    assert!(matches!(no_yes(&review), Some(NoYes::NotClear { .. })));
}

#[test]
fn a_review_of_something_else_than_was_tapped_has_no_yes() {
    let skill = review("phone-checked.json", "phone-update");
    let asked = asked_for(&skill).expect("tapped");
    let page = |change: fn(&mut phone_install::Asked)| {
        let mut asked = asked.clone();
        change(&mut asked);
        let mut phone = Phone::new();
        phone.opens_as(asked, &skill);
        phone.page().no_yes
    };
    assert_eq!(page(|_| {}), None);
    assert_eq!(page(|asked| asked.what = What::Update { from: None }), None);
    let changes: [fn(&mut phone_install::Asked); 5] = [
        |asked| asked.name.push('x'),
        |asked| asked.version = "2.0.1".to_owned(),
        |asked| asked.kind = PackageKind::Persona,
        |asked| asked.what = What::Add,
        // Another version was installed when the person tapped.
        |asked| {
            asked.what = What::Update {
                from: Some("0.9.0".to_owned()),
            }
        },
    ];
    for change in changes {
        assert_eq!(page(change), Some(NoYes::NotWhatWasAsked));
    }
}

#[test]
fn the_computer_is_always_named_and_two_of_the_same_name_are_told_apart() {
    let mut phone = Phone::with(&review("plain-skill.json", "phone-prepare-skill"));
    assert!(!phone.page().computer.shares_its_name);
    let mut computers = names();
    computers[1].name = " Studio".to_owned();
    phone.event(Event::Computers(computers.clone()));
    let computer = phone.page().computer;
    assert_eq!(
        (computer.id.as_str(), computer.shares_its_name),
        (STUDIO, true)
    );
    assert_eq!(phone.page().no_yes, None);

    computers[0].name = " ".to_owned();
    phone.event(Event::Computers(computers));
    assert_eq!(phone.page().no_yes, Some(NoYes::NoComputerName));
}

#[test]
fn two_things_to_choose_that_read_the_same_need_their_ids() {
    let mut review = review(
        "plugin-update-picks-preselected.json",
        "phone-plugin-update-picks-preselected-all_three-prepare",
    );
    let options = review["picks"]["sections"][0]["options"]
        .as_array_mut()
        .expect("a list");
    options[0]["label"] = json!("Ada");
    options[1]["label"] = json!("ada ");
    let page = Phone::with(&review).page();
    let choices = &page.review.as_ref().expect("a review").choices[0];
    assert_eq!(choices.kind, ChoiceKind::Fonsos);
    let marks: Vec<bool> = choices
        .options
        .iter()
        .map(|option| option.needs_its_id)
        .collect();
    assert_eq!(marks, [true, true, false]);
}

#[test]
fn what_is_ticked_at_first_can_be_changed_and_only_what_is_ticked_goes() {
    let review = review(
        "plugin-update-picks-preselected.json",
        "phone-plugin-update-picks-preselected-one_of_three-prepare",
    );
    let mut phone = Phone::with(&review);
    let ticked = phone.page().choosing[0].chosen.clone();
    assert_eq!(json!(ticked), review["picks"]["sections"][0]["preselected"]);
    let options = review["picks"]["sections"][0]["options"]
        .as_array()
        .expect("a list");
    let ids: Vec<&str> = options
        .iter()
        .map(|option| option["id"].as_str().expect("an id"))
        .collect();
    phone.chooses("alfonsos", &ticked[0], false);
    assert_eq!(phone.page().choosing[0].chosen, [""; 0]);
    phone.chooses("alfonsos", ids[2], true);
    phone.chooses("alfonsos", ids[0], true);
    phone.chooses("alfonsos", "somebody else", true);
    phone.says_yes();
    assert_eq!(
        phone.apply().1["selections"],
        json!({"alfonsos": [ids[0], ids[2]]})
    );
}

#[test]
fn too_few_and_too_many_are_no_yes_and_one_takes_the_place_of_the_other() {
    let mut phone = Phone::with(&review("sections.json", "phone-install-with-picks"));
    let lists = phone.page().review.expect("a review").choices.clone();
    let first = &lists[0];
    assert!(first.least > 0, "{first:?}");
    assert_eq!(
        phone.page().no_yes,
        Some(NoYes::Choose {
            list: first.key.clone(),
            least: first.least,
            most: first.most,
            chosen: 0
        })
    );
    for list in &lists {
        for option in &list.options {
            phone.chooses(&list.key, &option.id, true);
        }
    }
    let page = phone.page();
    assert_eq!(page.no_yes, None);
    for (list, choosing) in lists.iter().zip(&page.choosing) {
        assert_eq!(choosing.chosen.len() as u64, list.most);
        if list.most == 1 {
            assert_eq!(
                choosing.chosen,
                [list.options.last().expect("one").id.clone()]
            );
        }
    }

    // A tick for something that isn't there could give access to somebody whom nobody sees.
    let mut review = review(
        "plugin-update-picks-preselected.json",
        "phone-plugin-update-picks-preselected-one_of_three-prepare",
    );
    review["picks"]["sections"][0]["preselected"] = json!(["agent_somebody_else"]);
    assert!(contradictions(&review).contains(&"picks.sections[0].preselected".to_owned()));
}

#[test]
fn a_skill_from_github_is_shown_as_what_it_is() {
    let mut review = review("hire-github-skills.json", "fonso-hire-review-get");
    let mut asked = asked_for(
        &json!({"change": {"add": {"name": "@example/persona-software-head", "version": "1.0.0"}},
        "subject": {"kind": "persona", "name": "x"}}),
    )
    .expect("tapped");
    asked.title = None;
    let open = |review: &Value| {
        let mut phone = Phone::new();
        phone.opens_as(asked.clone(), review);
        phone.page().no_yes
    };
    review["change"]["add"]["version"] = json!("1.0.0");
    assert_eq!(open(&review), Some(NoYes::ForAProposal));
    review
        .as_object_mut()
        .expect("an object")
        .remove("requested_by");
    assert_eq!(open(&review), None);
    // One that also has a publisher says two things about where it's from.
    review["packages"][1]["publisher"] = review["packages"][0]["publisher"].clone();
    assert_eq!(open(&review), Some(NoYes::NotClear { places: 1 }));
}

#[test]
fn the_end_is_counted_from_the_question_and_on_the_clock_that_nobody_sets() {
    let skill = review("plain-skill.json", "phone-prepare-skill");
    // It ends 600 seconds after the first moment, and the answer took ten.
    let mut phone = Phone::new();
    phone.event(Event::Open(asked_for(&skill).expect("tapped")));
    let (id, _) = phone.ask("catalog.review_prepare");
    let age = phone.age();
    phone.wait(10 * SECOND);
    phone.event(Event::Answered(id, answer(&skill), age));
    assert_eq!(phone.page().end, Some(End::At { at: 600 * SECOND }));
    // Somebody sets the phone's clock a year back.
    phone.now.real -= 365 * 24 * 60 * MINUTE;
    phone.wait(589 * SECOND);
    assert_eq!(phone.page().no_yes, None);
    let yes = phone.yes();
    phone.wait(SECOND);
    assert_eq!(phone.page().no_yes, Some(NoYes::Expired));
    phone.event(Event::Yes(yes));
    assert!(phone.is_quiet());
    // The button that asks once more is still there.
    phone.event(Event::CheckAgain);
    phone.ask("catalog.review_prepare");
}

/// A review that seems to be over when it comes has met a wrong clock. The computer knows its own, but ten minutes are the most that
/// any review has.
#[test]
fn a_wrong_clock_shows_no_time_and_takes_the_yes_away_after_ten_minutes() {
    let skill = review("plain-skill.json", "phone-prepare-skill");
    for wrong in [3 * 60 * MINUTE, -3 * 60 * MINUTE] {
        let mut phone = Phone::new();
        phone.now.real += wrong;
        phone.opens(&skill);
        assert_eq!(
            (phone.page().end, phone.page().no_yes),
            (Some(End::NotKnown), None)
        );
        phone.wait(10 * MINUTE - 1);
        assert_eq!(phone.page().no_yes, None);
        phone.wait(1);
        assert_eq!(phone.page().no_yes, Some(NoYes::Expired));

        // Something has told by how much the computer's clock is ahead.
        let mut phone = Phone::new();
        phone.now.real += wrong;
        phone.event(Event::Open(asked_for(&skill).expect("tapped")));
        let (id, _) = phone.ask("catalog.review_prepare");
        let mut age = phone.age();
        age.clock_ahead = Some(-wrong);
        phone.event(Event::Answered(id, answer(&skill), age));
        assert_eq!(phone.page().end, Some(End::At { at: 600 * SECOND }));
    }
}

#[test]
fn what_is_no_review_is_no_page() {
    let skill = review("plain-skill.json", "phone-prepare-skill");
    let mut other = skill.clone();
    other["state"] = json!("review_v3");
    let mut nameless = skill.clone();
    nameless["review_digest"] = json!("short");
    for body in [
        other,
        nameless,
        json!({}),
        json!([1]),
        json!("review"),
        Value::Null,
    ] {
        let mut phone = Phone::new();
        phone.opens_as(asked_for(&skill).expect("tapped"), &body);
        assert_eq!(phone.state(), State::Failed(Failure::NotReadable), "{body}");
    }
}

#[test]
fn after_some_refusals_only_closing_is_left() {
    let skill = review("plain-skill.json", "phone-prepare-skill");
    for (code, can) in [
        ("approval_not_needed", false),
        ("review_bound_to_proposal", false),
        ("caller_forbidden", false),
        ("consumer_unavailable", true),
        ("a_new_code", true),
    ] {
        let mut phone = Phone::new();
        phone.event(Event::Open(asked_for(&skill).expect("tapped")));
        let (id, _) = phone.ask("catalog.review_prepare");
        phone.replies(id, refused(code, &Value::Null));
        assert_eq!(phone.page().can_check_again, can, "{code}");
        phone.event(Event::CheckAgain);
        assert_eq!(phone.asks().len(), usize::from(can), "{code}");
    }
    assert_eq!(
        {
            let mut phone = Phone::new();
            phone.event(Event::Open(asked_for(&skill).expect("tapped")));
            let (id, _) = phone.ask("catalog.review_prepare");
            phone.replies(id, refused("a_new\u{202e}code", &Value::Null));
            phone.state()
        },
        State::Failed(Failure::Refused(Refusal::Other(
            "a_new\\u202ecode".to_owned()
        )))
    );
}

/// The mark comes from the registry's word alone.
#[test]
fn a_name_makes_nobody_cortexkit() {
    let mut review = review("agent-plugin-server.json", "agent-plugin-server-prepare");
    review["packages"][0]["publisher"]
        .as_object_mut()
        .expect("an object")
        .remove("first_party");
    let page = Phone::with(&review).page();
    let review = page.review.expect("a review");
    let phone_install::From::Publisher {
        scope,
        is_certified,
        fingerprint,
    } = &review.packages[0].from
    else {
        panic!("a publisher");
    };
    assert_eq!(
        (scope.as_str(), *is_certified, fingerprint.len()),
        ("@cortexkit", false, 64)
    );
    assert!(matches!(
        review.sections[0].content,
        Content::Plugins { .. }
    ));
}

/// One question can stand for several plugins. The one answer counts for each, so each has to be named and there.
#[test]
fn a_shared_list_names_every_plugin_that_it_counts_for() {
    let shared = review("plugin-picks-packages.json", "phone-three-new-prepare");
    let mut phone = Phone::with(&shared);
    let choices = phone.page().review.expect("a review").choices.clone();
    let names: Vec<&str> = choices[0]
        .packages
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "@example/plugin-alpha",
            "@example/plugin-beta",
            "@example/plugin-gamma"
        ]
    );
    phone.chooses("alfonsos", "agent_0000000000000001", true);
    phone.says_yes();
    assert_eq!(
        phone.apply().1["selections"],
        json!({"alfonsos": ["agent_0000000000000001"]})
    );

    let place = "/picks/sections/0/packages/2/package";
    for (place, value) in [
        // One that isn't in the review, one that is there twice, one that is no plugin, and another version.
        (place, json!("@example/plugin-delta")),
        (place, json!("@example/plugin-alpha")),
        (place, json!("@example/skill-plugin-set")),
        ("/picks/sections/0/packages/2/version", json!("2.0.0")),
    ] {
        let mut other = shared.clone();
        *other.pointer_mut(place).expect("it's there") = value;
        assert!(
            contradictions(&other)
                .iter()
                .any(|place| place.starts_with("picks.sections[0]"))
        );
    }
    let mut both = shared.clone();
    both["picks"]["sections"][0]["package"] = json!("@example/plugin-alpha");
    assert!(contradictions(&both).contains(&"picks.sections[0].packages".to_owned()));
}

/// The phone has said all that it understands, so there's nothing else to try. Only a newer version of the app can show this review.
#[test]
fn a_review_for_a_newer_app_stays_refused() {
    let shared = review("plugin-picks-packages.json", "phone-three-new-prepare");
    let refusal = exchange(
        "plugin-picks-packages.json",
        "phone-three-new-get-without-accepts",
    );
    let mut phone = Phone::new();
    phone.event(Event::Open(asked_for(&shared).expect("tapped")));
    let (id, _) = phone.ask("catalog.review_prepare");
    let next = json!({"review_id": "a newer one"});
    phone.replies(id, refused("review_replaced", &next));
    let (id, params) = phone.ask("catalog.review_get");
    assert_eq!(
        params["accepts"],
        json!([
            "picks.packages",
            "picks.grant",
            "flow.growth_text",
            "flow.template_text",
            "flow.template_words",
            "package.changelog"
        ])
    );
    phone.replies(id, refusal.to_reply());
    assert!(phone.asks().is_empty());
    let feature = Some("picks.packages".to_owned());
    let refusal = Refusal::NeedsNewerApp { feature };
    assert_eq!(phone.state(), State::Failed(Failure::Refused(refusal)));
}

/// What goes away with an update matters as much as what comes.
#[test]
fn a_package_that_goes_is_on_the_page_and_among_the_differences() {
    let file = "update-removed-and-github.json";
    for (case, name) in [
        ("phone-update-removes-package", "@example/flow-remind-at"),
        (
            "phone-update-removes-github-skill",
            "github:cortexkit/skills#release-notes",
        ),
    ] {
        let update = review(file, case);
        let mut phone = Phone::with(&update);
        let page = phone.page();
        assert_eq!(page.no_yes, None, "{case}");
        let its = page
            .review
            .as_ref()
            .and_then(|review| review.package(name).cloned());
        assert_eq!(its.expect("it's there").status, Status::Removed);

        // In the review before, nothing went.
        let mut quiet = update.clone();
        quiet["packages"]
            .as_array_mut()
            .expect("a list")
            .retain(|one| one["name"] != name);
        phone.opens(&quiet);
        phone.event(Event::CheckAgain);
        let (id, _) = phone.ask("catalog.review_prepare");
        let mut new = update.clone();
        new["review_id"] = json!("the new one");
        phone.replies(id, answer(&new));
        let changes = phone.page().changed.expect("something goes");
        assert_eq!(changes.packages.len(), 1);
        assert_eq!(changes.packages[0].package, name);
        assert_eq!(changes.packages[0].aspects[0], Aspect::Package);

        // And a module that still says something about it speaks of something else.
        let mut other = update.clone();
        if let Some(row) = (other["packages"].as_array_mut().expect("a list").iter_mut())
            .find(|row| row["name"] == "@example/flow-board-tidy")
        {
            row["status"] = json!("removed");
            assert!(contradictions(&other).contains(&"sections[0]".to_owned()));
        }
    }
}

/// A commit can be named by anybody. What is there is only known by its digest.
#[test]
fn a_skill_from_github_is_updated_to_exactly_what_was_offered() {
    let moves = review(
        "update-removed-and-github.json",
        "phone-update-moves-github-skill",
    );
    let phone = Phone::with(&moves);
    let page = phone.page();
    assert_eq!(page.no_yes, None);
    let update = page
        .review
        .expect("a review")
        .update
        .clone()
        .expect("an update");
    assert!(!update.files[0].can_be_compared);
    let mut asked = asked_for(&moves).expect("tapped");
    asked.content = Some("ab".repeat(32));
    let mut phone = Phone::new();
    phone.opens_as(asked, &moves);
    assert_eq!(phone.page().no_yes, Some(NoYes::NotWhatWasAsked));
    let mut other = moves.clone();
    other["update"]["rows"][0]["to"]["content_sha256"] = json!("ab".repeat(32));
    assert!(contradictions(&other).contains(&"update.rows[0].to".to_owned()));
}
