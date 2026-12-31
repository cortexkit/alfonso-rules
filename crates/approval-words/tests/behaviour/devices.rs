use std::sync::Arc;

use super::text;
use crate::page;
use approval_words::{App, CheckBy, Device};
use phone_approval::{
    By, CardText, End, Ending, Line, NoCheck, NoYes, NotHere, OnlyDecline, Outcome, Page,
    Paragraph, Programs, ProgramsAre, Settled, SignedLine, State, TicksAllow, What,
};
use phone_signed::{
    Asker, Clock, Decision, Destination, Facts, Lasts, Named, NothingOn, OnlyNo, Permission,
    Request, Row, SecretUse, Subject, SubjectKind, TimeState, Timing, Use, Vault, VaultAccess,
    VaultChange, VaultEntries, VaultGrant, VaultRight, Wants, Who as VaultWho,
};
use sentences::{Language, Sentence};
use service_answers::VaultCode;

use super::{APP, blank, no_naked_quotes, signed};

pub(super) fn app_for(device: Device) -> App<'static> {
    App {
        language: Language::English,
        check: CheckBy::Fingerprint,
        device,
        computer: &|id| (id == "fed-computer:v1").then(|| "vault-pc".to_owned()),
        ..super::APP
    }
}

pub(super) fn named_fonso(name: Option<&str>) -> Named {
    Named {
        id: "agent_tally".into(),
        name: name.map(str::to_owned),
        named_by: "app".into(),
        needs_id: false,
    }
}

pub(super) fn permission(decision: Decision, count: usize) -> Permission {
    let row = Row {
        signs_in: false,
        holder: phone_signed::Holder::Fonso {
            name: named_fonso(Some("Tally")),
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
            destination: Some(Destination::Key {
                rules: Vec::new(),
                location: "authorization_bearer".into(),
            }),
        },
        resource: None,
        abilities: Vec::new(),
        methods: Vec::new(),
    };
    Permission {
        issuer: "claustrum".into(),
        decision,
        rows: vec![row; count],
        computers: Vec::new(),
        replaces: Vec::new(),
        records: Vec::new(),
        request: None,
    }
}

pub(super) fn secret_request() -> Request {
    Request {
        id: Some("r1".into()),
        only_no: None,
        says: Some(Use {
            signs_in: false,
            wants: Wants::Secret {
                name: "harbour".into(),
                secret_version: "1".into(),
                goes_to: Destination::Key {
                    rules: Vec::new(),
                    location: "authorization_bearer".into(),
                },
            },
            asks: Asker {
                fonso: Some(named_fonso(Some("Tally"))),
                part: phone_signed::Part::Itself,
                chat_owner: "chats".into(),
                chat: "H".into(),
                chat_epoch: 1,
            },
            workers: false,
            vault: Vault {
                id: "fed-computer:v1".into(),
                name: Some("vault-pc".into()),
            },
            asked_from: None,
            lengths: Vec::new(),
            ends_at_ms: 10_000,
        }),
    }
}

fn what(kind: phone_approval::Kind, has_sign_in: bool) -> Arc<What> {
    Arc::new(What {
        has_sign_in,
        ..super::what(kind)
    })
}

fn settled_page(kind: phone_approval::Kind, how: Ending, outcome: Option<Outcome>) -> Page {
    Page {
        what: Some(what(kind, false)),
        state: State::Settled(Settled {
            how,
            by: By::ThisPhone,
            at: None,
            lasting: Vec::new(),
            outcome,
            replaced_by: None,
        }),
        ..blank()
    }
}

fn heading_text(shown: &approval_words::Shown) -> String {
    let state = shown.state.as_ref().expect("state heading");
    match &state.line {
        Some(line) => format!("{} | {}", text(&state.title), text(line)),
        None => text(&state.title),
    }
}

