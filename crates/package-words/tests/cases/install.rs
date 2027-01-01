use std::sync::Arc;

use package_words::{CheckBy, Device, Prose, install as words};
use phone_install::{phone_signed as signed, *};

use crate::{COMPUTERS, Page as Reads, app, by_id, every, prose_text, recordings};

fn prose(text: &str) -> Prose {
    Prose {
        paragraphs: vec![Paragraph {
            parts: vec![Part::Words(text.to_owned())],
        }],
    }
}

fn phrase(code: &str, counts: &[(&str, u64)]) -> cause_words::Phrase {
    let mut phrase = cause_words::Phrase::new(code);
    phrase.module = Some("basal".into());
    phrase.values = (counts.iter())
        .map(|(name, count)| {
            (
                (*name).to_owned(),
                cause_words::Value::from_json(&(*count).into()),
            )
        })
        .collect();
    phrase
}

fn operation(name: &str, text: Option<&str>) -> AccessOperation {
    AccessOperation {
        service: "plexus".into(),
        name: name.into(),
        text: text.map(prose),
    }
}

/// Every right, and those with a value with several of them: plain ones, one that could be a sentence, and one that is very long.
pub(crate) fn rights() -> Vec<More> {
    let mut all = vec![
        More::ModelSpend { text: None },
        More::ModelSpend {
            text: Some(prose("Short answers")),
        },
        More::AdditionalBoards,
        More::ReadAdditionalBoards,
        More::AdditionalStatus,
        More::MoreFonsosPerRun { most: 2 },
        More::MoreFonsosPerRun { most: 20 },
        More::DifferentFonso,
        More::NewWorkspace,
        More::AllWorkspaces,
        More::AdditionalSummaryRecipient,
        More::AdditionalRoom,
        More::EndWaits,
        More::WakeForSummary,
        More::SummaryWithMessage,
        More::SilentSummary,
        More::OwnerNotices,
        More::AttentionNotices,
        More::ReadFacts,
        More::ReadFactsText,
        More::KeyAdded,
        More::KeyWider,
        More::SpendingLimitRemoved,
        More::MoreSpendingPerRun,
        More::MoreSpending,
        More::ShorterSpendingWindow,
        More::TemplateSettingsChanged(TemplateSays::default()),
        More::TemplateChanged(TemplateSays::default()),
        More::TemplateChanged(TemplateSays {
            words: Vec::new(),
            text: Some(prose("A Fonso can have up to 5 copies, before 2.")),
        }),
        More::TemplateChanged(TemplateSays {
            words: vec![
                phrase("template_copies_per_fonso", &[("after", 5), ("before", 2)]),
                phrase("template_copies_no_total_limit", &[("before", 1)]),
                phrase("template_due_date_shown", &[]),
            ],
            text: Some(prose(
                "A Fonso can have up to 5 copies, before 2. And more.",
            )),
        }),
        // One of them is newer than these words. So none is said, and the English has all of them.
        More::TemplateChanged(TemplateSays {
            words: vec![
                phrase("template_copies_allowed", &[]),
                phrase("template_of_a_later_version", &[]),
            ],
            text: Some(prose(
                "Fonsos can now start copies of it themselves. Something new.",
            )),
        }),
    ];
    let text = Some("Weather: Post a forecast");
    for one in [
        operation("post_forecast", None),
        operation("post_forecast", text),
        operation("post_other", text),
        operation("read_forecast", Some(" ")),
    ] {
        all.extend([
            More::OperationAdded(one.clone()),
            More::OperationMutates(one.clone()),
            More::OperationSpends(one.clone()),
            More::DelegateAdded(one),
        ]);
    }
    let named = |name: &str| Recipient::Named { name: name.into() };
    let recipients = every!(vec![Recipient::Running, Recipient::Audience, named("cedar"), named("river"), named("nobody-knows")];
        Recipient::Running, Recipient::Audience, Recipient::Named { .. });
    for recipient in recipients {
        all.extend([
            More::BreakThrough(recipient.clone()),
            More::FactsAbout(recipient.clone()),
        ]);
        for source_kind in ["pull_request", "a harmless thing. Nothing else"] {
            all.push(More::Claim {
                recipient: recipient.clone(),
                source_kind: source_kind.into(),
            });
        }
    }
    let long = format!("/example/{}", "deep folder/".repeat(60));
    let longer = format!("{long}another");
    for value in [
        "example",
        "example.com",
        "/example/my “own” folder",
        "exаmple.com",
        &long,
        &longer,
    ] {
        let value = || value.to_owned();
        all.extend([
            More::RoomMentions { room: value() },
            More::FolderAdded { folder: value() },
            More::FolderWider { folder: value() },
            More::FolderWrite { folder: value() },
            More::SiteAdded { host: value() },
            More::PrivateProvider { provider: value() },
            More::EventTrigger { source: value() },
            More::SiteMethod {
                host: value(),
                method: "POST".into(),
            },
            More::SiteMethod {
                host: value(),
                method: "DELETE".into(),
            },
        ]);
    }
    every!(all; More::OperationAdded(_), More::OperationMutates(_), More::ModelSpend { .. }, More::OperationSpends(_), More::DelegateAdded(_),
        More::AdditionalBoards, More::ReadAdditionalBoards, More::AdditionalStatus, More::MoreFonsosPerRun { .. }, More::DifferentFonso,
        More::NewWorkspace, More::AllWorkspaces, More::AdditionalSummaryRecipient, More::AdditionalRoom, More::EndWaits, More::WakeForSummary,
        More::SummaryWithMessage, More::SilentSummary, More::OwnerNotices, More::AttentionNotices, More::BreakThrough(_), More::RoomMentions { .. },
        More::ReadFacts, More::FactsAbout(_), More::ReadFactsText, More::Claim { .. }, More::FolderAdded { .. }, More::FolderWider { .. },
        More::FolderWrite { .. }, More::SiteAdded { .. }, More::SiteMethod { .. }, More::KeyAdded, More::KeyWider, More::PrivateProvider { .. },
        More::SpendingLimitRemoved, More::MoreSpendingPerRun, More::MoreSpending, More::ShorterSpendingWindow, More::EventTrigger { .. },
        More::TemplateSettingsChanged(_), More::TemplateChanged(_))
}

