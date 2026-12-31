use std::sync::Arc;

use super::text;
use crate::page;
use approval_words::{App, CheckBy};
use phone_approval::{
    AtVault, By, CardText, End, Ending, Gone, Line, NoCheck, NoYes, NotHere, Offer, OnlyDecline,
    Outcome, Pale, Settled, SignedLine, State, StaysOff, Switch, Without, Yes,
};
use phone_signed::{
    Choice, Clock, Facts, Lasts, NothingOn, OnlyNo, Reach, Request, SecretUse, TimeState, Timing,
};
use sentences::{Piece, TimeForm};
use service_answers::VaultCode;

use super::{APP, blank, no_naked_quotes, signed};

#[test]
fn each_state_has_its_heading_or_deliberate_silence() {
    let cases = [
        (State::Looking, Some("Opening approval")),
        (State::Away, Some("Can’t reach home-pc")),
        (State::Open { without: None }, None),
        (
            State::Open {
                without: Some(Without::OnlyInforms),
            },
            Some("Nothing to answer here. The details below say what to do."),
        ),
        (
            State::Open {
                without: Some(Without::Elsewhere),
            },
            Some("Answer this on another device."),
        ),
        // The note above the buttons says it, see `Page::key_note`.
        (
            State::Open {
                without: Some(Without::KeyNotListed),
            },
            None,
        ),
        (
            State::Checking {
                option: "yes".into(),
            },
            Some("Waiting for you to verify it’s you…"),
        ),
        (
            State::Signing {
                length: "once".into(),
            },
            Some("Waiting for you to verify it’s you…"),
        ),
        (
            State::Sending {
                option: "yes".into(),
            },
            Some("Sending your answer…"),
        ),
        (State::GivesWay, None),
        (
            State::AtTheVault(AtVault::Asking),
            Some("Asking the vault on home-pc…"),
        ),
        (
            State::AtTheVault(AtVault::Unsure),
            Some("Checking your answer…"),
        ),
        (
            State::AtTheVault(AtVault::Telling),
            Some("Telling the Fonso…"),
        ),
        (
            State::AtTheVault(AtVault::NotHeard),
            Some("This is allowed, but the Fonso may not know it yet. See Permissions."),
        ),
        (
            State::AtTheVault(AtVault::MayBeAllowed),
            Some(
                "This may already be allowed. If it’s still needed, you’re asked again. See Permissions.",
            ),
        ),
        (State::Unsure, Some("Checking your answer…")),
        (
            State::NotKnown,
            Some("It isn’t known whether this was allowed. Look on home-pc."),
        ),
        (State::Over, Some("Expired")),
        (
            State::Settled(settled(Ending::Expired, None)),
            Some("Expired without an answer"),
        ),
        (State::Unreadable, Some("Answer this on another device.")),
        (
            State::Gone(Gone::NotThere),
            Some("This approval isn’t available"),
        ),
        (
            State::Gone(Gone::FonsoDecides),
            Some("A Fonso decides this one. There’s nothing for you to do."),
        ),
        (State::HasItsOwnPage, None),
    ];
    for (state, expected) in cases {
        let shown = page(
            &phone_approval::Page {
                state: state.clone(),
                ..blank()
            },
            &APP,
        );
        assert_eq!(
            shown.state.map(|one| text(&one.title)).as_deref(),
            expected,
            "{state:?}"
        );
    }
    let shown = page(
        &phone_approval::Page {
            state: State::Away,
            line: Some(Line::PhoneNotAccepted),
            ..blank()
        },
        &APP,
    );
    assert_eq!(
        text(&shown.state.unwrap().title),
        "This phone can’t answer approvals on home-pc."
    );
    assert_eq!(shown.line, None, "don't repeat the title below itself");
}

