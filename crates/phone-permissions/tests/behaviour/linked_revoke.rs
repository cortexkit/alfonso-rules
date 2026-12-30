//! What a question says about the permissions that end with the one that is revoked.

use crate::{
    links::{ACCESS, EXTRAS, github, github_list, linked, sentences},
    support::*,
};

const BOTH: [&str; 2] = ["applied"; 2];

/// Two shared rows, the second below the first.
fn shared_below(id: &str, parent: &str) -> Value {
    with(shared(id, &BOTH), json!({"ends_with_row": parent}))
}

/// The row with this subject is pressed, and each computer answers with these bytes, or not at all.
fn asks_about(all: &mut Permissions, subject: &str, answers: &[Option<&[u8]>]) -> Question {
    let row = all_rows(all)
        .into_iter()
        .find(|row| row.subject.as_str() == subject)
        .unwrap();
    for ask in all.press(&row.key) {
        let at = (0..answers.len()).find(|at| key(*at) == ask.computer);
        let came = match answers[at.unwrap()] {
            Some(body) => Came::Answer(body),
            None => Came::NoAnswer,
        };
        let _ = all.heard(ask.id, came, NOW);
    }
    question(all)
}

/// The sentences, each with the computers.
fn ends(all: &[LinkedEnd]) -> Vec<(&str, Vec<&str>)> {
    all.iter()
        .map(|one| {
            let on = one.on.iter().map(|computer| &*computer.name).collect();
            (one.row.words.as_str(), on)
        })
        .collect()
}

fn words(id: &str) -> String {
    format!("use {id} for the weather")
}

#[test]
fn revoking_the_recorded_github_access_names_its_extras_and_sends_one_call() {
    let before = github_list("before-main");
    let mut all = paired(1);
    hears(&mut all, 0, &before, NOW);
    let rows = all_rows(&all);
    let access = &rows[0];
    for ask in all.press(&access.key) {
        let _ = all.heard(ask.id, Came::Answer(&before), NOW);
    }
    let asked = question(&all);
    assert_eq!(asked.change, Change::Revoke);
    let expected = EXTRAS.map(|words| (words, vec!["studio"]));
    assert_eq!(ends(&asked.also_ends), expected);
    let keys: Vec<_> = asked.also_ends.iter().map(|one| &one.row.row).collect();
    assert_eq!(
        keys,
        rows[1..].iter().map(|row| &row.key).collect::<Vec<_>>()
    );
    assert_eq!(asked.choices.len(), 1);
    assert_eq!(asked.also_ends_for(&asked.choices[0]), asked.also_ends);

    let calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(calls.len(), 1, "the computer ends the others by itself");
    let sent: Value = serde_json::from_str(&calls[0].params).unwrap();
    let recorded = github("revoke-main");
    assert_eq!(
        sent["targets"][0]["id"],
        recorded["request"]["params"]["id"]
    );
    let reply = recorded["reply"]["result"].to_string();
    let ended = all.ended(calls[0].id, End::Answer(reply.as_bytes()));
    assert!(ended.unexpected.is_none());
    let rows = all_rows(&all);
    assert_eq!(rows.len(), 4);
    for row in &rows[1..] {
        assert_eq!(states(row), [PlaceState::Allowed], "only a list says more");
        assert!(!row.revoked);
    }
    let after = github_list("after-main");
    let _ = all.heard(ended.ask.unwrap().id, Came::Answer(&after), NOW);
    assert!(all_rows(&all).is_empty());
}

#[test]
fn revoking_a_recorded_github_extra_ends_nothing_else() {
    let before = github_list("before-extra");
    let mut all = paired(1);
    hears(&mut all, 0, &before, NOW);
    let extra = all_rows(&all)[1].clone();
    assert_eq!(extra.sentence.as_ref().unwrap().as_str(), EXTRAS[0]);
    for ask in all.press(&extra.key) {
        let _ = all.heard(ask.id, Came::Answer(&before), NOW);
    }
    let asked = question(&all);
    assert!(asked.also_ends.is_empty());
    assert!(asked.also_ends_for(&asked.choices[0]).is_empty());
    let calls = all.confirm(asked.id, &asked.choices[0]);
    let recorded = github("revoke-extra");
    let sent: Value = serde_json::from_str(&calls[0].params).unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(sent["id"], recorded["request"]["params"]["id"]);
    let reply = recorded["reply"]["result"].to_string();
    let ended = all.ended(calls[0].id, End::Answer(reply.as_bytes()));
    let after = github_list("after-extra");
    let _ = all.heard(ended.ask.unwrap().id, Came::Answer(&after), NOW);
    assert_eq!(sentences(&all_rows(&all)), [ACCESS, EXTRAS[1], EXTRAS[2]]);
}