pub(crate) fn a_computer(at: usize) -> Computer {
    let (id, name, mark) = COMPUTERS[at];
    Computer {
        id: id.into(),
        name: name.into(),
        shares_its_name: mark.is_some(),
    }
}

/// A page with a recorded review of a skill, for what was asked for.
pub(crate) fn sheet(what: What) -> Page {
    let mut page = recordings::opened("plain-skill.json", "phone-prepare-skill");
    page.asked.what = what;
    page.computer = a_computer(0);
    page
}

fn whats() -> Vec<What> {
    every!(vec![What::Add, What::Update { from: Some("1.0.0".into()) }, What::ApproveHere];
        What::Add, What::Update { .. }, What::ApproveHere)
}

fn not_checked(code: &str, module: Option<&str>) -> NotChecked {
    NotChecked {
        package: "@example/orchard".into(),
        version: "1.2.0".into(),
        module: module.map(Into::into),
        code: code.into(),
    }
}

fn refusals() -> Vec<Refusal> {
    let packages = vec![("@example/orchard".to_owned(), "1.2.0".to_owned())];
    let names = vec!["@example/orchard".to_owned()];
    let mut all = vec![
        Refusal::Changed,
        Refusal::Replaced,
        Refusal::Expired,
        Refusal::NotThere,
        Refusal::Incomplete {
            packages: vec![not_checked("module_off", Some("basal"))],
        },
        Refusal::ForAProposal,
        Refusal::Declined,
        Refusal::NobodyToAsk { reason: None },
        Refusal::NotNeeded,
        Refusal::WrongChoice { list: None },
        Refusal::OtherPermissions,
        Refusal::Applying,
        Refusal::KeyWasUsed,
        Refusal::TooLarge { packages },
        Refusal::HeldByAnother {
            package: None,
            by: names.clone(),
        },
        Refusal::NeedsNewerApp { feature: None },
        Refusal::NotAllowed,
        Refusal::Other("a_later_word".into()),
    ];
    for module in [Some("plexus".to_owned()), Some("later".to_owned()), None] {
        all.extend([
            Refusal::ModuleSilent {
                module: module.clone(),
            },
            Refusal::ModuleRefused {
                module: module.clone(),
                packages: names.clone(),
            },
            Refusal::ModuleBroken {
                module,
                package: Some(names[0].clone()),
            },
        ]);
    }
    every!(all; Refusal::Changed, Refusal::Replaced, Refusal::Expired, Refusal::NotThere, Refusal::Incomplete { .. }, Refusal::ForAProposal,
        Refusal::Declined, Refusal::NobodyToAsk { .. }, Refusal::NotNeeded, Refusal::WrongChoice { .. }, Refusal::OtherPermissions, Refusal::Applying,
        Refusal::KeyWasUsed, Refusal::TooLarge { .. }, Refusal::ModuleSilent { .. }, Refusal::ModuleRefused { .. }, Refusal::ModuleBroken { .. },
        Refusal::HeldByAnother { .. }, Refusal::NeedsNewerApp { .. }, Refusal::NotAllowed, Refusal::Other(_))
}

fn heres() -> Vec<Here> {
    let waiting = |modules: &[&str]| Here::Waiting {
        modules: modules.iter().map(|id| (*id).to_owned()).collect(),
    };
    every!(vec![Here::Ready, waiting(&[]), waiting(&["basal", "later"]), Here::NeedsApproval, Here::NotAvailable, Here::NotKnown, Here::Offline];
        Here::Ready, Here::Waiting { .. }, Here::NeedsApproval, Here::NotAvailable, Here::NotKnown, Here::Offline)
}

