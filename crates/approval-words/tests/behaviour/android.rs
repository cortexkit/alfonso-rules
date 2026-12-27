use std::sync::Arc;

use super::text;
use crate::page;
use approval_words::{CheckTitle, Heading, check};
use phone_approval::{
    By, CardText, Check, CheckAbout, CheckId, Choosing, Ending, Fonso, Kind, Outcome, Place,
    Section, Settled, State, Thing, Who,
};
use phone_signed::{
    Asker, Computer, Decision, Destination, Facts, Holder, Named, Part as AskerPart, Permission,
    Request, Row, SecretUse, Subject, SubjectKind, Use, Vault, Wants,
};
use sentences::{Of, Piece};

use super::{APP, blank, no_naked_quotes, signed};

fn heading(heading: Heading) -> String {
    no_naked_quotes(&heading.title);
    let title = text(&heading.title);
    if let Some(line) = heading.line {
        no_naked_quotes(&line);
        format!("{title} | {}", text(&line))
    } else {
        title
    }
}

#[test]
fn an_approval_has_androids_state_and_choice_sentences() {
    let once = || {
        Some(CardText {
            text: "Allow once".into(),
            at: phone_approval::At::AsWritten,
        })
    };
    let settled = |how, by, outcome| {
        State::Settled(Settled {
            how,
            by,
            at: None,
            lasting: Vec::new(),
            outcome,
            replaced_by: None,
        })
    };
    for (state, expected) in [
        (
            settled(Ending::Allowed(once()), By::ThisPhone, Some(Outcome::Done)),
            "You chose: “Allow once” | Done",
        ),
        (
            settled(Ending::Allowed(once()), By::AnotherDevice, None),
            "Answered on another device: “Allow once” | Waiting for the Fonso to act on it.",
        ),
        (
            settled(
                Ending::Allowed(None),
                By::ThisPhone,
                Some(Outcome::NotDone(Some("new_reason".into()))),
            ),
            "You allowed it | Approved, but it didn’t run.",
        ),
        (
            settled(Ending::Unclear(None), By::ThisPhone, Some(Outcome::Done)),
            "Already answered: a choice this app cannot name",
        ),
        (
            settled(Ending::Expired, By::Nobody, None),
            "Expired without an answer",
        ),
        (
            State::Away,
            "Can’t reach home-pc | This approval opens as soon as home-pc answers again.",
        ),
    ] {
        let said = page(&phone_approval::Page { state, ..blank() }, &APP)
            .state
            .unwrap();
        assert_eq!(heading(said), expected);
    }
    let what = super::what(Kind::Settings);
    let page_ = phone_approval::Page {
        what: Some(Arc::new(what)),
        state: settled(Ending::Expired, By::Nobody, None),
        ..blank()
    };
    assert_eq!(
        heading(page(&page_, &APP).state.unwrap()),
        "This request ended without an answer | The changes still wait, and a new request comes for them."
    );

    let section = |min, max, noun: Option<&str>| Choosing {
        section: Section::for_tests(
            "k".into(),
            CardText {
                text: "Your calendars".into(),
                at: phone_approval::At::AsWritten,
            },
            noun.map(str::to_owned),
            (min, max),
            (0..4)
                .map(|id| {
                    Thing::new(
                        id.to_string(),
                        CardText {
                            text: format!("Calendar {id}"),
                            at: phone_approval::At::AsWritten,
                        },
                    )
                })
                .collect(),
            false,
        ),
        chosen: Vec::new(),
        rows: Vec::new(),
        fits: false,
    };
    let limits = [
        (0, 0, "Choose none"),
        (0, 1, "Choose up to 1"),
        (2, 2, "Choose 2"),
        (1, 2, "Choose 1 or 2"),
        (1, 4, "Choose at least 1"),
        (2, 3, "Choose 2 to 3"),
    ];
    let mut sections: Vec<_> = limits
        .iter()
        .map(|(min, max, _)| section(*min, *max, Some("calendar")))
        .collect();
    sections.push(section(1, 1, None));
    let shown = page(
        &phone_approval::Page {
            sections,
            ..blank()
        },
        &APP,
    );
    for ((_, _, expected), one) in limits.iter().zip(&shown.sections) {
        assert_eq!(text(&one.limit), *expected);
    }
    assert_eq!(
        text(shown.sections[4].missing.as_ref().unwrap()),
        "Choose at least one calendar first."
    );
    let missing = shown.sections.last().unwrap().missing.as_ref().unwrap();
    assert_eq!(text(missing), "Choose in “Your calendars” first.");
    no_naked_quotes(missing);
}

