//! The recorded exchanges, as whole pages in a text that a person can read through.

use std::{collections::BTreeSet, fmt::Write, fs, path::Path};

use phone_install::{Action, Asked, Event, NoYes, PackageKind, State, What};

use crate::render;
use crate::support::*;

/// Something that a person has tapped, for a review that the phone never asks for by itself.
fn something(review: &Value) -> Asked {
    asked_for(review).unwrap_or(Asked {
        computer: STUDIO.to_owned(),
        what: What::Add,
        kind: PackageKind::from_word(review["subject"]["kind"].as_str().expect("a kind")),
        name: review["subject"]["name"]
            .as_str()
            .expect("a name")
            .to_owned(),
        version: review["subject"]["version"]
            .as_str()
            .expect("a version")
            .to_owned(),
        content: None,
        title: None,
    })
}

/// `pages.txt` has the page of each recorded review, and what each refusal, status, program and comparison makes of a page. After a
/// change that is meant, `PHONE_INSTALL_PAGES=write` writes the file anew, and the difference is read like any other code.
#[test]
fn every_recorded_exchange_shows_its_page() {
    let mut pages = String::new();
    let mut seen = BTreeSet::new();
    for file in files() {
        writeln!(pages, "== {file}").unwrap();
        let mut last: Option<Value> = None;
        for one in exchanges(&file) {
            let shown = match one.operation.as_str() {
                _ if one.is_review() => {
                    last = Some(one.reply.clone());
                    let mut phone = Phone::new();
                    phone.opens_as(something(&one.reply), &one.reply);
                    render::page(&phone.page())
                }
                "catalog.review_prepare" => {
                    let mut phone = Phone::new();
                    phone.event(Event::Open(Asked {
                        computer: STUDIO.to_owned(),
                        what: What::Add,
                        kind: PackageKind::Skill,
                        name: "@example/tapped".to_owned(),
                        version: "1.0.0".to_owned(),
                        content: None,
                        title: None,
                    }));
                    let (id, _) = phone.ask("catalog.review_prepare");
                    phone.replies(id, one.to_reply());
                    format!("{:?}\n", phone.state())
                }
                "catalog.review_apply_checked" | "catalog.review_apply" => applied_as(&one),
                "catalog.review_status" => status(&one),
                "catalog.review_source" | "catalog.review_compare" => {
                    let Some(review) = &last else {
                        // Without a preceding review in this recording there is no page to attach this text to.
                        continue;
                    };
                    text(review, &one)
                }
                // What other programs ask each other, and the lists of installed packages.
                _ => continue,
            };
            // Most reviews were read twice, or by two devices.
            if seen.insert(shown.clone()) {
                writeln!(pages, "-- {}\n{shown}", one.case).unwrap();
            }
        }
    }
    let review = crate::access::recorded_review();
    let phone = Phone::with(&review);
    writeln!(
        pages,
        "== persona-update-more-access-1225/review.json\n-- GitHub activity update\n{}",
        render::page(&phone.page())
    )
    .unwrap();
    // Mark a trailing space explicitly, including the space after the last separator in a file diff.
    assert!(!pages.contains('␠'));
    let pages = pages.strip_suffix('\n').unwrap().replace(" \n", "␠\n");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_INSTALL_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n-- ").zip(expected.split("\n-- ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// What the person sees after a yes that got this answer.
fn applied_as(one: &Exchange) -> String {
    let mut phone = Phone::with(&review("plain-skill.json", "phone-prepare-skill"));
    phone.says_yes();
    let (id, _) = phone.apply();
    match one.is_answer {
        true => {
            let body = json!({ "result": one.reply }).to_string().into_bytes();
            phone.ends(id, phone_install::Ended::Answered(body));
        }
        false => phone.ends(id, no(one.code(), &one.reply["detail"])),
    }
    let page = phone.page();
    let changed = page.changed.as_ref().map(|changes| {
        let packages = changes.packages.iter();
        packages
            .map(|one| format!("{} {:?}", one.package, one.aspects))
            .collect::<Vec<_>>()
    });
    format!(
        "{:?}, {:?}, different: {changed:?}\n",
        page.state, page.line
    )
}

fn status(one: &Exchange) -> String {
    let mut phone = Phone::with(&review("plain-skill.json", "phone-prepare-skill"));
    phone.says_yes();
    let (id, _) = phone.apply();
    phone.ends(id, phone_install::Ended::NotKnown);
    let (id, _) = phone.ask("catalog.review_status");
    phone.replies(id, one.to_reply());
    format!("{:?}\n", phone.state())
}

/// The page of a program or of a comparison, or what a refusal makes of the review.
fn text(review: &Value, one: &Exchange) -> String {
    let mut phone = Phone::new();
    phone.opens_as(something(review), review);
    phone.reads();
    let version = phone.page().version;
    let is_source = one.operation == "catalog.review_source";
    let package = match is_source {
        true => review["sources"][0]["package"].as_str(),
        false => review["update"]["rows"][0]["package"].as_str(),
    };
    let package = package.expect("a package").to_owned();
    phone.event(match is_source {
        true => Event::OpenSource { version, package },
        false => Event::OpenFiles { version, package },
    });
    let (id, params) = phone.ask(&one.operation);
    if one.is_answer && is_source && params["offset"] != one.params["offset"] {
        // The test for programs puts the pieces together.
        return "a later piece\n".to_owned();
    }
    phone.replies(id, one.to_reply());
    let shown = phone.said.iter().find_map(|action| match action {
        Action::ShowText(text) => Some(render::text(text)),
        _ => None,
    });
    let page = phone.page();
    shown.unwrap_or_else(|| format!("{:?}, {:?}\n", page.state, page.text.map(|text| text.state)))
}

/// The same request with its choices in the order of their ids.
fn sorted(params: &Value) -> Value {
    let mut params = params.clone();
    let lists = params.get_mut("selections").and_then(Value::as_object_mut);
    for (_, chosen) in lists.into_iter().flatten() {
        let ids = chosen.as_array_mut().expect("a list");
        ids.sort_by_key(|id| id.as_str().expect("an id").to_owned());
    }
    params
}

/// Every recorded request to a review that the phone can say yes to is exactly what the phone would send.
#[test]
fn the_recorded_requests_are_what_the_phone_sends() {
    let (mut prepared, mut sent) = (0, 0);
    for file in files() {
        let mut reviews: Vec<Value> = Vec::new();
        for one in exchanges(&file) {
            if one.is_review() {
                if one.operation == "catalog.review_prepare"
                    && one.params.get("replaces").is_none()
                    && let Some(asked) = asked_for(&one.reply)
                {
                    let mut phone = Phone::new();
                    phone.event(Event::Open(asked));
                    let (mut id, mut params) = phone.ask("catalog.review_prepare");
                    if one.params.get("accepts").is_none() {
                        // That's how it asks an older computer, which has refused the other form.
                        phone.replies(id, refused("invalid_params", &Value::Null));
                        (id, params) = phone.ask("catalog.review_prepare");
                    }
                    // The recorded phones were older, and could show fewer things. The computer passes over what it doesn't know in the list.
                    if let Some(theirs) = one.params["accepts"].as_array() {
                        let ours = params["accepts"].as_array().expect("a list").clone();
                        assert!(theirs.iter().all(|word| ours.contains(word)));
                        params["accepts"] = json!(theirs);
                    }
                    assert_eq!(params, one.params, "{}", one.case);
                    phone.replies(id, one.to_reply());
                    assert_eq!(phone.state(), State::Reviewing, "{}", one.case);
                    prepared += 1;
                }
                reviews.push(one.reply.clone());
            }
            let is_apply = one.operation.starts_with("catalog.review_apply");
            if !is_apply || !one.is_answer {
                continue;
            }
            let mut its = reviews.iter();
            let Some(review) = its.find(|review| review["review_id"] == one.params["review_id"])
            else {
                continue;
            };
            if asked_for(review).is_none() {
                continue;
            }
            let mut phone = Phone::with(review);
            // What the computer has ticked and this person hasn't chosen goes first.
            for list in phone.page().choosing {
                for ticked in list.chosen {
                    phone.chooses(&list.list, &ticked, false);
                }
            }
            for (list, wished) in one.params["selections"].as_object().into_iter().flatten() {
                for choice in wished.as_array().expect("a list") {
                    phone.chooses(list, choice.as_str().expect("an id"), true);
                }
            }
            phone.reads();
            if let Some(NoYes::FlowUpdate { .. }) = phone.page().no_yes {
                // Only a computer says yes to these.
                continue;
            }
            assert_eq!(phone.page().no_yes, None, "{file} {}", one.case);
            let mut yes = phone.yes();
            yes.key = one.params["request_key"]
                .as_str()
                .expect("a key")
                .to_owned();
            phone.event(Event::Yes(yes));
            let (id, params) = phone.apply();
            // The computer takes what is chosen in any order.
            assert_eq!(sorted(&params), sorted(&one.params), "{file} {}", one.case);
            let body = json!({ "result": one.reply }).to_string().into_bytes();
            phone.ends(id, phone_install::Ended::Answered(body));
            assert!(
                matches!(phone.state(), State::Saved(_)),
                "{file} {}",
                one.case
            );
            sent += 1;
        }
    }
    assert!(prepared > 75 && sent > 25, "{prepared} {sent}");
}

/// The reviews to which a phone never says yes, each with the reason. Everything else that was recorded can be installed.
#[test]
fn a_recorded_review_has_a_yes_unless_there_is_a_reason() {
    let mut without = BTreeSet::new();
    let mut with = 0;
    for one in all_exchanges().iter().filter(|one| one.is_review()) {
        let mut phone = Phone::new();
        phone.opens_as(something(&one.reply), &one.reply);
        let page = phone.page();
        match page.no_yes {
            None | Some(NoYes::Choose { .. }) => {
                assert_eq!(page.review.expect("a review").flaws, []);
                with += 1;
            }
            Some(why) => {
                let name = format!("{why:?}");
                let name = name.split([' ', '(']).next().expect("a word").to_owned();
                without.insert((one.file.clone(), name));
            }
        }
    }
    let expected = [
        ("dependency-flow-update.json", "FlowUpdate"),
        ("flow-growth-text.json", "AllowMoreAccess"),
        ("flow-template-text.json", "NotWhatWasAsked"),
        ("flow-template-words.json", "NotWhatWasAsked"),
        ("hire-github-skills.json", "NotWhatWasAsked"),
        ("hire.json", "NotWhatWasAsked"),
        ("in-use.json", "FlowUpdate"),
        ("incomplete.json", "Incomplete"),
        ("lifted-dependency.json", "AllowMoreAccess"),
        ("lifted-dependency.json", "ForAProposal"),
        ("multi-update-direct.json", "NotWhatWasAsked"),
        ("multi-update-flows.json", "NotWhatWasAsked"),
        ("phone-checked.json", "NotWhatWasAsked"),
        ("phone.json", "FlowUpdate"),
        ("removal.json", "NotWhatWasAsked"),
        ("sections.json", "FlowUpdate"),
        ("states.json", "FlowUpdate"),
        ("states.json", "Incomplete"),
    ];
    let expected: BTreeSet<_> = expected
        .map(|(file, why)| (file.to_owned(), why.to_owned()))
        .into();
    assert_eq!(without, expected);
    assert!(with > 90, "{with}");
}
