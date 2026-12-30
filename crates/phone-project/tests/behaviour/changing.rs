//! From a choice to its end, one thing at a time. The app tests delivery through its durable queue.

use crate::support::*;

#[test]
fn before_the_yes_the_person_reads_what_a_change_means() {
    // The project follows the default, so another kind brings another pack.
    let mut phone = Phone::with(None, None);
    let mut meaning = |wish: &Wish| gist(&phone.chooses(wish).meaning);
    let uses = |name, from, outside| Gist::Uses(pack_id(name, "1.0.0"), from, outside);
    assert_eq!(
        meaning(&kind(MAPS)),
        uses(MAPS_PACK, Origin::KindDefault, Outside::Memories(3))
    );
    assert_eq!(meaning(&kind(SEA)), Gist::StopsSaving(9));

    let mut phone = Phone::with(Some(MAPS), None);
    let mut meaning = |wish: &Wish| gist(&phone.chooses(wish).meaning);
    assert_eq!(
        meaning(&Wish::Kind(None)),
        uses(BUILT_IN, Origin::BuiltIn, Outside::Memories(1))
    );
    // None is a number, too, and it's another thing than one that can't be read.
    assert_eq!(
        meaning(&pack(ALL_PACK)),
        uses(ALL_PACK, Origin::Chosen, Outside::None)
    );

    // With a pack of its own only the kind changes, and nobody has to be asked.
    let mut phone = Phone::with(Some(MAPS), Some(ALL_PACK));
    let todo = phone.page.choose(&kind(SEA));
    assert_eq!(todo, Todo::default());
    let question = phone.chooses(&kind(SEA));
    assert_eq!(
        gist(&question.meaning),
        Gist::Stays(pack_id(ALL_PACK, "1.0.0"))
    );
    let question = phone.chooses(&Wish::DefaultPack);
    assert_eq!(
        gist(&question.meaning),
        uses(MAPS_PACK, Origin::KindDefault, Outside::Memories(3))
    );
}

#[test]
fn what_cannot_be_counted_is_no_zero() {
    let mut phone = Phone::with(Some(MAPS), None);
    phone.computer.counts = false;
    let question = phone.chooses(&pack(ALL_PACK));
    let unknown = Gist::Uses(
        pack_id(ALL_PACK, "1.0.0"),
        Origin::Chosen,
        Outside::CantRead,
    );
    assert_eq!(gist(&question.meaning), unknown);
    // Whether anything will be saved then can't be said either.
    let question = phone.chooses(&kind(SEA));
    assert_eq!(gist(&question.meaning), Gist::NotKnown);
}

/// An older computer doesn't know a preview for a kind, and it's never asked in other words: those would be about another change.
#[test]
fn a_kind_can_be_changed_when_nobody_knows_what_it_means_and_a_pack_cannot() {
    for came in [Came::NoAnswer, Came::Refused("invalid_params")] {
        let mut phone = Phone::with(None, None);
        let todo = phone.page.choose(&kind(MAPS));
        let [ask] = &todo.asks[..] else {
            panic!("one question");
        };
        assert_eq!(
            ask.params,
            r#"{"project_id":"pj-atlas","domain":"@example/maps"}"#
        );
        assert_eq!(phone.page.heard(ask.id, came), Todo::default());
        let Some(Step::Ask(question)) = phone.page.page().step else {
            panic!("a question");
        };
        assert_eq!(question.meaning, Meaning::NotKnown);

        let mut phone = Phone::with(Some(MAPS), None);
        let todo = phone.page.choose(&pack(ALL_PACK));
        let _ = phone.page.heard(todo.asks[0].id, came);
        assert!(matches!(
            phone.page.page().step,
            Some(Step::CantCheck(Subject::Pack(_)))
        ));
        // "Check again" is the same choice.
        phone.chooses(&pack(ALL_PACK));
    }
    // A computer without any preview.
    let mut phone = Phone::with(None, None);
    phone.page.set_offers(Offers {
        preview: false,
        ..ALL
    });
    assert_eq!(phone.chooses(&kind(MAPS)).meaning, Meaning::NotKnown);
}

