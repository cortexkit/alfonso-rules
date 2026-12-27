use std::sync::Arc;

use approval_words::{App, CheckBy, Key, Moment, Part, page, text};
use phone_approval::{
    AtVault, By, CardText, End, Ending, Gone, Line, NoCheck, NoYes, NotHere, Offer, OnlyDecline,
    Outcome, Pale, Settled, SignedLine, State, StaysOff, Switch, Without, Yes,
};
use phone_signed::{
    Choice, Clock, Facts, Lasts, NothingOn, OnlyNo, Reach, Request, SecretUse, TimeState, Timing,
};
use service_answers::VaultCode;

use super::{APP, blank, no_naked_quotes, signed};

#[test]
fn each_state_has_its_heading_or_deliberate_silence() {
    let cases = [
        (State::Looking, Some(Key::ApprovalOpening)),
        (State::Away, Some(Key::CantReach)),
        (State::Open { without: None }, None),
        (
            State::Open {
                without: Some(Without::OnlyInforms),
            },
            Some(Key::ApprovalInforms),
        ),
        (
            State::Open {
                without: Some(Without::Elsewhere),
            },
            Some(Key::ApprovalElsewhere),
        ),
        (
            State::Checking {
                option: "yes".into(),
            },
            Some(Key::ApprovalVerifying),
        ),
        (
            State::Signing {
                length: "once".into(),
            },
            Some(Key::ApprovalVerifying),
        ),
        (
            State::Sending {
                option: "yes".into(),
            },
            Some(Key::ApprovalSending),
        ),
        (State::GivesWay, None),
        (State::AtTheVault(AtVault::Asking), Some(Key::VaultAsking)),
        (
            State::AtTheVault(AtVault::Unsure),
            Some(Key::ApprovalUnsure),
        ),
        (State::AtTheVault(AtVault::Telling), Some(Key::VaultTelling)),
        (
            State::AtTheVault(AtVault::NotHeard),
            Some(Key::VaultNotHeard),
        ),
        (
            State::AtTheVault(AtVault::MayBeAllowed),
            Some(Key::VaultMaybe),
        ),
        (State::Unsure, Some(Key::ApprovalUnsure)),
        (State::NotKnown, Some(Key::ApprovalNotKnown)),
        (State::Over, Some(Key::ApprovalExpired)),
        (
            State::Settled(settled(Ending::Expired, None)),
            Some(Key::ApprovalExpiredUnanswered),
        ),
        (State::Unreadable, Some(Key::ApprovalElsewhere)),
        (State::Gone(Gone::NotThere), Some(Key::ApprovalGone)),
        (
            State::Gone(Gone::FonsoDecides),
            Some(Key::ApprovalFonsoDecides),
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
        assert_eq!(shown.state.map(|one| one.title.key), expected, "{state:?}");
    }
    let shown = page(
        &phone_approval::Page {
            state: State::Away,
            line: Some(Line::PhoneNotAccepted),
            ..blank()
        },
        &APP,
    );
    assert_eq!(shown.state.unwrap().title.key, Key::LinePhoneNotAccepted);
    assert_eq!(shown.line, None, "don't repeat the title below itself");
}

#[test]
fn choices_that_fell_away_are_named_and_counted() {
    let said = |names: &[&str], more| {
        let line = Line::ChoicesGone {
            names: names.iter().map(|one| CardText((*one).into())).collect(),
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
        (Ending::Allowed(None), Key::ApprovalYouAllowed),
        (Ending::Declined(None), Key::ApprovalYouDeclined),
        (Ending::Unclear(None), Key::ApprovalUnclear),
        (Ending::Expired, Key::ApprovalExpiredUnanswered),
        (Ending::Withdrawn, Key::ApprovalWithdrawn),
        (Ending::AccessAdded, Key::ApprovalAccessAdded),
    ] {
        let state = State::Settled(settled(ending, Some(Outcome::Done)));
        let heading = page(&phone_approval::Page { state, ..blank() }, &APP)
            .state
            .unwrap();
        assert_eq!(heading.title.key, expected);
        assert_eq!(
            heading.line.map(|line| line.key),
            (expected == Key::ApprovalYouAllowed).then_some(Key::OutcomeDone)
        );
    }
    for (outcome, key) in [
        (None, Key::OutcomeWaiting),
        (Some(Outcome::Done), Key::OutcomeDone),
        (Some(Outcome::NotDone(None)), Key::OutcomeNotDone),
        (
            Some(Outcome::NotDone(Some("session_ended".into()))),
            Key::OutcomeChatEnded,
        ),
        (
            Some(Outcome::NotDone(Some("target_gone".into()))),
            Key::OutcomeTargetGone,
        ),
        (
            Some(Outcome::NotDone(Some("grant_store_unavailable".into()))),
            Key::OutcomeNotRecorded,
        ),
        (
            Some(Outcome::NotDone(Some("refused_at_dispatch".into()))),
            Key::OutcomeRefused,
        ),
        (Some(Outcome::NotKnown), Key::OutcomeUnknown),
        (
            Some(Outcome::Other("not_app_copy".into())),
            Key::OutcomeNewer,
        ),
    ] {
        let state = State::Settled(settled(Ending::Allowed(None), outcome));
        assert_eq!(
            page(&phone_approval::Page { state, ..blank() }, &APP)
                .state
                .unwrap()
                .line
                .unwrap()
                .key,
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
        (Line::Changed, Key::LineChanged),
        (Line::Replaced, Key::LineReplaced),
        (Line::TextChanged, Key::TextChanged),
        (
            Line::WrongChoices {
                section: "any".into(),
            },
            Key::LineWrongChoices,
        ),
        (Line::NothingApproved, Key::LineNothingApproved),
        (Line::ConfirmationNowNeeded, Key::LineConfirmationNowNeeded),
        (Line::NoCheck(NoCheck::NoScreenLock), Key::LineNoScreenLock),
        (Line::NoCheck(NoCheck::NoFinger), Key::LineNoFinger),
        (Line::NoCheck(NoCheck::NoSensor), Key::LineNoSensor),
        (Line::NoCheck(NoCheck::KeyGone), Key::LineKeyGone),
        (Line::NoCheck(NoCheck::Other), Key::LineNoCheck),
        (Line::NotOffered, Key::LineNotOffered),
        (Line::PhoneNotAccepted, Key::LinePhoneNotAccepted),
        (Line::NotAnswered, Key::LineNotAnswered),
        (Line::NotSent, Key::LineNotSent),
    ];
    let time = |state| {
        SignedLine::Time(Timing {
            state,
            by: Clock::Computer,
        })
    };
    let signed = [
        (SignedLine::ChangedMeanwhile, Key::SignedChanged),
        (SignedLine::WrongSignature, Key::SignedWrong),
        (SignedLine::CannotBeWritten, Key::SignedCannot),
        (time(TimeState::Open), Key::LineNotAnswered),
        (time(TimeState::CheckClock), Key::SignedCheckClock),
        (time(TimeState::PermissionOver), Key::SignedPermissionOver),
        (time(TimeState::DeliveryOver), Key::SignedDeliveryOver),
        (time(TimeState::RequestOver), Key::CodeExpired),
        (SignedLine::NotVerified, Key::SignedNotVerified),
        (SignedLine::TapNotSetUp, Key::SignedTapNotSetUp),
        (
            SignedLine::VaultNotAllowed {
                granted: Vec::new(),
                refused: Vec::new(),
            },
            Key::SignedVaultRefused,
        ),
        (
            SignedLine::VaultNotAllowed {
                granted: vec!["one".into()],
                refused: Vec::new(),
            },
            Key::SignedVaultNotAll,
        ),
        (
            SignedLine::VaultRefused(VaultCode::Expired),
            Key::NothingAllowed,
        ),
        (SignedLine::VaultNotReached, Key::SignedVaultAway),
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
        assert_eq!(shown.line.unwrap().key, key, "{line:?}");
    }
}

#[test]
fn each_reason_for_having_only_a_no_has_words() {
    for (reason, key) in [
        (OnlyDecline::NotBuilt, Key::ApprovalNotBuilt),
        (OnlyDecline::UnknownKind, Key::OnlyUnreadableNobody),
        (OnlyDecline::UnknownChoice, Key::OnlyUnreadableNobody),
        (OnlyDecline::NotReadable, Key::OnlyUnreadableNobody),
        (OnlyDecline::HiddenCharacters, Key::OnlyHidden),
        (OnlyDecline::Input, Key::OnlyInput),
        (OnlyDecline::NoDecline, Key::ApprovalElsewhere),
        (OnlyDecline::NoComputerName, Key::OnlyNoComputer),
        (OnlyDecline::AppNotProven, Key::OnlyAppNotProven),
    ] {
        assert_eq!(
            page(
                &phone_approval::Page {
                    only_decline: Some(reason),
                    ..blank()
                },
                &APP
            )
            .only_decline
            .unwrap()
            .key,
            key
        );
    }
    for (reason, key) in [
        (OnlyNo::Unreadable("example"), Key::NoUnreadable),
        (OnlyNo::Choices, Key::NoUnreadable),
        (OnlyNo::Contradiction("example"), Key::NoContradicts),
        (OnlyNo::HiddenCharacters, Key::OnlyHidden),
        (OnlyNo::HiddenValue, Key::NoHiddenValue),
        (OnlyNo::UnknownWord("example"), Key::NoNewer),
        (OnlyNo::NewerVersion, Key::NoNewer),
        (OnlyNo::MoreThanShown, Key::NoMoreThanShown),
        (OnlyNo::NeedsMore, Key::NoNeedsMore),
        (OnlyNo::TooManyThings(5), Key::NoTooMany),
        (OnlyNo::OtherComputer, Key::NoOtherComputer),
        (OnlyNo::OtherVault, Key::NoOtherVault),
        (OnlyNo::NoFonso, Key::NoFonso),
    ] {
        let signed = phone_approval::Signed {
            no_yes: Some(NoYes::OnlyNo),
            only_no: vec![reason],
            ..signed()
        };
        assert_eq!(
            page(
                &phone_approval::Page {
                    signed: Some(signed),
                    ..blank()
                },
                &APP
            )
            .signed
            .unwrap()
            .no_yes[0]
                .key,
            key
        );
    }
}

#[test]
fn each_reason_a_yes_is_unavailable_has_words() {
    let base = [
        (NoYes::OnlyNo, Key::NoUnreadable),
        (NoYes::WordsNotReadable, Key::NoWordsUnreadable),
        (NoYes::NoComputerName, Key::OnlyNoComputer),
        (
            NoYes::VaultRefused(VaultCode::NotFound),
            Key::NothingAllowed,
        ),
        (NoYes::RequestOver, Key::NoRequestOver),
        (NoYes::ComputerTooOld, Key::NoTooOld),
        (NoYes::NotReadYet, Key::NoNotReadYet),
        (NoYes::NothingOn(NothingOn::NoneOn), Key::OnNone),
        (
            NoYes::NothingOn(NothingOn::NoLengthInCommon),
            Key::OnNoLength,
        ),
        (NoYes::NothingOn(NothingOn::NotUsable), Key::OnNotUsable),
    ];
    let here = [
        (NotHere::Preparing, Key::HerePreparing),
        (NotHere::NoScreenLock, Key::HereNoLock),
        (NotHere::NoFinger, Key::HereNoFinger),
        (NotHere::NoSensor, Key::HereNoSensor),
        (NotHere::NotAccepted, Key::HereNotAccepted),
        (NotHere::NotAcceptedAtTheVault, Key::HereNotAccepted),
        (NotHere::VaultTakesNoPhones, Key::HereNoPhones),
        (NotHere::VaultRefusesThisPhone, Key::HereRefused),
        (
            NotHere::VaultWantsAWord { phone: "id".into() },
            Key::HereConfirm,
        ),
        (NotHere::VaultIsElsewhere, Key::HereElsewhere),
        (NotHere::VaultIsAway, Key::HereAway),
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
            page(
                &phone_approval::Page {
                    signed: Some(signed),
                    ..blank()
                },
                &APP
            )
            .signed
            .unwrap()
            .no_yes[0]
                .key,
            key,
            "{reason:?}"
        );
    }
    for (reason, key) in [
        (Pale::CannotBeSigned(OnlyNo::Choices), Key::ChoiceUnreadable),
        (Pale::ComputerTooOld, Key::NoTooOld),
        (Pale::NotReadYet, Key::NoNotReadYet),
        (Pale::NotHere(NotHere::NoScreenLock), Key::HereNoLock),
    ] {
        let offer = Offer {
            id: "yes".into(),
            label: CardText("Allow".into()),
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
                .key,
            key
        );
    }
    for (stays_off, key) in [
        (
            StaysOff::CannotBeAllowed(OnlyNo::NewerVersion),
            Key::NoNewer,
        ),
        (StaysOff::Over, Key::ThingOver),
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
                stays_off: Some(stays_off),
                left_out: None,
            }],
            ..signed()
        };
        assert_eq!(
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
                .key,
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
        (Lasts::Once, Key::LastsOnce),
        (Lasts::Day, Key::LastsDay),
        (Lasts::Hour { ends_at_ms: 42 }, Key::LastsHour),
        (Lasts::HourFromNow, Key::LastsHourFromNow),
        (
            Lasts::Until {
                ends_at_ms: 1_800_000_000_000,
            },
            Key::LastsUntil,
        ),
        (Lasts::UntilRevoked, Key::LastsRevoked),
        (Lasts::WhileInstalled, Key::LastsInstalled),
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
    assert_eq!(text(&shown.end.unwrap()), "Expires in <left until 180000>");
    let said = shown.signed.unwrap().lengths;
    for (sentence, (_, key)) in said.iter().zip(lengths) {
        assert_eq!(sentence.as_ref().unwrap().key, key);
    }
    assert_eq!(text(said[2].as_ref().unwrap()), "For an hour");
    assert_eq!(
        text(said[3].as_ref().unwrap()),
        "For an hour after you allow it"
    );
    let until = said[4].as_ref().unwrap();
    assert_eq!(text(until), "Until <at 1800000000000>");
    assert!(until.parts.contains(&Part::Moment(Moment::At {
        at: 1_800_000_000_000
    })));
}

#[test]
fn verification_method_is_the_outer_sentence() {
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
    for (method, key, wording) in [
        (
            CheckBy::Fingerprint,
            Key::WithFingerprint,
            "Allow once with your fingerprint",
        ),
        (CheckBy::Face, Key::WithFace, "Allow once with your face"),
        (
            CheckBy::ScreenLock,
            Key::WithScreenLock,
            "Allow once with your screen lock",
        ),
        (CheckBy::FaceId, Key::WithFaceId, "Allow once with Face ID"),
        (
            CheckBy::TouchId,
            Key::WithTouchId,
            "Allow once with Touch ID",
        ),
        (
            CheckBy::WindowsHello,
            Key::WithWindowsHello,
            "Allow once with Windows Hello",
        ),
        (
            CheckBy::Password,
            Key::WithPassword,
            "Allow once with your password",
        ),
        (
            CheckBy::ThenVerify,
            Key::WithThenVerify,
            "Allow once, then verify it’s you",
        ),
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
        assert_eq!(said.key, key);
        assert_eq!(text(&said), wording);
        no_naked_quotes(&said);
    }
}