#[test]
fn choices_that_fell_away_are_named_and_counted() {
    let said = |names: &[&str], more| {
        let line = Line::ChoicesGone {
            names: names
                .iter()
                .map(|one| CardText {
                    text: (*one).into(),
                    at: phone_approval::At::AsWritten,
                })
                .collect(),
            more,
        };
        let shown = page(
            &phone_approval::Page {
                line: Some(line),
                ..blank()
            },
            &APP,
        )
        .line
        .unwrap();
        no_naked_quotes(&shown);
        text(&shown)
            .strip_prefix("This request changed while you were choosing. ")
            .unwrap()
            .to_owned()
    };
    for (names, more, expected) in [
        (
            &["Mail"][..],
            0,
            "“Mail” is gone; your other choices are kept.",
        ),
        (
            &["Mail", "Notes"],
            0,
            "“Mail” and “Notes” are gone; your other choices are kept.",
        ),
        (
            &["Mail", "Notes", "Files"],
            2,
            "“Mail”, “Notes”, “Files” and 2 more are gone; your other choices are kept.",
        ),
        // A name that only has characters nobody can see is counted, so the number stays right.
        (
            &["Mail", "\u{200b}"],
            0,
            "“Mail” and 1 more are gone; your other choices are kept.",
        ),
        (
            &["\u{200b}"],
            0,
            "One of your choices is gone; the others are kept.",
        ),
        (
            &["\u{200b}"],
            2,
            "3 of your choices are gone; the others are kept.",
        ),
    ] {
        assert_eq!(said(names, more), expected);
    }
}

fn settled(how: Ending, outcome: Option<Outcome>) -> Settled {
    Settled {
        how,
        by: By::ThisPhone,
        at: None,
        lasting: Vec::new(),
        outcome,
        replaced_by: None,
    }
}

#[test]
fn endings_and_outcomes_do_not_confuse_allowed_and_done() {
    for (ending, expected) in [
        (Ending::Allowed(None), "You allowed it"),
        (Ending::Declined(None), "You declined it"),
        (
            Ending::Unclear(None),
            "Already answered: a choice this app cannot name",
        ),
        (Ending::Expired, "Expired without an answer"),
        (Ending::Withdrawn, "Withdrawn before you answered"),
        (Ending::AccessAdded, "Access added"),
        (Ending::PersonStopped, "You stopped this"),
    ] {
        let state = State::Settled(settled(ending, Some(Outcome::Done)));
        let heading = page(&phone_approval::Page { state, ..blank() }, &APP)
            .state
            .unwrap();
        assert_eq!(text(&heading.title), expected);
        assert_eq!(
            heading.line.map(|line| text(&line)).as_deref(),
            (expected == "You allowed it").then_some("Done")
        );
    }
    for (outcome, key) in [
        (
            Some(Outcome::Awaited),
            "Waiting for the Fonso to act on it.",
        ),
        (Some(Outcome::Done), "Done"),
        (Some(Outcome::NotDone(None)), "Approved, but it didn’t run."),
        (
            Some(Outcome::NotDone(Some("session_ended".into()))),
            "Approved; the result is unknown",
        ),
        (
            Some(Outcome::NotDone(Some("target_gone".into()))),
            "Approved, but it didn’t run: what it was for is no longer there.",
        ),
        (
            Some(Outcome::NotDone(Some("grant_store_unavailable".into()))),
            "Approved, but it didn’t run: the computer couldn’t record the permission.",
        ),
        (
            Some(Outcome::NotDone(Some("refused_at_dispatch".into()))),
            "Approved, but it didn’t run: it was refused when it was about to run.",
        ),
        (Some(Outcome::NotKnown), "Approved; the result is unknown"),
        (
            Some(Outcome::Other("not_app_copy".into())),
            "Approved. Update the app to see what happened next.",
        ),
    ] {
        let state = State::Settled(settled(Ending::Allowed(None), outcome));
        assert_eq!(
            text(
                &page(&phone_approval::Page { state, ..blank() }, &APP)
                    .state
                    .unwrap()
                    .line
                    .unwrap()
            ),
            key
        );
    }
}

#[test]
fn the_way_to_the_settings_is_there_only_when_it_helps() {
    for (why, helps) in [
        (NotHere::NoScreenLock, true),
        (NotHere::NoFinger, true),
        (NotHere::NoSensor, false),
        (NotHere::NotAccepted, false),
    ] {
        let signed = phone_approval::Signed {
            no_yes: Some(NoYes::NotHere(why.clone())),
            ..signed()
        };
        let card = phone_approval::Page {
            signed: Some(signed),
            ..blank()
        };
        let shown = page(&card, &APP).signed.unwrap();
        assert_eq!(shown.open_settings.is_some(), helps, "{why:?}");
    }
}

