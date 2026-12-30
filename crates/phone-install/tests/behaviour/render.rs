//! A page as a text that a person can read through.

use std::fmt::Write;

use phone_install::{
    Changed, Content, Flow, FlowUpdate, From, Mark, Page, Part, Plugin, PluginAction, PluginRow,
    Prose, Review, Service, Status, Text, TextContent, Tools, UsedBy, Wrong,
};

pub fn words(prose: &Prose) -> String {
    let lines = prose.paragraphs.iter().map(|paragraph| {
        let parts = paragraph.parts.iter().map(|part| match part {
            Part::Words(words) => words.clone(),
            Part::Code(code) => format!("[{code}]"),
            Part::Lookalike(text) => text.clone(),
        });
        parts.collect::<String>()
    });
    lines.collect::<Vec<_>>().join(" / ")
}

fn list(rows: &[String]) -> String {
    match rows.is_empty() {
        true => "-".to_owned(),
        false => rows.join("; "),
    }
}

/// The whole page.
pub fn page(page: &Page) -> String {
    let mut out = String::new();
    let asked = &page.asked;
    writeln!(
        out,
        "{:?} {} {} {} on {}: {:?}",
        asked.what,
        asked.kind.word(),
        asked.name,
        asked.version,
        page.computer.name,
        page.state
    )
    .unwrap();
    if let Some(review) = &page.review {
        self::review(review, &mut out);
    }
    for choosing in &page.choosing {
        writeln!(
            out,
            "  chosen in {}: {}",
            choosing.list,
            list(&choosing.chosen)
        )
        .unwrap();
    }
    for access in &page.access {
        let tick = if access.ticked { 'x' } else { ' ' };
        writeln!(
            out,
            "  [{tick}] {} ({}): {:?}",
            words(&access.title),
            access.package,
            access.more
        )
        .unwrap();
    }
    writeln!(out, "  end {:?}, no yes: {:?}", page.end, page.no_yes).unwrap();
    out
}

fn review(review: &Review, out: &mut String) {
    let subject = &review.subject;
    writeln!(
        out,
        "  about {} {} {} {:?}: {}",
        subject.kind.word(),
        subject.name,
        subject.version,
        subject.title,
        words(&subject.summary)
    )
    .unwrap();
    if let Some(proposal) = &review.proposal {
        writeln!(out, "  proposal: {proposal:?}").unwrap();
    }
    if !review.is_complete {
        writeln!(out, "  not complete").unwrap();
    }
    for row in &review.not_checked {
        writeln!(
            out,
            "  not checked: {} {} {:?} {}",
            row.package, row.version, row.module, row.code
        )
        .unwrap();
    }
    for package in &review.packages {
        let status = match &package.status {
            Status::Added => "new".to_owned(),
            Status::Present => "there already".to_owned(),
            Status::Updated { from } => format!("instead of {from}"),
            Status::Removed => "goes".to_owned(),
            Status::Other(word) => format!("?{word}"),
        };
        let from = match &package.from {
            From::Publisher {
                scope,
                fingerprint,
                is_certified,
            } => {
                let mark = if *is_certified {
                    "certified"
                } else {
                    "not certified"
                };
                format!("{scope} {} {mark}", &fingerprint[..8])
            }
            From::GitHub { content } => format!("GitHub {}", &content[..8]),
        };
        writeln!(
            out,
            "  * {} {} {}, {status}, by {from}, with {}: {}{}{}",
            package.kind.word(),
            package.name,
            package.version,
            list(&package.parents),
            words(&package.summary),
            match package.skills.is_empty() {
                true => String::new(),
                false => format!(" [skills: {}]", package.skills.join(", ")),
            },
            if package.needs_approval_here {
                " NEEDS APPROVAL HERE"
            } else {
                ""
            },
        )
        .unwrap();
        if let Some(changelog) = &package.changelog {
            let earlier = match changelog.earlier_are_missing {
                true => ", earlier ones may be missing",
                false => "",
            };
            writeln!(out, "    the publisher says{earlier}:").unwrap();
            for entry in &changelog.entries {
                let changes = entry.changes.iter().map(words).collect::<Vec<_>>();
                writeln!(out, "      {}: {}", entry.version, changes.join("; ")).unwrap();
            }
        }
    }
    for section in &review.sections {
        writeln!(out, "  = {} ({})", section.label, section.module).unwrap();
        match &section.content {
            Content::Text { text, packages } => {
                writeln!(out, "    {packages:?}: {}", words(text)).unwrap();
            }
            Content::Flows { flows } => flows.iter().for_each(|flow| self::flow(flow, out)),
            Content::Plugins { plugins } => {
                plugins.iter().for_each(|plugin| self::plugin(plugin, out));
            }
        }
    }
    for sign_in in &review.sign_ins {
        writeln!(
            out,
            "  sign-in {:?} {:?} for",
            sign_in.need.provider, sign_in.need.address
        )
        .unwrap();
        for by in &sign_in.needed_by {
            writeln!(out, "    {} {} ({})", by.package, by.version, by.module).unwrap();
        }
    }
    for choices in &review.choices {
        writeln!(
            out,
            "  choose {} \"{}\" {:?} for {:?}, {} to {}, note {:?}",
            choices.key,
            choices.label,
            choices.kind,
            choices.packages,
            choices.least,
            choices.most,
            choices.note.as_ref().map(words)
        )
        .unwrap();
        for option in &choices.options {
            let id = if option.needs_its_id {
                " (with its id)"
            } else {
                ""
            };
            writeln!(out, "    {}: {}{id}", option.id, option.label).unwrap();
        }
    }
    if let Some(update) = &review.update {
        for files in &update.files {
            writeln!(
                out,
                "  files of {}: {} {} -> {} {}",
                files.package,
                files.before.version,
                &files.before.digest[..8],
                files.after.version,
                &files.after.digest[..8]
            )
            .unwrap();
        }
        writeln!(out, "  used by {}", used_by(update.used_by.as_ref())).unwrap();
        if update.adds_no_access {
            writeln!(out, "  no additional access").unwrap();
        }
    }
    for flaw in &review.flaws {
        let wrong = match &flaw.wrong {
            Wrong::NotKnown { word: Some(word) } => format!("doesn't know the word {word}"),
            Wrong::NotKnown { word: None } => "doesn't know it".to_owned(),
            wrong => format!("{wrong:?}"),
        };
        writeln!(out, "  ! {}: {wrong}", flaw.place).unwrap();
    }
}

