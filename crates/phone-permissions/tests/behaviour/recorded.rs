//! The recorded answers, as whole pages in a text that a person can read through.

use std::{collections::BTreeSet, fmt::Write, fs, path::Path};

use crate::support::*;

/// `pages.txt` has the page for each list that was recorded, and for each revoke what it makes of the row. After a change
/// that is meant, `PHONE_PERMISSIONS_PAGES=write` writes the file anew, and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let mut pages = String::new();
    let mut seen = BTreeSet::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let list = fs::read_to_string(root.join("SHA256SUMS")).expect("the list of the samples");
    // The inventory also covers each service's own README and checksum file.
    let files: Vec<&str> = list
        .lines()
        .map(|line| &line[66..])
        .filter(|file| file.ends_with(".json"))
        // The direct Plexus identity recordings are checked as typed rows in `identity.rs`.
        .filter(|file| !file.starts_with("permission-identity-plexus-0.1.14/"))
        .collect();
    assert!(files.len() > 100);
    for file in files {
        let sample = fs::read(root.join(file)).expect("a sample");
        let sample: Value = serde_json::from_slice(&sample).expect("JSON");
        if !pages.is_empty() {
            pages.push('\n');
        }
        writeln!(pages, "== {file}").unwrap();
        // These files record the provider or evaluator side of the contract, not what a phone receives.
        if matches!(
            file,
            "permissions-entry-row-v1/inputs/cases.json"
                | "permissions-secret-fleet-served-v1/inputs/cases.json"
                | "permissions-secret-fleet-served-v1/inputs/removals.json"
                | "permissions-v1/federated-precedence.json"
                | "permissions-v1/provider-revoke-expired.json"
                | "permissions-v1/provider-revoke-not-found.json"
                | "permissions-v1/provider-revoke-refused-agent.json"
                | "permissions-v1/provider-revoke-revoked.json"
                | "permissions-v1/provider-revoke-stopping.json"
        ) {
            writeln!(pages, "-- no phone page").unwrap();
            continue;
        }
        let mut parts = Vec::new();
        walk(&sample, "", &mut parts);
        for (path, shown) in parts {
            // Most samples begin with the same list.
            if seen.insert(shown.clone()) {
                writeln!(
                    pages,
                    "-- {}\n{shown}",
                    if path.is_empty() { "/" } else { &path }
                )
                .unwrap();
            }
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_PERMISSIONS_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// Finds each answer in a sample. The samples have several shapes.
fn walk(value: &Value, path: &str, parts: &mut Vec<(String, String)>) {
    match value {
        Value::Object(members) => {
            let request = members.get("request").or_else(|| members.get("params"));
            let answer = members.get("reply");
            let method = members.get("method").and_then(Value::as_str);
            // These have tests of their own.
            let is_signed = matches!(
                method,
                Some("permissions.prepare" | "permissions.record" | "fleet.record_publish")
            );
            if let (Some(request), Some(answer)) = (request, answer)
                && !is_signed
                && answer.get("grants").is_none()
                && (request.get("id").is_some() || is_about_one(request))
            {
                parts.push((path.to_owned(), revoked(request, answer)));
            }
            if members.contains_key("modules") && members.contains_key("version") {
                parts.push((path.to_owned(), page(value)));
            }
            // An empty list of a module shows nothing.
            let is_a_list = request.is_some_and(|one| one["method"] == "permissions.list")
                && answer.is_some_and(|one| one["grants"] != json!([]));
            let of_module = answer.filter(|_| members.contains_key("tag") || is_a_list);
            let of_module = members.get("result").or(of_module);
            if let Some(rows) = of_module.and_then(|answer| answer["grants"].as_array()) {
                parts.push((path.to_owned(), page_of_modules(rows)));
            }
            for (name, rows) in members {
                if let (true, Some(rows)) = (name.starts_with("inventory_"), rows.as_array()) {
                    parts.push((format!("{path}/{name}"), page_of_modules(rows)));
                }
            }
            for (name, member) in members {
                if name != "provider_replies" && name != "catalog" {
                    walk(member, &format!("{path}/{name}"), parts);
                }
            }
        }
        Value::Array(all) => {
            for (index, one) in all.iter().enumerate() {
                walk(one, &format!("{path}/{index}"), parts);
            }
        }
        _ => {}
    }
}

/// What modules answer to Approvals. Approvals puts the name of each before its rows.
fn page_of_modules(rows: &[Value]) -> String {
    let mut names: Vec<&str> = rows
        .iter()
        .filter_map(|row| row["module"].as_str())
        .collect();
    names.dedup();
    let entry = |name: &&str| {
        let own = rows.iter().filter(|row| row["module"] == **name);
        module(name, &own.cloned().collect::<Vec<_>>())
    };
    let modules: Vec<Value> = names.iter().map(entry).collect();
    page(&json!({"version": "v", "modules": modules}))
}

/// A call about several rows is never made here.
fn is_about_one(request: &Value) -> bool {
    let targets = request.get("targets").and_then(Value::as_array);
    targets.is_some_and(|targets| targets.len() == 1)
}

/// The only computer, which the samples call by the first machine id, and a second one that hasn't answered.
fn reader() -> Permissions {
    let mut all = Permissions::new();
    all.set_computers(vec![
        Computer {
            modules: [].into(),
            ..computer(0)
        },
        Computer {
            modules: [].into(),
            ..computer(1)
        },
    ]);
    all.set_fonsos(vec![
        fonso("agent-alf", "Alf", 0),
        fonso("agent-river", "River", 1),
    ]);
    all
}

pub fn page(reply: &Value) -> String {
    let mut all = reader();
    let taken = hears(&mut all, 0, reply.to_string().as_bytes(), 2_000_000);
    assert_eq!(taken.unexpected, None);
    shown(&all)
}

fn shown(all: &Permissions) -> String {
    let mut to = String::new();
    let page = all.page();
    for note in page.notes.iter() {
        let note = match note {
            Note::NotYetRead { .. } => continue,
            Note::ModuleOff {
                module, read_at, ..
            } => format!("{} is off, rows from {read_at:?}", module.id),
            Note::ModuleUnread { module, .. } => format!("{} couldn't be read", module.id),
            Note::ModuleIncomplete { module, .. } => {
                format!("{} couldn't read all of its own", module.id)
            }
            Note::StillStarting { .. } => {
                "it's still starting, so something may be missing".to_owned()
            }
            Note::RowsUnreadable { module, count, .. } => {
                format!("{count} of {} can't be shown", module.id)
            }
            other => format!("{other:?}"),
        };
        writeln!(to, "NOTE {note}").unwrap();
    }
    for holder in &page.holders {
        writeln!(to, "{:?} {:?}: {}", holder.key, holder.name, holder.count).unwrap();
        for row in all.holder(&holder.key, 2_000_000).rows {
            write_row(&mut to, &row);
        }
    }
    to.trim_end().to_owned()
}

fn write_row(to: &mut String, row: &Row) {
    let sentence = row.sentence.as_ref().map_or("-", TheirWords::as_str);
    write!(
        to,
        "  * {} | {sentence}\n    {:?} by {}",
        row.subject.as_str(),
        row.offer,
        row.module.name
    )
    .unwrap();
    if let Some(line) = &row.line {
        write!(to, ", \"{}\"", line.as_str()).unwrap();
    }
    if row.effect != Effect::Allowed {
        write!(to, ", {:?}", row.effect).unwrap();
    }
    if !row.counts {
        to.push_str(", DOESN'T COUNT AT THE MOMENT");
    }
    if row.everywhere {
        to.push_str(", on all computers");
    }
    if row.broad {
        to.push_str(", broad");
    }
    if row.through_worker {
        to.push_str(", through a worker");
    }
    if let Some(name) = &row.held_by {
        write!(to, ", held by {}", name.as_str()).unwrap();
    }
    if !row.methods.is_empty() {
        write!(to, ", only {}", row.methods.join(", ")).unwrap();
    }
    if let Some(at) = row.ends.at {
        write!(
            to,
            ", ends at {at}{}",
            if row.ends.over { ", which is over" } else { "" }
        )
        .unwrap();
    }
    if let Some(with) = row.ends.with {
        write!(to, ", ends with {with:?}").unwrap();
    }
    if let Some(computer) = &row.fonso_is_on {
        write!(to, ", left behind, now on {}", computer.name).unwrap();
    }
    if row.parent.is_some() {
        to.push_str(", below the row that it ends with");
    }
    if row.revoked {
        to.push_str(", REVOKED EVERYWHERE");
    }
    to.push('\n');
    match &row.mail {
        None => {}
        Some(Mail::Unreadable { id }) => {
            writeln!(to, "    mail: can't be read, rule {id}").unwrap()
        }
        Some(Mail::Rule(rule)) => {
            let twin = if rule.reads_like_another {
                ", LIKE ANOTHER"
            } else {
                ""
            };
            writeln!(
                to,
                "    mail: account {}, from {:?}, to {:?}, connection {:?}{twin}",
                rule.account, rule.from, rule.to, rule.connection
            )
            .unwrap();
        }
    }
    let which = |computer: &WhichComputer| {
        let paired = computer
            .paired
            .as_ref()
            .map(|paired| format!(" = {}", paired.name));
        let name = computer.name.as_deref().unwrap_or("?");
        format!(
            "{name} ({}){}",
            computer.short_id,
            paired.unwrap_or_default()
        )
    };
    for place in &row.places {
        let state = match &place.state {
            PlaceState::Kept(Kept::Removing { on }) => ("being removed", removals(on, which)),
            PlaceState::Kept(Kept::Everywhere { on }) => ("removed on all", removals(on, which)),
            PlaceState::Kept(Kept::Failed { on }) => {
                let on: Vec<String> = on
                    .iter()
                    .map(|one| format!("{} {:?}", which(&one.computer), one.state))
                    .collect();
                ("removed here, not confirmed", on.join(", "))
            }
            other => ("", without_reason(other)),
        };
        let seen = match place.seen {
            Seen::WithTheList => String::new(),
            Seen::NotSince(at) => format!(", not checked since {at:?}"),
        };
        writeln!(
            to,
            "    on {}{seen}: {} {}",
            place.computer.name, state.0, state.1
        )
        .unwrap();
        if let Some(waiting) = place.waiting {
            let can = if place.can_confirm {
                ", and can be confirmed"
            } else {
                ""
            };
            writeln!(to, "      waits: {waiting:?}{can}").unwrap();
        }
        if let Some(problem) = &place.problem {
            writeln!(to, "      doesn't work now: \"{}\"", problem.as_str()).unwrap();
        }
        match &place.stopped_by {
            None => {}
            Some(StoppedBy::Another) => writeln!(to, "      stopped by another rule").unwrap(),
            Some(StoppedBy::Refusal(other)) => writeln!(
                to,
                "      stopped by \"{}\" of {:?}",
                other.words.as_str(),
                other.holder
            )
            .unwrap(),
        }
    }
    for one in &row.elsewhere {
        writeln!(
            to,
            "    also on {}: {:?}, {:?}",
            which(&one.computer),
            one.state,
            one.why
        )
        .unwrap();
    }
}

fn removals(on: &[RemovalOn], which: impl Fn(&WhichComputer) -> String) -> String {
    let on: Vec<String> = on
        .iter()
        .map(|one| format!("{} {:?}", which(&one.computer), one.state))
        .collect();
    on.join(", ")
}

/// How a row stands on one computer. The reasons beside that have tests of their own.
fn without_reason(state: &PlaceState) -> String {
    match state {
        PlaceState::Revoked { stopping, .. } => format!("Revoked {{ stopping: {stopping} }}"),
        PlaceState::Pending { since, message, .. } => {
            format!("Pending {{ since: {since:?}, message: {message:?} }}")
        }
        PlaceState::NotRevoked(refused, _) => format!("NotRevoked({refused:?})"),
        other => format!("{other:?}"),
    }
}

/// A row that such a request names, revoked, with the recorded answer.
pub fn revoked(request: &Value, reply: &Value) -> String {
    let target = request
        .get("targets")
        .map_or(request, |targets| &targets[0]);
    let mut held = with(
        row("x"),
        json!({"id": target["id"], "module": target["module"]}),
    );
    if let Some(grant) = target.get("grant_id") {
        let fleet = json!({"grant_id": grant, "row_key": target["row_key"], "computers": []});
        held = with(held, json!({"fleet": fleet}));
    }
    let name = target["module"].as_str().expect("a module").to_owned();
    let list = answer("v", &[module(&name, &[held])]);
    let mut all = reader();
    hears(&mut all, 0, &list, 1);
    let asks = all.press(&only(&all).key);
    let _ = all.heard(asks[0].id, Came::Answer(&list), 1);
    let asked = question(&all);
    let calls = all.confirm(asked.id, &asked.choices[0]);
    let sent: Value = serde_json::from_str(&calls[0].params).expect("JSON");
    // Both forms are allowed for a row of one computer, and nothing here goes to all with one call.
    let is_ours = request
        .get("scope")
        .is_none_or(|scope| scope == "this_computer")
        && request.get("targets").is_some() == target.get("grant_id").is_some();
    if is_ours {
        assert_eq!(sent, *request, "what is sent is what was recorded");
    }
    let ended = all.ended(calls[0].id, End::Answer(reply.to_string().as_bytes()));
    assert_eq!(ended.unexpected, None);
    assert!(ended.ask.is_some());
    let mut to = format!(
        "REVOKE {request}\n  {}",
        without_reason(&states(&only(&all))[0])
    );
    for said in all.page().said {
        write!(to, "\n  says {:?}", said.message.as_str()).unwrap();
    }
    to
}