#[test]
fn changed_sentences_for_every_device_apply_on_android_too() {
    // PermissionMany: three question forms instead of a question with a sentence stuck to it.
    for (decision, expected) in [
        (Decision::Use, "Allow these 2 permissions?"),
        (Decision::KeepExisting, "Keep these 2 permissions?"),
        (Decision::Install, "Install this and allow 2 permissions?"),
        (
            Decision::InstallAndUse,
            "Install this and allow 2 permissions?",
        ),
    ] {
        let facts = Facts::Permissions(vec![permission(decision, 1), permission(decision, 1)]);
        let shown = page(
            &Page {
                signed: Some(phone_approval::Signed {
                    facts: Some(Arc::new(facts)),
                    ..signed()
                }),
                ..blank()
            },
            &APP,
        );
        assert_eq!(
            text(&shown.signed.unwrap().question.title),
            expected,
            "{decision:?}"
        );
    }

    // While what happened to an answer is unsure, the line says the answer is being checked.
    let unsure = page(
        &Page {
            state: State::Unsure,
            ..blank()
        },
        &APP,
    );
    assert_eq!(text(&unsure.state.unwrap().title), "Checking your answer…");

    // A request past its deadline uses the same expiry words as an answer refused for expiry.
    let over = page(
        &Page {
            signed: Some(phone_approval::Signed {
                no_yes: Some(NoYes::RequestOver),
                ..signed()
            }),
            ..blank()
        },
        &APP,
    );
    assert_eq!(
        text(&over.signed.unwrap().no_yes[0]),
        "This request has expired. The Fonso has to ask again."
    );

    // HereNotAccepted drops "permissions" on Android too.
    let not_accepted = page(
        &Page {
            signed: Some(phone_approval::Signed {
                no_yes: Some(NoYes::NotHere(NotHere::NotAccepted)),
                ..signed()
            }),
            ..blank()
        },
        &APP,
    );
    assert_eq!(
        text(&not_accepted.signed.unwrap().no_yes[0]),
        "This phone isn’t set up to approve on home-pc yet. You can still decline."
    );

    // Settings and vault access outcomes replace only the waiting line; a declined settings card has no line.
    assert_eq!(
        heading_text(&page(
            &settled_page(phone_approval::Kind::Settings, Ending::Allowed(None), None),
            &APP,
        )),
        "You allowed it | The computer checks the approval before it changes anything."
    );
    let declined_settings = page(
        &settled_page(phone_approval::Kind::Settings, Ending::Declined(None), None),
        &APP,
    );
    let declined_state = declined_settings.state.unwrap();
    assert_eq!(text(&declined_state.title), "You declined it");
    assert_eq!(
        declined_state.line, None,
        "no line below a declined settings title"
    );
    assert_eq!(
        heading_text(&page(
            &settled_page(
                phone_approval::Kind::Consent,
                Ending::Allowed(None),
                Some(Outcome::Awaited),
            ),
            &APP,
        )),
        "You allowed it | Waiting for the Fonso to act on it."
    );

    // Without a word from the computer about a report, none may ever come. One that does come still gets its sentence.
    for (outcome, expected) in [
        (None, "You allowed it"),
        (
            Some(Outcome::NotKnown),
            "You allowed it | Approved; the result is unknown",
        ),
    ] {
        assert_eq!(
            heading_text(&page(
                &settled_page(
                    phone_approval::Kind::Consent,
                    Ending::Allowed(None),
                    outcome,
                ),
                &APP,
            )),
            expected
        );
    }

    // A command can still be running when its start is reported.
    assert_eq!(
        heading_text(&page(
            &settled_page(
                phone_approval::Kind::SandboxEscape,
                Ending::Allowed(None),
                Some(Outcome::Done),
            ),
            &APP,
        )),
        "You allowed it | It has started."
    );

    for (change, expected) in [
        (
            VaultChange::TakesIn {
                asked_name: "mailer".into(),
                label: None,
                gets: Vec::new(),
            },
            "You allowed it | The plugin can sign in now.",
        ),
        (
            VaultChange::Gives(VaultGrant {
                entries: VaultEntries::One("apikey:one".into()),
                right: VaultRight::Read,
            }),
            "You allowed it | It can use this access now.",
        ),
    ] {
        let access = VaultAccess {
            request_id: "req-1".into(),
            vault: None,
            who: VaultWho::Plugin("mailer".into()),
            change,
            change_digest: "cd".repeat(32),
            made_at_ms: 1,
            ends_at_ms: 2,
        };
        let shown = page(
            &Page {
                what: Some(what(phone_approval::Kind::VaultAccess, false)),
                state: State::Settled(Settled {
                    how: Ending::Allowed(None),
                    by: By::ThisPhone,
                    at: None,
                    lasting: Vec::new(),
                    outcome: None,
                    replaced_by: None,
                }),
                signed: Some(phone_approval::Signed {
                    facts: Some(Arc::new(Facts::VaultAccess(access))),
                    ..signed()
                }),
                ..blank()
            },
            &APP,
        );
        assert_eq!(heading_text(&shown), expected);
    }

    // ApprovalSignInOn keeps its title and gains the line about where the button is.
    let sign_in = page(
        &Page {
            what: Some(what(phone_approval::Kind::Consent, true)),
            ..blank()
        },
        &APP,
    );
    let heading = sign_in.details.sign_in.expect("sign-in words");
    assert_eq!(text(&heading.title), "Sign in on home-pc");
    assert_eq!(
        heading.line.map(|line| text(&line)).as_deref(),
        Some("This card has the button there, in Alfonso.")
    );
}