#[test]
fn only_its_own_children_are_named_and_never_before_a_refusal_goes() {
    let list = vault(
        "v1",
        &[
            linked("a", "m"),
            row("b"),
            linked("c", "z"),
            row("m"),
            linked("x", "m"),
            row("z"),
        ],
    );
    let mut all = paired(1);
    hears(&mut all, 0, &list, NOW);
    let mut named = |subject| {
        let asked = asks_about(&mut all, subject, &[Some(&list)]);
        asked
            .also_ends
            .iter()
            .map(|one| one.row.words.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(named("key m"), [words("a"), words("x")]);
    assert_eq!(named("key z"), [words("c")]);
    assert!(named("key b").is_empty());
    assert!(named("key a").is_empty());

    let refusal = with(row("m"), json!({"effect": "deny"}));
    let list = vault("v1", &[linked("a", "m"), refusal]);
    hears(&mut all, 0, &list, NOW);
    let asked = asks_about(&mut all, "key m", &[Some(&list)]);
    assert_eq!(asked.change, Change::AllowAgain);
    assert!(asked.also_ends.is_empty());
}

#[test]
fn each_choice_names_only_what_ends_on_its_computers() {
    let mut all = paired(2);
    // One below it on both computers, one only on the second, and one that is linked only on the first.
    let first = vault(
        "v1",
        &[
            shared("m", &BOTH),
            shared_below("a", "m"),
            shared_below("c", "m"),
        ],
    );
    let second = vault(
        "v1",
        &[
            shared("m", &BOTH),
            shared_below("a", "m"),
            linked("b", "m"),
            shared("c", &BOTH),
        ],
    );
    hears(&mut all, 0, &first, NOW);
    hears(&mut all, 1, &second, NOW);
    let asked = asks_about(&mut all, "key m", &[Some(&first), Some(&second)]);
    let [everywhere, studio, mbp] = &asked.choices[..] else {
        panic!("{:?}", asked.choices);
    };
    assert_eq!(*everywhere, Choice::Everywhere);
    let (a, b, c) = (words("a"), words("b"), words("c"));
    let of_all = [
        (&*a, vec!["studio", "mbp"]),
        (&*b, vec!["mbp"]),
        (&*c, vec!["studio"]),
    ];
    assert_eq!(ends(&asked.also_ends), of_all);
    assert_eq!(ends(&asked.also_ends_for(everywhere)), of_all);
    assert_eq!(
        ends(&asked.also_ends_for(studio)),
        [(&*a, vec!["studio"]), (&*c, vec!["studio"])]
    );
    assert_eq!(
        ends(&asked.also_ends_for(mbp)),
        [(&*a, vec!["mbp"]), (&*b, vec!["mbp"])]
    );
    let calls = all.confirm(asked.id, everywhere);
    assert_eq!(
        calls.len(),
        2,
        "one for each computer, as without the links"
    );
    assert!(calls.iter().all(|call| call.params.contains(r#""id":"m""#)));
}

#[test]
fn a_computer_that_does_not_answer_is_no_part_of_what_ends() {
    let states = ["applied"; 3];
    let list = vault(
        "v1",
        &[
            shared("m", &states),
            with(shared("a", &states), json!({"ends_with_row": "m"})),
        ],
    );
    let mut all = paired(3);
    (0..3).for_each(|at| _ = hears(&mut all, at, &list, NOW));
    let asked = asks_about(&mut all, "key m", &[Some(&list), Some(&list), None]);
    let Choice::These { computers } = &asked.choices[0] else {
        panic!("{:?}", asked.choices);
    };
    assert_eq!(computers.len(), 2);
    let a = words("a");
    let there = [(&*a, vec!["studio", "mbp"])];
    assert_eq!(ends(&asked.also_ends), there);
    assert_eq!(ends(&asked.also_ends_for(&asked.choices[0])), there);
    assert_eq!(
        ends(&asked.also_ends_for(&asked.choices[2])),
        [(&*a, vec!["mbp"])]
    );
}

#[test]
fn one_call_for_all_names_only_what_ends_on_the_computers_of_the_grant() {
    let states = ["applied", "queued", "superseded"];
    let mut parent = shared("m", &states);
    parent["fleet"]["revoke_all"] = true.into();
    let list = |parent: &Value| vault("v1", &[parent.clone(), linked("a", "m")]);
    let first = list(&parent);
    parent["fleet"]["computers"][2]["state"] = "applied".into();
    let others = list(&parent);
    let mut all = paired(3);
    let lists = [&first, &others, &others];
    for (at, list) in lists.iter().enumerate() {
        hears(&mut all, at, list, NOW);
    }
    let asked = asks_about(&mut all, "key m", &lists.map(|list| Some(&list[..])));
    assert_eq!(asked.choices[0], Choice::Everywhere);
    assert_eq!(asked.fleet_targets.len(), 2);
    let on = |choice: &Choice| -> Vec<String> {
        let ends = asked.also_ends_for(choice);
        let on = ends.iter().flat_map(|end| &end.on);
        let mut on: Vec<_> = on.map(|computer| computer.name.to_string()).collect();
        on.sort();
        on
    };
    assert_eq!(on(&asked.choices[0]), ["mbp", "studio"]);
    assert_eq!(on(&asked.choices[3]), ["attic"]);
    assert_eq!(asked.also_ends.len(), 3, "three rows of one computer each");
    let calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(calls.len(), 1);
    assert!(calls[0].params.contains("all_computers"));
}

#[test]
fn a_yes_does_nothing_when_only_a_link_has_changed_since_the_question() {
    let without_link = vault("v1", &[row("m"), row("a")]);
    let with_link = vault("v1", &[row("m"), linked("a", "m")]);
    let mut all = paired(1);
    hears(&mut all, 0, &without_link, NOW);
    let first = asks_about(&mut all, "key m", &[Some(&without_link)]);
    assert!(first.also_ends.is_empty());

    assert!(hears(&mut all, 0, &with_link, NOW).list_changed);
    let second = question(&all);
    assert_eq!(second.also_ends.len(), 1);
    assert_ne!(first.id, second.id);
    assert!(all.confirm(first.id, &first.choices[0]).is_empty());
    hears(&mut all, 0, &with_link, NOW);
    assert_eq!(question(&all), second, "nothing is new");

    hears(&mut all, 0, &without_link, NOW);
    let third = question(&all);
    assert!(third.also_ends.is_empty());
    assert_ne!(second.id, third.id);
    assert!(all.confirm(second.id, &second.choices[0]).is_empty());
    assert_eq!(all.confirm(third.id, &third.choices[0]).len(), 1);
}

#[test]
fn a_yes_does_nothing_when_a_link_has_gone_on_one_of_two_computers() {
    let list = |child: Value| vault("v1", &[shared("m", &BOTH), child]);
    let linked = list(shared_below("a", "m"));
    let mut all = paired(2);
    (0..2).for_each(|at| _ = hears(&mut all, at, &linked, NOW));
    let before = asks_about(&mut all, "key m", &[Some(&linked), Some(&linked)]);
    hears(&mut all, 1, &list(shared("a", &BOTH)), NOW);
    let after = question(&all);
    assert_eq!(before.also_ends[0].row, after.also_ends[0].row);
    assert_eq!(after.also_ends[0].on.len(), 1);
    assert_ne!(before.id, after.id);
    assert!(all.confirm(before.id, &before.choices[0]).is_empty());
}

#[test]
fn a_yes_does_nothing_when_another_permission_reads_like_the_one_that_ended_with_it() {
    let child = with(shared("a", &BOTH), json!({"ends_with_row": "m"}));
    let list = |child: &Value| vault("v1", &[row("m"), child.clone()]);
    let mut all = paired(1);
    hears(&mut all, 0, &list(&child), NOW);
    let before = asks_about(&mut all, "key m", &[Some(&list(&child))]);

    // The state of the grant on another computer changes nothing about what ends on this one.
    let mut later = child.clone();
    later["fleet"]["computers"][1]["state"] = "pending".into();
    hears(&mut all, 0, &list(&later), NOW);
    assert_eq!(question(&all), before);

    // The question shows the sentence, which stays. The subject says that it's for something else.
    let other = with(later, json!({"subject_label": "something else"}));
    hears(&mut all, 0, &list(&other), NOW);
    let after = question(&all);
    assert_eq!(after.also_ends, before.also_ends);
    assert_ne!(after.id, before.id);
    assert!(all.confirm(before.id, &before.choices[0]).is_empty());
}

#[test]
fn what_its_computer_has_already_ended_is_not_named_and_the_rest_still_is() {
    let list = vault("v1", &[row("m"), linked("a", "m"), linked("b", "m")]);
    let mut all = paired(1);
    hears(&mut all, 0, &list, NOW);
    let extra = asks_about(&mut all, "key a", &[Some(&list)]);
    let calls = all.confirm(extra.id, &extra.choices[0]);
    let before = asks_about(&mut all, "key m", &[Some(&list)]);
    assert_eq!(before.also_ends.len(), 2, "nobody has confirmed it yet");

    // From here until the next whole list the rows stand without a parent. The question still warns.
    let _ = all.ended(calls[0].id, End::Answer(br#"{"outcome":"revoked"}"#));
    assert!(all_rows(&all).iter().all(|row| row.parent.is_none()));
    let after = question(&all);
    let b = words("b");
    assert_eq!(ends(&after.also_ends), [(&*b, vec!["studio"])]);
    assert_ne!(before.id, after.id);
}