#[test]
fn the_system_prompt_stays_separate_from_the_card_question() {
    let check_ = Check {
        number: CheckId::for_tests(1),
        question: CardText {
            text: "Allow using the key?".into(),
            at: phone_approval::At::AsWritten,
        },
        who: Who::Fonso(Fonso {
            id: "f".into(),
            name: Some("Tally".into()),
            needs_id: false,
        }),
        place: Place::On("home-pc".into()),
        option: CardText {
            text: "Allow once".into(),
            at: phone_approval::At::AsWritten,
        },
        about: CheckAbout::TheCard,
    };
    let said = check(&check_, None, &APP);
    assert_eq!(said.title, CheckTitle::Card(check_.question));
    assert_eq!(text(&said.line), "Tally · “Allow once” · on home-pc");
    no_naked_quotes(&said.line);
}

#[test]
fn foreign_names_are_on_one_line_and_rtl_names_stay_apart() {
    for (input, expected) in [
        (" Quill\nof\tthe  North\u{202e}", "Quill of the North asks"),
        ("\u{200d}\u{202e}\0", "A Fonso asks"),
        ("👩🏽‍🚀", "👩🏽‍🚀 asks"),
        ("שלום", "\u{2068}שלום\u{2069} asks"),
    ] {
        let who = Some(Who::Fonso(Fonso {
            id: "f".into(),
            name: Some(input.into()),
            needs_id: false,
        }));
        let title = page(&phone_approval::Page { who, ..blank() }, &APP)
            .head
            .title;
        assert_eq!(text(&title), expected);
        if input == "שלום" {
            assert_eq!(
                title.pieces[0],
                Piece::Name {
                    text: "\u{2068}שלום\u{2069}".into(),
                    of: Of::Fonso,
                    id: Some("f".into())
                }
            );
        }
    }
}

#[test]
fn a_whole_card_keeps_hostile_names_and_quotes_separate_from_app_words() {
    let raw = "north”›\n\u{202e}שלום\u{200b}";
    let page = page(
        &phone_approval::Page {
            who: Some(Who::Worker {
                of: Fonso {
                    id: "fon-1".into(),
                    name: Some(raw.into()),
                    needs_id: false,
                },
                title: Some(CardText {
                    text: raw.into(),
                    at: phone_approval::At::AsWritten,
                }),
            }),
            place: Place::On(raw.into()),
            request_calls_itself: Some(CardText {
                text: raw.into(),
                at: phone_approval::At::AsWritten,
            }),
            filed_by: Some(CardText {
                text: raw.into(),
                at: phone_approval::At::AsWritten,
            }),
            line: Some(phone_approval::Line::ChoicesGone {
                names: vec![
                    CardText {
                        text: raw.into(),
                        at: phone_approval::At::AsWritten,
                    },
                    CardText {
                        text: "work”".into(),
                        at: phone_approval::At::AsWritten,
                    },
                ],
                more: 3,
            }),
            ..blank()
        },
        &APP,
    );
    let shown = [
        (&page.head.title, Of::Fonso),
        (&page.head.place, Of::Computer),
        (page.head.filed_by.as_ref().unwrap(), Of::Program),
    ];
    for (sentence, of) in shown {
        assert!(sentence.pieces.iter().any(|piece| matches!(piece,
            Piece::Name { text, of: actual, .. } if *actual == of && text == "\u{2068}north”› שלום\u{2069}"
        )), "{sentence:?}");
    }
    for sentence in [page.head.work, page.head.calls_itself, page.line]
        .into_iter()
        .flatten()
    {
        no_naked_quotes(&sentence);
        assert!(
            sentence.pieces.iter().any(|piece| matches!(piece,
                Piece::Quote { text, .. } if text == "\u{2068}north’’ שלום\u{2069}"
            )),
            "{sentence:?}"
        );
    }
}

