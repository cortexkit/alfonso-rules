//! A list in which things lie inside another: mail accounts and their mailboxes.

use phone_approval::{Line, Mark, Tap};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{Phone, SECOND, answer_of, with};

fn card(name: &str) -> Value {
    sample(&format!(
        "consent-card-picks-v3/{name}-phone-get-reply.json"
    ))["result"]
        .clone()
}

/// The marks of all rows, one sign each.
fn marks(phone: &Phone) -> String {
    let page = phone.page();
    let rows = page.sections[0].rows.iter();
    rows.map(|row| match row.mark {
        Mark::Off => '.',
        Mark::Partly => '-',
        Mark::On => 'x',
        Mark::Through => 'o',
    })
    .collect()
}

fn chosen(phone: &Phone) -> Vec<String> {
    phone.page().sections[0].chosen.clone()
}

/// The things that no longer stand for everything in them.
fn left(phone: &Phone) -> Vec<String> {
    let page = phone.page();
    let section = &page.sections[0];
    (section.section.options.iter().zip(&section.rows))
        .filter(|(_, row)| row.no_longer_follows)
        .map(|(thing, _)| thing.id.clone())
        .collect()
}

fn option<'a>(card: &'a mut Value, id: &str) -> &'a mut Value {
    let options = card["cardPicks"]["sections"][0]["options"].as_array_mut();
    let found = options.unwrap().iter_mut().find(|one| one["id"] == id);
    found.unwrap()
}

/// The same ticks as in the recording give the same answer.
#[test]
fn an_account_and_its_mailboxes_go_out_as_recorded() {
    for (name, taps, shown) in [
        ("account-and-junk", ["s1", "s4"], "xoox..."),
        ("two-mailboxes", ["s3", "s7"], "-.x..-x"),
    ] {
        let mut phone = Phone::with(&card(name));
        assert_eq!(marks(&phone), ".......", "nothing is chosen in advance");
        for tap in taps {
            phone.picks("mail", tap, true);
        }
        assert_eq!(marks(&phone), shown);
        phone.waits(SECOND);
        let mut sent = phone.taps("approve");
        if answer_of(&sent).is_none() {
            sent = phone.taps("approve");
        }
        let (_, params) = answer_of(&sent).expect("it goes out");
        let recorded = sample(&format!(
            "consent-card-picks-v3/{name}-phone-answer-request.json"
        ));
        for member in ["selections", "picksDigest", "choiceId", "elicitationId"] {
            assert_eq!(params[member], recorded["params"][member], "{name}");
        }
    }
}