/// An answer that contradicts itself says nothing about the change. A yes to it would be one to anything.
#[test]
fn a_preview_that_is_about_something_else_is_no_answer() {
    let good = json!({
        "project_id": PROJECT, "current_pack": null, "affected": 3,
        "target_pack": {"name": ALL_PACK, "version": "1.0.0"},
    });
    let step = |change: &dyn Fn(&mut Value)| {
        let mut phone = Phone::with(Some(MAPS), None);
        let mut answer = good.clone();
        change(&mut answer);
        let todo = phone.page.choose(&pack(ALL_PACK));
        let next = hears(&mut phone.page, todo.asks[0].id, &Ok(answer));
        (phone.page.page().step.expect("a step"), next)
    };
    assert!(matches!(step(&|_| {}).0, Step::Ask(_)));
    let breaks: [&dyn Fn(&mut Value); 10] = [
        &|it| it["project_id"] = "pj-notes".into(),
        &|it| drop(it.as_object_mut().unwrap().remove("current_pack")),
        &|it| drop(it.as_object_mut().unwrap().remove("target_pack")),
        &|it| it["target_pack"] = Value::Null,
        &|it| it["target_pack"]["version"] = "0.9.0".into(),
        &|it| it["target_pack"] = json!({"name": ALL_PACK}),
        &|it| it["affected"] = (-1).into(),
        &|it| it["affected"] = "3".into(),
        &|it| drop(it.as_object_mut().unwrap().remove("affected")),
        &|it| it["count_unavailable"] = json!({"reason": "timeout"}),
    ];
    for (at, change) in breaks.iter().enumerate() {
        let (step, next) = step(change);
        assert!(matches!(step, Step::CantCheck(_)), "{at}: {step:?}");
        assert!(next.unexpected.is_some(), "{at}");
    }
    // Somebody has chosen another pack meanwhile. That's no broken answer.
    let (step, next) =
        step(&|it| it["current_pack"] = json!({"name": BUILT_IN, "version": "1.0.0"}));
    assert!(matches!(
        step,
        Step::Ended {
            ending: Ending::Changed,
            ..
        }
    ));
    assert_eq!((next.asks.len(), next.unexpected), (5, None));
}

/// The computer would take the choice back all the same, and the project would save nothing any more without anybody saying it.
#[test]
fn there_is_no_yes_to_a_default_that_the_computer_cannot_name() {
    for (kind, counts) in [(Some(SEA), true), (Some(MAPS), false)] {
        let mut phone = Phone::with(kind, Some(ALL_PACK));
        phone.computer.counts = counts;
        let todo = phone.page.choose(&Wish::DefaultPack);
        phone.settles(todo);
        assert_eq!(phone.page.page().step, Some(Step::NoReplacement));
    }
}

#[test]
fn another_choice_drops_the_first_one() {
    let mut phone = Phone::with(None, None);
    let first = phone.page.choose(&kind(MAPS));
    let second = phone.page.choose(&kind(SEA));
    // The answer to the first one comes last.
    phone.settles(second);
    let step = phone.page.page().step;
    phone.settles(first);
    assert_eq!(phone.page.page().step, step);
    let Some(Step::Ask(question)) = step else {
        panic!("a question");
    };
    assert_eq!(question.subject.wish(), kind(SEA));

    // Confirming the first question changes nothing.
    let old = question.id;
    phone.chooses(&kind(MAPS));
    assert_eq!(phone.page.confirm(old), Todo::default());
}

#[test]
fn what_is_so_already_or_is_not_offered_cannot_be_chosen() {
    let mut phone = Phone::with(Some(MAPS), None);
    for wish in [
        kind(MAPS),
        Wish::DefaultPack,
        kind("@example/unknown"),
        pack("@example/unknown"),
        Wish::Pack(pack_id(ALL_PACK, "0.9.0")),
    ] {
        assert_eq!(phone.page.choose(&wish), Todo::default(), "{wish:?}");
        assert_eq!(phone.page.page().step, None);
    }
}

