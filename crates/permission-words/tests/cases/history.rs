use super::{NOW, Page, app, called, computer};
use permission_words::{CheckBy, Device, history as words};
use phone_history as h;

pub(crate) fn history(page: &mut Page) {
    let app = app(page.language, Device::IPhone, CheckBy::FaceId);
    let fonso = h::Named {
        id: "example-fonso".into(),
        name: called("Cedar").map(Into::into),
    };
    let worker = h::Who::Worker {
        of: fonso.clone(),
        title: None,
    };
    let other = h::Who::Other(h::CardText {
        text: "An outside program".into(),
        at: phone_approval::At::AsWritten,
    });
    let mut row = h::Row {
        key: "answer".into(),
        at: NOW,
        who: h::Who::Fonso(fonso.clone()),
        for_whom: vec![],
        what: h::What::Request(h::Kind::from("command".to_owned())),
        asked: None,
        given: h::Given {
            effect: h::Effect::Allowed,
            answer: None,
        },
        by: h::By::You(h::Device::ThisPhone),
        computer: Some(computer(0)),
        wording: None,
    };
    for (name, effect) in [
        ("Allowed", h::Effect::Allowed),
        ("Not allowed", h::Effect::NotAllowed),
        ("Allowed again", h::Effect::AllowedAgain),
        ("Revoked", h::Effect::Revoked),
        ("Removed", h::Effect::Removed),
        ("Deleted", h::Effect::Deleted),
        ("Unknown answer", h::Effect::NotKnown),
    ] {
        page.case(&format!("History · {name}"));
        row.given.effect = effect;
        page.entry(words::row(&row, &app));
    }
    for (name, who, what, by) in [
        (
            "Worker asked on a computer",
            worker.clone(),
            row.what.clone(),
            h::By::You(h::Device::Other {
                name: called("studio").unwrap_or_default().into(),
                kind: h::DeviceKind::Computer,
            }),
        ),
        (
            "The asker is not named",
            h::Who::NotNamed,
            row.what.clone(),
            h::By::NotKnown,
        ),
        (
            "A permission was given without a request",
            h::Who::NotNamed,
            h::What::PermissionGiven,
            h::By::You(h::Device::NoLongerPaired {
                name: None,
                kind: h::DeviceKind::Phone,
            }),
        ),
        (
            "A refusal was lifted",
            h::Who::NotNamed,
            h::What::DenialLifted,
            h::By::You(h::Device::Other {
                name: called("Handset").unwrap_or_default().into(),
                kind: h::DeviceKind::NotKnown,
            }),
        ),
        (
            "A permission was removed",
            other.clone(),
            h::What::PermissionRemoved,
            h::By::Fonso(fonso.clone()),
        ),
        (
            "History was deleted",
            h::Who::NotNamed,
            h::What::HistoryDeleted,
            h::By::You(h::Device::NotKnown),
        ),
        (
            "Alfonso on an unpaired computer",
            worker.clone(),
            row.what.clone(),
            h::By::You(h::Device::NoLongerPaired {
                name: called("loft").map(Into::into),
                kind: h::DeviceKind::Computer,
            }),
        ),
        (
            "An unpaired phone",
            other.clone(),
            row.what.clone(),
            h::By::You(h::Device::NoLongerPaired {
                name: called("Handset").map(Into::into),
                kind: h::DeviceKind::Phone,
            }),
        ),
        (
            "A paired phone",
            h::Who::NotNamed,
            row.what.clone(),
            h::By::You(h::Device::Other {
                name: called("Handset").unwrap_or_default().into(),
                kind: h::DeviceKind::Phone,
            }),
        ),
        (
            "Alfonso on the computer itself",
            other,
            row.what.clone(),
            h::By::You(h::Device::AlfonsoOn(
                called("loft").unwrap_or_default().into(),
            )),
        ),
    ] {
        page.case(name);
        row.who = who;
        row.what = what;
        row.by = by;
        page.entry(words::row(&row, &app));
    }
    let nameless = h::Named {
        id: "agent-nameless".into(),
        name: None,
    };
    for (name, by) in [
        (
            "A Fonso without a name asked",
            h::By::You(h::Device::ThisPhone),
        ),
        (
            "A Fonso without a name asked and answered",
            h::By::Fonso(nameless.clone()),
        ),
    ] {
        page.case(name);
        row.who = h::Who::Fonso(nameless.clone());
        row.by = by;
        page.entry(words::row(&row, &app));
    }
    page.case("A permission given to a Fonso without a name");
    row.what = h::What::PermissionGiven;
    row.for_whom = vec![nameless.clone()];
    page.entry(words::row(&row, &app));
    for n in 1..=4 {
        page.case(&format!("A permission given to {n} Fonsos"));
        row.for_whom = (0..n)
            .map(|i| h::Named {
                id: format!("agent-{i}").as_str().into(),
                name: (["Cedar", "", "Marble", "Pine"].get(i).filter(|_| i != 1))
                    .and_then(|name| called(name))
                    .map(Into::into),
            })
            .collect();
        page.entry(words::row(&row, &app));
    }

    let mut answer = h::Answer {
        key: row.key.clone(),
        at: NOW,
        computer: computer(0),
        who: worker.clone(),
        for_whom: vec![fonso.clone()],
        what: row.what,
        summary: None,
        title: None,
        prompt: vec![],
        target: None,
        facts: vec![],
        details: vec![],
        refused: vec![],
        picked: vec![],
        given: row.given,
        by: h::By::You(h::Device::ThisPhone),
        is_verified: true,
        is_shortened: true,
        is_incomplete: true,
        permissions_of: vec![fonso.clone()],
        wording: None,
    };
    for (heading, by) in [
        ("Your whole answer", h::By::You(h::Device::ThisPhone)),
        ("A Fonso's whole answer", h::By::Fonso(fonso.clone())),
        (
            "The whole answer of a Fonso without a name",
            h::By::Fonso(nameless),
        ),
        (
            "An answer from an old device",
            h::By::You(h::Device::NoLongerPaired {
                name: None,
                kind: h::DeviceKind::Phone,
            }),
        ),
        ("Whose answer it was is not known", h::By::NotKnown),
    ] {
        page.case(heading);
        answer.by = by;
        draw_answer(page, words::answer(&answer, &app));
    }

    let detail = || h::Detail {
        label: None,
        text: vec![],
        is_command: false,
    };
    answer.refused = vec![detail()];
    page.case("An answer that only refused something");
    draw_answer(page, words::answer(&answer, &app));
    answer.details = vec![detail()];
    page.case("An answer that allowed one part and refused another");
    draw_answer(page, words::answer(&answer, &app));

    // The person did these themselves, so the page must not say that somebody asked.
    answer.refused.clear();
    answer.details.clear();
    for (heading, who, what) in [
        (
            "The person ended a Fonso's permission",
            h::Who::Fonso(fonso.clone()),
            h::What::PermissionRemoved,
        ),
        (
            "The person ended a worker's permission",
            worker.clone(),
            h::What::PermissionRemoved,
        ),
        (
            "The person lifted a refusal for a Fonso",
            h::Who::Fonso(fonso.clone()),
            h::What::DenialLifted,
        ),
    ] {
        page.case(heading);
        answer.who = who;
        answer.what = what;
        draw_answer(page, words::answer(&answer, &app));
    }

    page.case("What is missing from history");
    for heading in words::notes(
        &[
            h::Missing::Unreached,
            h::Missing::NeedsUpdate,
            h::Missing::Refused {
                code: None,
                why: None,
            },
            h::Missing::Unreadable,
            h::Missing::Reading,
            h::Missing::Entries(1),
            h::Missing::Entries(2),
        ]
        .map(|why| h::Note {
            computer: computer(0),
            why,
            down_to: Some(NOW),
        }),
        page.language,
    ) {
        page.heading(heading);
    }
    page.case("Delete the history on a computer");
    let q = words::question(
        &h::Question {
            id: h::QuestionId(1),
            computer: computer(0),
        },
        &app,
    );
    page.words(q.title);
    for one in q.paragraphs {
        page.words(one);
    }
    page.words(q.button);
    page.words(q.reason);
    for (case, state) in [
        ("Checking who is asking", h::Deleting::Verifying),
        ("Deleting", h::Deleting::Sending),
        ("The deletion reply was lost", h::Deleting::Checking),
        ("History deleted", h::Deleting::Done),
        (
            "Identity verification did not finish",
            h::Deleting::NotVerified,
        ),
        ("Couldn't reach the computer", h::Deleting::NotReached),
        ("The history is still there", h::Deleting::StillThere),
        ("We don't know if it was deleted", h::Deleting::NotKnown),
        (
            "The deletion was refused",
            h::Deleting::Refused {
                code: None,
                why: None,
            },
        ),
    ] {
        page.case(case);
        page.heading(words::deletion(
            &h::Deletion {
                computer: computer(0),
                state,
                is_over: false,
            },
            &app,
        ));
    }
    for why in [
        h::NoCheck::NoScreenLock,
        h::NoCheck::NoFinger,
        h::NoCheck::NoSensor,
        h::NoCheck::KeyGone,
        h::NoCheck::Other,
    ] {
        page.case(&format!(
            "History delete · verification unavailable · {why:?}"
        ));
        page.heading(words::deletion(
            &h::Deletion {
                computer: computer(0),
                state: h::Deleting::NoCheck(why),
                is_over: true,
            },
            &app,
        ));
    }
}

pub(crate) fn draw_answer(page: &mut Page, answer: words::AnswerSays) {
    page.words(answer.page);
    page.reading(answer.title);
    for one in answer.head {
        page.reading(one);
    }
    page.maybe(answer.for_whom);
    for one in answer.picked {
        page.reading(one);
    }
    page.maybe(answer.allowed_heading);
    page.maybe(answer.refused_heading);
    page.words(answer.heading);
    page.reading(answer.answer);
    page.words(answer.when.0);
    page.words(answer.when.1);
    page.words(answer.from.0);
    page.words(answer.from.1);
    if let Some((label, value)) = answer.verified {
        page.words(label);
        page.words(value);
    }
    for one in answer.notes {
        page.words(one);
    }
    for one in answer.permissions {
        page.words(one);
    }
}
