use std::fmt::Write as _;
use std::path::Path;

use super::*;
use crate::list::{follow::Failure, now::Now, sample::Sample, thing::Withdrawal, words};
use crate::rows::items::{Arrival, Entry as RowEntry, Trailing};

#[derive(Default)]
struct English(BTreeSet<(&'static str, String)>);

impl English {
    fn add(&mut self, place: &'static str, text: impl AsRef<str>) {
        let text = text.as_ref();
        if !text.is_empty() {
            self.0.insert((place, text.into()));
        }
    }

    fn optional(&mut self, place: &'static str, text: Option<impl AsRef<str>>) {
        if let Some(text) = text {
            self.add(place, text);
        }
    }

    fn entry(&mut self, entry: &RowEntry) {
        match entry {
            RowEntry::Call(call) => {
                self.add("call title", &call.title);
                self.add("call subtitle", &call.subtitle);
                self.add("call duration", &call.took);
                self.optional("call doing", call.doing.as_ref().map(|doing| &doing.words));
                match &call.trailing {
                    Some(Trailing::Text(note)) => self.add("call trailing", &note.text),
                    Some(Trailing::Running { elapsed } | Trailing::Background { elapsed }) => {
                        self.optional("call elapsed", elapsed.as_deref());
                    }
                    _ => {}
                }
                if let Some(body) = &call.body {
                    self.optional("call body note", body.note.as_deref());
                }
                if let Some(items::Preview::Waiting(text)) = &call.preview {
                    self.add("call preview waiting", text);
                }
            }
            RowEntry::Notice(notice) => {
                self.add("call notice source", &notice.from);
                self.add("call notice time", &notice.time);
            }
            RowEntry::Reasoning(_) => {}
        }
    }

    fn arrival(&mut self, arrival: &Arrival) {
        self.add("arrival time", &arrival.time);
        self.optional(
            "arrival ended",
            arrival.ended.as_ref().map(|note| &note.text),
        );
        self.optional(
            "arrival status",
            arrival.status.as_ref().map(|note| &note.text),
        );
        self.optional("arrival subject", arrival.subject.as_deref());
        self.optional("arrival lead", arrival.lead.as_deref());
        self.add("arrival line", &arrival.text);
        self.optional("arrival reading title", arrival.reading.title.as_deref());
        self.optional("arrival woke", arrival.reading.woke.as_deref());
        match &arrival.reading.body {
            Some(crate::words::Body::Text(text)) => {
                self.optional("arrival cut", text.cut_note(crate::Language::English));
                self.optional(
                    "arrival other notices",
                    text.others_note(crate::Language::English),
                );
            }
            Some(crate::words::Body::Command(command)) => {
                self.add("command standing", &command.standing);
                self.optional(
                    "command output cut",
                    command.cut_note(crate::Language::English),
                );
            }
            None => {}
        }
    }

    fn item(&mut self, item: &Item) {
        match item {
            Item::User(user) => {
                self.add("user time", &user.time);
                self.optional("user about", user.about.as_ref().map(|about| &about.label));
                if let Some(sending) = &user.sending {
                    self.add("sending status", &sending.text);
                    self.optional("sending reason", sending.reason.as_deref());
                    self.optional("sending tooltip", sending.tip.as_deref());
                    for action in &sending.actions {
                        self.add("sending action", &action.label);
                    }
                }
            }
            Item::Said(said) | Item::Reply(said) => {
                self.add("reply time", &said.time);
                self.optional("reply about", said.about.as_ref().map(|about| &about.label));
            }
            Item::Work { entries, .. } => entries.iter().for_each(|entry| self.entry(entry)),
            Item::Arrivals(arrivals) => {
                self.optional(
                    "arrival delivery",
                    arrivals
                        .delivery
                        .as_ref()
                        .map(|delivery| delivery.label(crate::Language::English)),
                );
                arrivals
                    .rows
                    .iter()
                    .for_each(|arrival| self.arrival(arrival));
            }
            Item::Message(message) => self.arrival(message),
            Item::Ask(ask) => {
                self.add("ask heading", ask.heading(crate::Language::English));
                self.add("ask standing", &ask.stands);
                self.optional("ask count", ask.count.as_deref());
                if ask.stub {
                    self.add("ask stub", ask.stub_line(crate::Language::English));
                }
            }
            Item::CallCard(card) => {
                self.add("voice call title", &card.title);
                self.add("voice call detail", &card.under);
                self.add("voice call spoken label", card.label());
            }
            Item::Changes(changes) => {
                self.add("diff change", &changes.change);
                self.optional("diff more files", changes.more.as_deref());
            }
            Item::Line(line) => {
                self.add("reply line", &line.text);
                self.optional("reply detail", line.more.as_deref());
                self.optional("reply source", line.said.as_ref().map(|said| &said.from));
                for action in &line.actions {
                    self.add("reply action", action);
                }
            }
            Item::Prompt(prompt) => self.add("prompt time", &prompt.time),
            Item::HandOff { line, sent } => {
                self.item(line);
                sent.iter().for_each(|item| self.item(item));
            }
            Item::Commentary { .. }
            | Item::AskReply(_)
            | Item::Media { .. }
            | Item::Caption { .. } => {}
        }
    }

    fn shown(&mut self, bench: &Bench) {
        for thing in bench.things() {
            match thing {
                Thing::Item(item) => self.item(&item),
                Thing::Entry(entry) => self.entry(&entry),
            }
        }
        for view in &bench.levels {
            for row in view.rows() {
                if let steps::What::Line { summary, .. } = &row.what {
                    for phrase in &summary.phrases {
                        self.add("folded work", phrase);
                    }
                    self.add("folded time", &summary.took);
                }
            }
        }
        let mut now = Now::new();
        let runs = bench.held.runs(bench.view);
        now.take(&bench.held, &runs, Some(bench.setting.now));
        self.optional("running now", now.doing(&bench.setting, &bench.app));
        if let Some(ending) = now
            .ending_run()
            .and_then(|run| run.ending(bench.setting.now, Zone::Utc, crate::Language::English))
        {
            self.add("last run", ending.words);
        }
    }
}

#[test]
fn only_the_computers_explicit_reason_identifies_a_restore() {
    for (code, field) in [
        ("target_unavailable", "reason"),
        ("fed_target_unavailable", "host_reason"),
    ] {
        for member in ["reason", "host_reason", "host_refusal"] {
            let detail = json!({ (member): "restoring" });
            assert_eq!(
                words::held_for_restore(&failure(code, Some(detail))),
                member == field
            );
        }
        assert!(!words::held_for_restore(&failure(code, None)));
    }
    assert!(!words::held_for_restore(&Failure::RouteDead));
}

fn failure(code: &str, detail: Option<Value>) -> Failure {
    Failure::Refused {
        code: code.into(),
        message: "The service’s own words".into(),
        detail,
    }
}

fn failures(out: &mut English) {
    let names = words::Names {
        fonso: "Sam",
        computer: "Workshop",
    };
    for (code, detail) in [
        ("chat_not_readable", None),
        ("session_held_elsewhere", Some(json!({"archive": "arc_1"}))),
        ("session_held_elsewhere", None),
        (
            "provider_unavailable",
            Some(json!({"cause": "key_unavailable"})),
        ),
        (
            "provider_unavailable",
            Some(json!({"cause": "credentials_unavailable"})),
        ),
        (
            "provider_unavailable",
            Some(json!({"cause": "session_restoring"})),
        ),
        (
            "provider_unavailable",
            Some(
                json!({"cause": "session_restoring", "reason": "needs_folder", "path": "/home/sam/work"}),
            ),
        ),
        (
            "provider_unavailable",
            Some(json!({"cause": "session_restoring", "reason": "needs_folder"})),
        ),
        (
            "provider_unavailable",
            Some(json!({"cause": "session_restoring", "reason": "still_used"})),
        ),
        (
            "provider_unavailable",
            Some(json!({"cause": "session_restoring", "reason": "failing"})),
        ),
        (
            "provider_unavailable",
            Some(json!({"cause": "runner_away", "runner": "thalamus-harness"})),
        ),
        (
            "provider_unavailable",
            Some(json!({"cause": "runner_away", "runner": "other-runner"})),
        ),
        ("provider_unavailable", None),
        ("target_unavailable", Some(json!({"reason": "restoring"}))),
        (
            "fed_target_unavailable",
            Some(json!({"host_reason": "restoring"})),
        ),
        ("session_not_backed_up", None),
        ("unknown_session", None),
        ("not_admitted", None),
        ("module_reloading", None),
        ("store_error", None),
        ("unknown_method", None),
    ] {
        let failure = failure(code, detail);
        out.add(
            "chat read failure",
            words::words(&failure, names, crate::Language::English),
        );
        out.add(
            "chat watch failure",
            words::over_rows(None, Some(&failure), crate::Language::English),
        );
    }
    out.add(
        "chat read failure",
        words::words(&Failure::RouteDead, names, crate::Language::English),
    );
    out.add(
        "chat watch failure",
        words::over_rows(None, None, crate::Language::English),
    );
}

fn outbox(out: &mut English) {
    let mut setting = setting();
    setting.withdraws_waiting = true;
    setting.retries_unsent = true;
    let mut app = App::default();
    let mut shown = |entry: &Entry, app: &App| {
        for what in thing::thing(entry, None, &setting, app).things {
            if let Thing::Item(item) = what {
                out.item(&item);
            }
        }
    };
    for (reason, cause, runner) in [
        ("", None, None),
        ("", Some("workdir_missing"), None),
        ("", None, Some("spend_check_unavailable")),
        ("", None, Some("spending_unsettled")),
        ("", None, Some("account_limit_exhausted")),
        ("", None, Some("account_selection_refused")),
        ("", None, Some("concurrency_full")),
        ("", None, Some("account_selection_final")),
        (
            "",
            Some(crate::spend_pause::PLACEMENT_CHANGED),
            Some("account_selection_final"),
        ),
        ("", None, Some("pre_user_unavailable")),
        ("", None, Some("credential_vault_unavailable")),
        ("", None, Some("model_unknown")),
        ("", Some("needs_owner"), Some("session_restoring")),
        ("host_refused", Some("attachment_unreadable"), None),
        ("host_refused", Some("host_configuration_invalid"), None),
        ("host_refused", Some("host_version_unsupported"), None),
        ("host_refused", Some("host_policy_refused"), None),
        ("handover_failed", None, None),
        ("runner_unavailable", None, None),
        ("session_moving", None, None),
        ("withdrawn", None, None),
        ("superseded", None, None),
        ("expired", None, None),
        ("steer_expired", None, None),
        ("session_ended", None, None),
        ("template_part_gone", None, None),
    ] {
        let mut entry = waiting("waiting", "Let’s finish the report.");
        entry.state = State::Refused;
        entry.content.insert("state".into(), json!("unsent"));
        entry.content.insert("reason".into(), json!(reason));
        entry.content.insert("cause".into(), json!(cause));
        if let Some(code) = runner {
            entry.content.insert("runnerCode".into(), json!(code));
        }
        shown(&entry, &app);
    }
    let mut entry = waiting("waiting", "Let’s finish the report.");
    shown(&entry, &app);
    for withdrawal in [
        Withdrawal::Asking,
        Withdrawal::Checking,
        Withdrawal::Delivered,
        Withdrawal::Unavailable,
        Withdrawal::Unsupported,
        Withdrawal::NotSaved,
        Withdrawal::Removed,
        Withdrawal::Ineligible,
    ] {
        app.sent.insert(
            entry.id.clone(),
            SentHere {
                withdrawal: Some(withdrawal),
                ..Default::default()
            },
        );
        shown(&entry, &app);
    }
    entry.state = State::Unknown;
    app.sent.insert(
        entry.id.clone(),
        SentHere {
            not_deleted: Some("It is still waiting".into()),
            ..Default::default()
        },
    );
    shown(&entry, &app);
}

fn walk_files(root: &Path, visit: &mut impl FnMut(&Path, &Value)) {
    let mut files: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|file| file.unwrap().path())
        .collect();
    files.sort();
    for file in files {
        if file.is_dir() {
            walk_files(&file, visit);
        } else {
            match file.extension().and_then(|ext| ext.to_str()) {
                Some("json") => {
                    let body = std::fs::read(&file).unwrap();
                    // Some recordings intentionally contain an unreadable reply.
                    if let Ok(value) = serde_json::from_slice::<Value>(&body) {
                        visit(&file, &value);
                    }
                }
                Some("jsonl") => {
                    for line in std::fs::read_to_string(&file).unwrap().lines() {
                        if let Ok(value) = serde_json::from_str::<Value>(line) {
                            visit(&file, &value);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn collect(out: &mut English, answer: &Answer, notices: &[Answer], app: &App) {
    let mut bench = Bench::new();
    bench.app = app.clone();
    bench.checks = false;
    bench.setting.prompts = true;
    if bench.held.opened(answer) != Taken::Done {
        return;
    }
    bench.draw();
    out.shown(&bench);
    for notice in notices {
        if bench.held.noticed(notice) == Taken::Done {
            bench.draw();
            out.shown(&bench);
        }
    }
}

fn values(value: &Value, visit: &mut impl FnMut(&Value)) {
    visit(value);
    match value {
        Value::Array(values_) => values_.iter().for_each(|value| values(value, visit)),
        Value::Object(object) => object.values().for_each(|value| values(value, visit)),
        _ => {}
    }
}

fn fixtures(out: &mut English) {
    let roots = [
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures"),
        crate::test_support::fixtures().to_owned(),
    ];
    #[derive(Default)]
    struct BesidePage {
        app: App,
        replies: Vec<Value>,
    }

    let mut beside = HashMap::<_, BesidePage>::new();
    for root in &roots {
        walk_files(root, &mut |file, value| {
            let folder = beside.entry(file.parent().unwrap().to_owned()).or_default();
            values(value, &mut |value| {
                if let Some(views) = value.get("views").and_then(Value::as_object) {
                    for (pin, view) in views {
                        if let Some(summary) = view.get("summary") {
                            folder.app.summaries.insert(pin.clone(), summary.clone());
                        }
                    }
                }
                if ["messages", "calls", "notices"]
                    .into_iter()
                    .any(|key| value.get(key).is_some_and(Value::is_object))
                {
                    folder.replies.push(value.clone());
                }
            });
        });
    }
    assert!(
        beside
            .values()
            .any(|folder| !folder.app.summaries.is_empty())
    );
    let mut pages = 0;
    let mut lists = 0;
    for root in &roots {
        walk_files(root, &mut |file, value| {
            let folder = &beside[file.parent().unwrap()];
            values(value, &mut |value| {
                if value.get("messages").is_some_and(Value::is_array) {
                    let mut sample = Sample::of_page(value);
                    let opening = sample.opening();
                    let notices: Vec<_> = folder
                        .replies
                        .iter()
                        .map(|reply| sample.knows(reply))
                        .collect();
                    collect(out, &opening, &notices, &folder.app);
                    pages += 1;
                }
                if value.get("asOf").is_some()
                    && value.get("entries").is_some_and(Value::is_array)
                    && let Ok(answer) = serde_json::from_value::<Answer>(value.clone())
                    && answer.after.is_none()
                {
                    collect(out, &answer, &[], &folder.app);
                    lists += 1;
                }
                if let Some(run) = value.get("lastRun")
                    && let Ok(run) =
                        serde_json::from_value::<crate::transcript::LastRun>(run.clone())
                    && let Some(ending) = run.ending(NOON, Zone::Utc, crate::Language::English)
                {
                    out.add("last run", ending.words);
                }
                if let Some(code) = value.get("code").and_then(Value::as_str)
                    && value.get("message").is_some_and(Value::is_string)
                {
                    let fail = failure(code, value.get("detail").cloned());
                    let names = words::Names {
                        fonso: "Sam",
                        computer: "Workshop",
                    };
                    out.add(
                        "chat read failure",
                        words::words(&fail, names, crate::Language::English),
                    );
                    out.add(
                        "chat watch failure",
                        words::over_rows(None, Some(&fail), crate::Language::English),
                    );
                }
            });
        });
    }
    for (_, chat) in recorded::recorded() {
        collect(out, &chat.opened, &chat.notices, &App::default());
    }
    assert!(
        pages > 100 && lists > 20,
        "walk found {pages} pages and {lists} lists"
    );
}

#[test]
fn english_texts() {
    let mut english = English::default();
    failures(&mut english);
    outbox(&mut english);
    fixtures(&mut english);
    let mut out = String::new();
    for (place, text) in english.0 {
        writeln!(out, "{place}: {text:?}").unwrap();
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/texts/english.txt");
    if std::env::var_os("UPDATE").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &out).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), out);
}