#[test]
fn an_ended_request_no_longer_sends_anybody_to_the_button_on_the_computer() {
    let shown = |state| {
        page(
            &Page {
                state,
                what: Some(what(phone_approval::Kind::Consent, true)),
                ..blank()
            },
            &APP,
        )
    };
    let settled = |how| {
        State::Settled(Settled {
            how,
            by: By::Somebody,
            at: None,
            lasting: Vec::new(),
            outcome: None,
            replaced_by: None,
        })
    };
    for state in [
        settled(Ending::Allowed(None)),
        settled(Ending::Declined(None)),
        settled(Ending::AccessAdded),
        settled(Ending::PersonStopped),
        State::Over,
        State::Gone(phone_approval::Gone::NotThere),
    ] {
        assert!(shown(state.clone()).details.sign_in.is_none(), "{state:?}");
    }
    for state in [
        State::Open { without: None },
        State::Sending {
            option: "not_now".into(),
        },
    ] {
        assert!(shown(state.clone()).details.sign_in.is_some(), "{state:?}");
    }
}

#[test]
fn then_verify_check_says_action_then_verify_it_is_you() {
    let signed_card = phone_approval::Signed {
        yes: Some(phone_approval::Yes {
            choice: phone_signed::Choice {
                id: "hour".into(),
                lasts: Some(Lasts::HourFromNow),
                workers: None,
                reach: phone_signed::Reach::ThisComputer,
                reaches_far: false,
                grant_id: None,
            },
            things: Vec::new(),
            is_armed: false,
        }),
        ..signed()
    };
    let mut app = app_for(Device::Computer);
    app.check = CheckBy::ThenVerify;
    let shown = page(
        &Page {
            signed: Some(signed_card),
            ..blank()
        },
        &app,
    );
    assert_eq!(
        text(&shown.signed.unwrap().yes.unwrap()),
        "Allow, then verify it’s you"
    );
}

#[test]
fn key_gone_line_keeps_android_text_and_uses_device_words_elsewhere() {
    for (device, expected) in [
        (
            Device::AndroidPhone,
            "Android has deleted this phone’s approval key, for example because the screen lock was changed. Set up approvals again.",
        ),
        (
            Device::IPhone,
            "This iPhone can’t use its approval key any more. Set up approvals again.",
        ),
        (
            Device::IPad,
            "This iPad can’t use its approval key any more. Set up approvals again.",
        ),
        (
            Device::Computer,
            "This computer can’t use its approval key any more. Set up approvals again.",
        ),
    ] {
        let shown = page(
            &Page {
                line: Some(Line::NoCheck(NoCheck::KeyGone)),
                ..blank()
            },
            &app_for(device),
        );
        let line = shown.line.expect("key-gone line");
        assert_eq!(text(&line), expected, "{device:?}");
    }
}

