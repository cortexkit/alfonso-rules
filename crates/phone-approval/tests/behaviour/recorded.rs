//! The cards and answers that the real service has recorded.

use phone_approval::{
    By, CardText, Change, Command, CommandParts, Difference, End, Ending, Event, Fact, Fonso, Gone,
    Kind, Labeled, Offer, OnlyDecline, Outcome, Page, Paragraph, Part, Place, Silence, State,
    Target, Tool, What, Who, Without,
};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{
    OTHER, OWN, Phone, SECOND, answer_of, bytes, check_of, id, names, own_fonso, sample_card, with,
};

fn text(text: &str) -> CardText {
    CardText {
        text: text.to_owned(),
        at: phone_approval::At::AsWritten,
    }
}

fn at(path: impl Into<std::sync::Arc<str>>, text: &str) -> CardText {
    CardText {
        text: text.to_owned(),
        at: phone_approval::At::Card(path.into()),
    }
}

fn fact(index: usize, label: &str, value: &str) -> Fact {
    Fact {
        label: at(format!("facts/{index}/label"), label),
        value: at(format!("facts/{index}/value"), value),
    }
}

fn offer(id: &str, label: &str, allows: bool) -> Offer {
    Offer {
        id: id.to_owned(),
        label: at(format!("options/{id}/label"), label),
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

/// The page of a card that was opened from an alert and read once.
fn page(card: &Value) -> Page {
    Phone::with(card).page()
}

/// A page with nothing but this, to compare a whole one with.
fn bare(page: &Page, who: Who, what: What, options: Vec<Offer>) -> Page {
    Page {
        id: page.id.clone(),
        version: page.version,
        choices: page.choices,
        state: State::Open { without: None },
        place: Place::On("studio".to_owned()),
        who: Some(who),
        filed_by: None,
        what: Some(what.into()),
        end: End::Never,
        continue_until: None,
        silence: Silence::NotSaid,
        sections: Vec::new(),
        ticks_allow: None,
        text: None,
        programs: None,
        has_lookalikes: false,
        options,
        folder_choice: None,
        only_decline: None,
        signed: None,
        key_note: None,
        line: None,
    }
}

fn what(kind: Kind, title: &str, prompt: &str) -> What {
    What {
        kind,
        media: None,
        spending: None,
        title: Some(at("title", title)),
        prompt: Some(at("prompt", prompt)),
        target: None,
        command: None,
        tool: None,
        note: None,
        facts: Vec::new(),
        explanation: None,
        changes: None,
        warnings: Vec::new(),
        comparison: None,
        capabilities: Vec::new(),
        preview: None,
        source: None,
        dry_run: None,
        field: None,
        has_sign_in: false,
    }
}

#[test]
fn a_permission_that_a_fonso_has_passed_on() {
    for tagged in [false, true] {
        passed_on_permission(tagged);
    }
}

fn passed_on_permission(tagged: bool) {
    let page = page(&sample_card(
        &crate::recording(
            "tool-permission-v1.1/phone-get-escalated-reply.json",
            tagged,
        ),
        "",
    ));
    let who = Who::Worker {
        // The computer has only the id for a name, and that isn't one.
        of: Fonso {
            id: "agent".to_owned(),
            name: None,
            needs_id: true,
        },
        title: None,
    };
    let what = What {
        tool: Some(Tool {
            command: None,
            paths: vec![text("/tmp/file")],
            covers: Some(text("/tmp/file")),
            operation: Some("read".into()),
            home: None,
            suggested_is: None,
            has_lasting_yes: true,
        }),
        note: Some(text("Please decide")),
        facts: if tagged {
            vec![
                fact(0, "Folder", "/tmp"),
                fact(1, "Reason", "Inspect file"),
                fact(2, "Fonso's note", "Please decide"),
            ]
        } else {
            vec![
                fact(0, "Action", "Reads files"),
                fact(1, "Paths", "/tmp/file"),
                fact(2, "Reason", "Inspect file"),
                fact(3, "Fonso's note", "Please decide"),
            ]
        },
        ..what(
            Kind::ToolPermission,
            "Worker permission",
            if tagged {
                "A Fonso wants to read file"
            } else {
                "A Fonso wants to read 1 path: /tmp/file"
            },
        )
    };
    let options = vec![
        offer("allow_once", "Allow once", true),
        offer(
            "allow_scope",
            if tagged {
                "Until this worker ends, allow reading /tmp/file"
            } else {
                "Allow for this task"
            },
            true,
        ),
        offer("deny", "Don't allow", false),
    ];
    let expected = Page {
        silence: Silence::Option(at("options/deny/label", "Don't allow")),
        filed_by: Some(text("Agent Foundational Toolkit")),
        ..bare(&page, who, what, options)
    };
    assert_eq!(page, expected);
}

fn differs(index: usize, label: &str, change: Change) -> Difference {
    Difference {
        label: at(format!("comparison/rows/{index}/label"), label),
        change,
    }
}

/// What an automation can do, what its new version changes, and what is odd about it. Whoever allows it has read that.
#[test]
fn an_automation_says_what_it_can_do_and_what_has_changed() {
    let served = |file: &str| {
        let answer = sample(file);
        let is_bare = answer.get("result").is_some();
        let result = if is_bare {
            &answer["result"]
        } else {
            &answer["reply"]["result"]
        };
        result.clone()
    };
    // A form from which several Fonsos make automations of their own. Its yes has another name than that of an automation.
    let new = Phone::with(&served("flow-card-structure-v1/install-phone-get.json"));
    let what = new.page().what.expect("it can be read");
    assert_eq!(what.kind, Kind::Install);
    let rows: Vec<&str> = (what.capabilities.iter())
        .map(|row| row.label.text.as_str())
        .collect();
    assert_eq!(
        rows,
        [
            "Runs",
            "Can read",
            "Can change",
            "Wakes",
            "Can be set up for"
        ]
    );
    let last = what.capabilities.last().expect("five");
    assert_eq!(last.value, at("capabilities/rows/4/value", "synapse"));
    assert!(what.comparison.is_none() && what.warnings.is_empty());
    assert_eq!(new.offered(), ["allow", "deny"]);
    assert!(new.approval.unknown().is_empty());

    let update = Phone::with(&served("flow-card-structure-v1/update-phone-get.json"));
    let what = update.page().what.expect("it can be read");
    let odd = "synapse doesn't announce findings changes yet, so for now this flow runs only on its 6-hour timer.";
    assert_eq!(what.warnings, [at("warnings/0", odd)]);
    let comparison = what.comparison.as_ref().expect("a comparison");
    assert_eq!(
        comparison.against,
        at("comparison/against", "version 2, which you approved")
    );
    assert!(comparison.note.is_some());
    // The card says the same twice, for apps that don't know the comparison.
    assert_eq!(what.changes, None);
    let every = "Every 15 minutes";
    let runs = "When the chosen module reports new findings, and every 6 hours";
    let old = "Health findings of prefrontal, striatum, basal, synapse, broca and aft";
    let expected = [
        differs(
            0,
            "Runs",
            Change::Changed {
                before: Some(at("comparison/rows/0/before", every)),
                after: at("comparison/rows/0/after", runs),
            },
        ),
        differs(
            1,
            "Can read",
            Change::Removed(at("comparison/rows/1/before", old)),
        ),
        differs(
            2,
            "Can read",
            Change::Added(at(
                "comparison/rows/2/after",
                "Health findings and events of the chosen module",
            )),
        ),
        differs(
            3,
            "Can be set up for",
            Change::Changed {
                before: Some(at(
                    "comparison/rows/3/before",
                    "prefrontal, striatum, basal, synapse, broca, aft",
                )),
                after: at("comparison/rows/3/after", "synapse"),
            },
        ),
        differs(
            4,
            "Script",
            Change::Changed {
                before: None,
                after: at("comparison/rows/4/after", "New version. Source shows it."),
            },
        ),
    ];
    assert_eq!(comparison.rows, expected);
    assert_eq!(update.offered(), ["allow", "deny"]);

    // As Automations files them for a Fonso's own ones.
    for (name, can_do, differences, yes) in [
        ("agent-new", 4, 0, "approve"),
        ("agent-update-v2", 0, 2, "approve"),
        ("package-register", 4, 0, "allow"),
    ] {
        let file = format!("basal-flow-install-cards-served-v1.2/{name}-phone-get.json");
        let phone = Phone::with(&served(&file));
        let what = phone.page().what.expect("it can be read");
        assert_eq!(what.capabilities.len(), can_do, "{name}");
        let rows = what.comparison.as_ref().map_or(0, |its| its.rows.len());
        assert_eq!(rows, differences, "{name}");
        assert!(what.source.is_some(), "{name}");
        assert!(phone.offered().contains(&yes.to_owned()), "{name}");
        assert_eq!(phone.approval.unknown(), <Vec<String>>::new(), "{name}");
    }
    // One that uses saved keys is allowed with a signature. What it says of itself stands apart from what is signed, and says the same.
    let file = "basal-flow-install-cards-served-v1.2/flow-secrets-phone-get.json";
    let page = Phone::with(&served(file)).page();
    let signed = page.signed.expect("its yes is a signature");
    let own = signed.says_itself.expect("an automation says what it does");
    assert_eq!(own.capabilities.len(), 4);
    assert!(own.comparison.is_none() && own.warnings.is_empty() && own.source.is_some());
}

/// A part of the comparison that can't be read could be the one that the person wouldn't have allowed.
#[test]
fn a_comparison_counts_as_a_whole() {
    let update = sample("flow-card-structure-v1/update-phone-get.json")["result"].clone();
    let with_row = |row: Value| {
        with(update.clone(), |card| {
            card["comparison"]["rows"][0] = row.clone()
        })
    };
    for row in [
        json!({"label": "Runs", "change": "changed", "before": "Every hour"}),
        json!({"label": "Runs", "change": "added", "before": "Every hour", "after": "Every day"}),
        json!({"label": "Runs", "change": "removed", "after": "Every day"}),
        json!({"label": "Runs", "change": "moved"}),
        json!({"change": "added", "after": "Every day"}),
        json!({"label": "Runs", "change": "added", "after": null}),
    ] {
        let phone = Phone::with(&with_row(row.clone()));
        let only_decline = phone.page().only_decline;
        assert_eq!(only_decline, Some(OnlyDecline::NotReadable), "{row}");
        assert_eq!(phone.offered(), ["deny"], "{row}");
    }
    // A new word for a change hides nothing: its texts stand there.
    let row = json!({"label": "Runs", "change": "moved", "before": "At eight", "after": "At nine"});
    let phone = Phone::with(&with_row(row));
    let what = phone.page().what.expect("it can be read");
    let rows = &what.comparison.as_ref().expect("a comparison").rows;
    let both = Change::Other(vec![
        at("comparison/rows/0/before", "At eight"),
        at("comparison/rows/0/after", "At nine"),
    ]);
    assert_eq!(rows[0], differs(0, "Runs", both));
    assert_eq!(phone.offered(), ["allow", "deny"]);

    for (member, wrong) in [
        ("warnings", json!("one text")),
        ("comparison", json!({"against": "version 2"})),
        ("comparison", json!({"rows": []})),
        ("capabilities", json!({"rows": [{"label": "Runs"}]})),
    ] {
        let phone = Phone::with(&with(update.clone(), |card| card[member] = wrong.clone()));
        let only_decline = phone.page().only_decline;
        assert_eq!(
            only_decline,
            Some(OnlyDecline::NotReadable),
            "{member} {wrong}"
        );
    }
}

/// Code Tools couldn't read every part of the command, and the card says so right below it.
#[test]
fn a_command_of_which_something_could_not_be_read() {
    const NOTE: &str =
        "AFT couldn't read every part of this command, so it may use files that aren't shown here.";
    let card = sample("sandbox-escape-v1/partly-read.json")["phone-get"]["reply"]["result"].clone();
    let phone = Phone::with(&card);
    let what = phone.page().what.expect("it can be read");
    let command = what.command.as_ref().expect("a command");
    assert_eq!(command.note, Some(at("command_note", NOTE)));
    assert!(phone.approval.unknown().is_empty());
    assert_eq!(phone.offered(), ["run_once", "decline"]);

    for wrong in [
        json!(""),
        json!(7),
        json!(null),
        json!("Two\nlines"),
        json!("a".repeat(501)),
    ] {
        let phone = Phone::with(&with(card.clone(), |card| {
            card["commandNote"] = wrong.clone();
        }));
        let only_decline = phone.page().only_decline;
        assert_eq!(only_decline, Some(OnlyDecline::NotReadable), "{wrong}");
        assert_eq!(phone.offered(), ["decline"], "{wrong}");
    }
}

#[test]
fn a_command_outside_the_sandbox() {
    let card = sample("sandbox-escape-v1/cases.json")["phone-get"]["reply"]["result"].clone();
    let page = page(&card);
    let who = Who::Worker {
        of: Fonso {
            id: "agent-lark".to_owned(),
            name: Some("Lark".to_owned()),
            needs_id: false,
        },
        title: None,
    };
    let words = |text: &str| Paragraph {
        parts: vec![Part::Words(text.to_owned())],
    };
    let what = What {
        target: Some(Target {
            is_named: false,
            kind: "sandbox_escape".to_owned(),
            label: at("target/label", "Shell command"),
            id: None,
        }),
        command: Some(Command {
            text: text("  printf '%s\\n' 'Garden inventory'\n\tprintf '%s\\n' 'End of example'  "),
            folder: text("/example/orchard"),
            shell: text("/example/bin/sh"),
            marked: CommandParts {
                lines: vec![
                    words("  printf '%s\\n' 'Garden inventory'"),
                    words("\tprintf '%s\\n' 'End of example'  "),
                ],
                folder: words("/example/orchard"),
                shell: words("/example/bin/sh"),
            },
            level: "standard".to_owned(),
            keeps_running: true,
            reason: text("Show the inventory report in the example folder."),
            note: None,
        }),
        ..what(
            Kind::SandboxEscape,
            "Run one command outside the sandbox?",
            "Runs outside the standard sandbox, with full access to your logins and files.",
        )
    };
    let expected = Page {
        // Ten minutes from the moment it was read.
        end: End::At(5_000_000 + 600_000),
        silence: Silence::Option(at("options/decline/label", "Don't run")),
        ..bare(
            &page,
            who,
            what,
            vec![
                offer("run_once", "Run once", true),
                offer("decline", "Don't run", false),
            ],
        )
    };
    assert_eq!(page, expected);
}

#[test]
fn an_ordinary_request_with_a_preview() {
    let mut card = sample_card("consent-phone-v1/browser-get-pending.json", "");
    card.as_object_mut().unwrap().remove("expiresAtMs");
    let page = page(&card);
    let who = Who::Fonso(Fonso {
        id: "agent-alf".to_owned(),
        name: Some("ALF".to_owned()),
        // The phone doesn't know this one, so the name is only the computer's word.
        needs_id: true,
    });
    let what = What {
        target: Some(Target {
            is_named: false,
            kind: "browser".to_owned(),
            label: at("target/label", "docs.example.org"),
            id: None,
        }),
        facts: vec![
            fact(0, "Origin", "https://docs.example.org"),
            fact(1, "Action", "Read page"),
        ],
        preview: Some(Labeled {
            label: at("preview/label", "Page preview"),
            text: text("Documentation index"),
        }),
        ..what(
            Kind::Consent,
            "Allow browser access",
            "Allow reading this documentation page?",
        )
    };
    let options = vec![
        offer("allow_once", "Allow once", true),
        offer("deny", "Not now", false),
    ];
    let expected = Page {
        silence: Silence::Option(at("options/deny/label", "Not now")),
        filed_by: Some(text("Browser and Computer Use")),
        ..bare(&page, who, what, options)
    };
    assert_eq!(page, expected);
}

#[test]
fn a_card_that_only_informs() {
    for tagged in [false, true] {
        informing_card(tagged);
    }
}

fn informing_card(tagged: bool) {
    let page = page(&sample_card(
        &crate::recording("tool-permission-v1.1/phone-macos-reply.json", tagged),
        "",
    ));
    let who = Who::Fonso(Fonso {
        id: "agent".to_owned(),
        name: None,
        needs_id: true,
    });
    let what = What {
        facts: vec![
            fact(0, "Folder", "/protected"),
            fact(
                1,
                "Reason",
                "Open System Settings, Privacy & Security, Files and Folders",
            ),
        ],
        ..what(
            Kind::MacosPermission,
            "macOS permission",
            "Terminal needs macOS permission to access /protected",
        )
    };
    let expected = Page {
        state: State::Open {
            without: Some(Without::OnlyInforms),
        },
        filed_by: Some(text("Agent Foundational Toolkit")),
        ..bare(&page, who, what, Vec::new())
    };
    assert_eq!(page, expected);
}

/// The card on which each of the samples below is opened: long before its end.
fn opened(path: &str, pointer: &str) -> Phone {
    let mut card = sample_card(path, pointer);
    // The samples are from 1970 and from 2027. What counts here is that they are open.
    if card["expiresAtMs"].is_number() {
        card["expiresAtMs"] = json!(1_900_000_000_000_i64);
    }
    Phone::with(&card)
}

#[test]
fn who_asks() {
    let fonso = |id: &str, name: &str| Fonso {
        id: id.to_owned(),
        name: Some(name.to_owned()),
        // The phone of these tests knows only this one.
        needs_id: id != "agent-lark",
    };
    let program = |name| Who::Program(text(name));
    let rows = [
        (
            "sandbox-escape-worker-title-v1/operator-get.json",
            "/reply/result",
            Who::Worker {
                of: fonso("agent-lark", "Lark"),
                title: Some(text("Restore the index")),
            },
        ),
        (
            "tool-permission-v1.1/named-head-phone-get-reply.json",
            "",
            Who::Fonso(fonso("agent-example", "Navigator")),
        ),
        // Both ids are empty.
        (
            "session-cards-v1/access-phone-get-reply.json",
            "",
            Who::QuickSession { project: None },
        ),
        (
            "session-cards-v1/sandbox-phone-get-reply.json",
            "",
            Who::QuickSession { project: None },
        ),
        (
            "consent-requester-astrocyte-v1/alfonso-limit-paired-get-reply.json",
            "",
            program("Spending Tracker"),
        ),
        // `direct` has no name.
        (
            "answer-any-device-v1/phone-get-reply.json",
            "",
            Who::NotNamed,
        ),
    ];
    for (path, pointer, who) in rows {
        for path in recordings(path) {
            assert_eq!(
                opened(&path, pointer).page().who.as_ref(),
                Some(&who),
                "{path}"
            );
        }
    }
}

/// A page that names a Fonso would otherwise not say which part of CortexKit has filed the request for it.
#[test]
fn the_part_that_filed_a_request_is_named_beside_a_fonso() {
    let filed_by = |path: &str, pointer: &str| opened(path, pointer).page().filed_by;
    for path in recordings("tool-permission-v1.1/named-head-phone-get-reply.json") {
        assert_eq!(
            filed_by(&path, ""),
            Some(text("Agent Foundational Toolkit")),
            "{path}"
        );
    }
    // The page says it already, or only one part files such a card.
    for (path, pointer) in [
        (
            "consent-requester-astrocyte-v1/alfonso-limit-paired-get-reply.json",
            "",
        ),
        ("answer-any-device-v1/phone-get-reply.json", ""),
        (
            "sandbox-escape-worker-title-v1/operator-get.json",
            "/reply/result",
        ),
    ] {
        for path in recordings(path) {
            assert_eq!(filed_by(&path, pointer), None, "{path}");
        }
    }
}

/// The label beside an id comes from the computer that has sent the card, and somebody can have taken it over.
#[test]
fn a_fonso_that_asks_is_named_by_this_phone_or_with_its_id() {
    for path in recordings("tool-permission-v1.1/named-head-phone-get-reply.json") {
        name_of_asker(sample_card(&path, ""));
    }
}

fn name_of_asker(mut card: Value) {
    let who = |card: &Value, fonsos: &[(&str, &str)]| {
        let mut phone = Phone::with(card);
        let mut names = names();
        let own = fonsos.iter().map(|(id, name)| own_fonso(id, name));
        names.computers.own_fonsos = own.collect();
        phone.does(Event::Names(names));
        match phone.page().who {
            Some(Who::Fonso(fonso) | Who::Worker { of: fonso, .. }) => fonso,
            other => panic!("{other:?}"),
        }
    };
    let of = |name: &str, needs_id: bool| Fonso {
        id: "agent-example".to_owned(),
        name: Some(name.to_owned()),
        needs_id,
    };
    let maple = ("agent-example", "Maple");
    for by_worker in [false, true] {
        // The computer says "Navigator".
        assert_eq!(who(&card, &[maple]), of("Maple", false), "{by_worker}");
        assert_eq!(who(&card, &[]), of("Navigator", true));
        // It's called like one that this phone knows, and isn't that one.
        assert_eq!(
            who(&card, &[("agent-other", "Navigator")]),
            of("Navigator", true)
        );
        // Two of the same name don't say which one it is.
        assert_eq!(
            who(&card, &[maple, ("agent-other", "Maple")]),
            of("Maple", true)
        );
        card["subject"]["agentId"] = json!("worker-1");
    }
}

/// Automations files these cards itself, so only its own part of the card can name the Fonso that has written the automation.
#[test]
fn who_has_written_an_automation_asks() {
    let mut card = sample_card("consent-phone-v1/flow-install-get-pending.json", "");
    let author = |file: &str| {
        let filing = sample(&format!("basal-flow-install-cards-v1.10/{file}.json"));
        filing["params"]["flow_install"]["author"].clone()
    };
    let wren = Fonso {
        id: "ag_vector_sample".to_owned(),
        name: Some("Wren".to_owned()),
        needs_id: false,
    };
    let program = Who::Program(text("Agent Coordination"));
    let who = |card: &Value, knows: bool| {
        let mut phone = Phone::with(card);
        let mut names = names();
        if knows {
            let known = own_fonso("ag_vector_sample", "Wren");
            names.computers.own_fonsos.push(known);
        }
        phone.does(Event::Names(names));
        phone.page().who
    };
    assert_eq!(who(&card, true), Some(program.clone()), "an older computer");

    card["flowInstall"]["author"] = author("agent");
    assert_eq!(who(&card, true), Some(Who::Fonso(wren.clone())));
    assert_eq!(who(&card, false), Some(program.clone()), "never an id");

    // The card's own subject says who asked. The author is no proof of it.
    let mut other = card.clone();
    other["subject"] =
        json!({"agentId": "agent-lark", "headAgentId": "agent-lark", "label": "Lark"});
    assert!(matches!(who(&other, true), Some(Who::Fonso(fonso)) if fonso.id == "agent-lark"));

    card["flowInstall"]["author"] = author("local");
    assert_eq!(who(&card, true), Some(program.clone()));
    card["flowInstall"]["author"] = json!({"agent_id": 7});
    assert_eq!(who(&card, true), Some(program.clone()));
    // Only an automation has an author.
    card["flowInstall"]["author"] = author("agent");
    card["kind"] = json!("consent");
    assert_eq!(who(&card, true), Some(program));
}

#[test]
fn what_is_offered() {
    // Each option with what it needs: `!` a check, `!!` two taps.
    let of = |phone: &Phone| -> Vec<String> {
        (phone.page().options.iter())
            .map(|offer| {
                let check = if offer.needs_check { "!" } else { "" };
                let taps = if offer.is_dangerous { "!!" } else { "" };
                format!("{}{check}{taps}", offer.id)
            })
            .collect()
    };
    let rows: [(&str, &str, &[&str], Option<OnlyDecline>); 14] = [
        (
            "danger-option-group-v1/get-declared.json",
            "/reply",
            &[
                "app_30m",
                "app_always",
                "deny",
                "computer_30m!!",
                "computer_always!!",
            ],
            None,
        ),
        (
            "danger-option-group-v1/get-undeclared.json",
            "/reply",
            &["app_30m", "app_always", "deny"],
            None,
        ),
        (
            "answer-any-device-v1/phone-get-reply.json",
            "",
            &["allow_once!", "deny"],
            None,
        ),
        (
            "sandbox-escape-v1/always.json",
            "/get-with-feature/reply/result",
            &["run_once", "always_programs!!", "decline"],
            None,
        ),
        (
            "session-cards-v1/access-phone-get-reply.json",
            "",
            &["allow_once", "deny"],
            None,
        ),
        // Its typed facts are on `what.media` and its words are the app's, so the served prompt and facts aren't drawn.
        (
            "consent-requester-astrocyte-media-v1.3/allowance-exhausted-phone-get-reply.json",
            "",
            &["allow_once!", "deny"],
            None,
        ),
        (
            "consent-requester-astrocyte-media-v1.3/rule-ask-phone-get-reply.json",
            "",
            &["allow_once", "deny"],
            None,
        ),
        // It has a text to read first.
        (
            "option-presence-v1/phone.json",
            "/get/reply/result",
            &["approve", "always_exact!", "deny"],
            None,
        ),
        (
            "consent-phone-v1/flow-decision-get-pending.json",
            "",
            &["allow_once", "deny"],
            None,
        ),
        (
            "flow-decision-phone-v1/decision-reenable-phone-get.json",
            "",
            &["reenable", "keep"],
            None,
        ),
        (
            "flow-decision-phone-v1/decision-reconcile-phone-get.json",
            "",
            &["not_applied", "applied", "cancel", "leave"],
            None,
        ),
        (
            "flow-decision-phone-v1/decision-grant-lost-phone-get.json",
            "",
            &["check_now", "keep_disabled"],
            None,
        ),
        (
            "consent-card-text-v1/flow-install-phone-get.json",
            "",
            &["allow_once", "deny"],
            None,
        ),
        (
            "consent-phone-v1/package-get-pending.json",
            "",
            &["allow", "deny"],
            None,
        ),
    ];
    for (path, pointer, options, only_decline) in rows {
        for path in recordings(path) {
            let phone = opened(&path, pointer);
            assert_eq!(of(&phone), options, "{path}");
            assert_eq!(phone.page().only_decline, only_decline, "{path}");
        }
    }
}

/// Automations asks how an automation goes on. Whatever the answers are, each is a button, and the page has all that the card says.
#[test]
fn a_question_about_an_automation_can_be_answered() {
    for name in ["reenable", "reconcile", "grant-lost"] {
        let path = format!("flow-decision-phone-v1/decision-{name}-phone-get.json");
        let card = sample(&path)["result"].clone();
        let mut phone = opened(&path, "/result");
        let what = phone.page().what.unwrap();
        assert_eq!(what.kind, Kind::FlowDecision, "{name}");
        assert_eq!(
            what.title,
            Some(at("title", card["title"].as_str().unwrap()))
        );
        let filed: Vec<_> = (card["facts"].as_array().unwrap().iter())
            .enumerate()
            .map(|(index, one)| {
                fact(
                    index,
                    one["label"].as_str().unwrap(),
                    one["value"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(what.facts, filed, "{name}");
        for option in card["options"].as_array().unwrap() {
            let id = option["id"].as_str().unwrap();
            let offer = phone.offer(id);
            assert_eq!(
                offer.label,
                at(
                    format!("options/{id}/label"),
                    option["label"].as_str().unwrap()
                ),
                "{name}"
            );
            assert_eq!(offer.allows, option["effect"] == "choose", "{name}: {id}");
        }
        let first = card["options"][0]["id"].as_str().unwrap();
        let (_, answer) = answer_of(&phone.taps(first)).unwrap();
        assert_eq!(answer["choiceId"], first, "{name}");
    }
}

/// The paths on a card are those of the person's computer, and that can be one with Windows. They're shown letter for letter, and
/// nobody here asks how a path has to look.
#[test]
fn a_path_of_a_windows_computer_is_shown_as_it_is() {
    for set in ["windows-paths-v1", "windows-paths-v1-0.98.0"] {
        windows_paths(set);
    }
}

fn windows_paths(set: &str) {
    for file in ["tool-read", "tool-write", "tool-exec"] {
        let path = format!("{set}/{file}.json");
        let card = sample(&path)["phone"]["get"]["reply"]["result"].clone();
        let page = page(&card);
        let filed = card["paths"].as_array().unwrap().iter();
        let filed: Vec<_> = filed.map(|path| text(path.as_str().unwrap())).collect();
        let what = page.what.expect(file);
        assert_eq!(what.tool.as_ref().expect(file).paths, filed, "{file}");
        assert_eq!(page.only_decline, None, "{file}");
        assert_eq!(
            page.options
                .iter()
                .map(|one| one.id.as_str())
                .collect::<Vec<_>>(),
            card["options"]
                .as_array()
                .unwrap()
                .iter()
                .map(|one| one["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            "{path}"
        );
    }
    let card =
        sample(&format!("{set}/sandbox-escape.json"))["phone"]["get"]["reply"]["result"].clone();
    let page = page(&card);
    let what = page.what.expect("it can be read");
    let command = what.command.as_ref().expect("it says what would run");
    assert_eq!(command.folder, text(r"C:\Users\zoe\garden"));
    assert_eq!(command.shell, text(r"C:\Program Files\Git\bin\bash.exe"));
    assert_eq!(page.only_decline, None);
}

#[test]
fn where_it_counts_and_what_silence_does() {
    let path = "consent-card-applies-to-v1/operator-get-reply.json";
    let place = opened(path, "").page().place;
    let everywhere = Place::EveryComputer {
        asked_on: "studio".to_owned(),
    };
    assert_eq!(place, everywhere);

    let path = "consent-card-no-answer-v1/operator-get-reply.json";
    let words = "The flow stays disabled and keeps checking the grant in the background.";
    assert_eq!(
        opened(path, "").page().silence,
        Silence::Words(at("no_answer", words))
    );
}

#[test]
fn how_it_ended() {
    let answered = |by| {
        (
            Ending::Allowed(Some(at("options/allow_once/label", "Allow once"))),
            by,
            None,
        )
    };
    let rows = [
        (
            "answer-any-device-v1/phone-answer-reply.json",
            "/result/elicitation",
            answered(By::ThisPhone),
        ),
        (
            "answer-any-device-v1/desktop-answer-reply.json",
            "/result/elicitation",
            answered(By::AnotherDevice),
        ),
        // A permission card doesn't name the device.
        (
            "tool-permission-v1.1/access-escalated-phone-get-after-answer-reply.json",
            "",
            answered(By::Somebody),
        ),
        (
            "tool-permission-v1.1/access-escalated-phone-get-after-head-deny-reply.json",
            "",
            (Ending::Declined(None), By::Fonso, None),
        ),
        (
            "tool-permission-v1.1/access-escalated-phone-get-after-worker-withdraw-reply.json",
            "",
            (Ending::Withdrawn, By::Nobody, None),
        ),
        (
            "consent-phone-v1/package-get-expired.json",
            "",
            (Ending::Expired, By::Nobody, None),
        ),
        (
            "consent-phone-v1/package-get-withdrawn.json",
            "",
            (Ending::Withdrawn, By::Nobody, None),
        ),
        (
            "consent-phone-settled-v1/answered-after-ack-executed-phone-get.json",
            "",
            (
                Ending::Allowed(Some(at("options/allow/label", "Approve"))),
                By::Somebody,
                Some(Outcome::Done),
            ),
        ),
        (
            "consent-no-expiry-v1/execution-reason-phone-get-reply.json",
            "",
            (
                Ending::Allowed(Some(at("options/allow_once/label", "Allow once"))),
                By::Somebody,
                Some(Outcome::NotDone(Some("session_ended".to_owned()))),
            ),
        ),
    ];
    for (path, pointer, (how, by, outcome)) in rows {
        for path in recordings(path) {
            let card = sample_card(&path, pointer);
            let State::Settled(settled) = page(&card).state else {
                panic!("{path} has ended");
            };
            assert_eq!(
                (&settled.how, &settled.by, &settled.outcome),
                (&how, &by, &outcome),
                "{path}"
            );
            assert_eq!(settled.at, card["answeredAtMs"].as_i64(), "{path}");
        }
    }
}

#[test]
fn a_card_that_is_no_longer_kept() {
    let mut phone = Phone::new();
    let number = phone.opens(None, "el_1");
    let refusal = sample("consent-phone-settled-v1/pruned-after-ack-phone-get.json");
    let code = refusal["code"].as_str().unwrap().to_owned();
    let end = phone_approval::Reading::Refused(code, phone.age());
    phone.does(phone_approval::Event::Read(number, end));
    assert_eq!(phone.state(), State::Gone(Gone::NotThere));
}

/// The whole way of the recorded answers: the card, the tap, what goes out, and what came back.
#[test]
fn recorded_ways() {
    let media = "consent-requester-astrocyte-media-v1.3";
    let mut ways = vec![
        (
            sample_card("answer-any-device-v1/phone-get-reply.json", ""),
            sample("answer-any-device-v1/phone-answer-request.json")["params"].clone(),
            sample("answer-any-device-v1/phone-answer-reply.json"),
        ),
        (
            sample("sandbox-escape-v1/cases.json")["phone-get"]["reply"]["result"].clone(),
            sample("sandbox-escape-v1/cases.json")["run-once"]["params"].clone(),
            sample("sandbox-escape-v1/cases.json")["run-once"]["reply"].clone(),
        ),
        (
            sample("danger-option-group-v1/get-declared.json")["reply"].clone(),
            sample("danger-option-group-v1/answer-danger-declared.json")["request"].clone(),
            json!({"result": sample("danger-option-group-v1/answer-danger-declared.json")["reply"]}),
        ),
        (
            sample_card(
                &format!("{media}/allowance-exhausted-phone-get-reply.json"),
                "",
            ),
            sample(&format!(
                "{media}/allowance-exhausted-phone-answer-request.json"
            ))["params"]
                .clone(),
            sample(&format!(
                "{media}/allowance-exhausted-phone-answer-reply.json"
            )),
        ),
        (
            sample_card(&format!("{media}/rule-ask-phone-get-reply.json"), ""),
            sample(&format!("{media}/rule-ask-phone-answer-request.json"))["params"].clone(),
            sample(&format!("{media}/rule-ask-phone-answer-reply.json")),
        ),
    ];
    for (folder, get, answer) in [
        (
            "consent-requester-astrocyte-card-wait-v1",
            "search-phone-get",
            "search-answered-phone-answer",
        ),
        (
            "consent-requester-astrocyte-run-v1",
            "once-phone-get",
            "once-phone-answer",
        ),
        (
            "consent-requester-astrocyte-run-v1",
            "over-phone-get",
            "over-phone-answer",
        ),
        (
            "consent-requester-engram-v1",
            "phone-approval-phone-get",
            "phone-approval-phone-answer",
        ),
        (
            "consent-requester-prefrontal-v1",
            "phone-approval-phone-get",
            "phone-approval-phone-answer",
        ),
    ] {
        ways.push((
            sample_card(&format!("{folder}/{get}-reply.json"), ""),
            sample(&format!("{folder}/{answer}-request.json"))["params"].clone(),
            sample(&format!("{folder}/{answer}-reply.json")),
        ));
    }
    for (mut card, mut request, reply) in ways {
        // Without an end, so that the phone's clock has no say here.
        if card["kind"] == "sandbox_escape" {
            card["expiresAtMs"] = json!(1_900_000_000_000_i64);
        } else {
            card.as_object_mut().unwrap().remove("expiresAtMs");
        }
        let option = request["choiceId"].as_str().unwrap().to_owned();
        let mut phone = Phone::with(&card);
        let mut actions = phone.taps(&option);
        if phone.page().options.iter().any(|offer| offer.is_armed) {
            assert_eq!(actions, []);
            phone.waits(SECOND);
            actions = phone.taps(&option);
        }
        if let Some(check) = check_of(&actions) {
            actions = phone.is_checked(check, phone_approval::Checked::Verified);
        }
        let (number, params) = answer_of(&actions).expect("it goes out");
        // The same but for the list of what this version can show, which is always whole.
        request["clientFeatures"] = json!(phone_approval::CLIENT_FEATURES);
        assert_eq!(params, request);

        phone.is_answered(number, bytes(&reply));
        let State::Settled(settled) = phone.state() else {
            panic!("{option} has settled it: {:?}", phone.state());
        };
        let is_media = phone
            .page()
            .what
            .as_ref()
            .is_some_and(|what| what.media.is_some());
        if is_media {
            // A media card's choices have the app's own words, so no served label goes in `how`.
            assert!(matches!(settled.how, Ending::Allowed(None)), "{settled:?}");
        } else {
            assert!(
                matches!(settled.how, Ending::Allowed(Some(_))),
                "{settled:?}"
            );
        }
        // In every one of them the answer names its device or was the one that the computer recorded just then.
        let device = reply["result"]["elicitation"]["answeredDevice"].as_str();
        let by = if device.is_none_or(|device| device == OWN) {
            By::ThisPhone
        } else {
            By::AnotherDevice
        };
        assert_eq!(settled.by, by, "{option}");
    }
}

#[test]
fn choices_go_out_as_recorded() {
    let cases = sample("consent-card-picks-v2/cases.json");
    let first = &cases["phone_pending"]["reply"]["body"]["result"]["records"][0];
    let settled = &cases["phone_approved"]["reply"]["body"]["result"]["elicitation"];
    let stale = &cases["answer_refusals"]["stale-digest"]["reply"]["body"];

    let mut phone = Phone::with(first);
    assert!(
        !phone.offer("approve").is_ready,
        "nothing is chosen in advance"
    );
    phone.picks("calendars", "orchard", true);
    phone.picks("calendars", "volunteers", true);
    let check = check_of(&phone.taps("approve")).expect("this card wants a check");
    let sent = phone.is_checked(check, phone_approval::Checked::Verified);
    let (number, params) = answer_of(&sent).expect("it goes out");
    assert_eq!(params["picksDigest"], first["picksDigest"]);
    let chosen = json!({"calendars": ["orchard", "volunteers"], "chats": []});
    assert_eq!(params["selections"], chosen);

    // The things have changed meanwhile. What still exists stays chosen.
    phone.is_answered(number, bytes(stale));
    assert_eq!(
        phone.page().line,
        Some(phone_approval::Line::ChoicesGone {
            names: vec![CardText {
                text: "Orchard shifts".to_owned(),
                at: phone_approval::At::AsWritten
            }],
            more: 0,
        }),
    );
    assert_eq!(phone.page().sections[0].chosen, ["volunteers"]);
    phone.waits(SECOND);
    phone.picks("calendars", "greenhouse", true);
    let check = check_of(&phone.taps("approve")).expect("this card wants a check");
    let sent = phone.is_checked(check, phone_approval::Checked::Verified);
    let (number, params) = answer_of(&sent).expect("it goes out");
    let mut recorded = cases["phone_approved"]["params"].clone();
    recorded["clientFeatures"] = json!(phone_approval::CLIENT_FEATURES);
    // The service takes them in any order, and here they have the card's.
    recorded["selections"]["calendars"] = json!(["greenhouse", "volunteers"]);
    assert_eq!(params, recorded);

    // The recorded phone has another fingerprint than this one.
    let mut settled = settled.clone();
    settled["answeredDevice"] = json!(OWN);
    settled["selections"] = params["selections"].clone();
    phone.is_answered(number, crate::support::yes(&settled));
    let State::Settled(settled) = phone.state() else {
        panic!("it has ended");
    };
    assert_eq!(settled.by, By::ThisPhone);
    assert_ne!(OWN, OTHER);
}

/// Every recorded refusal of an answer with choices leaves the card open, and says what is wrong.
#[test]
fn recorded_refusals_of_choices() {
    use phone_approval::Line;
    let cases = sample("consent-card-picks-v2/cases.json");
    let refusals = cases["answer_refusals"].as_object().unwrap();
    assert_eq!(refusals.len(), 9);
    let refusals = refusals
        .iter()
        .flat_map(|refusal| [(refusal, false), (refusal, true)]);
    for ((name, refusal), is_error) in refusals {
        let result = &refusal["reply"]["body"]["result"];
        let card = &result["elicitation"];
        let mut phone = Phone::with(card);
        phone.picks("calendars", "greenhouse", true);
        let check = check_of(&phone.taps("approve")).unwrap();
        let sent = phone.is_checked(check, phone_approval::Checked::Verified);
        let (number, _) = answer_of(&sent).unwrap();
        if is_error {
            // The same refusal of the call itself: a code, a message, and no card.
            let message = result.get("message").map(Value::to_string);
            let code = result["code"].as_str().unwrap().to_owned();
            let message = message.unwrap_or_default();
            let end = phone_approval::Answered::Refused { code, message };
            phone.does(phone_approval::Event::Answered(number, end));
            assert_eq!(phone.state(), State::Looking, "{name}");
            phone.reads(card);
        } else {
            phone.is_answered(number, bytes(&refusal["reply"]["body"]));
        }
        let line = match name.as_str() {
            "stale-digest" => Line::Changed,
            "duplicate-id" | "too-few-picks" | "unknown-id" => Line::WrongChoices {
                section: "calendars".to_owned(),
            },
            // It names a section that the card doesn't have.
            "extra-section" => Line::NotAnswered,
            // The check was done, so it's the phone that isn't accepted.
            "development-phone" | "missing-phone-mark" => Line::YesNotAccepted,
            "decline-with-picks" | "missing-selections" => Line::NotOffered,
            other => panic!("{other} has no line yet"),
        };
        assert_eq!(phone.page().line, Some(line), "{name}");
        assert_eq!(phone.state(), State::Open { without: None }, "{name}");
    }
}

#[test]
fn recorded_refusals_of_other_answers() {
    use phone_approval::{Answered, Event, Line};
    let sandbox = sample("sandbox-escape-v1/cases.json");
    let error = |case: &str| {
        sandbox[case]["reply"]["error"]["code"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let open = State::Open { without: None };
    for (code, state, line) in [
        (error("answer-at-expiry"), State::Over, None),
        (
            error("desktop-answer-refused"),
            open.clone(),
            Some(Line::PhoneNotAccepted),
        ),
        (
            error("head-answer-refused"),
            open.clone(),
            Some(Line::PhoneNotAccepted),
        ),
        (
            error("unverified-run-once-refused"),
            open,
            Some(Line::YesNotAccepted),
        ),
    ] {
        let mut phone = Phone::with(&sandbox["phone-get"]["reply"]["result"]);
        let (number, _) = answer_of(&phone.taps("run_once")).unwrap();
        phone.does(Event::Answered(
            number,
            Answered::Refused {
                code: code.clone(),
                message: String::new(),
            },
        ));
        assert_eq!((phone.state(), phone.page().line), (state, line), "{code}");
    }

    // A reply that is a refusal, with the card beside it or without.
    for tagged in [false, true] {
        refusals_with_or_without_card(tagged);
    }
}

fn refusals_with_or_without_card(tagged: bool) {
    use phone_approval::Line;
    let quick = sample_card(
        &crate::recording("session-cards-v1/access-phone-get-reply.json", tagged),
        "",
    );
    for (path, state, line) in [
        (
            "session-cards-v1/access-answer-lasting-reply.json",
            State::Open { without: None },
            Some(Line::NotOffered),
        ),
        (
            "tool-permission-v1.1/phone-head-leg-reply.json",
            State::Gone(Gone::FonsoDecides),
            None,
        ),
        (
            "consent-phone-v1/answer-not-found.json",
            State::Gone(Gone::NotThere),
            None,
        ),
    ] {
        let mut phone = Phone::with(&quick);
        let (number, _) = answer_of(&phone.taps("allow_once")).unwrap();
        phone.is_answered(number, bytes(&sample(&crate::recording(path, tagged))));
        assert_eq!((phone.state(), phone.page().line), (state, line), "{path}");
    }
}

/// A quick session that works in a project says so. Every other label without a Fonso can be the raw id of a program.
#[test]
fn a_quick_session_has_its_project() {
    for path in recordings("session-cards-v1/sandbox-phone-get-reply.json") {
        project_of_quick_session(sample_card(&path, ""));
    }
}

fn project_of_quick_session(recorded: Value) {
    let asks = |label: &str| {
        let card = with(recorded.clone(), |card| {
            card["subject"]["label"] = json!(label)
        });
        page(&card).who.unwrap()
    };
    let project = Some(text("Garden"));
    assert_eq!(
        asks("Quick session in project Garden"),
        Who::QuickSession { project }
    );
    let program = Who::Program(text("Agent Foundational Toolkit"));
    for raw in ["reserved:aft", "Quick sessions", "in project Garden", ""] {
        assert_eq!(asks(raw), program, "{raw}");
    }
}

/// The name of a plugin's package comes along, for its picture. A broken one takes nothing else away.
#[test]
fn a_target_has_the_name_of_its_package() {
    for path in recordings("phone-ordinary-cards-v1/target-id.json") {
        name_of_target_package(&sample(&path));
    }
}

fn name_of_target_package(recorded: &Value) {
    let mut cards = recorded["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|step| step["route"] == "phone" && step["request"]["method"] == "consent.get");
    let mut target = |id: Option<Value>| {
        let mut card = cards.next().unwrap()["reply"]["result"].clone();
        if let Some(id) = id {
            card["target"]["id"] = id;
        }
        page(&card).what.unwrap().target.clone().unwrap()
    };
    let mail = |id: Option<&str>| Target {
        is_named: false,
        kind: "app".to_owned(),
        label: at("target/label", "Mail"),
        id: id.map(str::to_owned),
    };
    assert_eq!(target(Some(json!(7))), mail(None));
    assert_eq!(target(None), mail(Some("@example/plugin-mail")));
}

fn recordings(path: &str) -> impl Iterator<Item = String> {
    let newer = crate::recording(path, true);
    [Some(path.to_owned()), (newer != path).then_some(newer)]
        .into_iter()
        .flatten()
}

#[test]
fn the_recorded_spending_request_names_the_amount_and_requires_presence() {
    let sample = sample("budget-card-wait-v1/search-card.json");
    let mut card = sample["filing"]["params"].clone();
    // Spending Tracker records the filing and the card id, not a phone read of the card.
    card["elicitationId"] = sample["reply"]["result"]["card_id"].clone();
    card["state"] = json!("pending");
    card["requirePresence"] = card["require_presence"].clone();
    card["noAnswer"] = card["no_answer"].clone();
    let mut phone = Phone::with(&card);
    let page = phone.page();
    let what = page.what.unwrap();
    assert_eq!(what.prompt.as_ref().unwrap().text, card["prompt"]);
    assert_eq!(
        what.facts,
        [
            fact(0, "Daily limit", "$1.00"),
            fact(1, "Spent today", "$0.00"),
            fact(2, "This needs about", "$2.00")
        ]
    );
    assert_eq!(
        page.silence,
        phone_approval::Silence::Words(at(
            "no_answer",
            "The spend stays blocked while it exceeds the limit."
        ))
    );
    assert!(check_of(&phone.taps("allow_once")).is_some());
}

#[test]
fn recorded_config_plan_replies_show_the_recorded_end() {
    for (name, choice) in [
        ("local-approve", "approve"),
        ("local-decline", "decline"),
        ("paired-approve", "approve"),
    ] {
        let sample = sample(&format!("config-plan-local-v1.1/{name}.json"));
        let card = &sample["answer"]["reply"]["result"]["elicitation"];
        assert_eq!(card["answeredChoiceId"], choice);
        let page = page(card);
        assert_eq!(page.what.unwrap().kind, Kind::Settings);
        assert!(
            matches!(page.state, State::Settled(_)),
            "{name}: {:?}",
            page.state
        );
        assert!(page.options.is_empty());
    }
}

#[test]
fn recorded_non_consent_replies_never_offer_an_approval() {
    // A grant's presence in a list, a tool card in a chat, or a vault operation's response isn't a pending `consent` card.
    let permissions =
        sample("permissions-credential-grants-vectors-v1/permissions-credential-grants-v1.json");
    let vault = sample("vault-app-approval-vectors-v2.1/cases.json");
    let replies = permissions["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["reply"].clone());
    let vault_calls = vault["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["follow_up"]["body"].clone());
    let chat = [
        "01-page",
        "02-views",
        "03-records",
        "04-template-row",
        "05-template-page",
    ]
    .map(|name| sample(&format!("phone-reader-carried-cards-v1/{name}.json")));
    for reply in replies.chain(vault_calls).chain(chat) {
        assert!(reply.is_object());
        let mut phone = Phone::new();
        let read = phone.opens(None, "el_1");
        phone.does(Event::Read(
            read,
            phone_approval::Reading::Answered(bytes(&reply), phone.age()),
        ));
        assert_eq!(phone.state(), State::Away);
        assert!(phone.page().options.is_empty());
    }
}

/// Every card in every sample, whatever it's about: each text that says something is on the page, letter for letter.
#[test]
fn nothing_is_lost() {
    fn cards<'a>(value: &'a Value, found: &mut Vec<&'a Value>) {
        match value {
            Value::Object(members)
                if members.contains_key("elicitationId") && members.contains_key("state") =>
            {
                found.push(value);
            }
            Value::Object(members) => members.values().for_each(|value| cards(value, found)),
            Value::Array(values) => values.iter().for_each(|value| cards(value, found)),
            _ => {}
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut seen = 0;
    let mut missing = std::collections::BTreeSet::new();
    for folder in std::fs::read_dir(root).unwrap().map(Result::unwrap) {
        if !folder.path().is_dir() {
            continue;
        }
        for file in std::fs::read_dir(folder.path())
            .unwrap()
            .map(Result::unwrap)
        {
            let name = format!(
                "{}/{}",
                folder.file_name().to_string_lossy(),
                file.file_name().to_string_lossy()
            );
            if !name.ends_with(".json") {
                continue;
            }
            let sample = sample(&name);
            let mut found = Vec::new();
            cards(&sample, &mut found);
            // None of the words beside what is signed gets to the page of changed settings.
            for card in found
                .into_iter()
                .filter(|card| card["kind"] != "config_plan")
            {
                seen += 1;
                let mut phone = Phone::new();
                let number = phone.opens(None, id(card));
                assert_eq!(Some(number), phone.reading);
                phone.reads(card);
                let page = phone.page();
                if page.state == State::Unreadable {
                    missing.insert(format!("{name}: unreadable card {}", id(card)));
                }
                if !phone.approval.unknown().is_empty() && card["kind"] == "consent" {
                    missing.insert(format!("{name}: {:?}", phone.approval.unknown()));
                }
                if page.what.as_ref().is_some_and(|what| what.media.is_some()) {
                    // A readable media card's words are the app's sentences from typed facts, not its served texts.
                    continue;
                }
                let own = (page.signed.as_ref()).and_then(|signed| signed.says_itself.as_ref());
                if signed_permission_words(card, &page) {
                    continue;
                }
                let shown = format!("{:?} {own:?}", page.what);
                let mut texts = vec![&card["escalationNote"]];
                // Vault reviews show the purpose and scope of the signed request, not the unsigned filing's title or question.
                let is_vault_review = matches!(
                    page.signed
                        .as_ref()
                        .and_then(|signed| signed.facts.as_deref()),
                    Some(phone_signed::Facts::SecretUse(_) | phone_signed::Facts::VaultAccess(_))
                );
                if !is_vault_review {
                    texts.push(&card["title"]);
                }
                if own.is_none() && !is_vault_review {
                    texts.extend([&card["prompt"], &card["target"]["label"]]);
                }
                for fact in card["facts"].as_array().unwrap() {
                    texts.extend([&fact["label"], &fact["value"]]);
                }
                for part in ["preview", "explanation"] {
                    texts.extend([&card[part]["label"], &card[part]["text"]]);
                }
                // It says for older apps what the comparison says.
                match card.get("comparison") {
                    None => texts.extend([&card["changes"]["label"], &card["changes"]["text"]]),
                    Some(new) => texts.extend([&new["against"], &new["note"]]),
                }
                let empty = Vec::new();
                let list = |its: &'_ Value| its.as_array().unwrap_or(&empty).clone();
                let rows = [
                    list(&card["comparison"]["rows"]),
                    list(&card["capabilities"]["rows"]),
                ]
                .concat();
                for row in &rows {
                    texts.extend(["label", "before", "after", "value"].map(|name| &row[name]));
                }
                let warnings = list(&card["warnings"]);
                texts.extend(&warnings);
                for member in ["command", "cwd", "shell", "reason"] {
                    texts.push(&card["sandboxEscape"][member]);
                }
                for text in texts.into_iter().filter_map(Value::as_str) {
                    if !shown.contains(&format!("{text:?}")) {
                        missing.insert(format!("{name}: {text:?}"));
                    }
                }
            }
        }
    }
    assert!(seen > 80, "{seen} cards");
    assert!(
        missing.is_empty(),
        "{}",
        missing.into_iter().collect::<Vec<_>>().join("\n")
    );
}

/// A permission's scope is in the payload bound to the signed fleet record, not the surrounding prose.
fn signed_permission_words(card: &Value, page: &Page) -> bool {
    use phone_signed::{Decision, Facts, Holder};

    let Some(signed) = &page.signed else {
        return false;
    };
    let shown = match signed.facts.as_deref() {
        Some(Facts::Permission(one)) => std::slice::from_ref(one),
        Some(Facts::Permissions(many)) => many.as_slice(),
        _ => return false,
    };
    let grant = &card["grant"];
    let records = grant["records"]
        .as_array()
        .map_or_else(|| std::slice::from_ref(grant), Vec::as_slice);
    if records
        .iter()
        .any(|record| record["payload_b64url"].as_str().is_none())
    {
        return false;
    }
    let payloads: Vec<_> = records
        .iter()
        .map(|one| crate::signed_support::parts(&one["payload_b64url"]))
        .collect();
    assert_eq!(
        shown.len(),
        payloads.len(),
        "every signed permission is shown"
    );
    for (permission, payload) in shown.iter().zip(&payloads) {
        assert_eq!(permission.issuer, payload["issuer"].as_str().unwrap());
        let computers = permission
            .computers
            .iter()
            .map(|one| one.machine_id.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let expected = payload["computers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one.as_str().unwrap())
            .collect();
        assert_eq!(computers, expected);
        assert_eq!(
            permission.decision,
            match payload["decision"].as_str().unwrap() {
                "use" => Decision::Use,
                "keep_existing" => Decision::KeepExisting,
                other => panic!("unexpected permission decision: {other}"),
            }
        );
        let rows = payload["rows"].as_array().unwrap();
        assert_eq!(permission.rows.len(), rows.len());
        for (row, want) in permission.rows.iter().zip(rows) {
            assert_eq!(row.subject.name.id, want["subject"]["id"].as_str().unwrap());
            assert_eq!(
                format!("{:?}", row.subject.kind).to_ascii_lowercase(),
                want["subject"]["kind"]
            );
            match &row.holder {
                Holder::Fonso { name, workers } => {
                    assert_eq!(name.id, want["holder"]["agent_id"].as_str().unwrap());
                    assert_eq!(*workers, want["holder"]["workers"].as_bool());
                }
                Holder::Automation(flow) => {
                    assert_eq!(flow.flow_id, want["holder"]["flow_id"].as_str().unwrap());
                    assert_eq!(
                        flow.install_id,
                        want["holder"]["install_id"].as_str().unwrap()
                    );
                }
                other => panic!("a bot or saved key should name its holder: {other:?}"),
            }
            match &row.resource {
                Some(resource) => {
                    assert_eq!(resource.key, want["resource"]["key"].as_str().unwrap());
                    assert_eq!(resource.label, want["resource"]["label"].as_str().unwrap());
                    assert_eq!(
                        format!("{:?}", resource.kind).to_ascii_lowercase(),
                        want["resource"]["kind"]
                    );
                }
                None => assert!(want["resource"].is_null()),
            }
            let abilities = ["groups", "actions"]
                .iter()
                .flat_map(|key| want[*key].as_array().into_iter().flatten());
            assert_eq!(row.abilities.len(), abilities.clone().count());
            for ability in abilities {
                let id = ability["id"].as_str().unwrap();
                let shown = row.abilities.iter().find(|shown| shown.id == id).unwrap();
                assert_eq!(shown.label, ability["label"].as_str().unwrap());
                assert_eq!(
                    format!("{:?}", shown.effect).to_ascii_lowercase(),
                    ability["effect"]
                );
            }
        }
        let record = permission.records.first().expect("the signed frame");
        assert_eq!(record.grant_id, payload["grant_id"].as_str().unwrap());
        assert_eq!(record.ends_at_ms, payload["expires_at_ms"].as_i64());
    }

    let all_words = format!("{page:?}");
    let is_signed_word = |word: &str| {
        payloads
            .iter()
            .any(|payload| payload.to_string().contains(&format!("{word:?}")))
    };
    let mut unsigned = vec![&card["title"], &card["prompt"], &card["target"]["label"]];
    for fact in card["facts"].as_array().unwrap() {
        unsigned.extend([&fact["label"], &fact["value"]]);
    }
    for text in unsigned
        .into_iter()
        .filter_map(Value::as_str)
        .filter(|word| !is_signed_word(word))
    {
        assert!(
            !all_words.contains(&format!("{text:?}")),
            "unsigned: {text:?}"
        );
    }
    if matches!(page.state, State::Open { .. }) {
        use phone_approval::{NoYes, NotHere};

        assert!(signed.yes.is_none());
        assert_eq!(
            signed.no_yes,
            Some(if payloads.len() > 1 {
                NoYes::ComputerTooOld
            } else {
                NoYes::NotHere(NotHere::Preparing)
            }),
            "{}: {:?}",
            id(card),
            signed.only_no
        );
    }
    true
}