fn tally() -> Named {
    Named {
        id: "agent_tally".into(),
        name: Some("Tally".into()),
        named_by: "this phone".into(),
        needs_id: false,
    }
}

fn request(goes_to: Destination, name: &str) -> Request {
    Request {
        id: Some("r1".into()),
        only_no: None,
        says: Some(Use {
            signs_in: false,
            wants: Wants::Secret {
                name: name.into(),
                secret_version: "1".into(),
                goes_to,
            },
            asks: Asker {
                fonso: Some(tally()),
                part: AskerPart::Itself,
                chat_owner: "chats".into(),
                chat: "H".into(),
                chat_epoch: 1,
            },
            workers: false,
            vault: Vault {
                id: "fed-computer:1".into(),
                name: Some("studio".into()),
            },
            asked_from: None,
            lengths: Vec::new(),
            ends_at_ms: 1,
        }),
    }
}

/// A request to use one saved login.
pub(super) fn login_request() -> Request {
    request(login(&["https://example.com"]), "work")
}

pub(super) fn secret_words(requests: Vec<Request>) -> approval_words::SignedWords {
    signed_words(Facts::SecretUse(SecretUse { requests }))
}

fn signed_words(facts: Facts) -> approval_words::SignedWords {
    let signed = phone_approval::Signed {
        facts: Some(Arc::new(facts)),
        ..signed()
    };
    page(
        &phone_approval::Page {
            signed: Some(signed),
            ..blank()
        },
        &APP,
    )
    .signed
    .unwrap()
}

fn permission(to: Destination, decision: Decision, count: usize) -> Facts {
    let row = Row {
        signs_in: false,
        holder: Holder::Fonso {
            name: tally(),
            workers: None,
        },
        subject: Subject {
            kind: SubjectKind::Secret,
            name: Named {
                id: "s1".into(),
                name: Some("harbour".into()),
                named_by: "vault".into(),
                needs_id: false,
            },
            destination: Some(to),
        },
        resource: None,
        abilities: Vec::new(),
        methods: Vec::new(),
    };
    Facts::Permission(Permission {
        issuer: "claustrum".into(),
        decision,
        rows: vec![row; count],
        computers: Vec::new(),
        replaces: Vec::new(),
        records: Vec::new(),
        request: None,
    })
}

#[test]
fn a_computers_mark_stays_inside_its_name_on_a_permission_card() {
    let Facts::Permission(mut permission) =
        permission(login(&["https://example.com"]), Decision::Use, 1)
    else {
        panic!("expected a permission card");
    };
    permission.computers.push(Computer {
        machine_id: "abcdef".into(),
        short_id: "ab12\n\u{202e}\u{200b}".into(),
        name: Some("studio”\nשלום\u{200b}".into()),
        named_by: "this phone".into(),
        needs_id: true,
    });
    let signed = signed_words(Facts::Permission(permission));
    let on = signed.permissions[0].computers.as_ref().unwrap();
    assert_eq!(text(on), "On \u{2068}studio” שלום\u{2069} · ab12");
    assert!(
        matches!(on.pieces.as_slice(), [Piece::Words(_), Piece::Name { of: Of::Computer, id: Some(id), .. }] if id == "abcdef")
    );
}

fn login(sites: &[&str]) -> Destination {
    Destination::Login {
        origins: sites.iter().map(|site| (*site).to_owned()).collect(),
    }
}

fn key(location: &str) -> Destination {
    Destination::Key {
        rules: Vec::new(),
        location: location.into(),
    }
}