fn device_sentences(device: Device) -> Vec<Sentence> {
    let app = app_for(device);
    let mut sentences = Vec::new();

    let lines = [
        Line::NoCheck(NoCheck::NoScreenLock),
        Line::NoCheck(NoCheck::NoFinger),
        Line::NoCheck(NoCheck::NoSensor),
        Line::NoCheck(NoCheck::KeyGone),
        Line::NoCheck(NoCheck::Other),
        Line::PhoneNotAccepted,
        Line::YesNotAccepted,
        Line::Signed(SignedLine::CannotBeWritten),
        Line::Signed(SignedLine::Time(Timing {
            state: TimeState::CheckClock,
            by: Clock::Computer,
        })),
        Line::Signed(SignedLine::VaultRefused(VaultCode::Other("x".into()))),
    ];
    for line in lines {
        let shown = page(
            &Page {
                line: Some(line),
                ..blank()
            },
            &app,
        );
        if let Some(said) = shown.line {
            sentences.push(said);
        }
        if let Some(state) = shown.state {
            sentences.push(state.title);
        }
    }

    let away_refused = page(
        &Page {
            state: State::Away,
            line: Some(Line::PhoneNotAccepted),
            ..blank()
        },
        &app,
    );
    sentences.push(away_refused.state.unwrap().title);

    let end_unknown = page(
        &Page {
            end: End::NotKnown,
            ..blank()
        },
        &app,
    );
    sentences.push(end_unknown.end.unwrap());

    for decline in [
        OnlyDecline::NotBuilt,
        OnlyDecline::UnknownKind,
        OnlyDecline::UnknownChoice,
        OnlyDecline::NotReadable,
        OnlyDecline::HiddenCharacters,
        OnlyDecline::Input,
        OnlyDecline::NoDecline,
        OnlyDecline::NoComputerName,
    ] {
        let shown = page(
            &Page {
                only_decline: Some(decline),
                ..blank()
            },
            &app,
        );
        sentences.push(shown.only_decline.unwrap());
    }

    for are in [
        ProgramsAre::Offered,
        ProgramsAre::NotVisible,
        ProgramsAre::NotPlain,
        ProgramsAre::Allowed,
    ] {
        let shown = page(
            &Page {
                programs: Some(Programs {
                    project: CardText {
                        text: "proj".into(),
                        at: phone_approval::At::AsWritten,
                    },
                    marked_project: Paragraph { parts: Vec::new() },
                    marked_programs: Vec::new(),
                    programs: Vec::new(),
                    worktrees: None,
                    are,
                }),
                ..blank()
            },
            &app,
        );
        sentences.extend(shown.programs.unwrap().note);
    }

    let here_reasons = [
        NotHere::Preparing,
        NotHere::NoScreenLock,
        NotHere::NoFinger,
        NotHere::NoSensor,
        NotHere::NotAccepted,
        NotHere::NotAcceptedAtTheVault,
        NotHere::VaultTakesNoPhones,
        NotHere::VaultRefusesThisPhone,
        NotHere::VaultWantsAWord { phone: "fp".into() },
        NotHere::VaultIsElsewhere,
        NotHere::VaultIsAway,
    ];
    let mut no_yes_reasons: Vec<NoYes> = here_reasons
        .into_iter()
        .map(NoYes::NotHere)
        .chain([
            NoYes::OnlyNo,
            NoYes::WordsNotReadable,
            NoYes::NoComputerName,
            NoYes::RequestOver,
            NoYes::NothingOn(NothingOn::NoneOn),
        ])
        .collect();
    let only_nos = [
        OnlyNo::Unreadable("x"),
        OnlyNo::Choices,
        OnlyNo::Contradiction("x"),
        OnlyNo::HiddenCharacters,
        OnlyNo::HiddenValue,
        OnlyNo::UnknownWord("x"),
        OnlyNo::NewerVersion,
        OnlyNo::MoreThanShown,
        OnlyNo::NeedsMore,
        OnlyNo::TooManyThings(4),
        OnlyNo::OtherComputer,
        OnlyNo::OtherVault,
        OnlyNo::NoFonso,
    ];
    for why in only_nos {
        no_yes_reasons.push(NoYes::OnlyNo);
        let with_only_no = page(
            &Page {
                signed: Some(phone_approval::Signed {
                    no_yes: Some(NoYes::OnlyNo),
                    only_no: vec![why],
                    ..signed()
                }),
                ..blank()
            },
            &app,
        );
        let said = with_only_no.signed.unwrap();
        // Nothing of the card could be read. Whether another device helps depends on the reason.
        let is_wrong_itself = matches!(why, OnlyNo::Contradiction(_) | OnlyNo::NoFonso);
        assert_eq!(
            text(&said.question.title),
            if is_wrong_itself {
                "This request can only be declined."
            } else {
                "Answer this on another device."
            }
        );
        sentences.push(said.question.title);
        sentences.extend(said.no_yes);

        let ticks = page(
            &Page {
                ticks_allow: Some(TicksAllow::CannotBeSigned(why)),
                ..blank()
            },
            &app,
        );
        sentences.extend(ticks.ticks.and_then(|ticks| ticks.reason));
    }

    let vault_codes = [
        VaultCode::ApprovalInvalid,
        VaultCode::PhoneNotRegistered,
        VaultCode::PhoneNotAttested,
        VaultCode::PhoneKeyConflict,
        VaultCode::ApprovalKeyUnproven,
        VaultCode::PairingUnavailable,
        VaultCode::StoreError,
        VaultCode::NotFound,
        VaultCode::PhoneAccessOff,
        VaultCode::LocalProgramsDisabled,
        VaultCode::HomeElsewhere,
        VaultCode::SetupIncomplete,
        VaultCode::RemoteSetupIncomplete,
        VaultCode::AlreadyDecided,
        VaultCode::Expired,
        VaultCode::StatementChanged,
        VaultCode::PrincipalNotEnrolled,
        VaultCode::EnrollmentNameInUse,
        VaultCode::EnrollmentNameHasGrants,
        VaultCode::GrantConflict,
        VaultCode::CredentialReplaced,
        VaultCode::GrantRevocationsPending,
        VaultCode::LimitExceeded,
        VaultCode::InvalidParams,
        VaultCode::UnknownMethod,
        VaultCode::Other("new_code".into()),
    ];
    for code in vault_codes {
        no_yes_reasons.push(NoYes::VaultRefused(code.clone()));
        let via_line = page(
            &Page {
                line: Some(Line::Signed(SignedLine::VaultRefused(code))),
                ..blank()
            },
            &app,
        );
        sentences.push(via_line.line.unwrap());
    }

    for reason in no_yes_reasons {
        let shown = page(
            &Page {
                signed: Some(phone_approval::Signed {
                    no_yes: Some(reason),
                    only_no: vec![OnlyNo::Contradiction("x")],
                    ..signed()
                }),
                ..blank()
            },
            &app,
        );
        let signed_words = shown.signed.unwrap();
        sentences.extend(signed_words.no_yes);
        sentences.extend(signed_words.open_settings);
    }

    // Permission facts exercise holder, unnamed rows and asks-unknown sentences.
    let mut many_permission = permission(Decision::Use, 1);
    many_permission.rows[0].holder = phone_signed::Holder::Fonso {
        name: named_fonso(None),
        workers: None,
    };
    many_permission.rows[0].subject.kind = SubjectKind::Bot;
    many_permission.rows[0].subject.name.name = None;
    let mut use_ = secret_request();
    if let Some(says) = &mut use_.says {
        says.asks.fonso = Some(named_fonso(None));
    }
    for facts in [
        Facts::Permission(many_permission),
        Facts::SecretUse(SecretUse {
            requests: vec![use_],
        }),
    ] {
        let shown = page(
            &Page {
                signed: Some(phone_approval::Signed {
                    facts: Some(Arc::new(facts)),
                    ..signed()
                }),
                ..blank()
            },
            &app,
        );
        let signed_words = shown.signed.unwrap();
        sentences.push(signed_words.question.title);
        for permission in &signed_words.permissions {
            for row in &permission.rows {
                sentences.push(row.holder.clone());
                sentences.push(row.subject.clone());
                sentences.extend(row.unnamed.clone());
            }
        }
    }

    for sentence in &sentences {
        no_naked_quotes(sentence);
    }
    sentences
}

