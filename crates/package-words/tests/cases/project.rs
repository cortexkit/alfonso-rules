use std::sync::Arc;

use package_words::{CheckBy, Device, project as words};
use phone_project::*;

use crate::{Page as Reads, app, computer, every};

fn a_kind(title: Option<&str>) -> Kind {
    Kind {
        id: "gardening".into(),
        title: title.map(Into::into),
        summary: Some("Work on trees and beds".into()),
    }
}

fn a_pack(title: Option<&str>, mark: Mark) -> Pack {
    Pack {
        id: PackId {
            name: "@example/memory-trees".into(),
            version: "1.4.0".into(),
        },
        title: title.map(Into::into),
        publisher: (mark != Mark::Certified).then(|| "@example".into()),
        mark,
    }
}

fn a_page() -> Page {
    Page {
        computer: "studio".into(),
        name: Some("Sea charts".into()),
        is_gone: false,
        folders: Fact::Is {
            value: Folders {
                paths: vec!["/example/charts".into()],
                never_has_any: false,
            },
        },
        members: Fact::Is {
            value: [Member {
                id: FonsoId::from("cedar"),
                name: "Cedar".into(),
                leads: true,
            }]
            .into(),
        },
        kind: Fact::Is {
            value: Some(a_kind(Some("Gardening"))),
        },
        pack: Fact::Is {
            value: PackNow::Chosen {
                pack: a_pack(Some("Trees"), Mark::NotCertified),
                status: PackStatus::Ready,
            },
        },
        kinds: None,
        packs: None,
        may_choose: true,
        only_at_the_computer: false,
        back: None,
        step: None,
    }
}