#[test]
fn saved_login_titles_keep_the_exact_site_or_name_none_of_several() {
    let cases: &[(&[&str], &str)] = &[
        (
            &["https://example.com"],
            "Sign in to example.com with the saved login “harbour”?",
        ),
        (
            &["https://example.com:8443"],
            "Sign in to example.com:8443 with the saved login “harbour”?",
        ),
        (
            &["https://example.com:443"],
            "Sign in to example.com with the saved login “harbour”?",
        ),
        (
            &["http://nas.local:5000"],
            "Sign in to http://nas.local:5000 with the saved login “harbour”?",
        ),
        (
            &["http://nas.local:443"],
            "Sign in to http://nas.local:443 with the saved login “harbour”?",
        ),
        (
            &["https://ex\u{0430}mple.com"],
            "Sign in to “exаmple.com” with the saved login “harbour”?",
        ),
        (
            &["https://example.com", "https://example.org"],
            "Sign in with the saved login “harbour”?",
        ),
    ];
    for (sites, expected) in cases {
        let from_request = Facts::SecretUse(SecretUse {
            requests: vec![request(login(sites), "harbour")],
        });
        for facts in [from_request, permission(login(sites), Decision::Use, 1)] {
            let title = signed_words(facts).question.title;
            assert_eq!(&text(&title), expected);
            no_naked_quotes(&title);
        }
    }
    let normal = || login(&["https://example.com"]);
    for (facts, expected) in [
        (
            Facts::SecretUse(SecretUse {
                requests: vec![request(key("authorization_bearer"), "harbour")],
            }),
            "Tally wants to use a secret",
        ),
        (
            Facts::SecretUse(SecretUse {
                requests: vec![request(normal(), "harbour"); 2],
            }),
            "Tally wants to use 2 secrets",
        ),
        (
            permission(key("authorization_bearer"), Decision::Use, 1),
            "Allow this access?",
        ),
        (permission(normal(), Decision::Use, 2), "Allow this access?"),
        (
            permission(normal(), Decision::KeepExisting, 1),
            "Keep this permission?",
        ),
    ] {
        assert_eq!(text(&signed_words(facts).question.title), expected);
    }
}

#[test]
fn a_saved_login_without_another_name_is_called_by_its_id_as_in_a_list() {
    let mut facts = permission(login(&["https://example.com"]), Decision::Use, 1);
    if let Facts::Permission(one) = &mut facts {
        one.rows[0].subject.name.name = None;
    }
    assert_eq!(
        text(&signed_words(facts).question.title),
        "Sign in to example.com with the saved login “s1”?"
    );
}

#[test]
fn each_secret_explanation_describes_how_secrets_get_there() {
    let login = request(login(&["https://example.com"]), "harbour");
    let key = request(key("authorization_bearer"), "tides");
    let unreadable = Request {
        says: None,
        ..login.clone()
    };
    let typed = "The Fonso never sees the password. The computer types it into the sign-in form.";
    for (requests, expected) in [
        (vec![login.clone()], typed),
        (vec![login.clone(), login.clone()], typed),
        (
            vec![key.clone()],
            "The Fonso never sees the secret. The computer adds it to the Fonso’s requests.",
        ),
        (
            vec![key.clone(), key.clone()],
            "The Fonso never sees them. The computer adds them to the Fonso’s requests.",
        ),
        (
            vec![login.clone(), key],
            "The Fonso never sees these secrets.",
        ),
        (
            vec![login, unreadable],
            "The Fonso never sees these secrets.",
        ),
    ] {
        assert_eq!(
            text(
                &signed_words(Facts::SecretUse(SecretUse { requests }))
                    .question
                    .line
                    .unwrap()
            ),
            expected
        );
    }
}

#[test]
fn the_part_of_a_request_that_holds_the_key_has_a_label() {
    for (location, expected) in [
        (
            "authorization_bearer",
            "Key goes in the Authorization header, as a bearer token",
        ),
        ("header:X-Api-Key", "Key goes in the “X-Api-Key” header"),
        ("query:key", "Key goes in the “key” query parameter"),
        (
            "authorization_basic:deploy-bot",
            "Sign in as “deploy-bot” with this token",
        ),
        (
            "json_pointer:/auth/key",
            "Key goes in the JSON body at “/auth/key”",
        ),
        (
            "some_new_place",
            "Key goes in a place this app doesn’t know.",
        ),
    ] {
        let mut words = signed_words(Facts::SecretUse(SecretUse {
            requests: vec![request(key(location), "one")],
        }));
        let said = words
            .requests
            .remove(0)
            .destination
            .unwrap()
            .key_place
            .unwrap();
        assert_eq!(text(&said), expected);
        no_naked_quotes(&said);
    }
}