#[test]
fn no_device_sensitive_sentence_leaks_android_or_this_phone_to_other_devices() {
    for device in [Device::IPhone, Device::IPad, Device::Computer] {
        let sentences = device_sentences(device);
        assert!(sentences.len() > 100, "{device:?}: {}", sentences.len());
        for sentence in &sentences {
            let rendered = text(sentence);
            assert!(
                !rendered.contains("Android"),
                "{device:?} leaked Android: {rendered} ({sentence:?})"
            );
            assert!(
                !rendered.to_lowercase().contains("this phone"),
                "{device:?} leaked this phone: {rendered}"
            );
            assert!(
                !rendered.contains('{') && !rendered.contains('}'),
                "{device:?} left a raw place in {rendered}"
            );
        }

        // The setting's own name stays even off Android.
        assert!(
            sentences
                .iter()
                .any(|s| text(s) == "Phone access is off for the vault on home-pc."),
            "{device:?} lost Phone access setting name"
        );
    }

    // Android's own rendered words stay what they were, apart from the changes asserted above.
    let android: Vec<String> = device_sentences(Device::AndroidPhone)
        .iter()
        .map(text)
        .collect();
    for expected in [
        "This phone doesn’t have a screen lock, so it can’t verify it’s you. Set one up in Android’s settings.",
        "To approve this, set up a screen lock on this phone.",
        "This phone couldn’t verify it’s you. Try again.",
        "This phone can’t answer approvals on home-pc.",
        "This can’t be approved on this phone.",
        "Check the date and time on this phone.",
        "It’s still open. This phone doesn’t know until when.",
        "Phone access is off for the vault on home-pc.",
        "A Fonso this phone doesn’t know",
        "It has no name that this phone can check.",
        "Nothing was allowed. The computer holds other keys for this phone. This phone can’t store or approve secrets until it’s paired again.",
        "Confirm this phone on home-pc first. Until then, its secrets can’t be used from this phone. On home-pc, open Computers and allow vault use for this phone, or run the command below.",
    ] {
        assert!(
            android.iter().any(|said| said == expected),
            "Android lost {expected:?}"
        );
    }
}