pub(crate) fn project(page: &mut Reads) {
    let app = app(page.language, Device::IPhone, CheckBy::FaceId);
    let one = computer(0);
    let named = words::Around {
        app: &app,
        computer: Some(&one),
    };
    let unnamed_computer = computer(3);
    let unnamed = words::Around {
        app: &app,
        computer: Some(&unnamed_computer),
    };

    page.case("Project · Everything is known");
    page.project(&words::page(&a_page(), &named));
    let Fact::Is { value } = &a_page().members else {
        panic!("the Fonsos are known")
    };
    page.maybe(words::role(&value[0], &app).as_ref());
    for (how, around) in [
        ("a known computer", &named),
        ("a computer without a name", &unnamed),
    ] {
        page.case(&format!("Project · It's gone from {how}"));
        let mut its = a_page();
        its.is_gone = true;
        page.project(&words::page(&its, around));
    }

    page.case("Project · Its folders");
    let none = |never_has_any| Folders {
        paths: vec![],
        never_has_any,
    };
    let some = || Folders {
        paths: vec!["/example".into()],
        never_has_any: false,
    };
    for (around, folders) in [
        (&named, Fact::Reading),
        (&named, Fact::Is { value: some() }),
        (&named, Fact::Is { value: none(true) }),
        (&named, Fact::Is { value: none(false) }),
        (&unnamed, Fact::Is { value: none(false) }),
        (&named, Fact::CantRead { last: None }),
        (
            &named,
            Fact::CantRead {
                last: Some(none(false)),
            },
        ),
        (&named, Fact::CantRead { last: Some(some()) }),
    ] {
        let mut its = a_page();
        its.folders = folders;
        page.maybe(words::page(&its, around).folders.1.as_ref());
    }
    page.case("Project · Its Fonsos");
    let Fact::Is { value: members } = a_page().members else {
        panic!("the Fonsos are known")
    };
    let nobody: Arc<[Member]> = [].into();
    for members in [
        Fact::Reading,
        Fact::Is {
            value: nobody.clone(),
        },
        Fact::CantRead { last: None },
        Fact::CantRead { last: Some(nobody) },
        Fact::CantRead {
            last: Some(members),
        },
    ] {
        let mut its = a_page();
        its.members = members;
        page.maybe(words::page(&its, &named).fonsos.1.as_ref());
    }
    page.case("Project · Its kind");
    for kind in [
        Fact::Reading,
        Fact::Is { value: None },
        Fact::Is {
            value: Some(a_kind(None)),
        },
        Fact::CantRead { last: None },
        Fact::CantRead { last: Some(None) },
        Fact::CantRead {
            last: Some(Some(a_kind(Some("Gardening")))),
        },
    ] {
        let mut its = a_page();
        its.kind = kind;
        let says = words::page(&its, &named).kind;
        page.line(&says.value);
        page.maybe(says.note.as_ref());
    }

    let status = every!(vec![PackStatus::Ready, PackStatus::Blocked, PackStatus::NotHere, PackStatus::NotKnown];
        PackStatus::Ready, PackStatus::Blocked, PackStatus::NotHere, PackStatus::NotKnown);
    let origins = every!(vec![Origin::Chosen, Origin::KindDefault, Origin::BuiltIn];
        Origin::Chosen, Origin::KindDefault, Origin::BuiltIn);
    let marks = every!(vec![Mark::Certified, Mark::NotCertified, Mark::NotKnown];
        Mark::Certified, Mark::NotCertified, Mark::NotKnown);
    page.case("Project · Its memory pack");
    let mut packs = vec![Fact::Reading, Fact::CantRead { last: None }];
    for status in &status {
        for mark in &marks {
            packs.push(Fact::Is {
                value: PackNow::Chosen {
                    pack: a_pack(None, *mark),
                    status: *status,
                },
            });
        }
    }
    let by_default = |from| DefaultPack::Pack {
        pack: a_pack(Some("Trees"), Mark::Certified),
        from,
    };
    packs.extend(
        [Fact::Reading, Fact::CantRead { last: None }].map(|default| Fact::Is {
            value: PackNow::Default(default),
        }),
    );
    packs.extend(origins.iter().map(|from| Fact::Is {
        value: PackNow::Default(Fact::Is {
            value: by_default(*from),
        }),
    }));
    packs.extend([
        Fact::Is {
            value: PackNow::Default(Fact::Is {
                value: DefaultPack::Nothing,
            }),
        },
        Fact::Is {
            value: PackNow::Default(Fact::CantRead {
                last: Some(by_default(Origin::BuiltIn)),
            }),
        },
        Fact::CantRead {
            last: Some(PackNow::Default(Fact::Is {
                value: DefaultPack::Nothing,
            })),
        },
    ]);
    for pack in packs {
        let mut its = a_page();
        its.pack = pack;
        page.pack(&words::page(&its, &named).pack);
    }
    page.case("Project · Its memory pack on a computer without a name");
    for status in [PackStatus::Blocked, PackStatus::NotHere] {
        let mut its = a_page();
        its.pack = Fact::Is {
            value: PackNow::Chosen {
                pack: a_pack(None, Mark::NotKnown),
                status,
            },
        };
        page.pack(&words::page(&its, &unnamed).pack);
    }

    let subjects = every!(vec![
        Subject::Kind(None),
        Subject::Kind(Some(a_kind(Some("Gardening")))),
        Subject::Kind(Some(a_kind(None))),
        Subject::Pack(a_pack(Some("Trees"), Mark::NotCertified)),
        Subject::Pack(a_pack(None, Mark::NotKnown)),
        Subject::DefaultPack,
    ];
        Subject::Kind(_), Subject::Pack(_), Subject::DefaultPack);
    page.case("Project · Only the computer can change it, and the way back from a change");
    for subject in &subjects {
        let mut its = a_page();
        its.back = Some(subject.clone());
        its.only_at_the_computer = true;
        let says = words::page(&its, &named);
        page.button(says.back.as_ref());
        page.maybe(says.only_there.as_ref());
    }
    let list = |is_current| {
        subjects
            .iter()
            .map(|subject| Choice {
                subject: subject.clone(),
                is_current,
            })
            .collect::<Vec<_>>()
    };
    page.case("Project · Choosing a kind");
    page.choices(&words::kinds(&list(false)[..3], &named));
    page.case("Project · Choosing a memory pack");
    page.choices(&words::packs(&list(false)[3..], &named));
    page.case("Project · The memory pack that is in use");
    page.choices(&words::packs(&list(true)[3..], &named));

    changes(page, &named, &unnamed, &subjects, &status, &origins);
}