#[test]
fn each_ordinary_and_signed_line_has_words() {
    let ordinary = [
        (Line::Changed, "The request changed. Review it again."),
        (
            Line::Replaced,
            "This request changed while you had it open. Please look again.",
        ),
        (Line::TextChanged, "The text has changed. Read it again."),
        (
            Line::WrongChoices {
                section: "any".into(),
            },
            "This choice couldn’t be sent. Check the card and choose again.",
        ),
        (
            Line::NothingApproved,
            "Nothing was approved. Verifying it’s you didn’t complete.",
        ),
        (
            Line::ConfirmationNowNeeded,
            "Nothing was approved. This request now needs you to verify it’s you.",
        ),
        (
            Line::NoCheck(NoCheck::NoScreenLock),
            "This phone doesn’t have a screen lock, so it can’t verify it’s you. Set one up in Android’s settings.",
        ),
        (
            Line::NoCheck(NoCheck::NoFinger),
            "This phone needs a fingerprint or your face to verify it’s you; a screen lock alone isn’t enough. Add one in Android’s settings.",
        ),
        (
            Line::NoCheck(NoCheck::NoSensor),
            "This phone can’t verify it’s you. It needs a fingerprint or your face for that and has no sensor for either. Approve on another device.",
        ),
        (
            Line::NoCheck(NoCheck::KeyGone),
            "Android has deleted this phone’s approval key, for example because the screen lock was changed. Set up approvals again.",
        ),
        (
            Line::NoCheck(NoCheck::Other),
            "This phone couldn’t verify it’s you. Try again.",
        ),
        (
            Line::NotOffered,
            "This choice is no longer offered. Open the card again.",
        ),
        (
            Line::PhoneNotAccepted,
            "This phone can’t answer approvals on home-pc.",
        ),
        (
            Line::YesNotAccepted,
            "This phone isn’t set up to approve on home-pc yet. You can still decline.",
        ),
        (Line::NotAnswered, "The request wasn’t answered. Try again."),
        (
            Line::NotSent,
            "Nothing was sent. home-pc couldn’t be reached.",
        ),
    ];
    let time = |state| {
        SignedLine::Time(Timing {
            state,
            by: Clock::Computer,
        })
    };
    let signed = [
        (
            SignedLine::ChangedMeanwhile,
            "The request changed. Nothing was sent.",
        ),
        (
            SignedLine::WrongSignature,
            "The signature didn’t work. Nothing was sent.",
        ),
        (
            SignedLine::CannotBeWritten,
            "This can’t be approved on this phone.",
        ),
        (
            time(TimeState::Open),
            "The request wasn’t answered. Try again.",
        ),
        (
            time(TimeState::CheckClock),
            "Check the date and time on this phone.",
        ),
        (
            time(TimeState::PermissionOver),
            "This permission has expired.",
        ),
        (
            time(TimeState::DeliveryOver),
            "The delivery deadline has passed.",
        ),
        (
            time(TimeState::RequestOver),
            "This request has expired. The Fonso has to ask again.",
        ),
        (
            SignedLine::NotVerified,
            "The approval couldn’t be verified. Nothing was changed.",
        ),
        (
            SignedLine::TapNotSetUp,
            "Couldn’t set this up on home-pc. Try again.",
        ),
        (
            SignedLine::VaultNotAllowed {
                granted: Vec::new(),
                refused: Vec::new(),
            },
            "The vault didn’t allow this. Nothing changed.",
        ),
        (
            SignedLine::VaultNotAllowed {
                granted: vec!["one".into()],
                refused: Vec::new(),
            },
            "The vault didn’t allow everything that this automation needs, so it wasn’t installed.",
        ),
        (
            SignedLine::VaultRefused(VaultCode::Expired),
            "Nothing was allowed. This request has expired. The Fonso has to ask again.",
        ),
        (
            SignedLine::VaultNotReached,
            "The vault couldn’t be reached in time. Nothing was allowed.",
        ),
    ];
    for (line, key) in ordinary
        .into_iter()
        .chain(signed.map(|(line, key)| (Line::Signed(line), key)))
    {
        let shown = page(
            &phone_approval::Page {
                line: Some(line.clone()),
                ..blank()
            },
            &APP,
        );
        assert_eq!(text(&shown.line.unwrap()), key, "{line:?}");
    }
}

