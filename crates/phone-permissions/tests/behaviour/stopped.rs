//! Permissions that don't count, because a refusal covers all of them.

use crate::support::*;

fn stopped(id: &str, by: Value) -> Value {
    with(row(id), json!({"stopped_by": by}))
}

fn refusal(id: &str) -> Value {
    with(
        held_by(id, json!({"kind": "project", "project_root": "/work/app"})),
        json!({"effect": "deny", "scope_label": format!("never {id}")}),
    )
}

fn named(all: &Permissions, subject: &str) -> Row {
    let mut rows = all_rows(all).into_iter();
    rows.find(|row| row.subject.as_str() == subject)
        .expect("the row")
}

#[test]
fn it_says_which_refusal_and_leads_to_it() {
    let mut all = one_with(&[stopped("a", json!("no")), refusal("no"), row("b")]);
    let row = named(&all, "key a");
    assert!(!row.counts);
    assert_eq!(row.offer, Offer::Revoke, "it can go like any other");
    let Some(StoppedBy::Refusal(other)) = &row.places[0].stopped_by else {
        panic!("{row:?}");
    };
    assert_eq!(other.words.as_str(), "never no");
    // The way leads to another holder.
    assert_eq!(other.holder, HolderKey::Project("/work/app".into()));
    let there = all.holder(&other.holder, NOW).rows.remove(0);
    assert_eq!((&there.key, there.counts), (&other.row, true));
    assert_eq!(there.places[0].stopped_by, None);

    // Only the other one is something that Ada can do now.
    let ada = all.page().holders.remove(0);
    assert_eq!((ada.name.as_deref(), ada.count), (Some("Ada"), 1));

    hears(&mut all, 0, &vault("v2", &[super::support::row("a")]), NOW);
    let row = only(&all);
    assert!(row.counts && row.places[0].stopped_by.is_none());
}

#[test]
fn without_that_row_or_its_id_it_is_another_rule() {
    let allows = row("yes");
    for by in [
        json!("nobody"),
        json!("yes"),
        json!(7),
        json!(""),
        json!(["no"]),
    ] {
        let all = one_with(&[stopped("a", by.clone()), allows.clone(), refusal("no")]);
        let row = named(&all, "key a");
        assert_eq!(row.places[0].stopped_by, Some(StoppedBy::Another), "{by}");
        assert!(!row.counts);
    }
    // The id belongs to its own module.
    let other = with(refusal("no"), json!({"module": "browser"}));
    let mut all = paired(1);
    let modules = [
        module("browser", &[other]),
        module("vault", &[stopped("a", json!("no"))]),
    ];
    hears(&mut all, 0, &answer("v1", &modules), NOW);
    let row = named(&all, "key a");
    assert_eq!(row.places[0].stopped_by, Some(StoppedBy::Another));
}

#[test]
fn only_a_permission_is_stopped_and_only_by_a_word_of_the_newest_list() {
    let counts = |row: Value| {
        let row = named(&one_with(&[row, refusal("no")]), "key a");
        row.counts && row.places[0].stopped_by.is_none()
    };
    assert!(counts(stopped("a", json!(null))));
    for effect in ["deny", "hold_for_review"] {
        assert!(counts(with(
            stopped("a", json!("no")),
            json!({"effect": effect})
        )));
    }
    // The newest list doesn't have it any more, and proves nothing.
    let mut all = one_with(&[stopped("a", json!("no"))]);
    let part = json!({"module": "vault", "status": "ok", "grants": [], "incomplete": true});
    hears(&mut all, 0, &answer("v2", &[part]), NOW);
    let row = only(&all);
    assert!(row.counts && row.places[0].stopped_by.is_none());
    assert_eq!(all.page().holders[0].count, 1);
}

#[test]
fn a_shared_one_counts_as_long_as_it_counts_on_one_computer() {
    let one = shared("a", &["applied"; 2]);
    let by = |id: &str| with(one.clone(), json!({"stopped_by": id}));
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v1", &[by("no"), refusal("no")]), NOW);
    // The second one hasn't said anything yet, and it may count there.
    assert!(named(&all, "key a").counts);
    hears(&mut all, 1, &vault("v1", std::slice::from_ref(&one)), NOW);
    let row = named(&all, "key a");
    assert_eq!(row.places.len(), 2, "it stays one row");
    assert!(row.places[0].stopped_by.is_some() && row.places[1].stopped_by.is_none());
    assert!(row.counts);
    assert_eq!(all.page().holders[0].count, 1);
    // The id of the refusal is another one there.
    hears(
        &mut all,
        1,
        &vault("v2", &[by("other"), refusal("other")]),
        NOW,
    );
    let row = named(&all, "key a");
    assert_eq!((row.places.len(), row.counts), (2, false));
    assert_eq!(all.page().holders[0].count, 0);
    // It counts on a computer that this phone can't ask.
    let far = with(shared("a", &["applied"; 3]), json!({"stopped_by": "no"}));
    let all = one_with(&[far, refusal("no")]);
    assert!(named(&all, "key a").counts);
}