/// The question was about a project that was changed on another device, so there's nothing left to say yes to.
#[test]
fn a_question_ends_with_the_state_that_it_was_about() {
    for theirs in [stand(Some(SEA), None), stand(None, Some(BUILT_IN))] {
        let mut phone = Phone::with(None, None);
        let question = phone.chooses(&kind(MAPS));
        phone.computer.becomes(theirs);
        phone.reads();
        assert_eq!(phone.ending(), Ending::Changed);
        assert_eq!(phone.page.confirm(question.id), Todo::default());
    }
}

#[test]
fn a_yes_reads_the_project_once_more_and_goes_only_if_it_is_the_same() {
    let wish = pack(ALL_PACK);
    let mut phone = Phone::with(Some(MAPS), None);
    let call = phone.goes(&wish);
    assert_eq!(call.change, Change::Pack(pack_id(ALL_PACK, "1.0.0")));
    assert!(matches!(phone.page.page().step, Some(Step::Sending(_))));

    for theirs in [stand(None, None), stand(Some(MAPS), Some(BUILT_IN))] {
        let mut phone = Phone::with(Some(MAPS), None);
        let question = phone.chooses(&wish);
        let todo = phone.page.confirm(question.id);
        phone.computer.becomes(theirs);
        assert_eq!(phone.settles(todo), None);
        assert_eq!(phone.ending(), Ending::Changed);
    }

    // Without an answer nobody can compare, so nothing goes.
    let mut phone = Phone::with(Some(MAPS), None);
    let question = phone.chooses(&wish);
    for ask in phone.page.confirm(question.id).asks {
        assert_eq!(phone.page.heard(ask.id, Came::NoAnswer).call, None);
    }
    assert_eq!(phone.ending(), Ending::NotSent);
}

/// A reading that was under way before the yes may be from before a change of somebody else.
#[test]
fn only_a_reading_from_after_the_yes_counts_for_it() {
    let mut phone = Phone::with(Some(MAPS), None);
    let question = phone.chooses(&pack(ALL_PACK));
    let old = phone.page.read();
    let new = phone.page.confirm(question.id);
    assert_eq!(phone.settles(old), None);
    assert!(phone.settles(new).is_some());
}

#[test]
fn while_a_change_is_on_its_way_nothing_else_can_be_chosen() {
    let mut phone = Phone::with(Some(MAPS), None);
    let call = phone.goes(&pack(ALL_PACK));
    let step = phone.page.page().step;
    assert_eq!(phone.page.choose(&kind(SEA)), Todo::default());
    // The sheet can be closed, and the change goes on.
    phone.page.dismiss();
    assert_eq!(phone.page.page().step, step);
    phone.is_saved(&call);
    assert_eq!(phone.ending(), Ending::Saved);
    phone.page.dismiss();
    assert_eq!(phone.page.page().step, None);
}

#[test]
fn a_saved_change_stands_on_the_page_at_once_and_is_read_again() {
    let mut phone = Phone::with(Some(MAPS), None);
    let call = phone.goes(&kind(SEA));
    let late = phone.page.read();
    let answer = json!({"project_id": PROJECT, "domain": SEA, "noop": false, "generation": 7});
    let todo = (phone.page).ended(call.id, End::Answer(answer.to_string().as_bytes()));
    let kind_now = || Fact::Is {
        value: Some(SEA.to_owned()),
    };
    let shown = |phone: &Phone| match phone.page.page().kind {
        Fact::Is { value: kind } => Fact::Is {
            value: kind.map(|kind| kind.id.to_string()),
        },
        _ => Fact::Reading,
    };
    assert_eq!(shown(&phone), kind_now());
    // What was asked for before the end still has the kind from before.
    phone.settles(late);
    assert_eq!(shown(&phone), kind_now());
    // The next reading decides, whatever the answer has said.
    phone.settles(todo);
    let Fact::Is { value: Some(kind) } = phone.page.page().kind else {
        panic!("it's read");
    };
    assert_eq!(&*kind.id, MAPS);
}

