use std::sync::Arc;

use super::{NOW, Page, app, called, computer, outside, service};
use permission_words::{CheckBy, Device, permissions as words};
use phone_permissions as p;

pub(crate) fn changes(page: &mut Page) {
    let lang = page.language;
    let app = app(lang, Device::AndroidPhone, CheckBy::Fingerprint);
    page.case("What ends with a permission");
    let mut parent = crate::plain(p::Effect::Allowed, vec![]);
    page.words(words::linked(lang, &parent));
    parent.identity = Some(p::PermissionIdentity::GitHub);
    page.words(words::linked(lang, &parent));
    page.words(words::also_ends(lang));
    let subject = p::TheirWords::of("Sending email to the press list", 100).unwrap();
    let other = p::OtherRow {
        row: "row-other".into(),
        holder: p::HolderKey::AnyFonso,
        words: subject.clone(),
        names_actions: false,
        mail: None,
    };
    let kinds = [
        p::MailTo::Address("press@example.com".into()),
        p::MailTo::AnyoneAt("example.com".into()),
        p::MailTo::Anyone,
        p::MailTo::RepliesTo("answer@example.com".into()),
    ];
    let mut question = p::Question {
        id: p::QuestionId(1),
        change: p::Change::Revoke,
        row: "example".into(),
        holder: p::HolderKey::FonsoAndWorkers("example-fonso".into()),
        holder_name: called("Cedar").map(Into::into),
        needs_id: true,
        held_by: None,
        subject: subject.clone(),
        sentence: p::TheirWords::of("Cedar can send this mail.", 100),
        names_actions: false,
        read: None,
        mail: None,
        removal_note: None,
        asks_again: true,
        counts_again: vec![other.clone()],
        also_ends: Vec::new(),
        choices: vec![
            p::Choice::These {
                computers: vec![computer(0), computer(1)],
            },
            p::Choice::Only(computer(0)),
            p::Choice::Only(computer(1)),
            p::Choice::Only(computer(2)),
        ],
        silent: vec![computer(3)],
        fleet_targets: Vec::new(),
        elsewhere: vec![
            p::Elsewhere {
                computer: outside(Some("studio"), false),
                state: p::AllowedState::Active,
                why: p::NotHere::NotPaired,
            },
            p::Elsewhere {
                computer: outside(None, false),
                state: p::AllowedState::Active,
                why: p::NotHere::NotKnown,
            },
        ],
    };
    let around = words::Around {
        app: &app,
        several_computers: true,
        now: NOW,
    };
    let mut linked = question.clone();
    linked.counts_again.clear();
    linked.also_ends.push(p::LinkedEnd {
        row: other.clone(),
        on: vec![computer(0)],
    });
    let partial = words::linked_ends(&linked, &linked.choices[0], &around);
    assert_eq!(partial.len(), 1);
    let places = sentences::text(partial[0].places.as_ref().unwrap());
    assert!(places.contains("a12") && !places.contains("b34"));
    assert_eq!(
        partial[0].words.as_written.as_deref(),
        Some(subject.as_str())
    );
    assert!(
        words::linked_ends(&linked, &linked.choices[1], &around)[0]
            .places
            .is_none()
    );
    assert!(words::linked_ends(&linked, &linked.choices[2], &around).is_empty());
    linked.also_ends[0].on.push(computer(1));
    assert!(
        words::linked_ends(&linked, &linked.choices[0], &around)[0]
            .places
            .is_none()
    );
    linked.choices[0] = p::Choice::Everywhere;
    linked.fleet_targets = vec![
        p::WhichComputer {
            paired: Some(computer(0)),
            ..outside(None, false)
        },
        outside(Some("cabin"), false),
    ];
    assert!(
        words::linked_ends(&linked, &linked.choices[0], &around)[0]
            .places
            .is_some()
    );
    for (n, to) in kinds.into_iter().enumerate() {
        page.case(
            [
                "Revoke a rule for a single address",
                "Allow mail to a domain again",
                "Revoke a rule for any recipient",
                "Allow replies again",
            ][n],
        );
        question.change = if n % 2 == 0 {
            p::Change::Revoke
        } else {
            p::Change::AllowAgain
        };
        question.mail = Some(p::Mail::Rule(p::MailRule {
            account: "account@example.com".into(),
            from: [Arc::from("from@example.com")].into(),
            to,
            connection: None,
            sent_from: Some(outside((n % 2 == 0).then_some("nest"), false)),
            reads_like_another: n == 1,
        }));
        linked.also_ends[0].row.mail = question.mail.clone();
        let mail = words::linked_ends(&linked, &linked.choices[1], &around);
        assert!(mail[0].words.as_written.is_none());
        let card_words::Text::Ours(paragraphs) = &mail[0].words.text else {
            panic!("a linked mail rule needs its own structured reading");
        };
        let lines: Vec<_> = paragraphs
            .iter()
            .flat_map(|p| &p.lines)
            .map(sentences::text)
            .collect();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("account@example.com"))
        );
        assert!(lines.iter().any(|line| line.contains("from@example.com")));
        draw_question(page, words::question(&question, &app));
    }
    page.case("What the question can't read about an email rule");
    question.mail = Some(p::Mail::Unreadable {
        id: "example-mail".into(),
    });
    draw_question(page, words::question(&question, &app));
    let mut all = question.clone();
    all.silent.clear();
    all.elsewhere.clear();
    if let Some(first) = all.choices.first_mut() {
        *first = p::Choice::Everywhere;
    }
    page.case("Everyone who has this permission can be reached");
    all.change = p::Change::Revoke;
    draw_question(page, words::question(&all, &app));
    let mut fleet = all.clone();
    fleet.choices.truncate(2);
    fleet.silent = vec![computer(1)];
    fleet.fleet_targets = vec![
        p::WhichComputer {
            paired: Some(computer(0)),
            ..outside(None, false)
        },
        outside(None, true),
        outside(Some("studio"), false),
        outside(Some("cabin"), false),
    ];
    let words = words::question(&fleet, &app);
    assert!(words.silent.is_none());
    let local = sentences::text(words.choices[1].label.text.as_ref().unwrap());
    assert!(
        called("cabin").is_none() || local.contains("cabin") && local.contains("studio"),
        "{local}"
    );
    let scope = sentences::text(words.choices[0].label.text.as_ref().unwrap());
    assert!(
        called("cabin").is_none() || scope.contains("cabin") && scope.contains("studio"),
        "{scope}"
    );
    page.case("Everyone holding this refusal can be reached");
    all.change = p::Change::AllowAgain;
    draw_question(page, words::question(&all, &app));

    let module = service("vault", "Vault");
    let left: Vec<_> = [
        p::WhyLeftOut::Changed,
        p::WhyLeftOut::ModuleAway {
            module: module.clone(),
            computer: computer(0),
        },
        p::WhyLeftOut::NotReady,
        p::WhyLeftOut::NotBefore(Some(NOW + 1_000)),
        p::WhyLeftOut::NotBefore(None),
        p::WhyLeftOut::NotPossible,
    ]
    .into_iter()
    .map(|why| p::LeftOut {
        row: other.clone(),
        why,
    })
    .collect();
    for (label, state) in [
        ("Reading the question", p::Asking::Reading),
        ("The permission ended", p::Asking::Over),
        ("The permission isn't here", p::Asking::NotHere),
        (
            "The app cannot sign",
            p::Asking::CantSign {
                computer: computer(0),
                why: None,
            },
        ),
        (
            "No answer from its computer",
            p::Asking::NoAnswer {
                computer: computer(0),
                why: None,
            },
        ),
        (
            "No permission to read",
            p::Asking::NotAllowed {
                computer: computer(1),
                why: None,
            },
        ),
        (
            "The service's answer can't be read",
            p::Asking::CantRead {
                computer: computer(0),
                module,
                why: None,
            },
        ),
        (
            "Nothing in the question can be signed",
            p::Asking::NothingLeft(left.clone()),
        ),
        ("The question is ready", p::Asking::Ask(Box::new(question))),
    ] {
        page.case(label);
        let says = words::asking(&state, &app);
        page.maybe(says.status);
        for one in says.left_out {
            page.reading(one.subject);
            page.words(one.reason);
        }
    }

    let whole = p::SheetPart {
        lines: vec![phone_signed::PermissionLine {
            text: "Cedar may mail the press list.".into(),
            leaves_out: vec!["Only with the work account.".into()],
        }],
        computers: None,
        ends_at_ms: Some(NOW + 10_000),
    };
    let some = p::SheetPart {
        computers: Some(
            [
                ("studio", Some("studio"), false),
                ("loft", Some("loft"), true),
                ("other", None, true),
            ]
            .into_iter()
            .map(|(id, name, needs_id)| phone_signed::Computer {
                machine_id: id.into(),
                short_id: "fed7".into(),
                name: name.and_then(called).map(Into::into),
                named_by: "paired".into(),
                needs_id,
            })
            .collect(),
        ),
        ..whole.clone()
    };
    let mut sheet = p::Sheet {
        id: p::QuestionId(2),
        change: p::SignedChange::Confirm,
        computer: computer(0),
        holder: p::HolderKey::Fonso("example".into()),
        holder_name: called("Cedar").map(Into::into),
        needs_id: false,
        parts: vec![whole.clone(), some.clone()],
        belongs_together: true,
        waiting: Some(3),
        left_out: left,
        asks_again: true,
        counts_again: vec![other],
        not_known: Vec::new(),
        state: p::SheetState::Ready,
    };
    page.case("Confirm several permissions on a phone");
    draw_sheet(page, words::sheet(&sheet, None, &app));
    let all = [
        (Device::AndroidPhone, CheckBy::Icon),
        (Device::IPhone, CheckBy::FaceId),
        (Device::IPad, CheckBy::TouchId),
        (Device::Computer, CheckBy::WindowsHello),
        (Device::Computer, CheckBy::Password),
        (Device::AndroidPhone, CheckBy::ScreenLock),
        (Device::AndroidPhone, CheckBy::Face),
        (Device::AndroidPhone, CheckBy::Fingerprint),
        (Device::Computer, CheckBy::ThenVerify),
    ];
    sheet.left_out.clear();
    sheet.parts = vec![some];
    sheet.waiting = None;
    sheet.change = p::SignedChange::AllowAgain;
    page.case("Allow again on some computers");
    draw_sheet(page, words::sheet(&sheet, None, &app));
    sheet.parts = vec![whole];
    let silent = p::Note::Silent {
        computer: computer(1),
        since: None,
        why: None,
    };
    let asks = std::mem::replace(&mut sheet.asks_again, false);
    sheet.change = p::SignedChange::AllowAgain;
    sheet.not_known.push(silent);
    page.case("Allow again while another computer does not answer");
    draw_sheet(page, words::sheet(&sheet, None, &app));
    let named = sheet.holder_name.take();
    page.case("Allow again for an unnamed Fonso while another computer does not answer");
    draw_sheet(page, words::sheet(&sheet, None, &app));
    sheet.holder_name = named;
    sheet.not_known.clear();
    for takes_long in [false, true] {
        sheet.not_known = vec![p::Note::StillStarting {
            computer: computer(1),
            takes_long,
        }];
        let time = if takes_long { ", for long" } else { "" };
        page.case(&format!(
            "Allow again while another computer is still starting{time}"
        ));
        draw_sheet(page, words::sheet(&sheet, None, &app));
    }
    sheet.not_known.clear();
    sheet.asks_again = asks;
    for (device, check) in all {
        let app = crate::app(lang, device, check);
        for change in [p::SignedChange::Confirm, p::SignedChange::AllowAgain] {
            page.case(&format!("Signed change · {change:?} · {check:?}"));
            sheet.change = change;
            draw_sheet(page, words::sheet(&sheet, None, &app));
        }
    }
    use phone_signed::TimeState;
    for (label, state) in [
        ("Checking the person", p::SheetState::Signing),
        (
            "Identity not verified",
            p::SheetState::NotSigned(p::NotSigned::NotVerified),
        ),
        (
            "Could not sign",
            p::SheetState::NotSigned(p::NotSigned::NotPossible),
        ),
        (
            "Clock needs attention",
            p::SheetState::NotSigned(p::NotSigned::Time(TimeState::CheckClock)),
        ),
        (
            "Time to answer has passed",
            p::SheetState::NotSigned(p::NotSigned::Time(TimeState::RequestOver)),
        ),
        (
            "Permission expired",
            p::SheetState::NotSigned(p::NotSigned::Time(TimeState::PermissionOver)),
        ),
        (
            "Time to deliver passed",
            p::SheetState::NotSigned(p::NotSigned::Time(TimeState::DeliveryOver)),
        ),
        (
            "Nothing was answered",
            p::SheetState::NotSigned(p::NotSigned::Time(TimeState::Open)),
        ),
    ] {
        page.case(label);
        sheet.state = state;
        draw_sheet(page, words::sheet(&sheet, None, &app));
    }
    sheet.state = p::SheetState::Ready;
    for (label, reason) in [
        (
            "This device isn't accepted",
            phone_approval::NotHere::NotAccepted,
        ),
        ("No screen lock", phone_approval::NotHere::NoScreenLock),
        ("No fingerprint", phone_approval::NotHere::NoFinger),
        ("No sensor", phone_approval::NotHere::NoSensor),
        ("Preparing the device", phone_approval::NotHere::Preparing),
    ] {
        page.case(label);
        draw_sheet(page, words::sheet(&sheet, Some(&reason), &app));
    }
}

fn draw_question(page: &mut Page, says: words::QuestionSays) {
    page.words(says.title);
    page.words(says.whom);
    page.maybe(says.identity);
    for one in says.paragraphs {
        page.reading(one);
    }
    for one in says.afterwards {
        page.words(one);
    }
    page.maybe(says.silent);
    for one in says.elsewhere {
        page.words(one);
    }
    for one in says.choices {
        page.heading(one.label);
        page.words(one.button);
    }
}

fn draw_sheet(page: &mut Page, says: words::SheetSays) {
    page.words(says.title);
    page.words(says.whom);
    page.maybe(says.identity);
    for part in says.parts {
        for one in part.paragraphs {
            page.reading(one);
        }
        page.maybe(part.where_);
        page.maybe(part.ends);
    }
    page.maybe(says.some);
    for one in says.afterwards {
        page.words(one);
    }
    for one in says.not_known {
        page.words(one.title);
        page.maybe(one.text);
    }
    for one in says.left_out {
        page.reading(one.subject);
        page.words(one.reason);
    }
    page.maybe(says.blocked);
    page.maybe(says.not_signed);
    page.maybe(says.button);
    page.maybe(says.scroll);
}
