//! Words for a command with letters that look alike, a text to type, an automation that has changed, and what else a page can say.

use std::sync::Arc;

use super::text;
use crate::page;
use approval_words::{App, Device};
use phone_approval::{
    AtVault, By, CardText, Change, Comparison, Difference, Ending, Fact, Field, FieldState, Kind,
    Line, Offer, OnlyDecline, Page, Settled, State, TextId, TextIs, ToRead, Version, What, Without,
};
use phone_signed::Request;
use sentences::Sentence;

use super::{APP, blank, no_naked_quotes, what};

fn offer(id: &str, allows: bool) -> Offer {
    Offer {
        id: id.into(),
        label: CardText {
            text: id.into(),
            at: phone_approval::At::AsWritten,
        },
        detail: None,
        allows,
        is_dangerous: false,
        takes_two_taps: false,
        is_armed: false,
        needs_check: false,
        then_a_tap_is_enough: false,
        signs: None,
        pale: None,
        is_ready: true,
        waits_for_the_end: false,
    }
}

fn said(sentence: Option<Sentence>) -> Option<String> {
    sentence.map(|one| {
        no_naked_quotes(&one);
        text(&one)
    })
}

fn with(what: What) -> Page {
    Page {
        what: Some(Arc::new(what)),
        ..blank()
    }
}

#[test]
fn a_warning_about_letters_that_look_alike_names_only_buttons_that_are_there() {
    let shown = |options: &[(&str, bool)], state| {
        text(
            &page(
                &Page {
                    has_lookalikes: true,
                    options: options
                        .iter()
                        .map(|&(id, allows)| offer(id, allows))
                        .collect(),
                    state,
                    ..with(what(Kind::SandboxEscape))
                },
                &APP,
            )
            .lookalikes
            .unwrap(),
        )
    };
    let open = || State::Open { without: None };
    let (once, always, no) = (
        ("run_once", true),
        ("always_programs", true),
        ("decline", false),
    );
    assert_eq!(
        shown(&[once, no], open()),
        "Underlined characters can look like other characters. Check them before you tap Run once."
    );
    assert_eq!(
        shown(&[once, always, no], open()),
        "Underlined characters can look like other characters. Check them before you tap Run once or Always let."
    );
    assert_eq!(
        shown(&[no], open()),
        "Underlined characters can look like other characters."
    );
    let sending = State::Sending {
        option: "run_once".into(),
    };
    assert_eq!(
        shown(&[once, no], sending),
        "Underlined characters can look like other characters."
    );
    assert_eq!(
        page(&with(what(Kind::SandboxEscape)), &APP).lookalikes,
        None
    );
}

#[test]
fn a_request_with_another_name_is_a_warning_beside_the_known_one() {
    let shown = page(
        &Page {
            request_calls_itself: Some(CardText {
                text: "Ada\u{202e}".into(),
                at: phone_approval::At::AsWritten,
            }),
            ..blank()
        },
        &APP,
    );
    assert_eq!(
        said(shown.head.calls_itself).unwrap(),
        "The request calls itself “Ada”."
    );
}

fn field(state: FieldState, cleared: bool, requester: Option<&str>) -> Page {
    Page {
        options: vec![
            Offer {
                is_ready: state == FieldState::Ready,
                ..offer("send", true)
            },
            offer("decline", false),
        ],
        ..with(What {
            field: Some(Field {
                version: Version(1),
                label: CardText {
                    text: "Password".into(),
                    at: phone_approval::At::AsWritten,
                },
                requester: requester.map(|name| CardText {
                    text: name.into(),
                    at: phone_approval::At::AsWritten,
                }),
                max_bytes: 64,
                state,
                cleared,
            }),
            ..what(Kind::Consent)
        })
    }
}

#[test]
fn a_field_says_who_can_open_the_text_and_why_it_cannot_go() {
    for (state, cleared, note, waits) in [
        (FieldState::Empty, false, None, Some("Type it first.")),
        (
            FieldState::Empty,
            true,
            Some("What you typed was cleared from this screen, so type it again."),
            Some("Type it first."),
        ),
        (
            FieldState::TooLong,
            false,
            Some("Too long for this request."),
            None,
        ),
        (FieldState::Ready, false, None, None),
    ] {
        let shown = page(&field(state, cleared, Some("Code Tools")), &APP);
        let words = shown.field.unwrap();
        assert_eq!(text(&words.hint), "Type it here");
        assert_eq!(
            text(&words.sealed),
            "Sealed on this phone. Only Code Tools on home-pc can open it."
        );
        assert_eq!(said(words.note).as_deref(), note);
        assert_eq!(said(shown.options[0].waits.clone()).as_deref(), waits);
        assert_eq!(shown.options[1].waits, None);
    }
    let nameless = page(&field(FieldState::Empty, false, None), &APP)
        .field
        .unwrap();
    assert_eq!(
        text(&nameless.sealed),
        "Sealed on this phone. Only home-pc can open it."
    );
}

#[test]
fn an_empty_field_beside_an_answer_on_its_way_asks_for_nothing() {
    let shown = page(
        &Page {
            state: State::Sending {
                option: "send".into(),
            },
            ..field(FieldState::Empty, true, None)
        },
        &APP,
    );
    assert_eq!(shown.field.unwrap().note, None);
}

