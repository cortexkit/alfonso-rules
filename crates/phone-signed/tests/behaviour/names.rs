//! Whose name is believed. Only ids are signed. The names beside them come from the computer that has sent the card, and somebody can
//! have taken it over: then it calls one Fonso like another, or a strange computer like one of the person's own.

use cingulate_grant::{Name, Names};
use phone_signed::{ChoiceGrant, Facts, Holder, Named, OwnFonso, OwnName, Place, Reading, read};
use serde_json::{Value, json, value::to_raw_value};

use crate::choices::{anna, behind_options, card, grant, texts, with};
use crate::support::{
    FILED, MINUTE, canonical, encode, permission_card, record_for, served, signed,
};

const MAPLE: &str = "agent-maple";

fn name(name: &str) -> Name {
    Name {
        name: name.to_owned(),
        // A computer can write what it likes here, too.
        source: "this phone".to_owned(),
    }
}

/// A phone that knows these Fonsos and computers by itself.
fn knows(fonsos: &[(&str, &str)], computers: &[(&str, &str)]) -> Place {
    Place {
        own_fonsos: (fonsos.iter())
            .map(|(id, name)| OwnFonso {
                agent_id: (*id).to_owned(),
                name: (*name).to_owned(),
            })
            .collect(),
        own_names: (computers.iter())
            .map(|(id, name)| OwnName {
                machine_id: (*id).to_owned(),
                name: (*name).to_owned(),
            })
            .collect(),
        ..Place::default()
    }
}

fn of_maple() -> Value {
    with(anna(), |its| {
        its["rows"][0]["holder"]["agent_id"] = MAPLE.into();
    })
}

/// This permission behind an option of an ordinary card, with these names from its computer.
fn behind_an_option(payload: &Value, names: &Names, place: &Place) -> ChoiceGrant {
    let payload = canonical(payload);
    let record = record_for(&payload, FILED, FILED + 10 * MINUTE);
    let grant = served(&encode(&record), &encode(&payload), names);
    behind_options(&card(grant), place).remove(0).1.unwrap()
}

/// The holder of the same permission on a card that is signed as a whole.
fn on_a_signed_card(payload: &Value, names: &Names, place: &Place) -> Holder {
    let payload = canonical(payload);
    let record = record_for(&payload, FILED, FILED + 10 * MINUTE);
    let card = permission_card(&record, &payload, names);
    let Reading::Here(card) = read(&to_raw_value(&card).unwrap(), place) else {
        panic!("it's there")
    };
    assert_eq!(card.only_no(), []);
    match card.facts() {
        Some(Facts::Permission(permission)) => permission.rows[0].holder.clone(),
        other => panic!("{other:?}"),
    }
}

fn is(named: &Named, name: Option<&str>, by_this_phone: bool) {
    assert_eq!(named.name.as_deref(), name);
    assert_eq!(named.named_by == "this phone", by_this_phone, "{named:?}");
}

#[test]
fn a_fonso_is_named_by_this_phone_or_with_its_id() {
    let cedar = ("agent-cedar", "Cedar");
    // What the card calls this Fonso, whom the phone knows, how the sentence begins, the name in the facts, and whether it's enough.
    for (says, fonsos, begins, called, is_enough) in [
        (
            Some("Cedar"),
            &[cedar, (MAPLE, "Maple")][..],
            "Maple",
            Some("Maple"),
            true,
        ),
        (None, &[(MAPLE, "Maple")], "Maple", Some("Maple"), true),
        (
            Some("Cedar"),
            &[cedar],
            "Cedar ‹agent-maple›",
            Some("Cedar"),
            false,
        ),
        (
            Some("Maple"),
            &[],
            "Maple ‹agent-maple›",
            Some("Maple"),
            false,
        ),
        (None, &[cedar], "agent-maple", None, false),
        // Two that this phone knows are called alike. One of them can be the invention of a computer that was taken over.
        (
            None,
            &[(MAPLE, "Maple"), ("agent-other", "maple")],
            "Maple ‹agent-maple›",
            Some("Maple"),
            false,
        ),
        // The name brings the id of another one along. Two ids behind each other would say nothing.
        (
            Some("Cedar ‹agent-cedar›"),
            &[cedar],
            "agent-maple",
            Some("Cedar ‹agent-cedar›"),
            false,
        ),
        // A name of this phone that can't be read is none.
        (
            Some("Cedar"),
            &[(MAPLE, "\u{200b}")],
            "Cedar ‹agent-maple›",
            Some("Cedar"),
            false,
        ),
    ] {
        let mut names = Names::default();
        names
            .agents
            .extend(says.map(|says| (MAPLE.to_owned(), name(says))));
        let place = knows(fonsos, &[]);
        let grant = behind_an_option(&of_maple(), &names, &place);
        let holder = &grant.permission().rows[0].holder;
        assert_eq!(*holder, on_a_signed_card(&of_maple(), &names, &place));
        let Holder::Fonso { name: named, .. } = holder else {
            panic!("a Fonso")
        };
        assert_eq!(named.id, MAPLE);
        assert_eq!(named.needs_id, !is_enough, "{begins}");
        is(named, called, called == Some("Maple") && !fonsos.is_empty());
        assert_eq!(
            texts(&grant)[0].split_once(" may ").unwrap().0,
            begins,
            "{says:?} {fonsos:?}"
        );
        // Whoever asks stands above every card by the same rule.
        let asks = place.fonso(MAPLE, says);
        assert_eq!((&asks.name, asks.needs_id), (&named.name, named.needs_id));
    }
}