pub(crate) fn sheet_states() -> Vec<State> {
    let not_sent = every!(vec![NotSent::NotStored, NotSent::NoWay, NotSent::Expired]; NotSent::NotStored, NotSent::NoWay, NotSent::Expired);
    let mut failures = vec![
        Failure::NoAnswer,
        Failure::NotReadable,
        Failure::OldReview,
        Failure::FileMismatch {
            package: "@example/orchard".into(),
        },
    ];
    failures.extend(refusals().into_iter().map(Failure::Refused));
    let failures = every!(failures; Failure::NoAnswer, Failure::NotReadable, Failure::OldReview, Failure::FileMismatch { .. }, Failure::Refused(_));
    let mut all = vec![
        State::Checking,
        State::Reviewing,
        State::Signing,
        State::Saving,
        State::NoReply { is_asking: true },
        State::NoReply { is_asking: false },
        State::NeverArrived,
        State::Saved(Saved {
            version: "1.2.0".into(),
            computers: heres()
                .into_iter()
                .enumerate()
                .map(|(at, here)| (a_computer(at % 4), here))
                .collect(),
        }),
    ];
    all.extend(failures.into_iter().map(State::Failed));
    all.extend(refusals().into_iter().map(State::Refused));
    all.extend(not_sent.into_iter().map(State::NotSent));
    every!(all; State::Checking, State::Reviewing, State::Signing, State::Failed(_), State::Saving, State::NoReply { .. }, State::NeverArrived,
        State::Saved(_), State::Refused(_), State::NotSent(_))
}

fn not_here() -> Vec<NotHere> {
    let word = NotHere::VaultWantsAWord {
        phone: "ab12".into(),
    };
    every!(vec![NotHere::Preparing, NotHere::NoScreenLock, NotHere::NoFinger, NotHere::NoSensor, NotHere::NotAccepted, NotHere::NotAcceptedAtTheVault,
        NotHere::VaultTakesNoPhones, NotHere::VaultRefusesThisPhone, word, NotHere::VaultIsElsewhere, NotHere::VaultIsAway];
        NotHere::Preparing, NotHere::NoScreenLock, NotHere::NoFinger, NotHere::NoSensor, NotHere::NotAccepted, NotHere::NotAcceptedAtTheVault,
        NotHere::VaultTakesNoPhones, NotHere::VaultRefusesThisPhone, NotHere::VaultWantsAWord { .. }, NotHere::VaultIsElsewhere, NotHere::VaultIsAway)
}

fn no_yes() -> Vec<NoYes> {
    let package = || "@example/orchard".to_owned();
    let whys = every!(vec![FlowUpdateWhy::NotCompared, FlowUpdateWhy::ErasesValues]; FlowUpdateWhy::NotCompared, FlowUpdateWhy::ErasesValues);
    let mut pales = vec![
        Pale::CannotBeSigned(signed::OnlyNo::HiddenCharacters),
        Pale::ComputerTooOld,
        Pale::NotReadYet,
    ];
    pales.extend(not_here().into_iter().map(Pale::NotHere));
    let pales = every!(pales; Pale::CannotBeSigned(_), Pale::ComputerTooOld, Pale::NotReadYet, Pale::NotHere(_));
    let mut all = vec![
        NoYes::NoComputerName,
        NoYes::NotWhatWasAsked,
        NoYes::ForAProposal,
        NoYes::UpdateTheApp { places: 1 },
        NoYes::NotClear { places: 1 },
        NoYes::Hidden { places: 1 },
        NoYes::Incomplete { packages: 1 },
        NoYes::Incomplete { packages: 3 },
        NoYes::AllowMoreAccess,
        NoYes::Expired,
        NoYes::ReadingTicks,
        NoYes::TicksNotRead,
        NoYes::TooLarge,
        NoYes::Choose {
            list: "a list that nobody knows".into(),
            least: 1,
            most: 3,
            chosen: 0,
        },
    ];
    all.extend(whys.into_iter().map(|why| NoYes::FlowUpdate {
        package: package(),
        why,
    }));
    all.extend(pales.into_iter().map(NoYes::CannotSign));
    every!(all; NoYes::NoComputerName, NoYes::NotWhatWasAsked, NoYes::ForAProposal, NoYes::UpdateTheApp { .. }, NoYes::NotClear { .. }, NoYes::Hidden { .. },
        NoYes::Incomplete { .. }, NoYes::FlowUpdate { .. }, NoYes::AllowMoreAccess, NoYes::Expired, NoYes::ReadingTicks, NoYes::TicksNotRead,
        NoYes::CannotSign(_), NoYes::TooLarge, NoYes::Choose { .. })
}

fn lines() -> Vec<Line> {
    let checks = every!(vec![NoCheck::NoScreenLock, NoCheck::NoFinger, NoCheck::NoSensor, NoCheck::KeyGone, NoCheck::Other];
        NoCheck::NoScreenLock, NoCheck::NoFinger, NoCheck::NoSensor, NoCheck::KeyGone, NoCheck::Other);
    let mut all = vec![
        Line::ReviewChanged,
        Line::NoAnswer,
        Line::PermissionsChanged,
        Line::NothingApproved,
    ];
    all.extend([NotSent::NotStored, NotSent::NoWay, NotSent::Expired].map(Line::NotSent));
    all.extend(checks.into_iter().map(Line::NoCheck));
    all.extend(
        [
            SignedLine::ChangedMeanwhile,
            SignedLine::WrongSignature,
            SignedLine::CannotBeWritten,
            SignedLine::NotVerified,
            SignedLine::TapNotSetUp,
            SignedLine::VaultNotReached,
        ]
        .map(Line::Signed),
    );
    every!(all; Line::ReviewChanged, Line::NotSent(_), Line::NoAnswer, Line::PermissionsChanged, Line::NothingApproved, Line::NoCheck(_), Line::Signed(_))
}