#[test]
fn lock_and_vault_words_and_key_case_are_right_on_each_device() {
    let cases = [
        (
            Device::AndroidPhone,
            "To approve this, set up a screen lock on this phone.",
            "The computer holds other keys for this phone. This phone can’t store or approve secrets until it’s paired again.",
        ),
        (
            Device::IPhone,
            "To approve this, set up a passcode on this iPhone.",
            "The computer holds other keys for this iPhone. This iPhone can’t store or approve secrets until it’s paired again.",
        ),
        (
            Device::IPad,
            "To approve this, set up a passcode on this iPad.",
            "The computer holds other keys for this iPad. This iPad can’t store or approve secrets until it’s paired again.",
        ),
        (
            Device::Computer,
            "To approve this, set up a password on this computer.",
            "The computer holds other keys for this computer. This computer can’t store or approve secrets until it’s paired again.",
        ),
    ];
    for (device, no_lock, other_keys) in cases {
        let sentences = device_sentences(device);
        let rendered: Vec<String> = sentences.iter().map(text).collect();
        assert!(
            rendered.iter().any(|one| one == no_lock),
            "{device:?}: {rendered:?}"
        );
        assert!(
            rendered.iter().any(|one| one.ends_with(other_keys)),
            "{device:?}: {rendered:?}"
        );
    }
}