#[test]
fn each_reason_for_having_only_a_no_has_words() {
    for (reason, key) in [
        (
            OnlyDecline::NotBuilt,
            "This version of Alfonso can’t allow this kind of request. You can still decline it.",
        ),
        (
            OnlyDecline::UnknownKind,
            "This version of Alfonso can’t read this request, so it can’t be allowed here. You can still decline it.",
        ),
        (
            OnlyDecline::UnknownChoice,
            "This version of Alfonso can’t read this request, so it can’t be allowed here. You can still decline it.",
        ),
        (
            OnlyDecline::NotReadable,
            "This version of Alfonso can’t read this request, so it can’t be allowed here. You can still decline it.",
        ),
        (
            OnlyDecline::HiddenCharacters,
            "This request has characters this phone can’t show, so it can’t be allowed from here. You can still decline it.",
        ),
        (
            OnlyDecline::Input,
            "Something has to be typed in for this, and this version of Alfonso can’t do that yet. You can still decline it.",
        ),
        (OnlyDecline::NoDecline, "Answer this on another device."),
        (
            OnlyDecline::NoComputerName,
            "This phone doesn’t know which computer this is about, so it can’t be allowed from here. You can still decline it.",
        ),
        (
            OnlyDecline::AppNotProven,
            "This phone can’t prove that it runs the official Alfonso app, so it can’t approve running this command. You can still decline.",
        ),
    ] {
        assert_eq!(
            text(
                &page(
                    &phone_approval::Page {
                        only_decline: Some(reason),
                        ..blank()
                    },
                    &APP
                )
                .only_decline
                .unwrap()
            ),
            key
        );
    }
    for (reason, key) in [
        (
            OnlyNo::Unreadable("example"),
            "This request can’t be read here, so it can’t be allowed.",
        ),
        (
            OnlyNo::Choices,
            "This request can’t be read here, so it can’t be allowed.",
        ),
        (
            OnlyNo::Contradiction("example"),
            "This request contradicts itself, so it can’t be allowed. Decline it.",
        ),
        (
            OnlyNo::HiddenCharacters,
            "This request has characters this phone can’t show, so it can’t be allowed from here. You can still decline it.",
        ),
        (
            OnlyNo::HiddenValue,
            "A value in this request is hidden, and this phone can’t tell whether it changes. So it can’t be allowed here.",
        ),
        (
            OnlyNo::UnknownWord("example"),
            "This request needs a newer version of Alfonso. Update the app, or answer it on another device.",
        ),
        (
            OnlyNo::NewerVersion,
            "This request needs a newer version of Alfonso. Update the app, or answer it on another device.",
        ),
        (
            OnlyNo::MoreThanShown,
            "There’s more in this request than this version of Alfonso can show, so it can’t be allowed here.",
        ),
        (
            OnlyNo::NeedsMore,
            "This request needs something besides your approval, and this version of Alfonso can’t ask for it.",
        ),
        (
            OnlyNo::TooManyThings(5),
            "This needs 5 signatures. Answer it on a computer.",
        ),
        (
            OnlyNo::OtherComputer,
            "This automation is set to run on another computer, so it can’t be allowed here.",
        ),
        (
            OnlyNo::OtherVault,
            "This request names the vault of another computer, so you can only decline it.",
        ),
        (
            OnlyNo::NoFonso,
            "This request doesn’t say which Fonso asks, so it can’t be allowed.",
        ),
    ] {
        let signed = phone_approval::Signed {
            no_yes: Some(NoYes::OnlyNo),
            only_no: vec![reason],
            ..signed()
        };
        assert_eq!(
            text(
                &page(
                    &phone_approval::Page {
                        signed: Some(signed),
                        ..blank()
                    },
                    &APP
                )
                .signed
                .unwrap()
                .no_yes[0]
            ),
            key
        );
    }
}