fn a_permission() -> ForGood {
    let at = |at: usize| signed::Computer {
        machine_id: COMPUTERS[at].0.into(),
        short_id: COMPUTERS[at].0[..4].into(),
        name: Some(COMPUTERS[at].1.into()),
        named_by: "paired".into(),
        needs_id: true,
    };
    ForGood {
        section: Some("fonsos".into()),
        lines: vec![],
        permission: signed::Permission {
            issuer: "plexus".into(),
            decision: signed::Decision::Use,
            rows: vec![],
            computers: vec![at(0), at(1)],
            replaces: vec!["an earlier one".into()],
            records: vec![],
            request: None,
        },
        lasts: signed::Lasts::UntilRevoked,
    }
}

pub(crate) fn install(page: &mut Reads) {
    let l = page.language;
    let app = app(l, Device::IPhone, CheckBy::FaceId);
    let around = words::Around {
        app: &app,
        computer: &by_id,
    };
    buttons(page);
    devices(page);

    page.case("Installing · Every state of the sheet");
    for state in sheet_states() {
        for what in whats() {
            let is_saved = matches!(state, State::Saved(_) | State::Saving);
            if !is_saved && what != What::Add {
                continue;
            }
            let mut its = sheet(what);
            its.review = None;
            its.end = None;
            its.can_check_again = match &state {
                State::Checking | State::Signing | State::Saving | State::Saved(_) => false,
                State::NoReply { is_asking } => !is_asking,
                _ => true,
            };
            its.state = state.clone();
            its.asked.kind = PackageKind::Persona;
            let says = words::page(&its, &around);
            page.put("·");
            page.sheet(&says);
        }
    }
    page.case("Installing · A computer without a name");
    for state in sheet_states() {
        let mut its = sheet(What::Add);
        its.computer = a_computer(3);
        its.review = None;
        its.state = state;
        let says = words::page(&its, &around).state;
        let line: Vec<String> = says.iter().map(|one| page.plain(one)).collect();
        if !line.is_empty() {
            page.put(&line.join(" "));
        }
    }
    page.case("Installing · A request on the page of its package");
    let run = UnderWay {
        asked: sheet(What::Add).asked,
        state: State::Saving,
        is_installing: true,
    };
    let says = words::under_way(&run, &a_computer(0), &around);
    page.words(&says.title);
    page.words(&says.state);

    for (how, computer) in [("a known computer", 0), ("a computer without a name", 3)] {
        page.case(&format!("Installing · Why nobody can say yes, on {how}"));
        for why in no_yes() {
            let mut its = sheet(What::Add);
            its.computer = a_computer(computer);
            its.no_yes = Some(why);
            page.maybe(words::page(&its, &around).yes.unwrap().why_not.as_ref());
        }
        page.case(&format!("Installing · What has just happened, on {how}"));
        for line in lines() {
            let mut its = sheet(What::Add);
            its.computer = a_computer(computer);
            its.line = Some(line);
            page.maybe(words::page(&its, &around).news.as_ref());
        }
    }
    choices(page, &around);

    page.case("Installing · What the ticks allow");
    let reading = every!(vec![TicksAllow::Reading, TicksAllow::These([a_permission()].into()), TicksAllow::NotRead, TicksAllow::CannotBeSigned(signed::OnlyNo::NoFonso)];
        TicksAllow::Reading, TicksAllow::These(_), TicksAllow::NotRead, TicksAllow::CannotBeSigned(_));
    for allow in reading {
        let mut its = sheet(What::Add);
        its.ticks_allow = Some(allow);
        its.permissions = Some(Permissions {
            ticked: 1,
            most: 40,
            size: None,
            room: 1000,
        });
        its.waits_for_the_end = true;
        page.put("·");
        page.sheet(&words::page(&its, &around));
    }
    page.case("Installing · Too many permissions");
    let mut its = sheet(What::Add);
    its.ticks_allow = Some(TicksAllow::These([a_permission()].into()));
    its.no_yes = Some(NoYes::TooLarge);
    its.permissions = Some(Permissions {
        ticked: 50,
        most: 40,
        size: Some(70_000),
        room: 1000,
    });
    page.sheet(&words::page(&its, &around));
    page.case("Installing · When the review runs out");
    for end in every!(vec![End::At { at: 90_000 }, End::NotKnown]; End::At { .. }, End::NotKnown) {
        let mut its = sheet(What::Add);
        its.end = Some(end);
        page.maybe(words::page(&its, &around).end.as_ref());
    }

    page.case("Installing · The review changed");
    let mut its = sheet(What::Add);
    let aspects = every!(vec![Aspect::Package, Aspect::Version, Aspect::Publisher, Aspect::Access, Aspect::Warnings, Aspect::Files, Aspect::Skills, Aspect::SignIns,
        Aspect::Choices, Aspect::UsedBy, Aspect::Checks, Aspect::Words];
        Aspect::Package, Aspect::Version, Aspect::Publisher, Aspect::Access, Aspect::Warnings, Aspect::Files, Aspect::Skills, Aspect::SignIns,
        Aspect::Choices, Aspect::UsedBy, Aspect::Checks, Aspect::Words);
    its.changed = Some(Changes {
        before: its.review.clone().unwrap(),
        packages: vec![Difference {
            package: "@example/orchard".into(),
            aspects,
        }],
    });
    its.line = Some(Line::ReviewChanged);
    page.sheet(&words::page(&its, &around));

    page.case("Installing · What an automation could do after an update");
    let mut its = sheet(What::Update { from: None });
    its.access = vec![AccessBox {
        package: "@example/orchard".into(),
        title: prose("Tend the orchard"),
        more: rights(),
        ticked: false,
    }];
    its.no_yes = Some(NoYes::AllowMoreAccess);
    page.sheet(&words::page(&its, &around));
    page.case("Installing · An automation without a title could do more");
    its.access[0].title = prose("");
    its.access[0].more.truncate(1);
    let says = words::page(&its, &around);
    page.words(&says.access[0].title);
    page.words(&says.access[0].allow);

    review(page, &around);
    texts(page, &around);
}

