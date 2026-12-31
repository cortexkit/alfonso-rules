use chat_outbox::{
    Awaits, ComputerId, FileTrouble, ForNow, ModelEnd, ModelList, NotBack, PausedBy,
    RequestTooLong, State, WaitsFor, Why, WithoutEnd,
};

const NEXT: i64 = 1_800_000_060_000;
const END: i64 = 1_800_000_120_000;
const FOLDER: &str = "/example/project";

pub fn states(computer: &ComputerId) -> Vec<(String, State, bool)> {
    let mut cases = vec![
        ("On its way".into(), State::OnItsWay, false),
        (
            "Taken: nothing more to say".into(),
            State::Taken { awaits: None },
            false,
        ),
    ];
    let wait = |what, may_have_arrived| State::Waiting {
        what,
        may_have_arrived,
        since: 0,
        causes: None,
        account_reset_at_ms: None,
    };
    let stop = |why| State::Stopped {
        why,
        code: None,
        since: 0,
        causes: None,
        account_reset_at_ms: None,
    };
    let held = |awaits| State::Taken {
        awaits: Some(awaits),
    };
    for (name, what) in [
        ("Computer", WaitsFor::Computer(computer.clone())),
        ("Service", WaitsFor::Service(computer.clone())),
        ("Restore", WaitsFor::Restore(computer.clone())),
        ("Answer", WaitsFor::Answer(computer.clone())),
        ("Place", WaitsFor::Place),
        ("Move", WaitsFor::Move),
        ("Agreement", WaitsFor::Agreement(computer.clone())),
        ("Files", WaitsFor::Files),
        ("Storage", WaitsFor::Storage),
    ] {
        cases.push((format!("Waiting: {name}"), wait(what.clone(), false), false));
        if matches!(
            what,
            WaitsFor::Computer(_) | WaitsFor::Service(_) | WaitsFor::Restore(_)
        ) {
            cases.push((
                format!("Waiting: {name}, earlier try uncertain"),
                wait(what.clone(), true),
                false,
            ));
        }
        if matches!(what, WaitsFor::Computer(_)) {
            cases.push(("Waiting: offline".into(), wait(what.clone(), false), true));
            cases.push((
                "Waiting: offline, earlier try uncertain".into(),
                wait(what, true),
                true,
            ));
        }
    }
    for (name, party, reason, without_end) in [
        ("Asleep", "person", "agent_asleep", Some(WithoutEnd::Asleep)),
        ("Restart", "runner", "runner_restart", None),
        (
            "Vault unreachable",
            "runner",
            "credential_vault_unavailable",
            None,
        ),
        ("Shared room", "rooms_hub", "room-1", None),
        ("Other", "new-party", "new-reason", None),
        ("No further detail", "", "", None),
    ] {
        cases.push((
            format!("Held: {name}"),
            held(Awaits {
                party: party.into(),
                reason: reason.into(),
                without_end,
                ..Awaits::default()
            }),
            false,
        ));
    }
    for (name, reason, next, deadline) in [
        ("Account limit", "account_limit", None, None),
        (
            "Account limit, next try",
            "account_limit",
            Some(1_800_000_060_000),
            None,
        ),
        ("Spend check", "spend_check", None, Some(1_800_000_120_000)),
        ("Spending unsettled", "spending_unsettled", None, None),
    ] {
        cases.push((
            format!("Held: {name}"),
            held(Awaits {
                party: "runner".into(),
                reason: reason.into(),
                next,
                deadline,
                ..Awaits::default()
            }),
            false,
        ));
    }
    let restore = [
        ("Underway", NotBack::Underway, None),
        ("Needs folder", NotBack::NeedsFolder, Some(FOLDER)),
        ("Needs folder, unnamed", NotBack::NeedsFolder, None),
        ("Still used", NotBack::StillUsed, None),
        ("Failing", NotBack::Failing, None),
        ("Needs owner", NotBack::NeedsOwner, None),
    ];
    let mut temporary = vec![
        ("Account limit".to_owned(), ForNow::AccountLimit),
        ("No account now".to_owned(), ForNow::NoAccountNow),
        ("Account busy".to_owned(), ForNow::AccountBusy),
        ("Spend check".to_owned(), ForNow::SpendCheck),
        ("Vault not open".to_owned(), ForNow::VaultNotOpen),
        ("Busy".to_owned(), ForNow::Busy),
    ];
    for (name, list) in [
        ("Withdrawn", ModelList::Withdrawn),
        ("Unchecked", ModelList::Unchecked),
        ("Replaced", ModelList::Replaced),
        ("Other", ModelList::Other),
    ] {
        temporary.push((format!("Models: {name}"), ForNow::ModelList(list)));
    }
    for (name, reason, path) in restore {
        let path = path.map(str::to_owned);
        temporary.push((
            format!("Restore: {name}"),
            ForNow::Restoring {
                reason,
                path: path.clone(),
            },
        ));
        cases.push((
            format!("Stopped: restore, {name}"),
            stop(Why::NotRestored { reason, path }),
            false,
        ));
    }
    for (name, by) in [
        ("Sign-in or key", PausedBy::SignIn),
        ("Account limit", PausedBy::AccountLimit),
        ("Spend limit", PausedBy::SpendLimit),
        ("Spend check", PausedBy::SpendCheck),
        ("Approval", PausedBy::HeldTool),
        ("Restart", PausedBy::Restart),
        ("Other", PausedBy::Other(Some("new-reason".into()))),
        ("No reason", PausedBy::Other(None)),
    ] {
        temporary.push((format!("Paused reply: {name}"), ForNow::ReplyPaused(by)));
    }
    for (name, by) in temporary {
        for (when, next, until) in [
            ("no time", None, None),
            ("next alone", Some(NEXT), None),
            ("end alone", None, Some(END)),
            ("next first", Some(NEXT), Some(END)),
            ("end first", Some(END), Some(NEXT)),
            ("same time", Some(NEXT), Some(NEXT)),
        ] {
            cases.push((
                format!("Waiting after refusal: {name}, {when}"),
                wait(
                    WaitsFor::Refusal {
                        by: by.clone(),
                        next,
                        until,
                    },
                    false,
                ),
                false,
            ));
        }
        cases.push((
            format!("Held: {name}"),
            held(Awaits {
                without_end: Some(WithoutEnd::Refusal(by.clone())),
                ..Awaits::default()
            }),
            false,
        ));
        cases.push((
            format!("Stopped after refusal: {name}"),
            stop(Why::Refused {
                by: by.clone(),
                until: None,
            }),
            false,
        ));
        cases.push((
            format!("Stopped after refusal: {name}, time named"),
            stop(Why::Refused {
                by,
                until: Some(END),
            }),
            false,
        ));
    }
    cases.push((
        "Waiting after refusal, earlier try uncertain".into(),
        wait(
            WaitsFor::Refusal {
                by: ForNow::Busy,
                next: Some(NEXT),
                until: Some(END),
            },
            true,
        ),
        false,
    ));
    let program = Some("claude-code".to_owned());
    for (name, why) in [
        ("May have arrived", Why::MayHaveArrived),
        ("Taken back", Why::TakenBack),
        ("Too long", Why::TooLong),
        ("Moved", Why::Moved),
        ("Not paired", Why::NotPaired),
        ("Chat not running", Why::ChatNotRunning),
        ("Paused", Why::Paused),
        ("No account", Why::NoAccount),
        ("Spending changed", Why::SpendingPlacementChanged),
        ("Spend check unavailable", Why::SpendCheckUnavailable),
        ("Cost declined", Why::CostDeclined),
        (
            "Program missing",
            Why::NoProgram {
                harness: program.clone(),
                is_broken: false,
            },
        ),
        (
            "Program missing, unnamed",
            Why::NoProgram {
                harness: None,
                is_broken: false,
            },
        ),
        (
            "Program broken",
            Why::NoProgram {
                harness: program.clone(),
                is_broken: true,
            },
        ),
        (
            "Program broken, unnamed",
            Why::NoProgram {
                harness: None,
                is_broken: true,
            },
        ),
        (
            "Program switched off",
            Why::ProgramSwitchedOff { harness: program },
        ),
        (
            "Program switched off, unnamed",
            Why::ProgramSwitchedOff { harness: None },
        ),
        (
            "No folder",
            Why::NoFolder {
                path: Some(FOLDER.into()),
            },
        ),
        ("No folder, unnamed", Why::NoFolder { path: None }),
        ("Not backed up", Why::NotBackedUp),
        ("Was moving", Why::WasMoving),
        ("Not delivered", Why::NotDelivered(None)),
        (
            "Not delivered, other reason",
            Why::NotDelivered(Some("new-reason".into())),
        ),
        (
            "Not delivered, restart",
            Why::NotDelivered(Some("runner_unavailable".into())),
        ),
        (
            "Not delivered, vault",
            Why::NotDelivered(Some("credential_vault_unavailable".into())),
        ),
        ("Fonso’s program refused", Why::HostRefused(None)),
        (
            "Fonso’s program refused, other reason",
            Why::HostRefused(Some("new-reason".into())),
        ),
        (
            "Fonso’s program refused, unreadable file",
            Why::HostRefused(Some("attachment_unreadable".into())),
        ),
        (
            "Fonso’s program refused, setup",
            Why::HostRefused(Some("host_configuration_invalid".into())),
        ),
        (
            "Fonso’s program refused, version",
            Why::HostRefused(Some("host_version_unsupported".into())),
        ),
        (
            "Fonso’s program refused, policy",
            Why::HostRefused(Some("host_policy_refused".into())),
        ),
        ("Archived", Why::Archived),
        ("Released", Why::Released { deleted_at: None }),
        (
            "Released, deletion named",
            Why::Released {
                deleted_at: Some(END),
            },
        ),
        ("Not allowed", Why::NotAllowed),
        ("Refused by the program", Why::RunnerRefused),
        ("Not checked", Why::NotChecked),
        ("Invalid", Why::Invalid),
        ("Too large", Why::TooLarge),
        (
            "Request too long",
            Why::RequestTooLong(RequestTooLong {
                bytes: 80_000,
                max_bytes: 64_000,
            }),
        ),
        ("Another message has this id", Why::IdConflict),
        ("Files", Why::Files),
        ("Room ended", Why::RoomEnded),
        ("Not in room", Why::NotInRoom),
        ("Unknown", Why::Unknown),
    ] {
        cases.push((format!("Stopped: {name}"), stop(why), false));
    }
    for (name, end) in [
        ("No longer signed in", ModelEnd::NotSignedIn),
        ("Gone", ModelEnd::Unknown),
    ] {
        for (name_kind, provider, model) in [
            ("named", Some("anthropic".into()), Some("example-2".into())),
            ("unnamed", None, None),
            (
                "unknown provider",
                Some("unknown-provider".into()),
                Some("example-2".into()),
            ),
        ] {
            cases.push((
                format!("Stopped: model, {name}, {name_kind}"),
                stop(Why::ModelGone {
                    end,
                    provider,
                    model,
                }),
                false,
            ));
        }
    }
    for (name, trouble) in [
        ("Too large", FileTrouble::TooLarge { limit: None }),
        (
            "Too large, limit given",
            FileTrouble::TooLarge {
                limit: Some(12_000_000),
            },
        ),
        ("No space", FileTrouble::NoSpace),
        ("Not taken", FileTrouble::NotTaken),
        ("Damaged", FileTrouble::Damaged),
        ("Lost", FileTrouble::Lost),
        ("Not permitted", FileTrouble::NotPermitted),
        ("Folder changed", FileTrouble::FolderChanged),
        ("Folder unsafe", FileTrouble::FolderUnsafe),
        ("Not on this device", FileTrouble::NotOnThisDevice),
        ("Too many", FileTrouble::TooMany),
        (
            "Too large together",
            FileTrouble::TooLargeTogether { limit: None },
        ),
        (
            "Too large together, limit given",
            FileTrouble::TooLargeTogether {
                limit: Some(40_000_000),
            },
        ),
    ] {
        cases.push((
            format!("Stopped: file, {name}"),
            stop(Why::File(trouble)),
            false,
        ));
    }
    cases
}