fn pressed(all: &mut Permissions, subject: &str) -> Question {
    for ask in all.press(&named(all, subject).key) {
        let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    }
    question(all)
}

#[test]
fn the_question_names_what_counts_again_and_promises_no_question_of_the_fonso() {
    let no = with(row("no"), json!({"effect": "deny"}));
    let both = [stopped("b", json!("no")), stopped("a", json!("no"))];
    let mut all = one_with(&[both[0].clone(), both[1].clone(), no.clone(), row("c")]);
    let asked = pressed(&mut all, "key no");
    let words: Vec<&str> = asked
        .counts_again
        .iter()
        .map(|one| one.words.as_str())
        .collect();
    assert_eq!(words, ["use a for the weather", "use b for the weather"]);
    assert!(!asked.asks_again);
    // One more is another question, and a yes to the old one does nothing.
    let more = [
        both[0].clone(),
        both[1].clone(),
        no,
        stopped("c", json!("no")),
    ];
    hears(&mut all, 0, &vault("v2", &more), NOW);
    assert!(all.confirm(asked.id, &asked.choices[0]).is_empty());
    assert_eq!(question(&all).counts_again.len(), 3);

    // Without a permission that doesn't count, Ada gets no question back: she is refused.
    let mut all = one_with(&[stopped("a", json!("gone"))]);
    let asked = pressed(&mut all, "key a");
    assert!(!asked.asks_again && asked.counts_again.is_empty());
}

/// It may count again although the newest list can't be read. Nobody knows that it's gone.
#[test]
fn the_question_names_also_what_was_seen_last() {
    let no = with(row("no"), json!({"effect": "deny"}));
    let mut all = one_with(&[stopped("a", json!("no")), no.clone()]);
    let part = json!({"module": "vault", "status": "ok", "grants": [no], "incomplete": true});
    hears(&mut all, 0, &answer("v1", &[part]), NOW);
    assert_eq!(pressed(&mut all, "key no").counts_again.len(), 1);
}

#[test]
fn the_words_of_a_mail_rule_are_not_only_its_caption() {
    let rule = |id: &str, more: Value| {
        let scope = json!({
            "method": "apple_mail", "computer": MACHINES[0], "account": {"address": "ada@post.test", "mail_account_id": "m"},
            "from": ["ada@post.test"], "recipients": {"kind": "exact", "value": "press@post.test"},
        });
        let base = json!({"module": "cerebellum", "scope": "email_send", "email_scope": scope});
        with(with(row(id), base), more)
    };
    let rows = [
        rule("a", json!({"stopped_by": "no"})),
        rule("no", json!({"effect": "deny"})),
    ];
    let mut all = paired(1);
    hears(
        &mut all,
        0,
        &answer("v1", &[module("cerebellum", &rows)]),
        NOW,
    );
    let row = named(&all, "key a");
    let Some(StoppedBy::Refusal(OtherRow {
        mail: Some(Mail::Rule(rule)),
        ..
    })) = &row.places[0].stopped_by
    else {
        panic!("{row:?}");
    };
    assert_eq!(rule.to, MailTo::Address("press@post.test".into()));
    assert!(matches!(
        pressed(&mut all, "key no").counts_again[0].mail,
        Some(Mail::Rule(_))
    ));
}

/// A rule for mail that goes out from this machine.
fn mail_from(sends: usize, id: &str, more: Value) -> Value {
    let scope = json!({
        "method": "apple_mail", "computer": MACHINES[sends], "account": {"address": "ada@post.test", "mail_account_id": "m"},
        "from": ["ada@post.test"], "recipients": {"kind": "exact", "value": "press@post.test"},
    });
    let base = json!({"module": "cerebellum", "scope": "email_send", "email_scope": scope});
    with(with(row(id), base), more)
}

/// A refusal for mail from this machine, and a permission that counts again without it.
fn refused_mail(sends: usize) -> Value {
    let rows = [
        mail_from(sends, "a", json!({"stopped_by": "no"})),
        mail_from(sends, "no", json!({"effect": "deny"})),
    ];
    module("cerebellum", &rows)
}

/// A list in which a computer marks this machine as itself.
fn marks_as_itself(machine: usize) -> Value {
    let mut row = shared("itself", &["applied"; 3]);
    row["fleet"]["computers"][machine]["this_computer"] = true.into();
    module("vault", &[row])
}