fn used_by(used_by: Option<&UsedBy>) -> String {
    let Some(used_by) = used_by else {
        return "nobody says it".to_owned();
    };
    let users = used_by.users.iter().take(3);
    let users = users.map(|user| format!("{} of {} ({})", user.fonso, user.package, user.detach));
    let cut = if used_by.is_cut { ", CUT" } else { "" };
    format!(
        "{} in all, {} named{cut}: {}",
        used_by.total,
        used_by.users.len(),
        list(&users.collect::<Vec<_>>())
    )
}

fn change(change: &Changed) -> &str {
    match change {
        Changed::Added => "new",
        Changed::Removed => "gone",
        Changed::Changed => "other",
        Changed::Other(word) => word,
    }
}

fn flow(flow: &Flow, out: &mut String) {
    let there = if flow.is_present {
        " (there already)"
    } else {
        ""
    };
    writeln!(
        out,
        "    {} {}{there}: {}",
        flow.package,
        flow.version,
        words(&flow.title)
    )
    .unwrap();
    for (name, prose) in [
        ("for", &flow.purpose),
        ("runs", &flow.runs),
        ("explanation", &flow.explanation),
    ] {
        writeln!(out, "      {name}: {}", words(prose)).unwrap();
    }
    for warning in &flow.warnings {
        writeln!(out, "      WARNING {}", words(warning)).unwrap();
    }
    writeln!(out, "      can read: {}", list(&flow.can_read)).unwrap();
    writeln!(out, "      can change: {}", list(&flow.can_change)).unwrap();
    for (label, value) in &flow.more {
        writeln!(out, "      {label}: {value}").unwrap();
    }
    let source = &flow.source;
    writeln!(
        out,
        "      source: {}, {} bytes, {}",
        source.language,
        source.bytes,
        &source.digest[..8]
    )
    .unwrap();
    let Some(FlowUpdate {
        from,
        changes,
        rows,
        access,
    }) = &flow.update
    else {
        return;
    };
    writeln!(
        out,
        "      update of {from}: {:?}",
        changes.as_ref().map(words)
    )
    .unwrap();
    for row in rows {
        writeln!(
            out,
            "        {} {}: {:?} -> {:?}",
            row.label,
            change(&row.change),
            row.before,
            row.after
        )
        .unwrap();
    }
    match access {
        None => writeln!(out, "        its access wasn't compared").unwrap(),
        Some(access) => {
            let more = access.more.iter().map(|more| format!("{more:?}"));
            let erases = if access.erases_values {
                ", ERASES VALUES"
            } else {
                ""
            };
            writeln!(
                out,
                "        may do more: {}{erases}",
                list(&more.collect::<Vec<_>>())
            )
            .unwrap();
        }
    }
}