fn buttons(page: &mut Reads) {
    let l = page.language;
    let checks = every!(vec![CheckBy::Icon, CheckBy::Fingerprint, CheckBy::Face, CheckBy::ScreenLock, CheckBy::FaceId, CheckBy::TouchId, CheckBy::WindowsHello, CheckBy::Password, CheckBy::ThenVerify];
        CheckBy::Icon, CheckBy::Fingerprint, CheckBy::Face, CheckBy::ScreenLock, CheckBy::FaceId, CheckBy::TouchId, CheckBy::WindowsHello, CheckBy::Password, CheckBy::ThenVerify);
    page.case("Installing · The yes, with each way to check who is there");
    for what in whats() {
        for computer in [0, 3] {
            for check in &checks {
                let app = app(l, Device::Computer, *check);
                let around = words::Around {
                    app: &app,
                    computer: &by_id,
                };
                let mut its = sheet(what.clone());
                its.computer = a_computer(computer);
                its.permissions = Some(Permissions {
                    ticked: 1,
                    most: 40,
                    size: None,
                    room: 1,
                });
                its.asks_twice = true;
                let yes = words::page(&its, &around).yes.unwrap();
                page.button(Some(&yes.button));
                if *check == CheckBy::ThenVerify {
                    page.maybe(yes.asks_once_more.as_ref());
                }
            }
            if !matches!(what, What::ApproveHere) {
                break;
            }
        }
    }
    page.case("Installing · Nothing is signed here, so the computer may ask");
    let app = app(l, Device::IPhone, CheckBy::FaceId);
    let around = words::Around {
        app: &app,
        computer: &by_id,
    };
    for what in whats() {
        let its = sheet(what);
        page.button(Some(&words::page(&its, &around).yes.unwrap().button));
    }
    page.case("Installing · Nothing is signed here, and the app draws a sign for the check");
    let with_sign = package_words::App {
        device: Device::AndroidPhone,
        check: CheckBy::Icon,
        ..app
    };
    let around = words::Around {
        app: &with_sign,
        computer: &by_id,
    };
    for what in whats() {
        let its = sheet(what);
        page.button(Some(&words::page(&its, &around).yes.unwrap().button));
    }
}

fn devices(page: &mut Reads) {
    let l = page.language;
    for device in [
        Device::AndroidPhone,
        Device::IPhone,
        Device::IPad,
        Device::Computer,
    ] {
        page.case(&format!("Installing · What names the device · {device:?}"));
        let app = app(l, device, CheckBy::Password);
        let around = words::Around {
            app: &app,
            computer: &by_id,
        };
        for state in [
            State::NotSent(NotSent::NotStored),
            State::Refused(Refusal::NotAllowed),
            State::Failed(Failure::Refused(Refusal::NeedsNewerApp { feature: None })),
        ] {
            let mut its = sheet(What::Add);
            its.state = state;
            page.words(&words::page(&its, &around).state[0]);
        }
        let mut its = sheet(What::Add);
        its.no_yes = Some(NoYes::NoComputerName);
        page.maybe(words::page(&its, &around).yes.unwrap().why_not.as_ref());
    }
}