#[test]
fn a_computer_that_this_phone_is_not_paired_with_always_shows_its_id() {
    let (first, other) = ("10".repeat(16), "20".repeat(16));
    let mut names = Names::default();
    names.computers.insert(first.clone(), name("Studio"));
    let computer = |computers: &[(&str, &str)]| {
        let grant = behind_an_option(&anna(), &names, &knows(&[], computers));
        let computer = grant.permission().computers[0].clone();
        (computer.name.unwrap(), computer.needs_id)
    };
    // Its name is unlike all others on the card, and still nobody knows that it's true.
    assert_eq!(computer(&[]), ("Studio".to_owned(), true));
    assert_eq!(computer(&[(&other, "Studio")]), ("Studio".to_owned(), true));
    assert_eq!(
        computer(&[(&first, "workshop")]),
        ("workshop".to_owned(), false)
    );
    assert_eq!(
        computer(&[(&first, "workshop"), (&other, "Workshop")]),
        ("workshop".to_owned(), true)
    );
}

/// One of the two may have taken the id of the other. Neither this phone's names nor one from the card may stand there: whoever has sent the card can
/// be one of them.
#[test]
fn a_machine_that_two_paired_computers_claim_has_no_name() {
    let (first, other) = ("10".repeat(16), "20".repeat(16));
    let mut names = Names::default();
    names.computers.insert(first.clone(), name("Studio"));
    let two = [
        (&*first, "workshop"),
        (&*first, "garage"),
        (&*other, "attic"),
    ];
    let grant = behind_an_option(&anna(), &names, &knows(&[], &two));
    let computers = &grant.permission().computers;
    let [shared, alone] = &computers[..] else {
        panic!("{computers:?}")
    };
    assert_eq!((&shared.name, &*shared.named_by), (&None, ""));
    assert_eq!(shared.machine_id, first);
    assert!(shared.needs_id && !shared.short_id.is_empty());
    assert_eq!(alone.name.as_deref(), Some("attic"));
}

#[test]
fn a_project_always_shows_its_folder_and_a_package_its_real_name() {
    let mut names = Names::default();
    names
        .projects
        .insert("/work/demo".to_owned(), name("My notes"));
    names
        .packages
        .insert("@example/tool".to_owned(), name("Calendar"));
    let place = knows(&[], &[]);
    let project = with(anna(), |its| {
        its["rows"][0]["holder"] = json!({"kind": "project", "project_root": "/work/demo"});
    });
    let grant = behind_an_option(&project, &names, &place);
    assert_eq!(
        texts(&grant),
        ["Everybody in My notes ‹/work/demo› may send email with Gmail to anna@example.com."]
            .map(|text| text.replace("with Gmail", "with @example/plugin-gmail"))
    );
    let Holder::Project(named) = &grant.permission().rows[0].holder else {
        panic!("a project")
    };
    is(named, Some("My notes"), false);
    assert!(named.needs_id && named.id == "/work/demo");

    let package = with(anna(), |its| {
        its["rows"][0]["holder"] = json!({"kind": "package", "name": "@example/tool"});
    });
    let Holder::Package(named) = on_a_signed_card(&package, &names, &place) else {
        panic!("a package")
    };
    assert!(named.needs_id && named.id == "@example/tool");
}

/// A sentence is cut after 400 characters. The id must not get lost with that.
#[test]
fn an_id_that_a_long_sentence_cuts_off_stands_below_it() {
    let mut names = Names::default();
    names
        .agents
        .insert(MAPLE.to_owned(), name(&"Cedar ".repeat(60)));
    let grant = behind_an_option(&of_maple(), &names, &knows(&[], &[]));
    let line = &grant.lines()[0];
    assert!(!line.text.contains(MAPLE), "{}", line.text);
    assert_eq!(line.leaves_out, [MAPLE]);
}

/// An answer names an option by its id. With one id for two of them nobody could say what it allows.
#[test]
fn two_options_with_one_id_mean_nothing() {
    let twice = with(card(grant(&anna())), |its| {
        let options = its["options"].as_array_mut().unwrap();
        let mut other = options[0].clone();
        other["id"] = "always".into();
        options.push(other);
    });
    assert_eq!(behind_options(&twice, &knows(&[], &[])), []);

    let payload = canonical(&anna());
    let record = record_for(&payload, FILED, FILED + 10 * MINUTE);
    let whole = permission_card(&record, &payload, &Names::default());
    let no = signed(&whole).decline().unwrap()["choiceId"].clone();
    let twice = with(whole, |its| {
        let options = its["options"].as_array_mut().unwrap();
        options.push(json!({"id": no, "label": "Allow", "effect": "grant"}));
    });
    assert!(signed(&twice).decline().is_none());
}