fn service(service: &Service) -> String {
    let tools = match &service.tools {
        Tools::Reviewed { reads, writes } => format!("{reads} read, {writes} write"),
        Tools::FromTheServer => "the server says which".to_owned(),
        Tools::Other(word) => format!("?{word}"),
    };
    format!("{} at {}, actions: {tools}", service.name, service.address)
}

fn action(action: Option<&PluginAction>) -> String {
    let Some(action) = action else {
        return "-".to_owned();
    };
    let mut said = format!("{:?}", action.risk);
    said.push_str(if action.asks_first {
        ", asks"
    } else {
        ", doesn't ask"
    });
    for target in &action.targets {
        said.push_str(&format!(", to {target}"));
    }
    if let Some(title) = &action.title {
        said.push_str(&format!(", \"{title}\""));
    }
    for (is_set, word) in [
        (action.sends_email, "sends email"),
        (action.is_unavailable, "not available"),
        (action.returns_credentials, "returns credentials"),
        (action.has_limited_inputs, "limited inputs"),
    ] {
        if is_set {
            said.push_str(&format!(", {word}"));
        }
    }
    said
}

fn plugin(plugin: &Plugin, out: &mut String) {
    let its = plugin
        .service
        .as_ref()
        .map_or("no service".to_owned(), service);
    writeln!(out, "    {} {}: {its}", plugin.package, plugin.version).unwrap();
    for warning in &plugin.warnings {
        writeln!(out, "      WARNING {}", words(warning)).unwrap();
    }
    for row in &plugin.scopes {
        let mark = match row.mark {
            None => "asks for",
            Some(Mark::New) => "NEW",
            Some(Mark::Removed) => "gone",
            Some(Mark::Kept) => "kept",
        };
        writeln!(
            out,
            "      {mark} {} {:?}",
            row.scope.scope, row.scope.label
        )
        .unwrap();
    }
    for need in &plugin.needs {
        writeln!(out, "      needs {} {:?}", need.provider, need.address).unwrap();
    }
    let Some(update) = &plugin.update else {
        return;
    };
    let keeps = if update.keeps_access { "keep" } else { "LOSE" };
    writeln!(
        out,
        "      update of {}: the Fonsos {keeps} their access",
        update.from
    )
    .unwrap();
    for row in &update.rows {
        let row = match row {
            PluginRow::ServiceAdded(one) => format!("new service {}", service(one)),
            PluginRow::ServiceRemoved(one) => format!("gone service {}", service(one)),
            PluginRow::Address { before, after } => format!("address {before} -> {after}"),
            PluginRow::Tools { before, after } => format!("actions from {before} -> {after}"),
            PluginRow::SignIn { before, after } => format!("sign-in {before:?} -> {after:?}"),
            PluginRow::Action {
                name,
                change: what,
                before,
                after,
                also,
            } => format!(
                "action {name} {}: {} -> {}, also {}",
                change(what),
                action(before.as_ref()),
                action(after.as_ref()),
                list(also)
            ),
        };
        writeln!(out, "        {row}").unwrap();
    }
}

/// A program or a comparison.
pub fn text(text: &Text) -> String {
    let mut out = format!("{:?}\n", text.of);
    match &text.content {
        TextContent::Source { language, text } => {
            let lines = text.paragraphs.len();
            let whole = words(text);
            writeln!(out, "  {language}, {lines} lines, {} bytes", whole.len()).unwrap();
        }
        TextContent::Files(files) => {
            for file in &files.files {
                writeln!(
                    out,
                    "  {} {}: {:?} -> {:?}",
                    change(&file.change),
                    file.path,
                    file.before.as_ref().map(|state| state.bytes),
                    file.after.as_ref().map(|state| state.bytes)
                )
                .unwrap();
                let lines = file
                    .lines
                    .as_ref()
                    .map(words)
                    .unwrap_or("no lines".to_owned());
                writeln!(out, "    {}", lines.chars().take(160).collect::<String>()).unwrap();
            }
            writeln!(out, "  files are cut: {}", files.files_are_cut).unwrap();
            writeln!(out, "  used by {}", used_by(files.used_by.as_ref())).unwrap();
        }
    }
    out
}