#[test]
fn a_row_says_what_its_place_does_not() {
    let phone = Phone::with(&card("account-and-junk"));
    let page = phone.page();
    let section = &page.sections[0].section;
    assert!(section.has_layers());
    let rows: Vec<_> = (section.options.iter())
        .map(|thing| {
            (
                thing.title.text.as_str(),
                thing.detail.as_ref().map(|text| text.text.as_str()),
                thing.within.as_deref(),
                thing.stays_out,
                thing.more,
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("iCloud", Some("ada@example.com"), None, false, None),
            ("Inbox", None, Some("s1"), false, None),
            ("Archive", None, Some("s1"), false, None),
            ("Junk", None, Some("s1"), true, None),
            ("Trash", None, Some("s1"), true, None),
            ("Google", Some("ada@example.org"), None, false, Some(120)),
            ("Receipts", None, Some("s6"), false, None),
        ]
    );
    assert_eq!(section.options[1].label.text, "iCloud · Inbox");
}

/// A mailbox can be taken out of its account. The person has to learn that the account doesn't stand for new ones any more.
#[test]
fn a_mailbox_taken_out_of_its_account_leaves_the_others() {
    let mut phone = Phone::with(&card("account-and-junk"));
    phone.picks("mail", "s1", true);
    phone.picks("mail", "s2", false);
    assert_eq!(
        (marks(&phone).as_str(), left(&phone)),
        ("-.x....", vec!["s1".into()])
    );
    assert_eq!(chosen(&phone), ["s3"]);
    // The whole account again, and there's nothing to say about it.
    phone.picks("mail", "s1", true);
    assert_eq!((marks(&phone).as_str(), left(&phone)), ("xoo....", vec![]));
    // Everything away. A mailbox that is then ticked by itself was never part of anything.
    phone.picks("mail", "s2", false);
    phone.picks("mail", "s3", false);
    phone.picks("mail", "s2", true);
    assert_eq!((marks(&phone).as_str(), left(&phone)), ("-x.....", vec![]));
}

/// A tap says what the person wants. So the same one twice counts once, also in an account.
#[test]
fn a_tap_that_comes_twice_counts_once() {
    let mut phone = Phone::with(&card("account-and-junk"));
    for _ in 0..2 {
        phone.picks("mail", "s1", true);
        assert_eq!(marks(&phone), "xoo....");
    }
    for _ in 0..2 {
        phone.picks("mail", "s3", false);
        assert_eq!(marks(&phone), "-x.....");
    }
    // It's covered already, so there's nothing to tick.
    phone.picks("mail", "s1", true);
    phone.picks("mail", "s3", true);
    assert_eq!(marks(&phone), "xoo....");
}

type Change = fn(&mut Value);

/// Then each row says everything by itself, and a tick means that one thing.
#[test]
fn a_list_whose_layers_are_not_clear_is_flat() {
    let changes: [(&str, Change); 9] = [
        ("in nothing", |card| option(card, "s2")["in"] = json!("s9")),
        ("in a mailbox", |card| {
            option(card, "s3")["in"] = json!("s2")
        }),
        ("not after its own", |card| {
            option(card, "s7")["in"] = json!("s1")
        }),
        ("not an id", |card| option(card, "s2")["in"] = json!(1)),
        ("a name that isn't one", |card| {
            option(card, "s2")["name"] = json!(3)
        }),
        ("a blank name", |card| {
            option(card, "s2")["name"] = json!(" ")
        }),
        ("out of nothing", |card| {
            option(card, "s6")["staysOut"] = json!(true)
        }),
        ("perhaps out", |card| {
            option(card, "s4")["staysOut"] = json!("yes")
        }),
        ("more of a mailbox", |card| {
            option(card, "s2")["more"] = json!(2)
        }),
    ];
    for (what, change) in changes {
        let mut phone = Phone::with(&with(card("account-and-junk"), change));
        phone.picks("mail", "s1", true);
        assert_eq!(marks(&phone), "x......", "{what}");
        let page = phone.page();
        let section = &page.sections[0].section;
        assert!(!section.has_layers(), "{what}");
        for thing in &section.options {
            assert_eq!((&thing.title, thing.more), (&thing.label, None), "{what}");
        }
        assert!(phone.offer("approve").is_ready, "{what}: still answerable");
    }
}

/// Without any mailbox in the list, the account's own label says what it means.
#[test]
fn an_account_without_a_listed_mailbox_keeps_its_label() {
    let alone = with(card("account-and-junk"), |card| {
        let section = &mut card["cardPicks"]["sections"][0];
        let options = section["options"].as_array_mut().unwrap();
        options.retain(|one| one.get("in").is_none());
        section["max"] = json!(2);
    });
    let phone = Phone::with(&alone);
    let page = phone.page();
    let options = &page.sections[0].section.options;
    assert_eq!(options[1].title.text, "Google · all mailboxes");
    assert_eq!(options[1].more, Some(120));
}

#[test]
fn a_full_list_says_which_rows_are_closed() {
    let few = with(card("account-and-junk"), |card| {
        card["cardPicks"]["sections"][0]["max"] = json!(2);
    });
    let mut phone = Phone::with(&few);
    phone.picks("mail", "s2", true);
    phone.picks("mail", "s4", true);
    let page = phone.page();
    let can: Vec<bool> = page.sections[0]
        .rows
        .iter()
        .map(|row| row.can_change)
        .collect();
    // The whole account takes the place of its inbox, so it still fits.
    assert_eq!(can, [true, true, false, true, false, false, false]);
    phone.picks("mail", "s7", true);
    assert_eq!(chosen(&phone), ["s2", "s4"]);
}

/// A new mailbox comes along with its account, so the person has to look again.
#[test]
fn a_new_mailbox_in_a_ticked_account_is_a_change() {
    let before = card("account-and-junk");
    let after = with(before.clone(), |card| {
        card["picksDigest"] = json!("mail example 2");
        let options = card["cardPicks"]["sections"][0]["options"].as_array_mut();
        let new = json!({"id": "s8", "in": "s1", "label": "iCloud · Bank", "name": "Bank"});
        options.unwrap().insert(1, new);
    });
    let mut phone = Phone::with(&before);
    phone.picks("mail", "s1", true);
    let page = phone.page();
    let old_tap = Tap {
        version: page.version,
        choices: page.choices,
        option: "approve".to_owned(),
    };
    phone.hears(&after);
    assert_eq!(phone.page().line, Some(Line::Changed));
    assert_eq!(marks(&phone), "xooo....");
    let sent = phone.does(phone_approval::Event::Tap(old_tap));
    assert_eq!(answer_of(&sent), None);
}