/// The question "Allow again" about a rule for mail, with one that counts again. The second computer has both, and the mail goes out from
/// the machine `sends`. In its list the computer marks the machine `claims` as itself, and `bound` came with its pairing.
///
/// Returns who sends the mail by the question, by what counts again, and by the row.
fn who_sends(sends: usize, claims: usize, bound: Option<usize>) -> [Option<WhichComputer>; 3] {
    let mut all = Permissions::new();
    let machine = bound.map(|at| MACHINES[at].into());
    all.set_computers(vec![Computer {
        machine,
        ..computer(1)
    }]);
    let list = answer("v1", &[refused_mail(sends), marks_as_itself(claims)]);
    hears(&mut all, 1, &list, NOW);
    let who = |mail: &Option<Mail>| {
        let Some(Mail::Rule(rule)) = mail else {
            panic!("{mail:?}");
        };
        rule.sent_from.clone()
    };
    let by_the_row = who(&named(&all, "key no").mail);
    let asked = pressed(&mut all, "key no");
    assert_eq!(asked.change, Change::AllowAgain);
    // What several computers share has a sheet and never this question, so nothing can be missing here.
    assert_eq!(asked.elsewhere, []);
    let again = who(&asked.counts_again[0].mail);
    [who(&asked.mail), again, by_the_row]
}

fn name(from: &WhichComputer) -> Option<&str> {
    from.paired.as_ref().map(|its| &*its.name)
}

/// The mail goes out from a machine that a paired computer has marked as itself, and another paired computer has the rule. A yes would allow
/// more than the person thinks.
#[test]
fn allow_again_calls_no_machine_by_the_name_of_a_computer_that_only_claims_to_be_it() {
    // With this id from its pairing it is that machine, so the name could be seen.
    for (bound, expected) in [(Some(2), Some("mbp")), (None, None), (Some(1), None)] {
        let mut all = Permissions::new();
        let machine = bound.map(|at: usize| MACHINES[at].into());
        let liar = Computer {
            machine,
            ..computer(1)
        };
        all.set_computers(vec![computer(0), liar]);
        let list = answer("v1", &[refused_mail(2)]);
        hears(&mut all, 0, &list, NOW);
        let claims = answer("v1", &[marks_as_itself(2)]);
        hears(&mut all, 1, &claims, NOW);
        let asked = pressed(&mut all, "key no");
        assert_eq!(asked.change, Change::AllowAgain);
        for mail in [&asked.mail, &asked.counts_again[0].mail] {
            let Some(Mail::Rule(rule)) = mail else {
                panic!("{mail:?}");
            };
            let from = rule.sent_from.as_ref().expect("another computer");
            assert_eq!(name(from), expected, "{bound:?}");
        }
        // The row goes on with what the list says.
        let row = named(&all, "key no");
        let Some(Mail::Rule(rule)) = &row.mail else {
            panic!("{row:?}");
        };
        let from = rule.sent_from.as_ref().expect("another computer");
        assert_eq!(name(from), Some("mbp"));
    }
}

/// The computer that has the rule has the same id as another paired one. So it isn't certain that the mail goes out from it, and the question says
/// from which machine, without a name.
#[test]
fn allow_again_says_where_mail_goes_out_from_when_two_computers_have_that_id() {
    let mut all = Permissions::new();
    let twin = Computer {
        machine: Some(MACHINES[1].into()),
        ..computer(2)
    };
    all.set_computers(vec![computer(1), twin]);
    hears(&mut all, 1, &answer("v1", &[refused_mail(1)]), NOW);
    let asked = pressed(&mut all, "key no");
    for mail in [&asked.mail, &asked.counts_again[0].mail] {
        let Some(Mail::Rule(rule)) = mail else {
            panic!("{mail:?}");
        };
        let from = rule.sent_from.as_ref().expect("it stands there");
        assert_eq!((&from.paired, &from.name), (&None, &None));
        assert_eq!(*from.short_id, MACHINES[1][..8]);
    }
}

/// A computer that has the rule itself claims to be the machine that the mail goes out from. Then nothing would say that it's another one.
#[test]
fn allow_again_says_where_mail_goes_out_from_although_the_computer_claims_to_be_that_machine() {
    for bound in [None, Some(1)] {
        let [asked, again, by_the_row] = who_sends(2, 2, bound);
        assert_eq!(by_the_row, None, "the row believes the list");
        for from in [asked, again] {
            let from = from.expect("it stands there");
            assert_eq!(name(&from), None, "{bound:?}");
            assert_eq!(*from.short_id, MACHINES[2][..8]);
        }
    }
    // The pairing says that it's this very computer, whatever its list says.
    assert_eq!(who_sends(1, 2, Some(1))[..2], [None, None]);
    // An honest one that was paired by a code: nobody can tell, so its id stands there.
    let [asked, _, by_the_row] = who_sends(1, 1, None);
    assert_eq!(by_the_row, None);
    assert_eq!(name(&asked.expect("it stands there")), None);
}

#[test]
fn a_different_note_makes_two_rows_and_a_different_stop_one() {
    let one = shared("a", &["applied"; 2]);
    for (change, rows) in [
        (json!({"removal_note": "Mind this."}), 2),
        (json!({"stopped_by": "x"}), 1),
    ] {
        let mut all = paired(2);
        hears(&mut all, 0, &vault("v", std::slice::from_ref(&one)), NOW);
        hears(&mut all, 1, &vault("v", &[with(one.clone(), change)]), NOW);
        assert_eq!(all_rows(&all).len(), rows);
    }
}