#[test]
fn each_refusal_changes_nothing_and_says_why() {
    let endings = [
        ("operator_declined", Ending::Declined),
        ("operator_approval_stale", Ending::Changed),
        ("pin_conflict", Ending::Changed),
        (
            "project_unknown",
            refused(Refusal::ProjectGone, "project_unknown"),
        ),
        (
            "operator_presence_unavailable",
            refused(Refusal::CantVerify, "operator_presence_unavailable"),
        ),
        (
            "operator_confirmation_busy",
            refused(Refusal::VerifyingAnother, "operator_confirmation_busy"),
        ),
        (
            "write_not_permitted",
            refused(Refusal::NotAllowed, "write_not_permitted"),
        ),
        ("a_new_code", refused(Refusal::Other, "a_new_code")),
        (
            "A sentence about /Users/ada",
            Ending::Refused {
                why: Refusal::Other,
                code: None,
            },
        ),
    ];
    for (code, ending) in endings {
        let mut phone = Phone::with(Some(MAPS), None);
        let call = phone.goes(&pack(ALL_PACK));
        let todo = phone.page.ended(call.id, End::Refused(code));
        // Nothing is chosen any more, and the page is read anew.
        let expected = if ending == Ending::Declined { 2 } else { 5 };
        assert_eq!(todo.asks.len(), expected, "{code}");
        assert_eq!(phone.settles(todo), None);
        assert_eq!(phone.ending(), ending, "{code}");
        assert_eq!(phone.page.page().back, None);
    }
    let mut phone = Phone::with(Some(MAPS), None);
    let call = phone.goes(&pack(ALL_PACK));
    let todo = phone.page.ended(call.id, End::NotSent);
    phone.settles(todo);
    assert_eq!(phone.ending(), Ending::NotSent);
}

/// The project itself says what became of a change without an answer. It never goes a second time.
#[test]
fn after_a_lost_answer_the_project_is_read() {
    let lost = |theirs: Option<Stand>| {
        let mut phone = Phone::with(Some(MAPS), None);
        let call = phone.goes(&kind(SEA));
        if let Some(theirs) = theirs {
            phone.computer.becomes(theirs);
        }
        let todo = phone.page.ended(call.id, End::NotKnown);
        let looks = |phone: &Phone| match phone.page.page().step {
            Some(Step::NotKnown { is_looking, .. }) => Some(is_looking),
            _ => None,
        };
        assert_eq!(looks(&phone), Some(true));
        assert_eq!(phone.settles(todo), None);
        (looks(&phone), phone, call)
    };
    let (looks, phone, _) = lost(Some(stand(Some(SEA), None)));
    assert_eq!(looks, None);
    assert_eq!(phone.ending(), Ending::Saved);
    assert!(phone.page.page().back.is_some());

    let (_, phone, _) = lost(Some(stand(None, None)));
    assert_eq!(phone.ending(), Ending::Changed);

    // As before isn't "not saved": the computer may still be asking who is there. "Check status" looks again.
    let (looks, mut phone, _) = lost(None);
    assert_eq!(looks, Some(false));
    let todo = phone.page.check_status();
    assert_eq!(todo.asks.len(), 2);
    phone.settles(todo);
    assert!(matches!(
        phone.page.page().step,
        Some(Step::NotKnown { .. })
    ));
    phone.computer.becomes(stand(Some(SEA), None));
    let todo = phone.page.check_status();
    phone.settles(todo);
    assert_eq!(phone.ending(), Ending::Saved);

    // Somebody has found out after all.
    let (_, mut phone, call) = lost(None);
    let todo = phone.page.ended(call.id, End::Refused("operator_declined"));
    phone.settles(todo);
    assert_eq!(phone.ending(), Ending::Declined);

    // The person can also choose anew.
    let (_, mut phone, call) = lost(None);
    phone.chooses(&kind(SKY));
    assert_eq!(
        phone.page.ended(call.id, End::Refused("operator_declined")),
        Todo::default()
    );
}