fn choices(page: &mut Reads, around: &words::Around<'_>) {
    page.case("Installing · How much has to be chosen");
    let its = recordings::opened("plugin-picks.json", "published-linear-with-picks-prepare");
    let list = its.review.as_ref().unwrap().choices[0].clone();
    let count = list.options.len() as u64;
    for (least, most) in [
        (0, 0),
        (0, 1),
        (1, 1),
        (1, 2),
        (1, count.max(3)),
        (2, 9),
        (2, 3),
    ] {
        let mut its = its.clone();
        let mut review = (**its.review.as_ref().unwrap()).clone();
        let mut list = list.clone();
        (list.least, list.most) = (least, most);
        // More than two, so that "at least" and "between" can both be there.
        while list.options.len() < 4 {
            let mut one = list.options[0].clone();
            one.needs_its_id = true;
            list.options.push(one);
        }
        review.choices = vec![list.clone()];
        its.review = Some(Arc::new(review));
        its.no_yes = Some(NoYes::Choose {
            list: list.key.clone(),
            least,
            most,
            chosen: 0,
        });
        page.maybe(words::page(&its, around).yes.unwrap().why_not.as_ref());
        let says = words::review(&its, around).unwrap();
        page.words(&says.choices[0].limit);
    }
    page.case("Installing · A choice that counts on one computer only");
    let mut its = its;
    its.computer = a_computer(0);
    its.choosing = vec![Choosing {
        list: list.key,
        chosen: vec!["cedar".into()],
        only_here: vec!["cedar".into()],
    }];
    for (.., says) in &words::page(&its, around).only_here {
        page.words(says);
    }
}