fn changes(
    page: &mut Reads,
    named: &words::Around<'_>,
    unnamed: &words::Around<'_>,
    subjects: &[Subject],
    status: &[PackStatus],
    origins: &[Origin],
) {
    let pack = || a_pack(Some("Trees"), Mark::Certified);
    let question = |subject: &Subject, meaning: Meaning| Question {
        id: QuestionId(1),
        subject: subject.clone(),
        meaning,
    };
    let mut meanings: Vec<Meaning> = (status.iter())
        .map(|status| Meaning::PackStays {
            pack: pack(),
            status: *status,
        })
        .collect();
    let outside = every!(vec![Outside::None, Outside::Memories(1), Outside::Memories(12), Outside::CantRead];
        Outside::None, Outside::Memories(_), Outside::CantRead);
    for outside in outside {
        for from in origins {
            meanings.push(Meaning::Uses {
                pack: pack(),
                from: *from,
                outside,
            });
        }
    }
    meanings.extend([
        Meaning::StopsSaving { memories: 0 },
        Meaning::StopsSaving { memories: 1 },
        Meaning::StopsSaving { memories: 7 },
        Meaning::NotKnown,
    ]);
    let meanings = every!(meanings; Meaning::PackStays { .. }, Meaning::Uses { .. }, Meaning::StopsSaving { .. }, Meaning::NotKnown);
    for (subject, name) in subjects.iter().zip([
        "no kind",
        "another kind",
        "a kind without a title",
        "another memory pack",
        "a pack without a title",
        "the default",
    ]) {
        page.case(&format!("Project · The question before a change to {name}"));
        let its = question(subject, Meaning::NotKnown);
        page.change_sheet(&words::sheet(&Step::Ask(its), &a_page(), named));
        for meaning in &meanings {
            let its = question(subject, meaning.clone());
            let says = words::sheet(&Step::Ask(its), &a_page(), named).meaning;
            let line: Vec<String> = says.iter().map(|one| page.plain(one)).collect();
            page.put(&line.join(" "));
        }
    }

    let refusals = every!(vec![Refusal::ProjectGone, Refusal::NotInstalled, Refusal::VersionBlocked, Refusal::NotForProjects, Refusal::PublisherNotTrusted, Refusal::CantVerify, Refusal::VerifyingAnother, Refusal::NotAllowed, Refusal::Other];
        Refusal::ProjectGone, Refusal::NotInstalled, Refusal::VersionBlocked, Refusal::NotForProjects, Refusal::PublisherNotTrusted, Refusal::CantVerify, Refusal::VerifyingAnother, Refusal::NotAllowed, Refusal::Other);
    let mut endings = vec![
        Ending::Saved,
        Ending::Declined,
        Ending::Changed,
        Ending::NotSent,
    ];
    endings.extend(
        refusals
            .into_iter()
            .map(|why| Ending::Refused { why, code: None }),
    );
    let endings = every!(endings; Ending::Saved, Ending::Declined, Ending::Changed, Ending::NotSent, Ending::Refused { .. });
    let subject = &subjects[3];
    let its = || question(subject, Meaning::NotKnown);
    let mut steps = vec![
        Step::Checking(subject.clone()),
        Step::Ask(its()),
        Step::CantCheck(subject.clone()),
        Step::NoReplacement,
        Step::Sending(its()),
        Step::NotKnown {
            question: its(),
            is_looking: true,
        },
        Step::NotKnown {
            question: its(),
            is_looking: false,
        },
    ];
    steps.extend(endings.into_iter().map(|ending| Step::Ended {
        subject: subject.clone(),
        ending,
    }));
    let steps = every!(steps; Step::Checking(_), Step::Ask(_), Step::CantCheck(_), Step::NoReplacement, Step::Sending(_), Step::NotKnown { .. }, Step::Ended { .. });
    for (how, around) in [
        ("a known computer", named),
        ("a computer without a name", unnamed),
    ] {
        page.case(&format!("Project · What became of a change on {how}"));
        for step in &steps {
            page.maybe(words::sheet(step, &a_page(), around).state.as_ref());
        }
    }
    page.case("Project · The sheet and the page while a change isn't over");
    for step in &steps[..8] {
        page.change_sheet(&words::sheet(step, &a_page(), named));
        let mut its = a_page();
        its.step = Some(step.clone());
        page.maybe(
            words::page(&its, named)
                .status
                .map(|(words, _)| words)
                .as_ref(),
        );
    }
    page.case("Project · Another reading");
    page.button(Some(&words::try_again(named.app)));
}