#[test]
fn each_reason_a_yes_is_unavailable_has_words() {
    let base = [
        (
            NoYes::OnlyNo,
            "This request can’t be read here, so it can’t be allowed.",
        ),
        (
            NoYes::WordsNotReadable,
            "What this automation says about itself can’t be read, so it can’t be allowed here.",
        ),
        (
            NoYes::NoComputerName,
            "This phone doesn’t know which computer this is about, so it can’t be allowed from here. You can still decline it.",
        ),
        (
            NoYes::VaultRefused(VaultCode::NotFound),
            "Nothing was allowed. The computer has no such secret, or doesn’t let this phone use secrets.",
        ),
        (
            NoYes::RequestOver,
            "This request has expired. The Fonso has to ask again.",
        ),
        (
            NoYes::ComputerTooOld,
            "Update CortexKit on home-pc to approve this here.",
        ),
        (NoYes::NotReadYet, "Checking the request on home-pc…"),
        (
            NoYes::NothingOn(NothingOn::NoneOn),
            "Switch on at least one request to allow it.",
        ),
        (
            NoYes::NothingOn(NothingOn::NoLengthInCommon),
            "The requests switched on don’t share a duration. Switch one off to allow the rest.",
        ),
        (
            NoYes::NothingOn(NothingOn::NotUsable),
            "This request has changed. Open it again.",
        ),
    ];
    let here = [
        (
            NotHere::Preparing,
            "Setting up approvals from this phone for home-pc…",
        ),
        (
            NotHere::NoScreenLock,
            "To approve this, set up a screen lock on this phone.",
        ),
        (
            NotHere::NoFinger,
            "To approve this, add a fingerprint or your face in Android’s settings. On this phone, a screen lock alone isn’t enough.",
        ),
        (
            NotHere::NoSensor,
            "This phone can’t approve this. It needs a fingerprint or your face to verify it’s you, and it has no sensor for either. Approve on another device.",
        ),
        (
            NotHere::NotAccepted,
            "This phone isn’t set up to approve on home-pc yet. You can still decline.",
        ),
        (
            NotHere::NotAcceptedAtTheVault,
            "This phone isn’t set up to approve on the computer yet. You can still decline.",
        ),
        (
            NotHere::VaultTakesNoPhones,
            "Phone access is off for the vault on home-pc.",
        ),
        (
            NotHere::VaultRefusesThisPhone,
            "This phone can’t approve for this vault. Use a computer.",
        ),
        (
            NotHere::VaultWantsAWord { phone: "id".into() },
            "Confirm this phone on home-pc first. Until then, its secrets can’t be used from this phone. On home-pc, open Computers and allow vault use for this phone, or run the command below.",
        ),
        (
            NotHere::VaultIsElsewhere,
            "This is on a computer that this phone isn’t paired with. Answer on a computer.",
        ),
        (NotHere::VaultIsAway, "The computer can’t be reached."),
    ];
    for (reason, key) in base
        .into_iter()
        .chain(here.map(|(why, key)| (NoYes::NotHere(why), key)))
    {
        let signed = phone_approval::Signed {
            no_yes: Some(reason.clone()),
            ..signed()
        };
        assert_eq!(
            text(
                &page(
                    &phone_approval::Page {
                        signed: Some(signed),
                        ..blank()
                    },
                    &APP
                )
                .signed
                .unwrap()
                .no_yes[0]
            ),
            key,
            "{reason:?}"
        );
    }
    for (reason, key) in [
        (
            Pale::CannotBeSigned(OnlyNo::Choices),
            "This version of Alfonso can’t read this choice.",
        ),
        (
            Pale::ComputerTooOld,
            "Update CortexKit on home-pc to approve this here.",
        ),
        (Pale::NotReadYet, "Checking the request on home-pc…"),
        (
            Pale::NotHere(NotHere::NoScreenLock),
            "To approve this, set up a screen lock on this phone.",
        ),
    ] {
        let offer = Offer {
            id: "yes".into(),
            label: CardText {
                text: "Allow".into(),
                at: phone_approval::At::AsWritten,
            },
            detail: None,
            allows: true,
            is_dangerous: false,
            takes_two_taps: false,
            is_armed: false,
            needs_check: false,
            then_a_tap_is_enough: false,
            signs: None,
            pale: Some(reason),
            is_ready: false,
            waits_for_the_end: false,
        };
        assert_eq!(
            text(
                page(
                    &phone_approval::Page {
                        options: vec![offer],
                        ..blank()
                    },
                    &APP
                )
                .options[0]
                    .pale
                    .as_ref()
                    .unwrap()
            ),
            key
        );
    }
    for (stays_off, key) in [
        (
            StaysOff::CannotBeAllowed(OnlyNo::NewerVersion),
            "This request needs a newer version of Alfonso. Update the app, or answer it on another device.",
        ),
        (StaysOff::Over, "The time for this one is over."),
    ] {
        let one = Request {
            id: None,
            says: None,
            only_no: None,
        };
        let signed = phone_approval::Signed {
            facts: Some(Arc::new(Facts::SecretUse(SecretUse {
                requests: vec![one],
            }))),
            things: vec![Switch {
                id: None,
                is_on: false,
                can_change: false,
                stays_off: Some(stays_off),
                left_out: None,
            }],
            ..signed()
        };
        assert_eq!(
            text(
                page(
                    &phone_approval::Page {
                        signed: Some(signed),
                        ..blank()
                    },
                    &APP
                )
                .signed
                .unwrap()
                .requests[0]
                    .switch
                    .as_ref()
                    .unwrap()
            ),
            key
        );
    }
}