/// It's neither a yes nor a no, so the project has to say it.
#[test]
fn an_answer_about_another_change_is_no_yes() {
    for answer in [
        json!({"project_id": PROJECT, "domain": MAPS, "noop": false}),
        json!({"project_id": PROJECT, "noop": false}),
        json!({"project_id": PROJECT, "domain": SEA}),
        json!({"project_id": "pj-notes", "domain": SEA, "noop": false}),
        json!([]),
    ] {
        let mut phone = Phone::with(Some(MAPS), None);
        let call = phone.goes(&kind(SEA));
        let todo = (phone.page).ended(call.id, End::Answer(answer.to_string().as_bytes()));
        assert!(todo.unexpected.is_some(), "{answer}");
        assert!(matches!(
            phone.page.page().step,
            Some(Step::NotKnown { .. })
        ));
        assert_eq!(todo.asks.len(), 2);
    }
}

fn back(phone: &Phone) -> Option<Wish> {
    phone.page.page().back.map(|subject| subject.wish())
}

#[test]
fn a_change_can_be_taken_back_with_a_question_of_its_own() {
    let mut phone = Phone::with(Some(MAPS), Some(ALL_PACK));
    assert_eq!(back(&phone), None);
    phone.changes(&Wish::DefaultPack);
    assert_eq!(back(&phone), Some(pack(ALL_PACK)));
    phone.changes(&pack(ALL_PACK));
    assert_eq!(back(&phone), Some(Wish::DefaultPack));
    phone.changes(&kind(SEA));
    assert_eq!(back(&phone), Some(kind(MAPS)));
    phone.changes(&Wish::Kind(None));
    assert_eq!(back(&phone), Some(kind(SEA)));
}

/// Somebody else has changed it since. Going back would undo that.
#[test]
fn there_is_no_way_back_after_a_change_of_somebody_else() {
    let mut phone = Phone::with(Some(MAPS), Some(ALL_PACK));
    phone.changes(&Wish::DefaultPack);
    phone.computer.becomes(stand(Some(MAPS), Some(BUILT_IN)));
    phone.reads();
    assert_eq!(back(&phone), None);
    phone.computer.becomes(stand(Some(MAPS), None));
    phone.reads();
    assert_eq!(back(&phone), None);
}

/// A pack is chosen by its name, and the computer updates it by itself.
#[test]
fn the_way_back_leads_to_the_version_of_today() {
    let mut phone = Phone::with(Some(MAPS), Some(ALL_PACK));
    phone.changes(&Wish::DefaultPack);
    phone.computer.installed.insert(ALL_PACK, 4);
    phone.reads();
    assert_eq!(back(&phone), Some(Wish::Pack(pack_id(ALL_PACK, "1.4.0"))));
}

/// Another device had done the same a moment before, so nothing of this page can be taken back.
#[test]
fn a_change_that_changed_nothing_has_no_way_back() {
    let mut phone = Phone::with(Some(MAPS), None);
    let call = phone.goes(&pack(ALL_PACK));
    phone.computer.becomes(stand(Some(MAPS), Some(ALL_PACK)));
    let (operation, params) = request(&call.change, "a key");
    let reply = phone
        .computer
        .arrives(operation, &params)
        .expect("it asks nobody");
    let reply = reply.expect("it's so already").to_string();
    let todo = phone.page.ended(call.id, End::Answer(reply.as_bytes()));
    phone.settles(todo);
    assert_eq!(phone.ending(), Ending::Saved);
    assert_eq!(back(&phone), None);
}

#[test]
fn nothing_else_can_be_chosen_while_a_yes_is_on_its_way() {
    let mut phone = Phone::with(Some(MAPS), None);
    let may_choose = |phone: &Phone| phone.page.page().may_choose;
    let question = phone.chooses(&kind(SEA));
    assert!(may_choose(&phone));
    let todo = phone.page.confirm(question.id);
    assert!(!may_choose(&phone), "it's being compared");
    assert_eq!(phone.page.choose(&kind(SKY)), Todo::default());
    let call = phone.settles(todo).expect("it goes out");
    assert!(!may_choose(&phone), "it's sent");
    assert_eq!(phone.page.choose(&kind(SKY)), Todo::default());
    phone.is_saved(&call);
    assert!(may_choose(&phone));
    phone.chooses(&kind(SKY));
}