fn review(page: &mut Reads, around: &words::Around<'_>) {
    let l = page.language;
    page.case("Review · Who asks, and what an installation doesn't do");
    for asked_by in [Some("cedar"), Some("nobody-knows"), None] {
        let mut its = sheet(What::Add);
        its.asked.kind = PackageKind::Persona;
        let mut review = (**its.review.as_ref().unwrap()).clone();
        review.proposal = Some(Proposal {
            asked_by: asked_by.map(Into::into),
            hires: None,
        });
        its.review = Some(Arc::new(review));
        for one in &words::review(&its, around).unwrap().notes {
            page.words(one);
        }
    }
    for (how, computer) in [("a known computer", 0), ("a computer without a name", 3)] {
        page.case(&format!(
            "Review · Packages that couldn't be checked on {how}"
        ));
        let mut its = sheet(What::Add);
        its.computer = a_computer(computer);
        for code in [
            "capability_missing",
            "consumer_unavailable",
            "module_off",
            "no_consumer",
            "dependent_skipped",
            "role_not_provided",
            "later",
        ] {
            let mut review = (**its.review.as_ref().unwrap()).clone();
            review.not_checked = vec![
                not_checked(code, Some("basal")),
                not_checked(code, Some("later")),
                not_checked(code, None),
            ];
            its.review = Some(Arc::new(review));
            for one in &words::review(&its, around)
                .unwrap()
                .not_checked
                .unwrap()
                .lines
            {
                page.words(one);
            }
        }
        let mut review = (**its.review.as_ref().unwrap()).clone();
        review.not_checked = vec![not_checked("later", None); 9];
        its.review = Some(Arc::new(review));
        let says = words::review(&its, around).unwrap().not_checked.unwrap();
        page.words(&says.title);
        page.words(says.lines.last().unwrap());
    }
    page.case("Review · What is wrong with it");
    let wrong = every!(vec![Wrong::NotKnown { word: None }, Wrong::NotReadable, Wrong::Contradicts, Wrong::Hidden];
        Wrong::NotKnown { .. }, Wrong::NotReadable, Wrong::Contradicts, Wrong::Hidden);
    let mut its = sheet(What::Add);
    let mut broken = (**its.review.as_ref().unwrap()).clone();
    broken.flaws = (wrong.into_iter())
        .map(|wrong| Flaw {
            place: "packages[0]".into(),
            wrong,
        })
        .collect();
    let sources = every!(vec![
        From::Publisher { scope: "@cortexkit".into(), fingerprint: String::new(), is_certified: true },
        From::Publisher { scope: "@cortexkit".into(), fingerprint: String::new(), is_certified: false },
        From::GitHub { content: "ab".repeat(32) },
    ]; From::Publisher { .. }, From::GitHub { .. });
    let statuses = every!(vec![Status::Added, Status::Present, Status::Updated { from: "1.0.0".into() }, Status::Removed, Status::Other("later".into())];
        Status::Added, Status::Present, Status::Updated { .. }, Status::Removed, Status::Other(_));
    let kinds = every!(vec![PackageKind::Skill, PackageKind::Persona, PackageKind::Ability, PackageKind::Flow, PackageKind::Plugin, PackageKind::MemoryPack, PackageKind::Other("later".into())];
        PackageKind::Skill, PackageKind::Persona, PackageKind::Ability, PackageKind::Flow, PackageKind::Plugin, PackageKind::MemoryPack, PackageKind::Other(_));
    its.review = Some(Arc::new(broken.clone()));
    for one in &words::review(&its, around).unwrap().flaws {
        page.words(one);
    }
    page.case("Review · What happens to a package, and who has published it");
    let one = broken.packages[0].clone();
    broken.packages.clear();
    for (at, kind) in kinds.into_iter().enumerate() {
        broken.packages.push(Package {
            name: format!("@example/orchard-{at}"),
            kind,
            status: statuses[at % statuses.len()].clone(),
            from: sources[at % sources.len()].clone(),
            needs_approval_here: at % 3 == 1,
            parents: vec!["@example/orchard-0".into()],
            skills: vec!["pruning".into()],
            changelog: (at == 0 || at == 2).then(|| Changelog {
                entries: vec![ChangelogEntry {
                    version: "1.2.0".into(),
                    changes: vec![prose("Finds ripe pears.")],
                }],
                earlier_are_missing: true,
            }),
            ..one.clone()
        });
    }
    its.review = Some(Arc::new(broken));
    page.review(&words::review(&its, around).unwrap());

    page.case("Review · What an action of a plugin does");
    let risks = every!(vec![Risk::Read, Risk::Write, Risk::Destructive, Risk::Other("later".into())];
        Risk::Read, Risk::Write, Risk::Destructive, Risk::Other(_));
    let plain = |risk: &Risk| PluginAction {
        risk: risk.clone(),
        asks_first: true,
        targets: vec![],
        title: None,
        sends_email: false,
        is_unavailable: false,
        returns_credentials: false,
        has_limited_inputs: false,
    };
    let mut actions: Vec<PluginAction> = risks.iter().map(plain).collect();
    let change = |make: &dyn Fn(&mut PluginAction)| {
        let mut action = plain(&Risk::Write);
        make(&mut action);
        action
    };
    actions.extend([
        change(&|its| its.asks_first = false),
        change(&|its| its.targets = vec!["email".into()]),
        change(&|its| its.targets = vec!["email".into(), "web.host".into(), "later".into()]),
        change(&|its| its.sends_email = true),
        change(&|its| its.is_unavailable = true),
        change(&|its| its.returns_credentials = true),
        change(&|its| its.has_limited_inputs = true),
    ]);
    let changes = every!(vec![Changed::Added, Changed::Removed, Changed::Changed, Changed::Other("later".into())];
        Changed::Added, Changed::Removed, Changed::Changed, Changed::Other(_));
    let mut rows: Vec<PluginRow> = Vec::new();
    for (at, action) in actions.into_iter().enumerate() {
        rows.push(PluginRow::Action {
            name: format!("action_{at}"),
            change: changes[at % changes.len()].clone(),
            before: None,
            after: Some(action),
            also: vec![],
        });
    }
    let mut titled = plain(&Risk::Read);
    titled.title = Some("Read a tree".into());
    let mut renamed = plain(&Risk::Destructive);
    renamed.title = Some("Fell a tree".into());
    rows.push(PluginRow::Action {
        name: "tree".into(),
        change: Changed::Changed,
        before: Some(titled),
        after: Some(renamed),
        also: [
            "inputs",
            "destinations",
            "wording",
            "preview",
            "risk_source",
            "later",
        ]
        .map(Into::into)
        .to_vec(),
    });
    let service = |tools| Service {
        name: "Weather".into(),
        address: "https://mcp.example.com".into(),
        tools,
        scopes: vec![],
    };
    let need = |provider: &str, address: Option<&str>| Need {
        provider: provider.into(),
        address: address.map(Into::into),
    };
    rows.extend([
        PluginRow::ServiceAdded(service(Tools::FromTheServer)),
        PluginRow::ServiceRemoved(service(Tools::FromTheServer)),
        PluginRow::Address {
            before: "https://old.example.com".into(),
            after: "https://mcp.example.com".into(),
        },
        PluginRow::Tools {
            before: "reviewed".into(),
            after: "from_server".into(),
        },
        PluginRow::Tools {
            before: "reviewed".into(),
            after: "later".into(),
        },
        PluginRow::SignIn {
            before: Some(need("slack", None)),
            after: Some(need("google-workspace", None)),
        },
        PluginRow::SignIn {
            before: Some(need("weather", None)),
            after: Some(need("weather", None)),
        },
        PluginRow::SignIn {
            before: None,
            after: Some(need("mcp", Some("https://mcp.example.com"))),
        },
        PluginRow::SignIn {
            before: Some(need("weather", None)),
            after: None,
        },
    ]);
    let rows = every!(rows; PluginRow::ServiceAdded(_), PluginRow::ServiceRemoved(_), PluginRow::Address { .. }, PluginRow::Tools { .. }, PluginRow::SignIn { .. }, PluginRow::Action { .. });
    let mut plugin = Plugin {
        package: "@example/orchard".into(),
        version: "1.2.0".into(),
        service: Some(service(Tools::Reviewed {
            reads: 4,
            writes: 1,
        })),
        scopes: vec![],
        needs: vec![need("weather", None)],
        warnings: vec![],
        update: Some(PluginUpdate {
            from: "1.0.0".into(),
            keeps_access: true,
            rows,
        }),
    };
    let base = sheet(What::Update { from: None });
    let shown = |plugin: &Plugin| {
        let mut its = base.clone();
        let mut review = (**its.review.as_ref().unwrap()).clone();
        review.packages[0].name = plugin.package.clone();
        review.sections = vec![Section {
            module: "plexus".into(),
            label: "Plugins".into(),
            content: Content::Plugins {
                plugins: vec![plugin.clone()],
            },
        }];
        its.review = Some(Arc::new(review));
        words::review(&its, around).unwrap().packages[0]
            .plugin
            .clone()
            .unwrap()
    };
    page.plugin(&shown(&plugin));

    page.case("Review · Where the actions of a plugin come from");
    for tools in every!(vec![Tools::Reviewed { reads: 0, writes: 1 }, Tools::FromTheServer, Tools::Other("later".into())]; Tools::Reviewed { .. }, Tools::FromTheServer, Tools::Other(_))
    {
        let mut plugin = plugin.clone();
        plugin.update = None;
        plugin.service = Some(service(tools));
        page.plugin(&shown(&plugin));
    }
    page.case("Review · What a plugin asks for at an account, and what an update does with it");
    let marks =
        every!(vec![Mark::New, Mark::Removed, Mark::Kept]; Mark::New, Mark::Removed, Mark::Kept);
    let row = |at: usize, mark: Option<&Mark>| ScopeRow {
        scope: Scope {
            scope: format!("trees.{at}"),
            label: (at != 2).then(|| "See your trees".into()),
        },
        mark: mark.cloned(),
    };
    for provider in ["google-workspace", "slack", "weather"] {
        plugin.needs = vec![need(provider, None)];
        for some in [&marks[..], &marks[..1], &marks[1..2], &marks[2..]] {
            for has_service in [true, false] {
                let mut plugin = plugin.clone();
                plugin.scopes = (some.iter().enumerate())
                    .map(|(at, mark)| row(at, Some(mark)))
                    .collect();
                let update = plugin.update.as_mut().unwrap();
                update.rows.clear();
                update.keeps_access = some.len() == 3;
                if !has_service {
                    plugin.service = None;
                }
                let says = shown(&plugin);
                let scopes = says.scopes.unwrap();
                page.words(&scopes.title);
                page.words(&scopes.note);
                page.maybe(says.no_service.as_ref());
                page.maybe(says.keeps_access.as_ref());
            }
        }
        let mut plugin = plugin.clone();
        plugin.update = None;
        plugin.scopes = vec![row(0, None), row(1, None), row(2, None)];
        page.plugin(&shown(&plugin));
    }

    page.case("Review · Who uses the packages of an update");
    let user = |fonso: &str| User {
        fonso: fonso.into(),
        package: "@example/orchard".into(),
        detach: "auto".into(),
    };
    let users = |ids: &[&str], total, is_cut| {
        Some(UsedBy {
            users: ids.iter().map(|id| user(id)).collect(),
            total,
            is_cut,
        })
    };
    for used_by in [
        None,
        users(&[], 0, false),
        users(&["cedar"], 1, false),
        users(&["cedar", "river", "cedar", "nobody-knows"], 4, false),
        users(&["cedar"], 2, true),
        users(&["cedar"], 9, true),
    ] {
        for adds_no_access in [true, false] {
            let mut its = sheet(What::Update { from: None });
            let mut review = (**its.review.as_ref().unwrap()).clone();
            review.update = Some(Update {
                files: vec![],
                used_by: used_by.clone(),
                adds_no_access,
            });
            its.review = Some(Arc::new(review));
            let says = words::review(&its, around).unwrap();
            page.maybe(says.no_more_access.as_ref());
            page.used_by(&says.used_by.unwrap());
        }
    }
    // The second one is a value from a newer computer.
    for detach in ["auto", "never-seen"] {
        page.words(&words::way_of_use(detach, l));
    }
    assert_eq!(page.language, l);
}