fn choice(lasts: Lasts) -> Choice {
    Choice {
        id: "length".into(),
        lasts: Some(lasts),
        workers: None,
        reach: Reach::ThisComputer,
        reaches_far: false,
        grant_id: None,
    }
}

#[test]
fn all_lengths_keep_their_words_and_their_exact_clock() {
    let lengths = [
        (Lasts::Once, "Once"),
        (Lasts::Day, "For a day"),
        (Lasts::Hour { ends_at_ms: 42 }, "For an hour"),
        (Lasts::HourFromNow, "For an hour after you allow it"),
        (
            Lasts::Until {
                ends_at_ms: 1_800_000_000_000,
            },
            "Until <at 1800000000000>",
        ),
        (Lasts::UntilRevoked, "Until you revoke it"),
        (
            Lasts::WhileInstalled,
            "As long as this version is installed",
        ),
    ];
    let signed = phone_approval::Signed {
        lengths: lengths.map(|(lasts, _)| choice(lasts)).into(),
        ..signed()
    };
    let source = phone_approval::Page {
        signed: Some(signed),
        end: End::At(180_000),
        ..blank()
    };
    let shown = page(&source, &APP);
    let end = shown.end.unwrap();
    assert_eq!(text(&end), "Expires in <left until 180000>");
    assert!(end.pieces.contains(&Piece::Countdown { until: 180_000 }));
    let said = shown.signed.unwrap().lengths;
    for (sentence, (_, key)) in said.iter().zip(lengths) {
        assert_eq!(text(sentence.as_ref().unwrap()), key);
    }
    assert_eq!(text(said[2].as_ref().unwrap()), "For an hour");
    assert_eq!(
        text(said[3].as_ref().unwrap()),
        "For an hour after you allow it"
    );
    let until = said[4].as_ref().unwrap();
    assert_eq!(text(until), "Until <at 1800000000000>");
    assert!(until.pieces.contains(&Piece::Time {
        at: 1_800_000_000_000,
        form: TimeForm::Moment
    }));
}

#[test]
fn verification_method_matches_the_action_on_the_button() {
    let signed = phone_approval::Signed {
        yes: Some(Yes {
            choice: choice(Lasts::Once),
            things: Vec::new(),
            is_armed: false,
        }),
        ..signed()
    };
    let source = phone_approval::Page {
        signed: Some(signed),
        ..blank()
    };
    for (method, wording) in [
        (CheckBy::Icon, "Allow once"),
        (CheckBy::Fingerprint, "Allow once with your fingerprint"),
        (CheckBy::Face, "Allow once with your face"),
        (CheckBy::ScreenLock, "Allow once with your screen lock"),
        (CheckBy::FaceId, "Allow once with Face ID"),
        (CheckBy::TouchId, "Allow once with Touch ID"),
        (CheckBy::WindowsHello, "Allow once with Windows Hello"),
        (CheckBy::Password, "Allow once with your password"),
        (CheckBy::ThenVerify, "Allow once, then verify it’s you"),
    ] {
        let said = page(
            &source,
            &App {
                check: method,
                ..APP
            },
        )
        .signed
        .unwrap()
        .yes
        .unwrap();
        assert_eq!(text(&said), wording);
        no_naked_quotes(&said);
    }
}

/// The sign on the button is the check. A small line that asks for it as well would say it twice, but the line of the second tap is another thing.
#[test]
fn a_sign_for_the_check_leaves_no_words_for_it_below_the_button() {
    let offer = phone_approval::Offer {
        id: "yes".into(),
        label: CardText {
            text: "Run once".into(),
            at: phone_approval::At::AsWritten,
        },
        detail: None,
        allows: true,
        is_dangerous: false,
        takes_two_taps: false,
        is_armed: false,
        needs_check: true,
        then_a_tap_is_enough: false,
        signs: None,
        pale: None,
        is_ready: true,
        waits_for_the_end: false,
    };
    let below = |check, is_armed| {
        let source = phone_approval::Page {
            options: vec![phone_approval::Offer {
                is_armed,
                ..offer.clone()
            }],
            ..blank()
        };
        let said = page(&source, &App { check, ..APP }).options.remove(0);
        said.hint.map(|hint| text(&hint))
    };
    assert_eq!(below(CheckBy::Icon, false), None);
    assert!(below(CheckBy::ThenVerify, false).is_some());
    assert!(below(CheckBy::Icon, true).is_some());
}