#[test]
fn a_text_has_to_be_scrolled_to_its_end_before_a_yes() {
    let shown = |was_read| {
        page(
            &Page {
                text: Some(ToRead {
                    label: CardText {
                        text: "Draft".into(),
                        at: phone_approval::At::AsWritten,
                    },
                    is: TextIs::Here {
                        text: TextId(1),
                        was_read,
                    },
                }),
                options: vec![
                    Offer {
                        is_ready: was_read,
                        ..offer("send", true)
                    },
                    offer("decline", false),
                ],
                ..blank()
            },
            &APP,
        )
        .options
        .into_iter()
        .map(|one| said(one.waits))
        .collect::<Vec<_>>()
    };
    assert_eq!(
        shown(false),
        [Some("Scroll down to allow".to_owned()), None]
    );
    assert_eq!(shown(true), [None, None]);
}

#[test]
fn a_new_version_says_what_changed_and_what_did_not() {
    let words = |text: &str| CardText {
        text: text.into(),
        at: phone_approval::At::AsWritten,
    };
    let row = |label: &str, change| Difference {
        label: words(label),
        change,
    };
    let shown = page(
        &with(What {
            comparison: Some(Comparison {
                against: words("version 2, which you approved"),
                note: None,
                rows: vec![
                    row(
                        "Runs",
                        Change::Changed {
                            before: Some(words("Every day")),
                            after: words("Every hour"),
                        },
                    ),
                    row("Writes to", Change::Added(words("Ada"))),
                    row("Reads", Change::Removed(words("Mail"))),
                    row("Other", Change::Other(vec![words("?")])),
                ],
            }),
            capabilities: vec![Fact {
                label: words("Runs"),
                value: words("Every hour"),
            }],
            ..what(Kind::Install)
        }),
        &APP,
    )
    .details;
    let comparison = shown.comparison.unwrap();
    assert_eq!(text(&comparison.title), "What changed");
    let rows: Vec<_> = comparison.rows.into_iter().map(said).collect();
    assert_eq!(
        rows,
        [Some("Changed"), Some("Added"), Some("Removed"), None].map(|one| one.map(str::to_owned))
    );
    assert_eq!(
        said(Some(comparison.rest)).unwrap(),
        "Everything else is the same as “version 2, which you approved”."
    );
    assert_eq!(said(shown.capabilities).unwrap(), "What it can do");
}

#[test]
fn a_card_that_cannot_even_be_declined_offers_no_no() {
    for (why, expected) in [
        (
            OnlyDecline::NotReadable,
            Some("This version of Alfonso can’t read this request, so it can’t be answered here."),
        ),
        (OnlyDecline::NoDecline, None),
        (OnlyDecline::HiddenCharacters, None),
    ] {
        let shown = page(
            &Page {
                state: State::Open {
                    without: Some(Without::Elsewhere),
                },
                only_decline: Some(why),
                ..blank()
            },
            &APP,
        );
        assert_eq!(
            text(&shown.state.unwrap().title),
            "Answer this on another device."
        );
        assert_eq!(
            shown.only_decline.map(|one| text(&one)).as_deref(),
            expected
        );
    }
}

#[test]
fn a_declined_change_of_settings_says_only_that() {
    for choice in [
        None,
        Some(CardText {
            text: "Undo the change".into(),
            at: phone_approval::At::AsWritten,
        }),
    ] {
        let shown = page(
            &Page {
                state: State::Settled(Settled {
                    how: Ending::Declined(choice),
                    by: By::ThisPhone,
                    at: None,
                    lasting: Vec::new(),
                    outcome: None,
                    replaced_by: None,
                }),
                ..with(what(Kind::Settings))
            },
            &APP,
        );
        let state = shown.state.unwrap();
        assert_eq!(text(&state.title), "You declined it");
        assert_eq!(state.line, None);
    }
}

#[test]
fn only_a_computer_offers_to_send_the_answer_again_and_only_when_nobody_heard() {
    let shown = |device, step| {
        said(
            page(
                &Page {
                    state: State::AtTheVault(step),
                    ..blank()
                },
                &App { device, ..APP },
            )
            .send_again,
        )
    };
    assert_eq!(
        shown(Device::Computer, AtVault::NotHeard).as_deref(),
        Some("Send the answer again")
    );
    for step in [
        AtVault::Asking,
        AtVault::Unsure,
        AtVault::Telling,
        AtVault::MayBeAllowed,
    ] {
        assert_eq!(shown(Device::Computer, step), None);
    }
    for device in [Device::AndroidPhone, Device::IPhone, Device::IPad] {
        assert_eq!(shown(device, AtVault::NotHeard), None);
    }
}

#[test]
fn a_confirmation_that_became_necessary_is_said() {
    let shown = page(
        &Page {
            line: Some(Line::ConfirmationNowNeeded),
            ..blank()
        },
        &APP,
    );
    assert_eq!(
        said(shown.line).unwrap(),
        "Nothing was approved. This request now needs you to verify it’s you."
    );
}

/// One login that only fills in, or that also presses the button.
fn login(signs_in: bool) -> Request {
    let mut request = super::android::login_request();
    request.says.as_mut().unwrap().signs_in = signs_in;
    request
}

#[test]
fn a_login_says_whether_the_sign_in_button_is_pressed_too() {
    let types = "The Fonso never sees the password. The computer types it into the sign-in form";
    for (requests, line, rows) in [
        (vec![login(false)], format!("{types}."), vec![None]),
        (
            vec![login(true)],
            format!("{types} and presses the sign-in button."),
            vec![None],
        ),
        // Only one of the two presses it, so the sentence above both can't say so.
        (
            vec![login(true), login(false)],
            format!("{types}."),
            vec![Some("Also presses the sign-in button".to_owned()), None],
        ),
    ] {
        let words = super::android::secret_words(requests);
        assert_eq!(said(words.question.line).unwrap(), line);
        let presses: Vec<_> = words
            .requests
            .into_iter()
            .map(|one| said(one.signs_in))
            .collect();
        assert_eq!(presses, rows);
    }
}