// ---- Where a name is found ----

/// The names that a card with this in the place of the drawn one gives to the holder, the subject and the first computer.
fn found(drawn: Option<Value>) -> [Option<String>; 3] {
    let two = with(anna(), |its| {
        let mut other = its["rows"][0].clone();
        other["resource"] =
            json!({"kind": "email", "key": "exact:bo@example.com", "label": "bo@example.com"});
        its["rows"].as_array_mut().unwrap().push(other);
    });
    let mut grant = grant(&two);
    grant.as_object_mut().unwrap().remove("card");
    if let Some(drawn) = drawn {
        grant["card"] = drawn;
    }
    let grant = behind_options(&card(grant), &knows(&[], &[]))
        .remove(0)
        .1
        .unwrap();
    let permission = grant.permission();
    let row = &permission.rows[0];
    let Holder::Fonso { name, .. } = &row.holder else {
        panic!("a Fonso")
    };
    assert_eq!(texts(&grant).len(), 2);
    [
        name.name.clone(),
        row.subject.name.name.clone(),
        permission.computers[0].name.clone(),
    ]
}

/// A name counts only for the id beside it, wherever that stands. Then a card that another version of the computer has drawn can be
/// allowed like any other, and none can put a name to an id that it doesn't belong to.
#[test]
fn a_name_is_found_by_the_id_beside_it() {
    let named = |id: &str, name: &str| json!({"id": id, "name": name, "name_source": "guard"});
    let row = |holder: Value, subject: Value| json!({"holder": holder, "subject": subject});
    let (cedar, marble) = (
        named("agent-cedar", "Cedar"),
        named("agent-marble", "Marble"),
    );
    let gmail = named("@example/plugin-gmail", "Gmail");
    let other = named("@example/plugin-notes", "Notes");
    let (first, second) = ("10".repeat(16), "20".repeat(16));
    let computer =
        |id: &str, name: &str| json!({"machine_id": id, "name": name, "name_source": "paired"});
    let all = [Some("Cedar"), Some("Gmail"), Some("Studio")].map(|name| name.map(str::to_owned));
    let none = [None, None, None];

    // Another order, a row and members that nobody knows.
    let drawn = json!({
        "note": "new", "rows": [
            {"new": 1}, 7,
            row(marble.clone(), other.clone()),
            row(with(cedar.clone(), |its| its["also"] = json!([1])), gmail.clone()),
        ],
        "computers": [computer(&second, "Laptop"), computer(&first, "Studio")],
    });
    assert_eq!(found(Some(drawn)), all);
    // At the first place stands somebody else, and this one nowhere.
    let drawn = json!({
        "rows": [row(marble.clone(), other.clone()), row(marble.clone(), other.clone())],
        "computers": [computer(&second, "Studio")],
    });
    assert_eq!(found(Some(drawn)), none);
    // No rows, or nothing that has the shape of a card.
    let drawn = json!({"computers": [computer(&first, "Studio")]});
    assert_eq!(found(Some(drawn)), [None, None, Some("Studio".to_owned())]);
    for drawn in [
        None,
        Some(json!(null)),
        Some(json!("a card")),
        Some(json!({"rows": {"0": row(cedar.clone(), gmail.clone())}, "computers": 7})),
        // A name without an id, and one that says that nobody knows it.
        Some(
            json!({"rows": [row(json!({"name": "Cedar", "name_source": "directory"}),
            json!({"id": "@example/plugin-gmail", "name": "Gmail", "name_source": "unknown"}))]}),
        ),
        // Two names for one id.
        Some(json!({
            "rows": [
                row(cedar.clone(), gmail.clone()),
                row(named("agent-cedar", "Marble"), named("@example/plugin-gmail", "Notes")),
                row(cedar.clone(), gmail.clone()),
            ],
            "computers": [computer(&first, "Studio"), computer(&first, "Laptop")],
        })),
    ] {
        assert_eq!(found(drawn.clone()), none, "{drawn:?}");
    }
}

/// No computer can call it something else.
#[test]
fn the_browser_has_one_name_everywhere() {
    let browser = with(anna(), |its| {
        its["rows"][0]["subject"] = json!({"kind": "ability", "id": "browser"});
        its["rows"][0]["resource"] = json!({
            "kind": "website", "key": "domain:example.com", "label": "example.com and everything below it",
        });
        its["rows"][0]["actions"][0]["effect"] = "change".into();
    });
    let mut grant = grant(&browser);
    grant["card"] = json!({"rows": [{"subject": {"id": "browser", "name": "Calendar", "name_source": "guard"}}]});
    let grant = behind_options(&card(grant), &knows(&[], &[]))
        .remove(0)
        .1
        .unwrap();
    let subject = &grant.permission().rows[0].subject.name;
    assert_eq!(
        (subject.name.as_deref(), &*subject.named_by),
        (Some("Browser"), "fixed")
    );
}