fn texts(page: &mut Reads, around: &words::Around<'_>) {
    let package = || "@example/orchard".to_owned();
    let state = |bytes| FileState {
        bytes,
        digest: "cd".repeat(32),
    };
    let of = every!(vec![TextOf::Source { package: package() }, TextOf::Files { package: package() }]; TextOf::Source { .. }, TextOf::Files { .. });
    let states = every!(vec![TextState::Loading { here: 0, of: 0 }, TextState::Loading { here: 1_000, of: 5_000 }, TextState::Ready, TextState::Failed];
        TextState::Loading { .. }, TextState::Ready, TextState::Failed);
    for of in of {
        for state_ in &states {
            page.case(&format!("Text · {of:?}, {state_:?}"));
            let its = TextPage {
                id: TextId(1),
                of: of.clone(),
                state: *state_,
            };
            let content = match &of {
                TextOf::Source { .. } => TextContent::Source {
                    language: "javascript".into(),
                    text: prose("water(trees);"),
                },
                TextOf::Files { .. } => TextContent::Files(Comparison {
                    files: vec![
                        FileChange {
                            path: "README.md".into(),
                            change: Changed::Changed,
                            before: Some(state(100)),
                            after: Some(state(120)),
                            lines: Some(prose("+ pears")),
                        },
                        FileChange {
                            path: String::new(),
                            change: Changed::Added,
                            before: None,
                            after: Some(state(1)),
                            lines: None,
                        },
                    ],
                    files_are_cut: true,
                    used_by: Some(UsedBy {
                        users: vec![],
                        total: 0,
                        is_cut: false,
                    }),
                }),
            };
            let text = Text {
                id: TextId(1),
                of: of.clone(),
                content,
            };
            page.text_page(&words::text(&its, Some(&text), around));
        }
    }
    assert_eq!(prose_text(&prose("a")), "a");
}
